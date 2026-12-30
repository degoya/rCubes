# Properties

What a thing is like: names at the left, values at the right, in groups that fold. A value is a text, a number, a tick, one of several or a colour, and is changed where it stands.

| Light | Dark |
| --- | --- |
| ![The properties of a circle in two groups. The width was changed and has a dot and an arrow to reset it; its explanation stands below the table](pictures/properties-light.png) | ![The same in dark colours](pictures/properties-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/properties-high-contrast.png) | ![The same in light high contrast](pictures/properties-high-contrast-light.png) |

What cannot be taken stays, and says why:

| Light | Dark |
| --- | --- |
| ![In the field for the width stands 160, with "From 1 to 100, please" below it](pictures/properties-wrong-light.png) | ![The same in dark colours](pictures/properties-wrong-dark.png) |

```rust
use rcubes::Element;
use rcubes::input::{ColorWords, Numbers, Separators};
use rcubes::properties::{Change, Event, Group, Properties, Property, State, Value, Words};
use rcubes::theme::Rgb;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Of {
    Look,
    Name,
    Width,
    Line,
    Colour,
    Filled,
    Server,
    Token,
}

struct Shape {
    values: Vec<(Of, Value)>,
    folded: Vec<Of>,
    shows_token: bool,
    state: State<Of>,
}

const LINES: [&str; 3] = ["Solid", "Dotted", "Dashed"];
const WIDTHS: Numbers = Numbers::new(Separators::ENGLISH).units(&["mm"]);

/// What each property has as long as nobody changes it.
fn usual() -> Vec<(Of, Value)> {
    let lines = LINES.map(str::to_owned).to_vec();
    vec![
        (Of::Name, Value::Text("Circle".to_owned())),
        (Of::Width, Value::Number(12.0, WIDTHS.between(1.0..=100.0))),
        (Of::Line, Value::Choice(lines, Some(0))),
        (Of::Colour, Value::Color(Rgb([31, 95, 191]))),
        (Of::Filled, Value::Tick(true)),
        (Of::Token, Value::Text("not-a-real-one".to_owned())),
    ]
}

impl Shape {
    fn property(&self, of: Of, name: &str) -> Property<Of> {
        let find = |all: &[(Of, Value)]| all.iter().find(|(key, _)| *key == of).unwrap().1.clone();
        let value = find(&self.values);
        let is_changed = value != find(&usual());
        Property::new(of, name, value).changed(is_changed)
    }

    fn view(&self) -> Element<'_, Event<Of>> {
        let is_open = |group| !self.folded.contains(&group);
        let look = [
            self.property(Of::Name, "Name"),
            self.property(Of::Width, "Width")
                .help("From edge to edge, without the line.")
                .wrong("From 1 to 100, please"),
            self.property(Of::Line, "Line"),
            self.property(Of::Colour, "Colour"),
            self.property(Of::Filled, "Filled"),
        ];
        let token = self.property(Of::Token, "Token").secret(self.shows_token);
        let groups = [
            Group::new(Of::Look, "Look", look).open(is_open(Of::Look)),
            Group::new(Of::Server, "Server", [token]).open(is_open(Of::Server)),
        ];
        Properties::new("Circle", words(), groups, &self.state, |event| event).into()
    }

    fn update(&mut self, event: Event<Of>) {
        match self.state.update(event) {
            Some(Change::Set(values)) => {
                for (of, value) in values {
                    if of == Of::Name && value == Value::Text(String::new()) {
                        self.state.refuse("It needs a name");
                    } else {
                        self.set(of, value);
                    }
                }
            }
            Some(Change::Reset(of)) => {
                let value = usual().into_iter().find(|(key, _)| *key == of);
                self.set(of, value.unwrap().1);
            }
            Some(Change::Fold { key, open: false }) => self.folded.push(key),
            Some(Change::Fold { key, .. }) => self.folded.retain(|group| *group != key),
            Some(Change::Show { shown, .. }) => self.shows_token = shown,
            _ => {}
        }
    }

    fn set(&mut self, of: Of, value: Value) {
        if let Some(one) = self.values.iter_mut().find(|(key, _)| *key == of) {
            one.1 = value;
        }
    }
}

fn words() -> Words {
    Words {
        name: "Property".to_owned(),
        value: "Value".to_owned(),
        reset: "Reset".to_owned(),
        changed: "changed".to_owned(),
        folded: "closed".to_owned(),
        on: "Yes".to_owned(),
        off: "No".to_owned(),
        secret: ["Show", "hidden", "Hide"].map(str::to_owned),
        wrong: "A number, please".to_owned(),
        color: ColorWords {
            shade: "Saturation and brightness".to_owned(),
            hue: "Hue".to_owned(),
            hex: "Hex value".into(),
            wrong: "Please a colour such as #1db954.".to_owned(),
        },
    }
}
```

The program keeps the values, which groups are open and the `State`. It gives each `Event` to `State::update` and does the `Change` that may come of it.

## Settings

| Call | What it does |
| --- | --- |
| `Property::new(key, name, value)` | One line. The program knows it by its key. |
| `.help(words)` | What it is for. It stands below the table while the cursor is there. |
| `.changed(bool)` | It has another value than usual: a dot stands behind its name, and an arrow resets it |
| `.enabled(bool)` | Without it the value is only shown |
| `.wrong(words)` | What is said of a wrong number, in place of the usual words |
| `.secret(shown)` | The text is a secret, and `shown` says whether it is to be seen |
| `Group::new(key, title, properties)` | Properties below a heading. With an empty title there is none. |
| `.open(bool)` | Whether a group shows its properties |
| `Properties::new(label, words, groups, &state, on_event)` | The table. `Words` are all words that it needs. |
| `.density(Density)` | How high the controls are. A row is 4 higher. |
| `.look(look::List)`, `.head(look::Head)`, `.cells(look::Cells)` | Rows, head and the cell of the cursor look as the program says |

| `Value` | How it is changed |
| --- | --- |
| `Text` | a field |
| `Number` | a [field for a number](Number-field.md) with its limits, its steps and its unit |
| `Tick` | a tick |
| `Choice` | a [select](Select.md). A letter leads to the next option that begins with it. |
| `Color` | a [colour picker](Colour-picker.md) at a button |

| `State` | |
| --- | --- |
| `State::at(key)` | The cursor is on this property. `State::default()` is nowhere. |
| `State::update(event)` | Does what an event asks for and gives back the `Change` for the program |
| `State::refuse(words)` | Right after a text was to be set: it is not taken, is back in its field and says why |
| `State::cursor()` | The property where the cursor is |

## What the program does

| `Change` | When |
| --- | --- |
| `Set(values)` | these properties get new values, each of the kind that it had. Several come from the clipboard. |
| `Reset(key)` | the property gets its usual value back |
| `Fold { key, open }` | a group opens or closes |
| `Show { key, shown }` | a secret is to be seen, or no longer |

## Keyboard

The keys are those of [cells](Cells.md), and these:

| Key | What happens |
| --- | --- |
| Enter, Space | folds a group, turns a tick, opens a choice or a colour, resets in the last column |
| Enter, F2, a letter | edits a text or a number |
| Tab | leads to the control and the button in the row, and out of the table |

## Take care

- A hidden secret is neither copied nor read out, and neither Delete nor cutting empties it. Its field shows dots, too.
- What is put in from the clipboard goes only into values that can take it. The others stay.
- While somebody picks a colour the program hears of it once for each change, when the hand lets go.
- The table takes all the height there is. Below it is room for two lines of explanation; longer ones make it lower.
