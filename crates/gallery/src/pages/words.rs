//! Words that the library brings when a program takes them.

use iced::Element;
use iced::widget::{column, text};
use rcubes::date::{self, Day};
use rcubes::focus::assign;
use rcubes::input::{self, Kind};
use rcubes::text::{heading, muted};
use rcubes::theme::space;
use rcubes::words::{Language, Word};

use crate::app::{App, Texts};

/// Those of the gallery, in its order.
const LANGUAGES: [Language; 4] = [
    Language::English,
    Language::German,
    Language::French,
    Language::Spanish,
];
const HINT: Texts = [
    "No text on this page but this one comes from the program. The language is chosen at the side.",
    "Bis auf diesen Satz kommt kein Text auf dieser Seite aus dem Programm. Die Sprache wählt man an der Seite.",
    "Hormis cette phrase, aucun texte de cette page ne vient du programme. La langue se choisit sur le côté.",
    "Salvo esta frase, ningún texto de esta página viene del programa. El idioma se elige al lado.",
];
/// The days of the page are always the same, for its pictures.
const TODAY: Day = Day::new(2027, 8, 24).expect("a day");
const BUTTONS: [Word; 5] = [
    Word::Save,
    Word::DontSave,
    Word::Cancel,
    Word::Help,
    Word::Search,
];

#[derive(Default)]
pub struct State {
    day: Option<Day>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Day(Day),
    Pressed,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Day(day) => self.day = Some(day),
            Message::Pressed => {}
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let body = iced::Settings::default().default_text_size;
    let language = LANGUAGES[app.language];
    let day = app.pages.words.day.unwrap_or(TODAY);
    let names = assign(&BUTTONS.map(|word| language.say(word)));
    let buttons = names.into_iter().enumerate().map(|(nth, name)| {
        let button = input::button(name, Some(Message::Pressed));
        if nth == 0 {
            button.kind(Kind::Main).into()
        } else {
            button.into()
        }
    });
    let month = date::month(language.say(Word::From), Some(day), TODAY, language)
        .first(language.first_weekday())
        .on_choose(Message::Day);
    column![
        heading(language.name(), body),
        text(app.say(HINT)).style(muted),
        iced::widget::Row::with_children(buttons)
            .spacing(space::SMALL)
            .wrap(),
        month,
        text(date::Words::day(&language, day)),
        text(language.say(Word::Required)),
        text(language.between(0.5, 100.0)),
    ]
    .spacing(space::MEDIUM)
    .max_width(440)
    .into()
}

#[cfg(test)]
mod tests {
    use rcubes_test::{Rig, load_font};

    use crate::app::{App, LANGUAGES, Message};
    use crate::pages::Page;

    #[test]
    fn the_page_follows_the_chosen_language() {
        load_font(rcubes::icon::FONT);
        let wanted = [
            "Tuesday, 24 August 2027",
            "Dienstag, 24. August 2027",
            "mardi 24 août 2027",
            "martes, 24 de agosto de 2027",
        ];
        for (language, wanted) in (0..LANGUAGES.len()).zip(wanted) {
            let app = App {
                language,
                page: Page::Words,
                ..App::default()
            };
            let mut rig: Rig<App, Message> =
                Rig::new(app, App::view, App::update, (1000.0, 1000.0));
            rig.find(wanted);
        }
    }
}
