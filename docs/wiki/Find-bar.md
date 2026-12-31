# Find bar

Asks what is looked for in a text that somebody writes, and what takes its place. For a list or a page of settings take a [search field](Search-field.md).

| Light | Dark |
| --- | --- |
| ![A bar with two fields and buttons above a text, in which three words are marked](pictures/find-light.png) | ![The same in dark colours](pictures/find-dark.png) |

It comes with the feature `code`.

```rust
use iced::widget::column;
use rcubes::Element;
use rcubes::code::{Action, Code, editor};
use rcubes::find::{Event, Find, Words, find_bar};
use rcubes::theme::space;

struct State {
    code: Code,
    find: Find,
    with: String,
}

#[derive(Debug, Clone)]
enum Message {
    Code(Action),
    Find(Event),
}

fn view(state: &State) -> Element<'_, Message> {
    let words = Words {
        find: "Find".into(),
        with: "Replace with".into(),
        previous: "Previous".into(),
        next: "Next".into(),
        replace: "Replace".into(),
        all: "Replace all".into(),
        case: "Match case".into(),
        whole: "Whole words".into(),
        close: "Close".into(),
    };
    let count = state.code.places(&state.find).len();
    let bar = find_bar(&state.find, words, Message::Find)
        .replace(&state.with)
        .found(format!("{count} found"));
    let text = editor("Text", &state.code)
        .on_action(Message::Code)
        .found(&state.find);
    column![bar, text].spacing(space::SMALL).into()
}

fn update(state: &mut State, message: Message) {
    let State { code, find, with } = state;
    match message {
        Message::Code(action) => _ = code.act(action),
        Message::Find(event) => match event {
            Event::Text(text) => find.text = text,
            Event::With(text) => *with = text,
            Event::Case(case) => find.case = case,
            Event::Whole(whole) => find.words = whole,
            Event::Next => _ = code.find(find, false),
            Event::Previous => _ = code.find(find, true),
            Event::Replace => _ = code.replace_next(find, with),
            Event::All => _ = code.replace_all(find, with),
            // The program takes the bar away and puts the keyboard into the text.
            Event::Close => {}
            _ => {}
        },
    }
}
```

## Settings

| Call | What it does |
| --- | --- |
| `Find::new(text)` | What is looked for. `Find { text, case, words }` also says whether capital letters count and whether only whole words do. |
| `.places(line)` | Where it stands in a line of your own |
| `find_bar(find, words, message)` | A `FindBar`. `Words` are what it says. It sends an `Event`, and the program does it, as above. |
| `.replace(with)` | A second row, to replace what was found |
| `.found(words)` | How many there are |
| `.ids(find, with)` | The names of its two fields for `focus` |

## Keyboard

Enter in the first field goes to the next one, in the second field it replaces. Escape in a field closes the bar.

## Take care

- The program opens the bar, with Ctrl+F or Ctrl+H, and puts the keyboard into its first field. When it closes, the keyboard belongs into the text again.
- It is a good idea to begin with the word that is selected: `Find::new(code.selected())`.
