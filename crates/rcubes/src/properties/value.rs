//! The values of properties, and how they are written and read.

use crate::input::{NumberError, Numbers};
use crate::theme::Rgb;

/// What a property has, and with it how somebody changes it.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Any text, in one line.
    Text(String),
    /// A number, with the ones that it may be.
    Number(f64, Numbers<'static>),
    /// On or off.
    Tick(bool),
    /// One of several, by its number. Without one nothing is chosen yet.
    Choice(Vec<String>, Option<usize>),
    /// A colour.
    Color(Rgb),
}

impl Value {
    /// As a text to be seen and copied. `ticks` are the words for on and off.
    pub(super) fn write(&self, ticks: [&str; 2]) -> String {
        match self {
            Self::Text(text) => text.clone(),
            Self::Number(number, numbers) => {
                let unit = numbers.units.first();
                let unit = unit.map_or_else(String::new, |unit| format!(" {unit}"));
                numbers.write(*number) + &unit
            }
            Self::Tick(on) => ticks[usize::from(!on)].to_owned(),
            Self::Choice(options, chosen) => {
                let chosen = chosen.and_then(|at| options.get(at));
                chosen.cloned().unwrap_or_default()
            }
            Self::Color(color) => color.to_string(),
        }
    }

    /// The same kind of value out of a text.
    pub(super) fn read(&self, text: &str, ticks: [&str; 2]) -> Result<Self, NumberError> {
        let read = match self {
            Self::Text(_) => Some(Self::Text(text.to_owned())),
            Self::Number(_, numbers) => Some(Self::Number(numbers.read(text)?, *numbers)),
            Self::Tick(_) => {
                let is = ticks.iter().position(|word| *word == text.trim());
                is.map(|at| Self::Tick(at == 0))
            }
            Self::Choice(options, _) => {
                let at = options.iter().position(|option| option == text.trim());
                at.map(|at| Self::Choice(options.clone(), Some(at)))
            }
            Self::Color(_) => text.trim().parse().ok().map(Self::Color),
        };
        read.ok_or(NumberError::Unreadable)
    }

    /// The next of several that begins with these letters, round and round.
    pub(super) fn leads_to(&self, typed: &str) -> Option<Self> {
        let Self::Choice(options, chosen) = self else {
            return None;
        };
        let (len, from) = (options.len(), chosen.map_or(0, |at| at + 1));
        let typed = typed.to_lowercase();
        let mut round = (0..len).map(|step| (from + step) % len);
        let at = round.find(|at| options[*at].to_lowercase().starts_with(&typed))?;
        Some(Self::Choice(options.clone(), Some(at)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Separators;

    const TICKS: [&str; 2] = ["Yes", "No"];

    #[test]
    fn what_is_copied_can_be_put_back() {
        let numbers = Numbers::new(Separators::GERMAN).units(&["mm"]);
        let options = vec!["Left".to_owned(), "Right".to_owned()];
        for (value, text) in [
            (Value::Text("a b".into()), "a b"),
            (Value::Number(2.5, numbers), "2,5 mm"),
            (Value::Tick(true), "Yes"),
            (Value::Tick(false), "No"),
            (Value::Choice(options, Some(1)), "Right"),
            (Value::Color(Rgb([29, 185, 84])), "#1db954"),
        ] {
            assert_eq!(value.write(TICKS), text);
            assert_eq!(value.read(text, TICKS), Ok(value));
        }
    }

    #[test]
    fn what_does_not_fit_is_not_taken() {
        let numbers = Numbers::new(Separators::ENGLISH).between(1.0..=9.0);
        let number = Value::Number(2.0, numbers);
        assert_eq!(number.read("x", TICKS), Err(NumberError::Unreadable));
        assert_eq!(number.read("12", TICKS), Err(NumberError::TooLarge));
        for value in [
            Value::Tick(true),
            Value::Choice(vec!["Left".into()], None),
            Value::Color(Rgb([0, 0, 0])),
        ] {
            assert_eq!(value.read("maybe", TICKS), Err(NumberError::Unreadable));
        }
    }

    #[test]
    fn letters_go_round_the_options() {
        let options = ["Solid", "Dotted", "Dashed"].map(str::to_owned).to_vec();
        let mut value = Value::Choice(options, None);
        let mut go = |typed: &str| {
            value = value.leads_to(typed)?;
            Some(value.write(TICKS))
        };
        assert_eq!(go("d").as_deref(), Some("Dotted"));
        assert_eq!(go("D").as_deref(), Some("Dashed"));
        assert_eq!(go("d").as_deref(), Some("Dotted"));
        assert_eq!(go("x"), None);
        assert_eq!(Value::Choice(Vec::new(), None).leads_to("a"), None);
    }
}
