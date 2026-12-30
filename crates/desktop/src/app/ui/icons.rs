//! Cached SVG controls: antialiased at the window scale without MSAA on guest canvases.
use super::*;
use iced::widget::svg;
use std::sync::OnceLock;

#[derive(Clone, Copy)]
#[repr(usize)]
pub(super) enum Icon {
    Check,
    Plus,
    Minus,
    Sidebar,
    Device,
    Back,
    Home,
    Recent,
    Rotate,
    Close,
    More,
    Settings,
    Camera,
    Clipboard,
    InstallApk,
    SingleView,
    SplitView,
    Search,
    History,
    Stop,
    Focus,
    Keyboard,
    VolumeDown,
    VolumeUp,
    VolumeMute,
    Terminal,
    Success,
    Info,
    Error,
    Warning,
}

impl Icon {
    const ALL: [Self; 30] = [
        Self::Check,
        Self::Plus,
        Self::Minus,
        Self::Sidebar,
        Self::Device,
        Self::Back,
        Self::Home,
        Self::Recent,
        Self::Rotate,
        Self::Close,
        Self::More,
        Self::Settings,
        Self::Camera,
        Self::Clipboard,
        Self::InstallApk,
        Self::SingleView,
        Self::SplitView,
        Self::Search,
        Self::History,
        Self::Stop,
        Self::Focus,
        Self::Keyboard,
        Self::VolumeDown,
        Self::VolumeUp,
        Self::VolumeMute,
        Self::Terminal,
        Self::Success,
        Self::Info,
        Self::Error,
        Self::Warning,
    ];

    fn source(self) -> String {
        let shape = match self {
            Self::Check => r#"<path d="M3 10l4.5 4.5L17 5" stroke-width="2.4"/>"#,
            Self::Success => r#"<circle cx="10" cy="10" r="8"/><path d="m6 10 2.7 2.7 5.3-5.4"/>"#,
            Self::Info => r#"<circle cx="10" cy="10" r="8"/><path d="M10 9v5M10 6v.2"/>"#,
            Self::Error => r#"<circle cx="10" cy="10" r="8"/><path d="m7 7 6 6m0-6-6 6"/>"#,
            Self::Warning => {
                r#"<path d="M8.6 3a1.6 1.6 0 0 1 2.8 0l7 12a1.6 1.6 0 0 1-1.4 2.4H3A1.6 1.6 0 0 1 1.6 15ZM10 8v3.5M10 14v.2"/>"#
            }
            Self::Terminal => r#"<path d="m3 5 5 5-5 5m7 0h7"/>"#,
            Self::Search => r#"<circle cx="8.5" cy="8.5" r="5.5"/><path d="m13 13 4 4"/>"#,
            Self::History => r#"<path d="M3 7a7 7 0 1 1-.2 5M3 3v4h4M10 6v4l3 2"/>"#,
            Self::Stop => r#"<path d="M5 5a7 7 0 1 0 10 0M10 2v8"/>"#,
            Self::Focus => r#"<path d="M3 7V3h4M13 3h4v4M17 13v4h-4M7 17H3v-4"/>"#,
            Self::VolumeDown => r#"<path d="M2 7h3l5-4v14l-5-4H2ZM13 10h5"/>"#,
            Self::VolumeUp => r#"<path d="M2 7h3l5-4v14l-5-4H2ZM13 10h5M15.5 7.5v5"/>"#,
            Self::VolumeMute => r#"<path d="M2 7h3l5-4v14l-5-4H2ZM13 8l4 4m0-4-4 4"/>"#,
            Self::Keyboard => {
                r#"<rect x="1.5" y="4" width="17" height="12" rx="2"/><path d="M5 8h.1M8.3 8h.1M11.6 8h.1M15 8h.1M5 11h.1M8.3 11h.1M11.6 11h.1M15 11h.1M6 13.5h8"/>"#
            }
            Self::SingleView => r#"<rect x="2.5" y="3" width="15" height="14" rx="2"/>"#,
            Self::SplitView => {
                r#"<rect x="2.5" y="3" width="6" height="14" rx="1.5"/><rect x="11.5" y="3" width="6" height="14" rx="1.5"/>"#
            }
            Self::Plus => r#"<path d="M4 10h12M10 4v12"/>"#,
            Self::Minus => r#"<path d="M4 10h12"/>"#,
            Self::Sidebar => {
                r#"<rect x="2.5" y="3" width="15" height="14" rx="2"/><path d="M7.5 3v14"/>"#
            }
            Self::Device => {
                r#"<rect x="4.5" y="1.5" width="11" height="17" rx="2.5"/><path d="M8.5 15.5h3"/>"#
            }
            Self::Back => r#"<path d="M13.5 4L5 10l8.5 6Z" fill="black" stroke="none"/>"#,
            Self::Home => r#"<circle cx="10" cy="10" r="5.5" fill="black" stroke="none"/>"#,
            Self::Recent => {
                r#"<rect x="4.5" y="4.5" width="11" height="11" rx="2" fill="black" stroke="none"/>"#
            }
            Self::Rotate => {
                r#"<rect x="6.75" y="3" width="6.5" height="14" rx="1.5" transform="rotate(45 10 10)"/><path d="M8 1.5Q2.8 2.7 1.3 7.5M1.3 4.5v3h3M12 18.5q5.2-1.2 6.7-6M18.7 15.5v-3h-3"/>"#
            }
            Self::Camera => {
                r#"<path d="M2 6h4l2-3h4l2 3h4v11H2Z"/><circle cx="10" cy="11" r="3.2"/>"#
            }
            Self::Clipboard => {
                r#"<path d="M6.5 4H5a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V6a2 2 0 0 0-2-2h-1.5"/><rect x="6.5" y="2" width="7" height="4" rx="1"/><path d="M7 10h6M7 13h4"/>"#
            }
            Self::InstallApk => {
                r#"<path d="M10 2v9m-3-3 3 3 3-3M4 7H3v10h14V7h-1M3 13h4l1 2h4l1-2h4"/>"#
            }
            Self::More => {
                r#"<g fill="black" stroke="none"><circle cx="4" cy="10" r="1.5"/><circle cx="10" cy="10" r="1.5"/><circle cx="16" cy="10" r="1.5"/></g>"#
            }
            Self::Close => r#"<path d="M5 5l10 10M15 5L5 15"/>"#,
            Self::Settings => {
                r#"<path d="M8 2h4l.4 2.2 1.2.7 2.1-.7 2 3.5-1.7 1.5v1.6l1.7 1.5-2 3.5-2.1-.7-1.2.7L12 18H8l-.4-2.2-1.2-.7-2.1.7-2-3.5L4 10.8V9.2L2.3 7.7l2-3.5 2.1.7 1.2-.7Z"/><circle cx="10" cy="10" r="2.7"/>"#
            }
        };
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20"><g fill="none" stroke="black" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">{shape}</g></svg>"#
        )
    }
}

pub(super) fn icon(symbol: Icon) -> Element<'static, Message> {
    enabled_icon(symbol, true)
}

pub(super) fn enabled_icon(symbol: Icon, enabled: bool) -> Element<'static, Message> {
    rendered_icon(symbol, enabled, false)
}

pub(super) fn selected_icon(symbol: Icon, selected: bool) -> Element<'static, Message> {
    rendered_icon(symbol, true, selected)
}

fn rendered_icon(symbol: Icon, enabled: bool, selected: bool) -> Element<'static, Message> {
    colored_icon(symbol, move |theme| {
        if selected && crate::appearance::is_smooth(theme) {
            theme.palette().primary
        } else if selected {
            theme.extended_palette().primary.base.text
        } else if enabled {
            theme.palette().text
        } else {
            secondary_text(theme).color.unwrap()
        }
    })
}

pub(super) fn colored_icon(
    symbol: Icon,
    color: impl Fn(&Theme) -> Color + 'static,
) -> Element<'static, Message> {
    static HANDLES: OnceLock<[svg::Handle; Icon::ALL.len()]> = OnceLock::new();
    let handles = HANDLES
        .get_or_init(|| Icon::ALL.map(|icon| svg::Handle::from_memory(icon.source().into_bytes())));
    let size = if matches!(symbol, Icon::Check) {
        14
    } else {
        20
    };
    svg(handles[symbol as usize].clone())
        .width(size)
        .height(size)
        .style(move |theme: &Theme, _| svg::Style {
            color: Some(color(theme)),
        })
        .into()
}
