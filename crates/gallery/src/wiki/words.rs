use iced::widget::{column, row};
use rcubes::Element;
use rcubes::date::{self, Day};
use rcubes::focus::{Window, assign};
use rcubes::input::{self, EditMenu, Kind};
use rcubes::theme::space;
use rcubes::words::{Language, Word};

struct App {
    /// What somebody chose, else that of the system: `Language::of("fr-CA")`.
    language: Language,
    note: String,
    due: Option<Day>,
    /// From the clock of the program.
    today: Day,
}

#[derive(Debug, Clone)]
enum Message {
    Note(String),
    Due(Day),
    Save,
    Close,
}

fn view(app: &App) -> Element<'_, Message> {
    let language = app.language;
    // Letters for the keyboard that do not clash, whatever the language is.
    let words = [Word::Name, Word::Save, Word::Cancel].map(|word| language.say(word));
    let [name, save, cancel] = assign(&words).try_into().expect("three words");
    let due = language.say(Word::To);
    let page = column![
        input::field(name, &app.note).on_input(Message::Note),
        date::month(due, app.due, app.today, language)
            .first(language.first_weekday())
            .on_choose(Message::Due),
        row![
            input::button(save, Some(Message::Save)).kind(Kind::Main),
            input::button(cancel, Some(Message::Close)),
        ]
        .spacing(space::SMALL),
    ];
    // The menu for the right mouse button in every field.
    let menu = own_menu(language).keys(move |chord| chord.shown(|key| language.key(key)));
    Window::new(page.spacing(space::MEDIUM).padding(space::LARGE))
        .field_menu(&menu)
        .into()
}

fn update(app: &mut App, message: Message) {
    match message {
        Message::Note(note) => app.note = note,
        Message::Due(day) => app.due = Some(day),
        Message::Save | Message::Close => {}
    }
}

/// The menu with another word for one entry.
fn own_menu(language: Language) -> EditMenu {
    let mut words = language.edit_words();
    if language == Language::German {
        words.paste = "Hier &einsetzen".to_owned();
    }
    EditMenu::new(words)
}

/// The value of stars in words.
fn rating(language: Language, stars: f64) -> Element<'static, Message> {
    let words = language.out_of(stars, 5);
    input::stars(language.say(Word::Rating), stars, words)
        .read_only()
        .into()
}

// Below: only for the picture and the test.

use iced::Task;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(language: Language) -> Rig<App, Message> {
    let app = App {
        language,
        note: String::new(),
        due: Day::new(2027, 8, 24),
        today: Day::new(2027, 8, 10).expect("a day"),
    };
    let update = |app: &mut App, message| {
        update(app, message);
        Task::none()
    };
    Rig::new(app, view, update, (290.0, 390.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("words-german", || open(Language::German));
    shoot.take("words-spanish", || open(Language::Spanish));
}

#[test]
fn the_page_speaks_the_language() {
    for (language, wanted) in [
        (Language::English, ["Cancel", "August 2027"]),
        (Language::German, ["Abbrechen", "August 2027"]),
        (Language::French, ["Annuler", "août 2027"]),
        (Language::Spanish, ["Cancelar", "agosto de 2027"]),
    ] {
        let mut rig = open(language);
        let texts: Vec<_> = rig.texts().into_iter().map(|(text, _)| text).collect();
        for text in wanted {
            assert!(texts.contains(&text.to_owned()), "{language}: {texts:?}");
        }
    }
    let view = |(): &()| framed(rating(Language::German, 3.5));
    let mut rig = Rig::new((), view, |(), _: Message| Task::none(), (260.0, 80.0));
    assert!(rig.texts().iter().any(|(text, _)| text == "3,5 von 5"));
}
