//! Select the Windows message font once at startup. Iced expects a static family name.
use iced::advanced::graphics::text::{cosmic_text::fontdb, font_system};

#[cfg(windows)]
pub(in crate::app) fn body_font() -> iced::Font {
    static FAMILY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let name = FAMILY.get_or_init(|| {
        message_face()
            .and_then(|face| available_family(&face))
            .unwrap_or_else(|| "Inter".into())
    });
    iced::Font::with_name(name)
}

#[cfg(windows)]
fn message_face() -> Option<String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        NONCLIENTMETRICSW, SPI_GETNONCLIENTMETRICS, SystemParametersInfoW,
    };
    let mut metrics = NONCLIENTMETRICSW {
        cbSize: size_of::<NONCLIENTMETRICSW>() as u32,
        ..Default::default()
    };
    // SAFETY: both sizes describe the writable structure, valid for the entire call.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETNONCLIENTMETRICS,
            metrics.cbSize,
            (&raw mut metrics).cast(),
            0,
        )
    };
    if ok == 0 {
        return None;
    }
    decode_face(&metrics.lfMessageFont.lfFaceName)
}

fn decode_face(face: &[u16]) -> Option<String> {
    let end = face.iter().position(|&unit| unit == 0)?;
    let name = String::from_utf16(&face[..end]).ok()?;
    let name = name.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

fn available_family(name: &str) -> Option<String> {
    let mut fonts = font_system().write().ok()?;
    let system = fonts.raw();
    // Some Win32 implementations return a full face name such as
    // "Noto Sans Regular", while the Iced database indexes "Noto Sans".
    let family = std::iter::once(name)
        .chain(name.strip_suffix(" Regular"))
        .find_map(|candidate| {
            system
                .db()
                .faces()
                .flat_map(|face| &face.families)
                .find(|(family, _)| family.eq_ignore_ascii_case(candidate))
                .map(|(family, _)| family.clone())
        })?;
    let id = system.db().query(&fontdb::Query {
        families: &[fontdb::Family::Name(&family)],
        ..Default::default()
    })?;
    // Basic text widgets need a face that can render both UI languages directly.
    let font = system.get_font(id)?;
    "Android Hub Tiếng Việt Cài đặt Ngôn ngữ ăâđêôơư"
        .chars()
        .all(|c| font.rustybuzz().glyph_index(c).is_some())
        .then_some(family)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_face_names_are_terminated_utf16() {
        let face: Vec<_> = " Segoe UI\0ignored".encode_utf16().collect();
        assert_eq!(decode_face(&face).as_deref(), Some("Segoe UI"));
        for invalid in [&[0u16][..], &[0xd800, 0], &[65]] {
            assert_eq!(decode_face(invalid), None);
        }
    }

    #[test]
    fn unavailable_families_do_not_trigger_arbitrary_font_substitution() {
        assert_eq!(available_family("AndroidHubMissingFont-7a40"), None);
        font_system().write().unwrap().load_font(
            include_bytes!("../../../assets/inter/Inter-Regular.ttf")
                .as_slice()
                .into(),
        );
        for name in ["inter", "Inter Regular"] {
            assert_eq!(available_family(name).as_deref(), Some("Inter"));
        }
    }
}
