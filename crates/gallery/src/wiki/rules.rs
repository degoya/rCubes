use iced::Task;
use iced::widget::{column, container};
use rcubes::Element;
use rcubes::input::{self, Numbers, Separators};
use rcubes::rules::{
    Compare, Event, Field, Group, Kind, Rule, Rules, State, Value, Words,
};
use rcubes::theme::space;

struct App {
    fields: Vec<Field>,
    rules: Group,
    state: State,
}

#[derive(Debug, Clone)]
enum Message {
    Rules(Event),
    Use,
}

/// What a condition can be about. The first name of each is for the program, the second one to read.
fn fields() -> Vec<Field> {
    let years = Numbers::new(Separators::ENGLISH).between(1900.0..=2100.0);
    let kinds = [("folk", "Folk"), ("jazz", "Jazz"), ("rock", "Rock")];
    let kinds = kinds.map(|(name, words)| (name.to_owned(), words.to_owned()));
    let artist = [
        Compare::new("is", "is"),
        Compare::new("contains", "contains"),
        Compare::new("missing", "is missing").without_value(),
    ];
    let year = [
        Compare::new("after", "is after"),
        Compare::new("before", "is before"),
    ];
    let is = || [Compare::new("is", "is")];
    vec![
        Field::new("artist", "Artist", Kind::Text, artist),
        Field::new("year", "Year", Kind::Number(years), year),
        Field::new("genre", "Genre", Kind::Choice(kinds.to_vec()), is()),
        Field::new("live", "Live", Kind::YesNo, is()),
    ]
}

fn words() -> Words {
    let own = |words: &str| words.to_owned();
    Words {
        and: own("and"),
        or: own("or"),
        joined: own("Joined by"),
        add: own("Condition"),
        add_group: own("Group"),
        remove: own("Remove"),
        group: own("Group"),
        field: own("Field"),
        compare: own("Comparison"),
        value: own("Value"),
        yes_no: [own("yes"), own("no")],
        choose: own("Choose"),
        missing: [
            own("Choose a field."),
            own("Choose a comparison."),
            own("A value is missing."),
        ],
        unreadable: own("This value does not fit."),
        empty: own("Without a condition all songs show."),
    }
}

fn view(app: &App) -> Element<'_, Message> {
    let App {
        fields,
        rules,
        state,
    } = app;
    let block = Rules::new("Which songs", words(), fields, rules, state, Message::Rules);
    column![
        container(block.deepest(3)).height(250),
        input::button("Use", Some(Message::Use)),
    ]
    .spacing(space::MEDIUM)
    .into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Rules(event) => {
            // It says whether the conditions are others now, so that a program knows when to save.
            app.state.update(&mut app.rules, event);
        }
        // Says what is missing and leads there.
        Message::Use => {
            if app.state.check(&app.rules, &app.fields) {
                // Here the program would look for the songs.
            }
        }
    }
    Task::none()
}

struct Song {
    artist: &'static str,
    year: f64,
    genre: &'static str,
    live: bool,
}

/// The program knows what its comparisons mean, and answers for one condition at a time.
fn fits(rules: &Group, song: &Song) -> bool {
    rules.holds(|rule| {
        let compare = rule.compare.as_str();
        match (rule.field.as_str(), compare, &rule.value) {
            ("artist", "is", Value::Text(name)) => song.artist == name,
            ("artist", "contains", Value::Text(part)) => song.artist.contains(part),
            ("artist", "missing", _) => song.artist.is_empty(),
            ("year", "after", Value::Number(year)) => song.year > *year,
            ("year", "before", Value::Number(year)) => song.year < *year,
            ("genre", _, Value::Choice(genre)) => song.genre == genre,
            ("live", _, Value::Yes(live)) => song.live == *live,
            _ => false,
        }
    })
}

/// Conditions can also be made in code, or read from a file.
fn begin() -> Group {
    let rule = |field: &str, compare: &str, value| Rule::new(field, compare, value).into();
    let either = Group::any([
        rule("genre", "is", Value::Choice("folk".to_owned())),
        rule("live", "is", Value::Yes(true)),
    ]);
    Group::all([
        rule("year", "after", Value::Number(2000.0)),
        either.into(),
        rule("artist", "contains", Value::Text(String::new())),
    ])
}

// Below: only for the picture and the test.

use rcubes_test::Rig;

use super::{Shoot, framed};

fn shown(width: f32, height: f32) -> Rig<App, Message> {
    let app = App {
        fields: fields(),
        rules: begin(),
        state: State::default(),
    };
    Rig::new(app, |app| framed(view(app)), update, (width, height))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("rules", || {
        let mut rig = shown(780.0, 330.0);
        let at = rig.find("Use");
        rig.click(at);
        rig
    });
    shoot.take("rules-narrow", || {
        let mut rig = shown(400.0, 330.0);
        rig.app.rules.nodes.remove(0);
        rig.frame();
        rig
    });
}

#[test]
fn a_song_fits_or_not_and_what_is_missing_is_said() {
    let mut rig = shown(780.0, 330.0);
    let song = |year, live| Song {
        artist: "Ada Lind",
        year,
        genre: "rock",
        live,
    };
    rig.app.rules.nodes.pop();
    assert!(fits(&rig.app.rules, &song(2001.0, true)));
    assert!(!fits(&rig.app.rules, &song(2001.0, false)));
    assert!(!fits(&rig.app.rules, &song(1999.0, true)));
    let at = rig.find("Use");
    rig.click(at);
    assert!(!super::shows(&mut rig, "A value is missing."));
    rig.app.rules = begin();
    rig.frame();
    rig.click(at);
    assert!(super::shows(&mut rig, "A value is missing."));
}
