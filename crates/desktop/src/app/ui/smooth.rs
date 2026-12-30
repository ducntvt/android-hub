//! One diffuse backdrop beneath translucent regions. Menus, alerts and dialogs
//! stay opaque because they can overlap arbitrary Android content.
use super::{Surface, button_style, container};
use crate::appearance::Preset;
use iced::{Border, Color, Shadow, Theme, Vector, color};

fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::from_rgb(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
    )
}

#[derive(Clone, Copy)]
pub(super) enum Control {
    Idle,
    Hover,
    Pressed,
    Selected,
    Disabled,
}

// Controls share a tint with the preset. Only popups need an opaque backing.
pub(super) fn control(theme: &Theme, state: Control) -> Color {
    let p = theme.palette();
    let (tint, amount, opacity) = match state {
        Control::Idle => (p.text, 0.17, 0.64),
        Control::Hover => (p.text, 0.21, 0.78),
        Control::Pressed => (p.primary, 0.13, 0.85),
        Control::Selected => (p.primary, 0.29, 0.94),
        Control::Disabled => (p.text, 0.075, 0.45),
    };
    mix(p.background, tint, amount).scale_alpha(opacity)
}

pub(super) fn menu(theme: &Theme) -> iced::widget::overlay::menu::Style {
    let p = theme.palette();
    iced::widget::overlay::menu::Style {
        background: Color {
            a: 1.,
            ..control(theme, Control::Idle)
        }
        .into(),
        border: field_border(theme, false, false),
        text_color: p.text,
        selected_background: Color {
            a: 1.,
            ..control(theme, Control::Selected)
        }
        .into(),
        selected_text_color: p.text,
    }
}

const CONTROL: f32 = 8.;
pub(super) const MUTED: Color = color!(0xDFE8F9);

pub(super) fn enabled(hub: &super::Hub) -> bool {
    hub.appearance.is_glass()
}

fn edge(radius: f32, color: Color) -> Border {
    Border {
        radius: radius.into(),
        color,
        width: 1.,
    }
}

fn lift(y: f32) -> Shadow {
    Shadow {
        color: Color::from_rgba(0., 0., 0.04, 0.32),
        offset: Vector::new(0., y),
        blur_radius: 3. * y,
    }
}

// Normalized coordinates keep the color pools anchored as panes open and close.
pub(super) fn backdrop_color(preset: Preset, x: f32, y: f32) -> [u8; 4] {
    let glow = |cx: f32, cy: f32, sx: f32, sy: f32| {
        (-((x - cx) / sx).powi(2) - ((y - cy) / sy).powi(2)).exp()
    };
    let lilac = glow(0.09, 0.78, 0.31, 0.48);
    let blue = glow(0.42, 0.52, 0.21, 0.31);
    let mint = glow(0.91, 0.16, 0.26, 0.38);
    let lagoon = glow(0.68, 1.04, 0.29, 0.29);
    let [r, g, b] = match preset {
        Preset::Smooth => [
            32. + 32. * lilac + 19. * blue + 19. * mint + 9. * lagoon,
            39. + 22. * lilac + 35. * blue + 56. * mint + 35. * lagoon,
            59. + 59. * lilac + 63. * blue + 37. * mint + 36. * lagoon,
        ],
        Preset::Lagoon => [
            13. + 12. * blue + 8. * mint,
            39. + 26. * lilac + 47. * mint + 28. * lagoon,
            46. + 51. * lilac + 26. * mint + 25. * blue,
        ],
        Preset::Dusk => [
            45. + 46. * lilac + 60. * mint + 35. * lagoon,
            26. + 18. * lilac + 27. * mint + 15. * blue,
            47. + 52. * lilac + 20. * mint + 37. * blue,
        ],
        Preset::Graphite => {
            let shade = 28. + 25. * lilac + 39. * mint + 15. * lagoon;
            [shade, shade + 2., shade + 7.]
        }
    };
    [r as u8, g as u8, b as u8, 255]
}

pub(super) const PREVIEW_RADIUS: f32 = 5.0;

pub(super) fn preview(preset: Preset) -> iced::widget::image::Handle {
    // Render at 2x so the mask stays circular when filling the 112 × 36 swatch.
    texture::<224, 72>(preset, PREVIEW_RADIUS * 2.)
}

fn texture<const W: u32, const H: u32>(preset: Preset, radius: f32) -> iced::widget::image::Handle {
    use iced::widget::image;
    use std::sync::OnceLock;
    type Cache = [OnceLock<image::Handle>; Preset::COUNT];
    static BACKGROUNDS: Cache = [const { OnceLock::new() }; Preset::COUNT];
    static PREVIEWS: Cache = [const { OnceLock::new() }; Preset::COUNT];
    let cache = if radius > 0. { &PREVIEWS } else { &BACKGROUNDS };
    cache[preset as usize]
        .get_or_init(|| {
            let mut pixels = Vec::with_capacity((W * H * 4) as usize);
            for y in 0..H {
                for x in 0..W {
                    pixels.extend(backdrop_color(
                        preset,
                        x as f32 / W as f32,
                        y as f32 / H as f32,
                    ));
                }
            }
            crate::app::rgba::round_corners(&mut pixels, W as usize, H as usize, radius);
            image::Handle::from_rgba(W, H, pixels)
        })
        .clone()
}

pub(super) fn backdrop<'a>(
    preset: Preset,
    content: super::Element<'a, super::Message>,
) -> super::Element<'a, super::Message> {
    use iced::{
        ContentFit,
        Length::Fill,
        widget::{image, stack},
    };
    let background = image(texture::<384, 256>(preset, 0.))
        .width(Fill)
        .height(Fill)
        .content_fit(ContentFit::Fill);
    stack![background, content].width(Fill).height(Fill).into()
}

fn glass(radius: f32, tint: Color, rim: Color) -> container::Style {
    let sheen = iced::gradient::Linear::new(iced::Radians(2.72))
        .add_stop(0., tint)
        .add_stop(0.58, tint.scale_alpha(0.42))
        .add_stop(1., color!(0x101934).scale_alpha(0.16));
    container::Style {
        background: Some(sheen.into()),
        border: edge(radius, rim),
        ..Default::default()
    }
}

pub(super) fn card(_: &Theme) -> container::Style {
    glass(
        12.,
        color!(0xD3E6FF).scale_alpha(0.052),
        Color::WHITE.scale_alpha(0.16),
    )
}

pub(super) fn rail(theme: &Theme) -> container::Style {
    if !crate::appearance::is_smooth(theme) {
        return super::surface(theme, Surface::Panel, 0.);
    }
    let mut style = glass(
        0.,
        theme.palette().primary.scale_alpha(0.055),
        Color::TRANSPARENT,
    );
    style.border = Border::default();
    style
}

pub(super) fn selection(theme: &Theme) -> container::Style {
    glass(
        10.,
        theme.palette().primary.scale_alpha(0.12),
        theme.palette().primary.scale_alpha(0.52),
    )
}

#[derive(Clone, Copy)]
pub(super) enum Pane {
    Single,
    Active,
    Secondary,
    Empty,
}

pub(super) fn workspace(theme: &Theme, pane: Pane) -> container::Style {
    let (tint, rim) = match pane {
        Pane::Single => (
            color!(0xBCD8FF).scale_alpha(0.045),
            Color::WHITE.scale_alpha(0.13),
        ),
        Pane::Active => (
            theme.palette().primary.scale_alpha(0.055),
            theme.palette().primary.scale_alpha(0.48),
        ),
        Pane::Secondary => (
            theme.palette().primary.scale_alpha(0.035),
            theme.palette().primary.scale_alpha(0.26),
        ),
        Pane::Empty => (
            theme.palette().background.scale_alpha(0.26),
            Color::WHITE.scale_alpha(0.12),
        ),
    };
    glass(14., tint, rim)
}

pub(super) fn stage<'a>(
    hub: &super::Hub,
    mirroring: bool,
    content: super::Element<'a, super::Message>,
) -> super::Element<'a, super::Message> {
    use iced::{
        Length::Fill,
        widget::{Space, row, stack},
    };
    let has_profiles = hub
        .state
        .as_ref()
        .is_some_and(|state| !state.profiles.is_empty());
    if !hub.split || !(mirroring || has_profiles) {
        return container(content)
            .width(Fill)
            .height(Fill)
            .style(|t| workspace(t, Pane::Single))
            .into();
    }

    // Paint beneath the existing layout: no change to the native mirror or input coordinates.
    let pane = |index: usize| {
        let kind = if mirroring {
            match (index, hub.selected.is_some()) {
                (0, _) => Pane::Active,
                (_, true) => Pane::Secondary,
                (_, false) => Pane::Empty,
            }
        } else if hub.slots.ids[index].is_none() {
            Pane::Empty
        } else if index == hub.slots.active {
            Pane::Active
        } else {
            Pane::Secondary
        };
        container(Space::new(Fill, Fill))
            .width(Fill)
            .height(Fill)
            .style(move |t| workspace(t, kind))
    };
    let backdrop = row![pane(0), pane(1)]
        .spacing(crate::app::workspace::SLOT_GAP / 2.)
        .width(Fill)
        .height(Fill);
    stack![backdrop, content].width(Fill).height(Fill).into()
}

pub(super) fn error_notice(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(theme.palette().background.into()),
        border: edge(CONTROL, theme.palette().danger.scale_alpha(0.34)),
        ..Default::default()
    }
}

pub(super) fn waiting(theme: &Theme) -> container::Style {
    // Keep the guest footprint visible until its first frame arrives.
    container::Style {
        background: Some(theme.palette().background.scale_alpha(0.48).into()),
        border: edge(12., theme.palette().primary.scale_alpha(0.24)),
        ..Default::default()
    }
}

pub(super) fn segment(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(control(theme, Control::Idle).into()),
        border: edge(10., theme.palette().text.scale_alpha(0.2)),
        ..Default::default()
    }
}

pub(super) fn surface(theme: &Theme, role: Surface, radius: f32) -> container::Style {
    if matches!(role, Surface::Selected) && radius > 0. {
        return selection(theme);
    }
    if matches!(role, Surface::Panel) && radius > 0. {
        return card(theme);
    }
    let p = theme.palette();
    let fill = match role {
        Surface::Base => p.background,
        Surface::Panel => mix(p.background, p.text, 0.04),
        Surface::Raised => mix(p.background, p.text, 0.12),
        Surface::Selected => Color {
            a: 1.,
            ..control(theme, Control::Selected)
        },
        Surface::Scrim => Color::from_rgba(0.01, 0.02, 0.06, 0.62),
    };
    let mut style = container::Style {
        background: Some(fill.into()),
        text_color: Some(p.text),
        ..Default::default()
    };
    if radius > 0. {
        style.border = field_border(theme, false, false);
    }
    style
}

pub(super) fn dialog(theme: &Theme) -> container::Style {
    container::Style {
        shadow: lift(8.),
        border: edge(16., theme.palette().text.scale_alpha(0.24)),
        ..surface(theme, Surface::Panel, 0.)
    }
}

pub(super) fn field_border(theme: &Theme, focused: bool, hovered: bool) -> Border {
    let mut border = edge(
        CONTROL,
        theme
            .palette()
            .text
            .scale_alpha(if hovered { 0.36 } else { 0.2 }),
    );
    if focused {
        border.color = theme.palette().primary;
        border.width = 1.5;
    }
    border
}

#[derive(Clone, Copy)]
pub(super) enum Button {
    Pill,
    Primary,
    Danger,
    Quiet,
    Selected,
}

pub(super) fn button(
    theme: &Theme,
    status: button_style::Status,
    kind: Button,
) -> button_style::Style {
    use button_style::Status::*;
    let p = theme.palette();
    let mut style = button_style::Style {
        text_color: p.text,
        border: field_border(theme, false, status == Hovered),
        ..Default::default()
    };
    if matches!(kind, Button::Quiet) {
        style.border.width = 0.;
    }
    if status == Disabled {
        style.text_color = MUTED;
        if !matches!(kind, Button::Quiet) {
            style.background = Some(control(theme, Control::Disabled).into());
        }
        return style;
    }
    let interactive = |idle, hover, down| match status {
        Hovered => hover,
        Pressed => down,
        _ => idle,
    };
    let fill = match kind {
        Button::Quiet if status == Active => return style,
        Button::Quiet => Color::WHITE.scale_alpha(if status == Hovered { 0.08 } else { 0.04 }),
        Button::Pill => interactive(
            control(theme, Control::Idle),
            control(theme, Control::Hover),
            control(theme, Control::Pressed),
        ),
        Button::Selected => {
            style.border.color = p.primary.scale_alpha(0.40);
            let selected = control(theme, Control::Selected);
            interactive(
                selected,
                mix(selected, p.text, 0.06),
                control(theme, Control::Pressed),
            )
        }
        Button::Primary => {
            style.text_color = p.background;
            interactive(
                p.primary,
                mix(p.primary, Color::WHITE, 0.24),
                mix(p.primary, p.background, 0.14),
            )
        }
        Button::Danger => {
            style.text_color = p.background;
            interactive(p.danger, color!(0xFFC0CA), color!(0xF5859A))
        }
    };
    if matches!(kind, Button::Primary | Button::Danger) {
        style.border.width = 0.;
    }
    style.background = Some(fill.into());
    if status == Hovered && !matches!(kind, Button::Quiet) {
        style.shadow = lift(2.);
    }
    style
}

/// A small vector landscape in the same frame as the device workspace.
pub(super) fn empty_device() -> iced::widget::Svg<'static> {
    use iced::widget::svg;
    use std::sync::OnceLock;
    static HANDLE: OnceLock<svg::Handle> = OnceLock::new();
    svg(HANDLE
        .get_or_init(|| svg::Handle::from_memory(include_bytes!("empty-device.svg").as_slice()))
        .clone())
    .width(168)
    .height(112)
}

#[test]
fn only_preview_has_transparent_corners() {
    use iced::widget::image::Handle;
    for (handle, alpha) in [
        (preview(Preset::Smooth), 0),
        (texture::<384, 256>(Preset::Smooth, 0.), 255),
    ] {
        let Handle::Rgba {
            width,
            height,
            pixels,
            ..
        } = handle
        else {
            panic!()
        };
        let opacity = |x, y| pixels[((y * width + x) * 4u32 + 3u32) as usize];
        for y in [0, height - 1] {
            for x in [0, width - 1] {
                assert_eq!(opacity(x, y), alpha);
            }
        }
        assert_eq!(opacity(width / 2, height / 2), 255);
    }
}
