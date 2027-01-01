# Rules

Conditions that somebody puts together, joined by "and" or "or", also in groups: which songs belong to a list, which mails go into a folder.

| Light | Dark |
| --- | --- |
| ![Four conditions, two of them in a group that is joined by "or". The last one has no value, and below it stands "A value is missing."](pictures/rules-light.png) | ![The same in dark colours](pictures/rules-dark.png) |
| ![The same in high contrast](pictures/rules-high-contrast.png) | ![The same in high contrast on light ground](pictures/rules-high-contrast-light.png) |
| ![In a narrow window the field, the comparison and the value of a condition stand below each other](pictures/rules-narrow-light.png) | ![The same in dark colours](pictures/rules-narrow-dark.png) |

Your program says which `Field`s there are, how each can be compared and what kind of value that takes. It keeps the conditions, a `Group`, and one `State` beside them.

```rust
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
```

For a few filters in a row, without "or" and without groups, take the [Filter bar](Filter-bar.md).

## The data

A `Group` has `any`, whether one condition is enough, and `nodes`. Each `Node` is a `Rule` or a group again. A `Rule` has the names of its `field` and its `compare`, as your program gave them, and a `Value`: `Nothing`, `Text`, `Number`, `Day`, `Choice`, `Yes` or `Own`. All of it is public, so you save it in the way of your program and make it again with `Rule::new` and `Group::new`.

- `Group::holds` puts the answers together. You answer for one condition. A group with nothing in it is passed over, and without any condition everything fits.
- `Rule::is_complete` says whether anything is missing in a condition.
- Two groups are equal when they say the same, so you see whether something is to be saved.
- A `Key` names a condition while the program runs. `Group::rule` and `Group::rule_mut` find it again. Do not save it.
- A field or a comparison that your program no longer knows stays as it is, shows its name and counts as missing.

## Fields

| Part | Effect |
| --- | --- |
| `Field::new(key, name, kind, compares)` | Something that a condition can be about. A new one begins with the first field and its first comparison. |
| `Field::check(check)` | Your own words for what is wrong, such as an end before its beginning |
| `Compare::new(key, name)` | How it is compared |
| `Compare::without_value()` | It needs no value, such as "is missing" |
| `Compare::takes(kind)` | It takes another kind of value, such as a number for "in the last days" |

| `Kind` | Control |
| --- | --- |
| `Kind::Text` | a field |
| `Kind::Number` | a field for a number, with its limits, steps and units |
| `Kind::Day` | a field for a day with a month, see `Rules::days` |
| `Kind::Choice` | one of several, by name and words |
| `Kind::YesNo` | yes or no |
| `Kind::Own` | a control of yours, see `Rules::own` |

With another field or comparison the value stays if it still fits.

## Settings

| Setting | Effect |
| --- | --- |
| `Rules::new(label, words, fields, rules, state, on_event)` | `Words` has all words, in the language of your program |
| `.days(dates, month)` | How a day is written, and the month to choose one in, see [Date](Date.md). Without it a day cannot be set. |
| `.own(control)` | Builds your control for a condition. Its message changes the value with `Group::rule_mut`. |
| `.deepest(groups)` | So many groups can stand in each other. With 0 there are none. |
| `.density(Density)` | How high the controls are |
| `.height(height)` | How high all of it is, else all there is |
| `.look(look::List)` | How the lines look, see [Look of your program](Look-of-your-program.md) |
| `.id(id)` | A name of its own, for two with the same label in one window |

`State::update` changes the conditions and says whether they are others now. `State::check` says what is missing in all of them, opens the groups around the first one and leads there. `State::chosen` is the condition or the group with the keyboard.

## Keyboard

| Key | What happens |
| --- | --- |
| Up, Down, Home, End | another line |
| Enter | into the first control of the line. Tab goes on from there. |
| Alt+Up, Alt+Down | the line moves within its group |
| Alt+Right, Alt+Left | the line goes into the group beside it, or out of its own |
| Left, Right | folds and opens a group |
| Delete | takes the line away, a group with all that is in it |

With the mouse or a finger a line is dragged where it has no control, such as at its beginning.

## Take care

- What is missing is said when somebody leaves the condition, or with `State::check`, and it goes as soon as it is right. In between your program has conditions with `Value::Nothing`: do not use them, or call `Rule::is_complete` first.
- The letters that lead to a line in a list find it by its first word. Here that is "and" or "or" for all but the first of a group.
- A value from `Kind::Own` goes only to another `Kind::Own`. All other values begin anew there.
- A group goes without a question. For an undo keep a clone of the conditions from before.
- In a narrow window the parts of a condition stand below each other. In deep groups each one is moved in less, so that the controls keep their room.
- Fingers are only tested in simulation.
