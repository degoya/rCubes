//! Which slants and widths of letters there are.

use std::cell::RefCell;
use std::collections::HashMap;

use iced_core::Font;
use iced_core::font::{Stretch, Style};
use iced_widget::graphics::text::{Version, font_system, to_attributes};

type Known = HashMap<(Style, Stretch), bool>;

thread_local! {
    /// What was found among the fonts of a version.
    static KNOWN: RefCell<(Version, Known)> = RefCell::default();
}

/// This font, or the nearest one in slant and width that there is. Where no font at all has them, iced
/// ends the program as soon as it is asked for one.
pub(crate) fn there(font: Font) -> Font {
    let slants = match font.style {
        Style::Oblique => &[Style::Oblique, Style::Italic, Style::Normal][..],
        Style::Italic => &[Style::Italic, Style::Oblique, Style::Normal],
        Style::Normal => &[Style::Normal],
    };
    let widths = [font.stretch, Stretch::Normal];
    let all = slants
        .iter()
        .flat_map(|&style| widths.map(|stretch| (style, stretch)));
    let (style, stretch) = all
        .into_iter()
        .find(|one| is_there(*one))
        .unwrap_or_default();
    Font {
        style,
        stretch,
        ..font
    }
}

fn is_there((style, stretch): (Style, Stretch)) -> bool {
    // iced brings such a font along.
    if (style, stretch) == Default::default() {
        return true;
    }
    let Ok(mut fonts) = font_system().write() else {
        return false;
    };
    KNOWN.with_borrow_mut(|(version, known)| {
        if *version != fonts.version() {
            *version = fonts.version();
            known.clear();
        }
        *known.entry((style, stretch)).or_insert_with(|| {
            let wanted = to_attributes(Font {
                style,
                stretch,
                ..Font::DEFAULT
            });
            let mut faces = fonts.raw().db().faces();
            faces.any(|face| face.style == wanted.style && face.stretch == wanted.stretch)
        })
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Once;

    use iced_widget::graphics::text::cosmic_text::fontdb;
    use rcubes_test::{Element, Rig};

    use super::*;

    /// An italic font of a width that only one font has, and that is oblique. No other test asks for
    /// this width.
    pub(crate) fn only_oblique() -> Font {
        static ONCE: Once = Once::new();
        ONCE.call_once(|| {
            // A window takes the fonts of the machine away.
            let view = |(): &()| -> Element<'_, ()> { iced_widget::text("").into() };
            let nothing = |(): &mut (), ()| iced_runtime::Task::none();
            let _ = Rig::new((), view, nothing, (100.0, 100.0));
            let mut system = font_system().write().expect("the fonts");
            let fonts = system.raw().db_mut();
            let mut faces = fonts.faces();
            let usual = faces.find(|face| face.families[0].0 == "Fira Sans");
            let slanted = fontdb::FaceInfo {
                style: fontdb::Style::Oblique,
                stretch: fontdb::Stretch::UltraCondensed,
                ..usual.expect("the font of iced").clone()
            };
            drop(faces);
            fonts.push_face_info(slanted);
        });
        Font {
            style: Style::Italic,
            stretch: Stretch::UltraCondensed,
            ..Font::with_name("Fira Sans")
        }
    }

    #[test]
    fn an_oblique_font_stands_in_for_an_italic_one() {
        let wanted = only_oblique();
        let found = there(wanted);
        assert_eq!(found.style, Style::Oblique);
        assert_eq!(found.stretch, wanted.stretch);
        let upright = there(Font {
            style: Style::Italic,
            ..Font::DEFAULT
        });
        assert_eq!(upright.style, Style::Normal, "there is none in this width");
    }
}
