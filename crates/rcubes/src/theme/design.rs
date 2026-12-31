//! Known colour schemes to choose from.

use super::Colors;

/// A colour scheme with a name, such as Nord in its dark form. All are in [`Design::ALL`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Design {
    /// To save it by. It never changes, such as `nord-dark`.
    pub id: &'static str,
    /// To show, such as `Nord`. The light and the dark form have the same.
    pub name: &'static str,
    /// Light text on dark ground.
    pub dark: bool,
    /// The ten colours. [`Colors::theme`] makes the theme for iced of them.
    pub colors: Colors,
}

impl Design {
    /// All of them, in the order to show them in.
    ///
    /// The four in [`Colors::ALL`] are not among them.
    pub const ALL: &'static [Self] = &super::designs::ALL;

    pub(super) const fn new(
        id: &'static str,
        name: &'static str,
        dark: bool,
        colors: [u32; 10],
    ) -> Self {
        Self {
            id,
            name,
            dark,
            colors: Colors::new(colors),
        }
    }

    /// The one that was saved, or none when this version of the library does not know it.
    pub fn find(id: &str) -> Option<&'static Self> {
        Self::ALL.iter().find(|design| design.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Role, TEXT};

    /// The source of the colours. It is read here a second time, without the script.
    const LIST: &str = include_str!("../../resources/designs.json");

    /// The next `"key": value` of the list, without its quotation marks.
    fn value<'a>(text: &'a str, key: &str) -> &'a str {
        let (_, rest) = text.split_once(&format!("\"{key}\": ")).expect(key);
        rest.split([',', '\n']).next().unwrap().trim_matches('"')
    }

    #[test]
    fn the_colours_are_those_of_the_list() {
        let (designs, _) = LIST.split_once("\"sources\": {").unwrap();
        let mut left = Design::ALL.iter();
        for text in designs.split("\"id\": ").skip(1) {
            let text = &format!("\"id\": {text}");
            // The library has two of its own.
            if value(text, "family") == "high-contrast" {
                continue;
            }
            let design = left.next().expect("one more");
            assert_eq!(design.id, value(text, "id"));
            assert_eq!(design.name, value(text, "name"));
            assert_eq!(design.dark.to_string(), value(text, "dark"));
            for role in Role::ALL {
                let color = design.colors.get(role).to_string();
                assert_eq!(color, value(text, role.name()), "{} {role:?}", design.id);
            }
        }
        assert_eq!(left.next(), None);
        assert_eq!(Design::ALL.len(), 28);
    }

    #[test]
    fn every_design_can_be_read() {
        for Design { id, colors, .. } in Design::ALL {
            assert_eq!(colors.weak(), [], "{id}");
            for ground in [Role::Background, Role::Surface] {
                let contrast = colors.accent_text().contrast(colors.get(ground));
                assert!(contrast >= TEXT, "{id}: the accent on {ground:?}");
            }
            let accent = colors.get(Role::Accent);
            assert!(accent.contrast(accent.on()) >= TEXT, "{id}");
        }
    }

    #[test]
    fn an_id_finds_its_design_and_says_light_or_dark() {
        for design in Design::ALL {
            assert_eq!(Design::find(design.id), Some(design));
            let end = if design.dark { "-dark" } else { "-light" };
            assert!(design.id.ends_with(end), "{}", design.id);
            // What is written on the window says it, too.
            let text = design.colors.get(Role::Text);
            assert_eq!(text.on() == "#000000".parse().unwrap(), design.dark);
        }
        assert_eq!(Design::find("Nord"), None);
    }
}
