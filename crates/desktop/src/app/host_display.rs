//! Host-window geometry only. Never changes Android resolution, density or data.
use super::Hub;
use iced::{Rectangle, Size};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Snapshot {
    pub scale: f32,
    pub work_area: Rectangle,
    pub content_size: Size,
}

impl Snapshot {
    fn valid(self) -> bool {
        self.scale.is_finite()
            && self.scale > 0.
            && valid_rect(self.work_area)
            && self.content_size.width.is_finite()
            && self.content_size.height.is_finite()
            && self.content_size.width > 0.
            && self.content_size.height > 0.
    }
}

fn valid_rect(rect: Rectangle) -> bool {
    [rect.x, rect.y, rect.width, rect.height]
        .iter()
        .all(|v| v.is_finite())
        && rect.width > 0.
        && rect.height > 0.
}

/// Keep the title bar/top edge when shrinking. Do not snap ordinary partially
/// spanning windows back onto a monitor; only recover oversized/off-screen ones.
#[cfg(any(test, target_os = "macos"))]
fn fit_frame(frame: Rectangle, area: Rectangle) -> Rectangle {
    if !valid_rect(frame) || !valid_rect(area) {
        return frame;
    }
    let width = frame.width.min(area.width);
    let height = frame.height.min(area.height);
    let offscreen = frame.x >= area.x + area.width
        || frame.x + frame.width <= area.x
        || frame.y >= area.y + area.height
        || frame.y + frame.height <= area.y;
    if width == frame.width && height == frame.height && !offscreen {
        return frame;
    }
    Rectangle {
        x: frame.x.clamp(area.x, area.x + area.width - width),
        y: (frame.y + frame.height - height).clamp(area.y, area.y + area.height - height),
        width,
        height,
    }
}

impl Hub {
    pub(super) fn refresh_host_display(&mut self) {
        #[cfg(target_os = "macos")]
        {
            let minimized = super::minimization::current();
            if minimized != self.minimized {
                if minimized {
                    self.release_inputs();
                }
                self.minimized = minimized;
                for display in self.displays.values() {
                    display.session.set_minimized(minimized);
                }
            }
        }
        if let Some(snapshot) = refresh() {
            self.observe_host_display(snapshot);
        }
    }
    fn observe_host_display(&mut self, snapshot: Snapshot) {
        if snapshot.valid() && self.host_display != Some(snapshot) {
            // A held guest gesture must not continue in a changed coordinate space.
            self.release_inputs();
            self.host_display = Some(snapshot);
        }
    }
}

#[cfg(target_os = "macos")]
fn refresh() -> Option<Snapshot> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSEvent, NSScreen, NSWindowStyleMask};
    use objc2_foundation::{NSPoint, NSRect, NSSize};

    let main = MainThreadMarker::new()?;
    // Main window, not a transient file picker. Queries and mutations stay on
    // AppKit's main thread; worker-thread unit tests simply return None.
    let window = NSApplication::sharedApplication(main).mainWindow()?;
    let screen = window.screen().or_else(|| NSScreen::mainScreen(main))?;
    let rect = |r: NSRect| Rectangle {
        x: r.origin.x as f32,
        y: r.origin.y as f32,
        width: r.size.width as f32,
        height: r.size.height as f32,
    };
    let visible = screen.visibleFrame();
    let area = rect(visible);
    if !valid_rect(area) {
        return None;
    }
    let fullscreen = window.styleMask().contains(NSWindowStyleMask::FullScreen);
    // Never fight a monitor drag or live resize. The existing 3-second refresh
    // retries after release and also catches Dock/work-area changes or unplugging.
    if !fullscreen && !window.inLiveResize() && NSEvent::pressedMouseButtons() == 0 {
        let available = window.contentRectForFrameRect(visible).size;
        let minimum = NSSize::new(1000_f64.min(available.width), 640_f64.min(available.height));
        if minimum.width > 0. && minimum.height > 0. && window.contentMinSize() != minimum {
            window.setContentMinSize(minimum);
        }
        let current = rect(window.frame());
        let fitted = fit_frame(current, area);
        if fitted != current {
            window.setFrame_display(
                NSRect::new(
                    NSPoint::new(fitted.x as f64, fitted.y as f64),
                    NSSize::new(fitted.width as f64, fitted.height as f64),
                ),
                true,
            );
        }
    }
    let content = window.contentRectForFrameRect(window.frame()).size;
    Some(Snapshot {
        scale: window
            .convertRectToBacking(NSRect::new(NSPoint::new(0., 0.), NSSize::new(1., 1.)))
            .size
            .width as f32,
        work_area: area,
        content_size: Size::new(content.width as f32, content.height as f32),
    })
}

#[cfg(windows)]
fn refresh() -> Option<Snapshot> {
    use windows_sys::Win32::{
        Foundation::RECT,
        Graphics::Gdi::*,
        UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::*},
    };
    let mut client = RECT::default();
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let mut pid = 0;
    // SAFETY: the foreground window is borrowed only for these queries. Reject
    // other applications before observing bounds, and check every output.
    let scale = unsafe {
        let window = GetForegroundWindow();
        if window.is_null()
            || GetWindowThreadProcessId(window, &mut pid) == 0
            || pid != std::process::id()
            || IsIconic(window) != 0
            || GetClientRect(window, &mut client) == 0
            || GetMonitorInfoW(
                MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST),
                &mut info,
            ) == 0
        {
            return None;
        }
        GetDpiForWindow(window) as f32 / 96.
    };
    if scale <= 0. {
        return None;
    }
    let r = info.rcWork;
    Some(Snapshot {
        scale,
        work_area: Rectangle {
            x: r.left as f32 / scale,
            y: r.top as f32 / scale,
            width: (r.right - r.left) as f32 / scale,
            height: (r.bottom - r.top) as f32 / scale,
        },
        content_size: Size::new(client.right as f32 / scale, client.bottom as f32 / scale),
    })
}
#[cfg(not(any(windows, target_os = "macos")))]
fn refresh() -> Option<Snapshot> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monitor_transitions_preserve_fitting_windows_and_recover_oversized_ones() {
        let area = Rectangle {
            x: -1920.,
            y: 24.,
            width: 1920.,
            height: 1000.,
        };
        let fitting = Rectangle {
            x: -1800.,
            y: 80.,
            width: 1180.,
            height: 820.,
        };
        assert_eq!(fit_frame(fitting, area), fitting);
        let spanning = Rectangle {
            x: -500.,
            ..fitting
        };
        assert_eq!(fit_frame(spanning, area), spanning);
        let large = Rectangle {
            x: -2100.,
            y: -100.,
            width: 2560.,
            height: 1600.,
        };
        assert_eq!(fit_frame(large, area), area);
        let disconnected = Rectangle {
            x: 2000.,
            y: 100.,
            ..fitting
        };
        let recovered = fit_frame(disconnected, area);
        assert_eq!(recovered.width, fitting.width);
        assert!(recovered.x >= area.x && recovered.x + recovered.width <= area.x + area.width);
        assert_eq!(fit_frame(fitting, Rectangle { width: 0., ..area }), fitting);
    }

    #[test]
    fn dpi_resize_and_work_area_changes_release_input_without_changing_guest_settings() {
        let (mut hub, _) = Hub::new();
        let profile =
            android_hub_domain::Profile::standard("hub-host-screen".into(), "Phone".into(), 5584);
        hub.state = Some(android_hub_infrastructure::Snapshot {
            profiles: vec![profile.clone()],
            runtime: Default::default(),
            android_versions: Default::default(),
        });
        hub.draft = Some(profile.clone());
        hub.busy = false;
        let mut snapshot = Snapshot {
            scale: 2.,
            work_area: Rectangle {
                x: 0.,
                y: 24.,
                width: 1512.,
                height: 930.,
            },
            content_size: Size::new(1180., 820.),
        };
        hub.observe_host_display(snapshot);
        let unchanged = hub.input_epoch;
        hub.observe_host_display(snapshot);
        assert_eq!(hub.input_epoch, unchanged);
        for (scale, width, area_x) in [(1., 1180., -1920.), (1., 1000., -1920.), (2., 1000., 0.)] {
            snapshot.scale = scale;
            snapshot.content_size.width = width;
            snapshot.work_area.x = area_x;
            let epoch = hub.input_epoch;
            hub.observe_host_display(snapshot);
            assert!(hub.input_epoch > epoch);
            assert_eq!(hub.host_display, Some(snapshot));
            assert!(!hub.busy);
            assert!(hub.lifecycle_action.is_none());
            assert_eq!(hub.state.as_ref().unwrap().profiles, vec![profile.clone()]);
            assert_eq!(hub.draft.as_ref(), Some(&profile));
        }
        let before = hub.host_display;
        for scale in [0., -1., f32::NAN, f32::INFINITY] {
            hub.observe_host_display(Snapshot { scale, ..snapshot });
            assert_eq!(hub.host_display, before);
        }
    }
}
