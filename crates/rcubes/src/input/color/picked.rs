//! A colour while somebody picks it.

use iced_core::Color;

use crate::theme::Rgb;

/// What a program keeps for a [`color_picker`](super::color_picker): the colour, its place in the
/// area and on the line, and the text in the field, which may be half typed.
///
/// Grey has no hue and black no saturation. This one remembers both, so nothing leaps when somebody
/// passes a grey on the way to another colour. [`rgb`](Self::rgb) is what to save.
#[derive(Debug, Clone, PartialEq)]
pub struct PickedColor {
    /// Hue to 360, saturation and brightness to 100.
    place: [f64; 3],
    pub(super) text: String,
    /// The text is no colour and cannot become one.
    pub(super) wrong: bool,
}

impl From<Rgb> for PickedColor {
    fn from(color: Rgb) -> Self {
        let mut picked = Self {
            place: [0.0; 3],
            text: String::new(),
            wrong: false,
        };
        picked.set(color);
        picked
    }
}

impl PickedColor {
    /// The colour.
    pub fn rgb(&self) -> Rgb {
        let parts = parts(self.place);
        // fixed-colour: the picked one
        Rgb(parts.map(|part| (part * 255.0).round() as u8))
    }

    /// Takes another colour, for example with undo. A grey keeps the hue from before.
    pub fn set(&mut self, color: Rgb) {
        self.place = place(color, self.place);
        self.write();
    }

    fn write(&mut self) {
        (self.text, self.wrong) = (self.rgb().to_string(), false);
    }

    pub(super) fn hue(&self) -> f64 {
        self.place[0]
    }

    /// Saturation and brightness.
    pub(super) fn shade(&self) -> [f64; 2] {
        [self.place[1], self.place[2]]
    }

    pub(super) fn with_hue(&self, hue: f64) -> Self {
        self.at([hue, self.place[1], self.place[2]])
    }

    pub(in super::super) fn with_shade(&self, [saturation, brightness]: [f64; 2]) -> Self {
        self.at([self.place[0], saturation, brightness])
    }

    fn at(&self, place: [f64; 3]) -> Self {
        let mut picked = Self {
            place,
            ..self.clone()
        };
        picked.write();
        picked
    }

    pub(super) fn with(&self, color: Rgb) -> Self {
        let mut picked = self.clone();
        picked.set(color);
        picked
    }

    /// With another text in the field. The colour follows as soon as the text is one.
    pub(super) fn typed(&self, text: String) -> Self {
        let read = read(&text);
        let place = read.map_or(self.place, |color| place(color, self.place));
        Self {
            place,
            text,
            wrong: read == Err(HexError::Wrong),
        }
    }

    /// Somebody says that the text is done, so half a colour is wrong, too.
    pub(super) fn entered(&self) -> Self {
        Self {
            wrong: read(&self.text).is_err(),
            ..self.clone()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HexError {
    /// It can still become a colour.
    Unfinished,
    Wrong,
}

/// Three or six digits, with or without the sign in front.
fn read(text: &str) -> Result<Rgb, HexError> {
    let text = text.trim();
    let digits = text.strip_prefix('#').unwrap_or(text);
    if digits.len() > 6 || !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
        return Err(HexError::Wrong);
    }
    let whole = match digits.len() {
        3 => digits.chars().flat_map(|digit| [digit; 2]).collect(),
        6 => digits.to_owned(),
        _ => return Err(HexError::Unfinished),
    };
    format!("#{whole}").parse().map_err(|()| HexError::Wrong)
}

/// Red, green and blue from 0 to 1.
fn parts([hue, saturation, brightness]: [f64; 3]) -> [f64; 3] {
    let (saturation, brightness) = (saturation / 100.0, brightness / 100.0);
    [5.0, 3.0, 1.0].map(|part| {
        let turn = (part + hue / 60.0) % 6.0;
        let less = turn.min(4.0 - turn).clamp(0.0, 1.0);
        brightness * (1.0 - saturation * less)
    })
}

/// The colour at a place, for the screen.
pub(super) fn mixed(place: [f64; 3]) -> Color {
    let [red, green, blue] = parts(place).map(|part| part as f32);
    // fixed-colour: one of all that there are
    Color::from_rgb(red, green, blue)
}

/// Where a colour lies. What it does not have stays as it was.
fn place(color: Rgb, [hue, saturation, _]: [f64; 3]) -> [f64; 3] {
    let [red, green, blue] = color.0.map(|part| f64::from(part) / 255.0);
    let most = red.max(green).max(blue);
    let span = most - red.min(green).min(blue);
    if most == 0.0 {
        return [hue, saturation, 0.0];
    }
    if span == 0.0 {
        return [hue, 0.0, 100.0 * most];
    }
    let turn = if most == red {
        ((green - blue) / span).rem_euclid(6.0)
    } else if most == green {
        (blue - red) / span + 2.0
    } else {
        (red - green) / span + 4.0
    };
    [60.0 * turn, 100.0 * (span / most), 100.0 * most]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn color(text: &str) -> Rgb {
        text.parse().expect("a colour")
    }

    #[test]
    fn every_colour_comes_back() {
        for red in (0..=255).step_by(15) {
            for green in (0..=255).step_by(17) {
                for blue in (0..=255).step_by(5) {
                    // fixed-colour: all of them
                    let color = Rgb([red, green, blue]);
                    let picked = PickedColor::from(color);
                    assert_eq!(picked.rgb(), color);
                    assert_eq!(read(&picked.text), Ok(color));
                    let [hue, saturation, brightness] = picked.place;
                    assert!((0.0..360.0).contains(&hue), "{color} {hue}");
                    for part in [saturation, brightness] {
                        assert!((0.0..=100.0).contains(&part), "{color} {part}");
                    }
                }
            }
        }
    }

    #[test]
    fn grey_keeps_the_hue_and_black_the_saturation() {
        let mut picked = PickedColor::from(color("#336699"));
        let [hue, saturation, _] = picked.place;
        picked.set(color("#000000"));
        assert_eq!(picked.place, [hue, saturation, 0.0]);
        let back = picked.with_shade([saturation, 60.0]);
        assert_eq!(back.rgb(), color("#336699"));
        picked.set(color("#808080"));
        assert_eq!(picked.shade()[0], 0.0);
        let typed = picked.typed("fff".to_owned());
        assert_eq!((typed.rgb(), typed.hue()), (color("#ffffff"), hue));
        assert_eq!(typed.with_hue(120.0).rgb(), color("#ffffff"));
        assert_eq!(typed.with_hue(360.0).hue(), 360.0);
    }

    #[test]
    fn a_text_is_read_when_it_is_a_colour() {
        for text in ["#1db954", "1DB954", " #1Db954 "] {
            assert_eq!(read(text), Ok(color("#1db954")), "{text}");
        }
        for text in ["#1bd", "1BD"] {
            assert_eq!(read(text), Ok(color("#11bbdd")), "{text}");
        }
        for text in ["", "#", "1", "#12", "#1234", "12345"] {
            assert_eq!(read(text), Err(HexError::Unfinished), "{text}");
        }
        for text in [
            "#1db9544", "blue", "##123", "#+1b954", "ä12b9", "1 2", "٣٣٣",
        ] {
            assert_eq!(read(text), Err(HexError::Wrong), "{text}");
        }
    }

    #[test]
    fn half_a_colour_stays_and_is_wrong_only_when_it_is_done() {
        let picked = PickedColor::from(color("#336699"));
        let half = picked.typed("#1d".to_owned());
        assert_eq!((&*half.text, half.wrong), ("#1d", false));
        assert_eq!(half.rgb(), picked.rgb());
        assert!(half.entered().wrong);
        assert!(!half.entered().typed("#1db".to_owned()).entered().wrong);
        assert!(half.typed("#1dx".to_owned()).wrong);
        assert_eq!(half.with_hue(half.hue()), picked);
    }
}
