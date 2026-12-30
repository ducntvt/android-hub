//! Host presentation preference. Never changes guest configuration or macOS settings.
use iced::{Color, Theme, theme::Palette};
use std::{path::Path, sync::OnceLock};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Preference {
    #[default]
    System,
    Light,
    Dark,
    Gundam,
    Glass(Preset),
}
impl Preference {
    pub const ALL: [Self; 8] = [
        Self::System,
        Self::Light,
        Self::Dark,
        Self::Gundam,
        Self::Glass(Preset::Smooth),
        Self::Glass(Preset::Lagoon),
        Self::Glass(Preset::Dusk),
        Self::Glass(Preset::Graphite),
    ];
    pub fn is_glass(self) -> bool {
        matches!(self, Self::Glass(_))
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Hệ thống",
            Self::Light => "Sáng",
            Self::Dark => "Tối",
            Self::Gundam => "Gundam",
            Self::Glass(preset) => preset.label(),
        }
    }
    fn key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
            Self::Gundam => "gundam",
            Self::Glass(preset) => preset.key(),
        }
    }
    pub fn theme(self, system_dark: bool) -> Theme {
        match self {
            Self::System => theme(system_dark),
            Self::Light => theme(false),
            Self::Dark => theme(true),
            Self::Glass(preset) => preset.theme(),
            Self::Gundam => GUNDAM
                .get_or_init(|| {
                    Theme::custom(
                        "Android Hub Gundam".into(),
                        Palette {
                            background: iced::color!(0xFAFCFF),
                            text: iced::color!(0x14243C),
                            primary: iced::color!(0x1246B5),
                            success: iced::color!(0x00644E),
                            danger: iced::color!(0xB7192C),
                        },
                    )
                })
                .clone(),
        }
    }
    pub fn load(root: &Path) -> Self {
        let Ok(key) = std::fs::read_to_string(root.join("ui-appearance")) else {
            return Self::System;
        };
        Self::ALL
            .into_iter()
            .find(|p| p.key() == key.trim())
            .unwrap_or_default()
    }
    pub fn save(self, root: &Path) -> std::io::Result<()> {
        let dir = root;
        std::fs::create_dir_all(dir)?;
        let staging = dir.join(format!(".ui-appearance-{}.tmp", std::process::id()));
        std::fs::write(&staging, format!("{}\n", self.key()))?;
        let result = std::fs::rename(&staging, dir.join("ui-appearance"));
        if result.is_err() {
            let _ = std::fs::remove_file(staging);
        }
        result
    }
}

/// Match only the Hub window chrome. Keep application appearance inherited
/// so System continues to follow macOS even while Smooth is selected.
#[cfg(target_os = "macos")]
pub fn smooth_window(preference: Preference) {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{
        NSAppearance, NSAppearanceCustomization, NSAppearanceNameDarkAqua, NSApplication, NSColor,
        NSTitlebarSeparatorStyle, NSWindowStyleMask,
    };
    let Some(main) = MainThreadMarker::new() else {
        return;
    };
    // mainWindow is nil on background launch. Avoid styling transient panels.
    let windows = NSApplication::sharedApplication(main).windows();
    let mut candidates = (0..windows.count())
        .map(|i| windows.objectAtIndex(i))
        .filter(|w| w.styleMask().contains(NSWindowStyleMask::Miniaturizable));
    let (Some(window), None) = (candidates.next(), candidates.next()) else {
        return;
    };
    let Preference::Glass(preset) = preference else {
        window.setTitlebarAppearsTransparent(false);
        window.setTitlebarSeparatorStyle(NSTitlebarSeparatorStyle::Automatic);
        window.setBackgroundColor(Some(&NSColor::windowBackgroundColor()));
        window.setAppearance(None);
        return;
    };
    // SAFETY: AppKit exports this immutable name for the process lifetime.
    let dark = unsafe { NSAppearanceNameDarkAqua };
    if window.appearance().is_none_or(|a| &*a.name() != dark) {
        window.setAppearance(NSAppearance::appearanceNamed(dark).as_deref());
    }
    // Tint the native title bar without changing the content rect or drag region.
    let tint = preset.theme().palette().background;
    let color =
        NSColor::colorWithSRGBRed_green_blue_alpha(tint.r.into(), tint.g.into(), tint.b.into(), 1.);
    if window.backgroundColor() != color {
        window.setBackgroundColor(Some(&color));
    }
    if !window.titlebarAppearsTransparent() {
        window.setTitlebarAppearsTransparent(true);
        window.setTitlebarSeparatorStyle(NSTitlebarSeparatorStyle::None);
    }
}

/// Called on Iced's main thread at startup and the existing 3-second refresh.
/// MainThreadMarker keeps AppKit off worker threads (including unit tests).
#[cfg(target_os = "macos")]
pub fn system_dark() -> Option<bool> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication};
    use objc2_foundation::NSArray;
    let main = MainThreadMarker::new()?;
    let appearance = NSApplication::sharedApplication(main).effectiveAppearance();
    // Apple exports immutable NSString constants. No appearance override is set,
    // so application.effectiveAppearance continues to inherit macOS settings.
    unsafe {
        let names = NSArray::from_slice(&[NSAppearanceNameAqua, NSAppearanceNameDarkAqua]);
        appearance
            .bestMatchFromAppearancesWithNames(&names)
            .map(|name| &*name == NSAppearanceNameDarkAqua)
    }
}
#[cfg(windows)]
pub fn system_dark() -> Option<bool> {
    use windows_sys::Win32::System::Registry::*;
    let mut value = 0u32;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: both strings are static and terminated. Only a DWORD can be returned.
    let code = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            windows_sys::w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            windows_sys::w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&raw mut value).cast(),
            &mut size,
        )
    };
    (code == 0).then_some(value == 0)
}
#[cfg(not(any(windows, target_os = "macos")))]
pub fn system_dark() -> Option<bool> {
    None
}

/// Immutable glass presets share UI behavior. Keys are persisted independently
/// of the displayed names, including the original "smooth" preference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Smooth,
    Lagoon,
    Dusk,
    Graphite,
}

static GLASS: [OnceLock<Theme>; Preset::COUNT] = [const { OnceLock::new() }; Preset::COUNT];

impl Preset {
    pub const COUNT: usize = 4;

    fn label(self) -> &'static str {
        match self {
            Self::Smooth => "Smooth",
            Self::Lagoon => "Lagoon",
            Self::Dusk => "Dusk",
            Self::Graphite => "Graphite",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Smooth => "smooth",
            Self::Lagoon => "lagoon",
            Self::Dusk => "dusk",
            Self::Graphite => "graphite",
        }
    }

    fn theme(self) -> Theme {
        use iced::color;
        GLASS[self as usize]
            .get_or_init(|| {
                let (background, primary) = match self {
                    Self::Smooth => (color!(0x1D273B), color!(0xAFD6FF)),
                    Self::Lagoon => (color!(0x102F32), color!(0x86E8D1)),
                    Self::Dusk => (color!(0x362134), color!(0xFFB9CD)),
                    Self::Graphite => (color!(0x232529), color!(0xE2E6EF)),
                };
                Theme::custom_with_fn(
                    format!("Android Hub {}", self.label()),
                    Palette {
                        background,
                        primary,
                        text: color!(0xF6F9FF),
                        success: color!(0x79E7BC),
                        danger: color!(0xFFA0AF),
                    },
                    |palette| {
                        let mut extended = iced::theme::palette::Extended::generate(palette);
                        extended.background.strong.color = palette.text.scale_alpha(0.13);
                        extended
                    },
                )
            })
            .clone()
    }
}

pub fn is_smooth(theme: &Theme) -> bool {
    GLASS.iter().any(|slot| slot.get() == Some(theme))
}

static GUNDAM: OnceLock<Theme> = OnceLock::new();

pub fn is_gundam(theme: &Theme) -> bool {
    GUNDAM.get() == Some(theme)
}

pub fn theme(dark: bool) -> Theme {
    static LIGHT: OnceLock<Theme> = OnceLock::new();
    static DARK: OnceLock<Theme> = OnceLock::new();
    (if dark { &DARK } else { &LIGHT })
        .get_or_init(|| {
            Theme::custom(
                if dark {
                    "Android Hub Dark"
                } else {
                    "Android Hub Light"
                }
                .into(),
                Palette {
                    background: if dark {
                        Color::from_rgb8(24, 27, 33)
                    } else {
                        Color::WHITE
                    },
                    text: if dark {
                        Color::from_rgb8(236, 239, 245)
                    } else {
                        Color::from_rgb8(33, 36, 41)
                    },
                    primary: if dark {
                        Color::from_rgb8(120, 170, 255)
                    } else {
                        Color::from_rgb8(37, 99, 235)
                    },
                    success: if dark {
                        Color::from_rgb8(100, 210, 158)
                    } else {
                        Color::from_rgb8(20, 106, 66)
                    },
                    danger: if dark {
                        Color::from_rgb8(255, 150, 150)
                    } else {
                        Color::from_rgb8(170, 35, 35)
                    },
                },
            )
        })
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preference_round_trip_and_unknown_fallback_are_independent_of_guest_data() {
        let root = std::env::temp_dir().join(format!("hub-appearance-test-{}", std::process::id()));
        assert_eq!(Preference::load(&root), Preference::System);
        for p in Preference::ALL {
            p.save(&root).unwrap();
            assert_eq!(Preference::load(&root), p);
        }
        let file = root.join("ui-appearance");
        std::fs::write(&file, "future-version").unwrap();
        assert_eq!(Preference::load(&root), Preference::System);
        std::fs::write(&file, [0xff]).unwrap();
        assert_eq!(Preference::load(&root), Preference::System);
        for dark in [false, true] {
            assert_eq!(Preference::System.theme(dark), theme(dark));
            assert_eq!(Preference::Light.theme(dark), theme(false));
            assert_eq!(Preference::Dark.theme(dark), theme(true));
            for p in Preference::ALL {
                assert_eq!(is_smooth(&p.theme(dark)), p.is_glass());
            }
            assert!(!is_smooth(&theme(dark)));
            assert!(is_gundam(&Preference::Gundam.theme(dark)));
            assert!(!is_gundam(&theme(dark)));
        }
        std::fs::remove_dir_all(root).unwrap();
    }
}
