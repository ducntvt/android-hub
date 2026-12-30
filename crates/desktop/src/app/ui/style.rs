//! Semantic colors shared by shell, panels, dialogs and feedback.
use super::*;
use crate::appearance::{is_gundam, is_smooth};

pub(super) const CONTROL_RADIUS: f32 = 10.;
pub(in crate::app) const BODY: u16 = 14;
pub(super) const LABEL: u16 = 13;
pub(super) const CAPTION: u16 = 12;
pub(super) const DIALOG_TITLE: u16 = 20;
pub(super) const SECTION: u16 = 18;
pub(super) const GAP: u16 = 12;

pub(super) fn weighted_text<'a>(
    value: impl text::IntoFragment<'a>,
    size: u16,
    weight: iced::font::Weight,
) -> iced::widget::Text<'a> {
    text(value)
        .size(size)
        .font(iced::Font {
            #[cfg(not(windows))]
            family: iced::font::Family::Name("Inter"),
            weight,
            ..body_font()
        })
        .shaping(text::Shaping::Advanced)
}

// Shape localized headings and user-provided device names with glyph fallback.
pub(super) fn heading_text<'a>(
    value: impl text::IntoFragment<'a>,
    size: u16,
) -> iced::widget::Text<'a> {
    #[cfg(windows)]
    let font = iced::Font {
        weight: iced::font::Weight::Semibold,
        ..body_font()
    };
    #[cfg(not(windows))]
    let font = iced::Font {
        family: iced::font::Family::Name("Helvetica Neue"),
        weight: iced::font::Weight::Medium,
        ..iced::Font::DEFAULT
    };
    text(value)
        .size(size)
        .font(font)
        .shaping(text::Shaping::Advanced)
}

#[derive(Clone, Copy)]
pub(super) enum Surface {
    Base,
    Panel,
    Raised,
    Selected,
    Scrim,
}

pub(super) fn surface(theme: &Theme, role: Surface, radius: f32) -> container::Style {
    if is_smooth(theme) {
        return smooth::surface(theme, role, radius);
    }
    let dark = theme.extended_palette().is_dark;
    let color = match role {
        Surface::Base => theme.palette().background,
        Surface::Panel if gundam::is_navy(theme) => theme.palette().background,
        Surface::Selected if gundam::is_navy(theme) => iced::color!(0x1A3963),
        Surface::Panel if is_gundam(theme) => iced::color!(0xE5ECF6),
        Surface::Raised if is_gundam(theme) => iced::color!(0xD3DEED),
        Surface::Selected if is_gundam(theme) => iced::color!(0xBED7FF),
        Surface::Panel => {
            if dark {
                Color::from_rgb8(31, 35, 43)
            } else {
                Color::from_rgb8(245, 247, 251)
            }
        }
        Surface::Raised => {
            if dark {
                Color::from_rgb8(44, 50, 60)
            } else {
                Color::from_rgb8(233, 237, 243)
            }
        }
        Surface::Selected => {
            if dark {
                Color::from_rgb8(39, 57, 85)
            } else {
                Color::from_rgb8(225, 235, 252)
            }
        }
        Surface::Scrim => Color::from_rgba(0.02, 0.03, 0.05, 0.45),
    };
    let highlighted = matches!(role, Surface::Selected) && gundam::is_navy(theme);
    container::Style {
        background: Some(color.into()),
        text_color: Some(theme.palette().text),
        border: Border {
            radius: if highlighted { 3. } else { radius }.into(),
            color: theme.palette().primary,
            width: if highlighted { 1.5 } else { 0. },
        },
        ..Default::default()
    }
}
pub(super) fn region(theme: &Theme) -> container::Style {
    if is_smooth(theme) {
        smooth::card(theme)
    } else {
        surface(theme, Surface::Panel, 0.)
    }
}

pub(super) fn dialog_surface(theme: &Theme) -> container::Style {
    if is_smooth(theme) {
        smooth::dialog(theme)
    } else {
        surface(theme, Surface::Base, 16.)
    }
}

pub(super) fn secondary_text(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(if is_smooth(theme) {
            smooth::MUTED
        } else if is_gundam(theme) {
            iced::color!(0x41546D)
        } else if theme.extended_palette().is_dark {
            Color::from_rgb8(176, 187, 204)
        } else {
            Color::from_rgb8(90, 102, 120)
        }),
    }
}
pub(super) fn input_style(
    theme: &Theme,
    status: iced::widget::text_input::Status,
) -> iced::widget::text_input::Style {
    let mut style = iced::widget::text_input::default(theme, status);
    use iced::widget::text_input::Status;
    style.border = control_border(theme, status == Status::Focused, status == Status::Hovered);
    if is_smooth(theme) {
        style.background = smooth::control(
            theme,
            match status {
                Status::Disabled => smooth::Control::Disabled,
                Status::Hovered => smooth::Control::Hover,
                _ => smooth::Control::Idle,
            },
        )
        .into();
        style.placeholder = smooth::MUTED;
        style.value = theme.palette().text;
        return style;
    }
    style.background = surface(
        theme,
        if status == Status::Disabled {
            Surface::Panel
        } else {
            Surface::Base
        },
        CONTROL_RADIUS,
    )
    .background
    .unwrap();
    if status != iced::widget::text_input::Status::Disabled {
        style.placeholder = secondary_text(theme).color.unwrap();
    }
    style
}
pub(super) fn accent_text(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(theme.palette().primary),
    }
}

pub(super) fn control_border(theme: &Theme, focused: bool, hovered: bool) -> Border {
    if is_smooth(theme) {
        return smooth::field_border(theme, focused, hovered);
    }
    let mut color = theme.palette().text;
    color.a = if hovered { 0.35 } else { 0.2 };
    Border {
        color: if focused {
            theme.palette().primary
        } else {
            color
        },
        width: if focused { 1.5 } else { 1. },
        radius: CONTROL_RADIUS.into(),
    }
}

pub(super) fn picker_style(
    theme: &Theme,
    status: iced::widget::pick_list::Status,
) -> iced::widget::pick_list::Style {
    use iced::widget::pick_list::Status;
    let mut style = iced::widget::pick_list::default(theme, status);
    style.border = control_border(theme, status == Status::Opened, status == Status::Hovered);
    if is_smooth(theme) {
        style.background = smooth::control(
            theme,
            if status == Status::Hovered {
                smooth::Control::Hover
            } else {
                smooth::Control::Idle
            },
        )
        .into();
        style.text_color = theme.palette().text;
        style.handle_color = smooth::MUTED;
        style.placeholder_color = smooth::MUTED;
        return style;
    }
    style.background = surface(theme, Surface::Base, CONTROL_RADIUS)
        .background
        .unwrap();
    style.placeholder_color = secondary_text(theme).color.unwrap();
    style
}

pub(super) fn tooltip_style(theme: &Theme) -> container::Style {
    let mut style = surface(theme, Surface::Base, 8.);
    // Keep the outline opaque so dividers behind the tooltip cannot bleed
    // through the rounded corners. The renderer smooths the outer edge.
    style.border.width = 1.;
    style.border.color = if theme.extended_palette().is_dark {
        Color::from_rgb8(66, 72, 82)
    } else {
        Color::from_rgb8(216, 222, 232)
    };
    style
}

pub(super) fn picker_menu(theme: &Theme) -> iced::widget::overlay::menu::Style {
    if is_smooth(theme) {
        return smooth::menu(theme);
    }
    let mut style = iced::widget::overlay::menu::default(theme);
    style.border = control_border(theme, false, false);
    style.background = surface(theme, Surface::Base, CONTROL_RADIUS)
        .background
        .unwrap();
    style
}

pub(super) fn compact_picker_style(
    theme: &Theme,
    status: iced::widget::pick_list::Status,
) -> iced::widget::pick_list::Style {
    use iced::widget::pick_list::Status;
    let mut style = picker_style(theme, status);
    if is_smooth(theme) {
        return style;
    }
    style.border.width = if status == Status::Opened { 1. } else { 0. };
    style.background = if status == Status::Active {
        Color::TRANSPARENT.into()
    } else {
        theme.palette().text.scale_alpha(0.06).into()
    };
    style
}

pub(super) fn compact_picker_menu(theme: &Theme) -> iced::widget::overlay::menu::Style {
    let mut style = picker_menu(theme);
    if is_smooth(theme) {
        return style;
    }
    style.selected_background = theme.palette().primary.scale_alpha(0.12).into();
    style.selected_text_color = theme.palette().text;
    style
}
pub(super) fn error_text(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(theme.palette().danger),
    }
}
pub(super) fn warning_color(theme: &Theme) -> Color {
    if theme.extended_palette().is_dark {
        Color::from_rgb8(240, 196, 115)
    } else {
        Color::from_rgb8(130, 78, 8)
    }
}
pub(super) fn warning_text(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(warning_color(theme)),
    }
}
pub(super) fn pill(theme: &Theme, status: button_style::Status) -> button_style::Style {
    if is_smooth(theme) {
        return smooth::button(theme, status, smooth::Button::Pill);
    }
    if status == button_style::Status::Disabled {
        return button_style::Style {
            background: surface(theme, Surface::Raised, CONTROL_RADIUS).background,
            text_color: secondary_text(theme).color.unwrap(),
            border: control_border(theme, false, false),
            ..Default::default()
        };
    }
    let p = theme.extended_palette();
    let pair = match status {
        button_style::Status::Hovered => p.primary.weak,
        button_style::Status::Pressed => p.secondary.strong,
        _ => p.background.base,
    };
    button_style::Style {
        background: Some(pair.color.into()),
        text_color: pair.text,
        border: Border {
            color: p.background.strong.color,
            width: 1.,
            radius: CONTROL_RADIUS.into(),
        },
        ..Default::default()
    }
}
pub(super) fn primary(theme: &Theme, status: button_style::Status) -> button_style::Style {
    if is_smooth(theme) {
        return smooth::button(theme, status, smooth::Button::Primary);
    }
    if status == button_style::Status::Disabled {
        return pill(theme, status);
    }
    let mut style = pill(theme, status);
    let p = theme.extended_palette();
    let pair = if matches!(
        status,
        button_style::Status::Hovered | button_style::Status::Pressed
    ) {
        p.primary.strong
    } else {
        p.primary.base
    };
    style.background = Some(pair.color.into());
    style.text_color = pair.text;
    style.border.color = pair.color;
    if is_gundam(theme) {
        style.border.radius = iced::border::top_left(10.).bottom_right(10.);
    }
    style
}
/// Quiet icon controls share one toolbar surface instead of individual outlines.
pub(super) fn quiet(theme: &Theme, status: button_style::Status) -> button_style::Style {
    if is_smooth(theme) {
        return smooth::button(theme, status, smooth::Button::Quiet);
    }
    let mut style = pill(theme, status);
    style.border.width = 0.;
    // The translucent hover fill sits on the underlying panel, unlike a solid pill.
    if status != button_style::Status::Disabled {
        style.text_color = theme.palette().text;
    }
    if matches!(
        status,
        button_style::Status::Active | button_style::Status::Disabled
    ) {
        style.background = None;
    } else {
        let mut color = if status == button_style::Status::Pressed {
            theme.palette().primary
        } else {
            theme.palette().text
        };
        color.a = 0.1;
        style.background = Some(color.into());
    }
    style
}
/// Selected options sit on a neutral surface. Reserve blue fills for actions.
pub(super) fn selected_option(theme: &Theme, status: button_style::Status) -> button_style::Style {
    if is_smooth(theme) {
        return smooth::button(theme, status, smooth::Button::Selected);
    }
    let mut style = quiet(theme, status);
    if status == button_style::Status::Active {
        style.background = surface(theme, Surface::Raised, CONTROL_RADIUS).background;
        style.text_color = theme.palette().text;
    }
    style
}
pub(super) fn danger(theme: &Theme, status: button_style::Status) -> button_style::Style {
    if is_smooth(theme) {
        return smooth::button(theme, status, smooth::Button::Danger);
    }
    if status == button_style::Status::Disabled {
        return pill(theme, status);
    }
    let mut style = pill(theme, status);
    let p = theme.extended_palette();
    let pair = if matches!(
        status,
        button_style::Status::Hovered | button_style::Status::Pressed
    ) {
        p.danger.base
    } else {
        p.danger.weak
    };
    style.background = Some(pair.color.into());
    style.text_color = pair.text;
    style.border.color = theme.palette().danger;
    style
}

#[cfg(test)]
mod tests {
    use super::*;
    fn themes() -> impl Iterator<Item = Theme> {
        crate::appearance::Preference::ALL
            .into_iter()
            .map(|p| p.theme(false))
            .chain([gundam::navy()])
    }

    #[test]
    fn glass_controls_and_popup_menus_share_the_preset() {
        use iced::widget::{pick_list, text_input};
        for theme in themes().filter(is_smooth) {
            for (button, picker, input) in [
                (
                    button_style::Status::Active,
                    pick_list::Status::Active,
                    text_input::Status::Active,
                ),
                (
                    button_style::Status::Hovered,
                    pick_list::Status::Hovered,
                    text_input::Status::Hovered,
                ),
            ] {
                let normal = picker_style(&theme, picker);
                let compact = compact_picker_style(&theme, picker);
                assert_eq!(normal.background, compact.background);
                assert_eq!(normal.border, compact.border);
                assert_eq!(Some(normal.background), pill(&theme, button).background);
                assert_eq!(normal.background, input_style(&theme, input).background);
            }
            let field = picker_style(&theme, pick_list::Status::Active);
            assert_eq!(smooth::segment(&theme).background, Some(field.background));
            let menu = picker_menu(&theme);
            let compact = compact_picker_menu(&theme);
            assert_eq!(menu.background, compact.background);
            assert_eq!(menu.selected_background, compact.selected_background);
            assert_ne!(menu.selected_background, menu.background);
            for (fill, text) in [
                (menu.background, menu.text_color),
                (menu.selected_background, menu.selected_text_color),
            ] {
                let iced::Background::Color(bg) = fill else {
                    panic!("expected opaque menu")
                };
                assert_eq!(bg.a, 1.);
                assert!(contrast(bg, text) >= 4.5);
            }
        }
    }

    #[test]
    fn smooth_shares_panel_and_dialog_materials_and_reserves_accent_for_actions() {
        use button_style::Status::Active;
        let theme =
            crate::appearance::Preference::Glass(crate::appearance::Preset::Smooth).theme(false);
        let panel = surface(&theme, Surface::Panel, 0.);
        assert_eq!(dialog_surface(&theme).background, panel.background);
        assert_eq!(
            pill(&theme, Active).border.radius,
            control_border(&theme, false, false).radius
        );
        assert_eq!(
            control_border(&theme, true, false).color,
            theme.palette().primary
        );
        assert_ne!(
            primary(&theme, Active).background,
            selected_option(&theme, Active).background
        );
        assert_eq!(
            smooth::error_notice(&theme).background,
            Some(theme.palette().background.into())
        );
        assert!(contrast(theme.palette().background, theme.palette().danger) >= 4.5);
        for material in [smooth::segment(&theme), panel] {
            let Some(iced::Background::Color(bg)) = material.background else {
                panic!("expected opaque material")
            };
            assert!(contrast(bg, smooth::MUTED) >= 4.5);
        }
    }

    fn over(fg: Color, bg: Color) -> Color {
        let [r, g, b, a] = fg.into_linear();
        let [x, y, z, _] = bg.into_linear();
        Color::from_linear_rgba(
            r * a + x * (1. - a),
            g * a + y * (1. - a),
            b * a + z * (1. - a),
            1.,
        )
    }

    #[test]
    fn smooth_panes_keep_status_text_readable_across_the_gradient() {
        for preference in crate::appearance::Preference::ALL {
            if let crate::appearance::Preference::Glass(preset) = preference {
                check_panes(preset, preference.theme(false));
            }
        }
    }

    fn check_panes(preset: crate::appearance::Preset, theme: Theme) {
        use smooth::Pane::*;
        let mut backgrounds = Vec::new();
        for pane in [Single, Active, Secondary, Empty] {
            let style = smooth::workspace(&theme, pane);
            assert!(!backgrounds.contains(&style.background));
            backgrounds.push(style.background);
            let Some(iced::Background::Gradient(iced::Gradient::Linear(gradient))) =
                style.background
            else {
                panic!("expected linear gradient")
            };
            for y in 0..=16 {
                for x in 0..=16 {
                    let [r, g, b, _] =
                        smooth::backdrop_color(preset, x as f32 / 16., y as f32 / 16.);
                    for stop in gradient.stops.into_iter().flatten() {
                        let background = over(stop.color, Color::from_rgb8(r, g, b));
                        assert!(
                            contrast(background, smooth::MUTED) >= 4.5,
                            "contrast {}",
                            contrast(background, smooth::MUTED)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn tooltip_outline_masks_the_divider_in_all_themes() {
        for theme in themes() {
            let style = tooltip_style(&theme);
            assert_eq!(style.border.color.a, 1.);
            assert_ne!(style.border.color, theme.palette().background);
            assert_eq!(style.border.width, 1.);
        }
    }

    fn contrast(a: Color, b: Color) -> f32 {
        let luminance = |c: Color| {
            let f = |v: f32| {
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
        };
        let a = luminance(a);
        let b = luminance(b);
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    #[test]
    fn semantic_text_and_buttons_keep_readable_contrast_in_all_palettes() {
        for theme in themes() {
            for role in [Surface::Base, Surface::Panel] {
                let Some(iced::Background::Color(background)) =
                    surface(&theme, role, 0.).background
                else {
                    panic!("solid surface required");
                };
                for foreground in [
                    theme.palette().text,
                    secondary_text(&theme).color.unwrap(),
                    theme.palette().primary,
                    theme.palette().danger,
                    theme.palette().success,
                    warning_color(&theme),
                ] {
                    assert!(
                        contrast(background, foreground) >= 4.5,
                        "{theme}, contrast={}",
                        contrast(background, foreground)
                    );
                }
            }
            for role in [Surface::Selected, Surface::Raised] {
                let Some(iced::Background::Color(background)) =
                    surface(&theme, role, 0.).background
                else {
                    panic!("solid surface required");
                };
                for foreground in [theme.palette().text, secondary_text(&theme).color.unwrap()] {
                    assert!(
                        contrast(background, foreground) >= 4.5,
                        "sidebar {theme}, contrast={}",
                        contrast(background, foreground)
                    );
                }
            }
            for button in [quiet, selected_option] {
                for status in [
                    button_style::Status::Active,
                    button_style::Status::Hovered,
                    button_style::Status::Pressed,
                ] {
                    assert_eq!(button(&theme, status).text_color, theme.palette().text);
                }
            }
            for button in [pill, primary, danger] {
                for status in [
                    button_style::Status::Active,
                    button_style::Status::Hovered,
                    button_style::Status::Pressed,
                    button_style::Status::Disabled,
                ] {
                    let style = button(&theme, status);
                    let Some(iced::Background::Color(background)) = style.background else {
                        panic!("solid control required");
                    };
                    assert!(
                        contrast(background, style.text_color) >= 4.5,
                        "{theme}, status={status:?}, contrast={}",
                        contrast(background, style.text_color)
                    );
                }
            }
            for status in [
                iced::widget::text_input::Status::Active,
                iced::widget::text_input::Status::Hovered,
                iced::widget::text_input::Status::Focused,
            ] {
                let style = input_style(&theme, status);
                let iced::Background::Color(background) = style.background else {
                    panic!("solid input required");
                };
                assert!(contrast(background, style.placeholder) >= 4.5);
                assert!(contrast(background, style.value) >= 4.5);
            }
        }
    }
}
