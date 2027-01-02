# Comparison

Two versions of a text line by line. A line that went has a minus and one that came a plus, and in a changed line the words that differ are marked.

| Light | Dark |
| --- | --- |
| ![Two versions of a list beside each other, with the lines and the words that differ marked](pictures/compare-light.png) | ![The same in dark colours](pictures/compare-dark.png) |

It needs a small package that finds the differences, so it is a feature:

```toml
rcubes = { version = "0.14", features = ["compare"] }
```

```rust
use iced::widget::{column, row};
use rcubes::Element;
use rcubes::compare::{Compared, Ignore, Words, compare};
use rcubes::input;
use rcubes::list::{Arrows, Chosen, Event, Keys};
use rcubes::theme::space;

struct State {
    compared: Compared,
    /// The row that the reader is at.
    chosen: Chosen<usize>,
}

#[derive(Debug, Clone)]
enum Message {
    Row(Event<usize>),
    To(usize),
}

impl State {
    fn new(before: &str, after: &str) -> Self {
        let compared = Compared::new(before, after, Ignore::default());
        // It begins with the first difference.
        let chosen = compared.next(None).map(Chosen::one).unwrap_or_default();
        Self { compared, chosen }
    }
}

fn view(state: &State) -> Element<'_, Message> {
    let at = state.chosen.cursor().copied();
    let previous = at.and_then(|row| state.compared.previous(row));
    let next = state.compared.next(at);
    let buttons = row![
        input::button("Previous", previous.map(Message::To)),
        input::button("Next", next.map(Message::To)),
    ]
    .spacing(space::SMALL);
    let words = Words {
        changed: "Changed".into(),
        removed: "Removed".into(),
        added: "Added".into(),
    };
    let versions = compare("Versions", &state.compared, &state.chosen, words);
    column![buttons, versions.on_event(Message::Row)]
        .spacing(space::MEDIUM)
        .into()
}

fn update(state: &mut State, message: Message) {
    match message {
        Message::Row(event) => {
            let keys = Keys::new(state.compared.rows().len(), |row| row);
            state.chosen.follow(&event, Arrows::Choose, &keys);
        }
        Message::To(row) => state.chosen = Chosen::one(row),
    }
}
```

`Compared::new` does the work, `compare` only shows it. Make it once and keep it. For long texts make it in a `Task`, not in `view`: a hundred thousand lines take a tenth of a second, and two texts that have nothing in common up to five.

In a narrow place, `state.compared.form(Form::Below)` puts all in one column. The rows have other numbers then.

| Light | Dark |
| --- | --- |
| ![The same list in one column, first the lines that went, then those that came](pictures/compare-below-light.png) | ![The same in dark colours](pictures/compare-below-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `Compared::new(left, right, ignore)` | Finds out which lines belong together. `Ignore { spaces, case, endings }` says what is no difference. |
| `.form(Form)` | `Form::Beside` or `Form::Below` |
| `.next(after)`, `.previous(before)` | The first row of a difference, to go there |
| `.differences()`, `.difference_at(row)`, `.is_same()` | How many there are, which one a row belongs to, and whether there is none |
| `.unified(lines)` | The differences as `diff -u` writes them, with so many equal lines round each. The program writes the two lines with the names of the files before it. |
| `.rows()`, `.line(side, number)`, `.ending(side, number)`, `.count(side)`, `.parts(row, side)` | What it found: `Row { kind, left, right }` with its `Kind`, the lines at a `Side` with their `Ending`, and the parts of a line that differ |
| `compare(label, compared, chosen, words)` | A `Compare`. Nobody sees the label. `Words` are what a screen reader says before a line that differs. |
| `.on_event(message)` | A row was clicked or the keyboard goes there. `Chosen::follow` does it, as in a [list](List.md). |
| `.id(id)` | The name for `focus` |
| `.look(look::Compare)` | [Your own look](Look-of-your-program.md): `look::Compare::new` gets a `CompareStatus` and gives a `CompareStyle`. `.list` takes the look of your lists, `.text` the size and the font, `.numbers` the room for the numbers. |

## Keyboard

It is one stop of the Tab key, as a [list](List.md): the arrows, Page Up, Page Down, Home and End go from row to row. The arrows to the left and to the right move long lines, as Shift with the wheel and the bar below them do.

## Take care

- It gets texts, not files. Which bytes are a text and how it is encoded is up to the program.
- If only the ending of a line differs, the ending stands behind it, such as "CRLF". Otherwise nobody could see why the line is marked.
- Of a line it draws at most 2,000 characters.
