//! The letters of a test must not depend on the machine it runs on.

use std::sync::{Mutex, Once};

use iced_renderer::graphics::text::{cosmic_text::fontdb::Source, font_system};

/// Gives the tests a font that the program brings along, as `iced::application(…).font` does. The
/// same font again changes nothing, whichever test asks for it.
///
/// # Panics
/// When another test broke while it held the fonts.
pub fn load_font(bytes: &'static [u8]) {
    // iced knows a font by its address, and a constant has one in each place that uses it. With
    // every new font it measures all texts again, also those of the tests that run beside this one.
    static LOADED: Mutex<Vec<&[u8]>> = Mutex::new(Vec::new());
    let mut loaded = LOADED.lock().expect("the fonts");
    if !loaded.contains(&bytes) {
        let mut system = font_system().write().expect("the fonts");
        system.load_font(bytes.into());
        loaded.push(bytes);
    }
}

/// Takes away the fonts of the machine. What is left is Fira Sans and what [`load_font`] gave.
pub(crate) fn only_bundled() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let mut system = font_system().write().expect("the fonts");
        let fonts = system.raw().db_mut();
        let of_the_machine: Vec<_> = fonts
            .faces()
            .filter(|face| !matches!(face.source, Source::Binary(_)))
            .map(|face| face.id)
            .collect();
        for font in of_the_machine {
            fonts.remove_face(font);
        }
        fonts.set_sans_serif_family("Fira Sans");
        fonts.set_serif_family("Fira Sans");
        fonts.set_monospace_family("Fira Sans");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_font_of_the_machine_is_left() {
        only_bundled();
        let mut system = font_system().write().expect("the fonts");
        let mut names: Vec<_> = system
            .raw()
            .db()
            .faces()
            .map(|face| face.families[0].0.clone())
            .collect();
        names.sort();
        assert_eq!(names, ["Fira Sans", "Iced-Icons"]);
    }
}
