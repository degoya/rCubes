# Code editor

An editor for source code and other plain text: numbers beside the lines, colours, steps to undo. The lines do not break. For a text of some lines take a [text area](Text-area.md).

| Light | Dark |
| --- | --- |
| ![A text with numbers beside its lines, the notes in it are green and the line with the caret is lighter](pictures/code-light.png) | ![The same in dark colours](pictures/code-dark.png) |

It is much code for a program without one, so it is a feature:

```toml
rcubes = { version = "0.10", features = ["code"] }
```

```rust
use iced::advanced::text::highlighter::Format;
use iced::{Font, Theme};
use rcubes::Element;
use rcubes::code::{Action, Code, editor};
use rcubes::theme::{Colors, Role, TEXT};

struct State {
    code: Code,
    /// The version that is in the file.
    saved: u64,
}

#[derive(Debug, Clone)]
enum Message {
    Code(Action),
    Save,
}

fn view(state: &State) -> Element<'_, Message> {
    editor("Source", &state.code)
        .on_action(Message::Code)
        .highlight::<Notes>((), colour)
        .into()
}

fn update(state: &mut State, message: Message) {
    match message {
        Message::Code(action) => {
            state.code.act(action);
        }
        Message::Save => {
            // state.code.text() is what belongs into the file.
            state.saved = state.code.version();
        }
    }
}

/// Finds the notes behind `#`. One for a whole language does the same with more parts.
struct Notes(usize);

impl iced::advanced::text::Highlighter for Notes {
    type Settings = ();
    type Highlight = ();
    type Iterator<'a> = std::option::IntoIter<(std::ops::Range<usize>, ())>;

    fn new((): &()) -> Self {
        Self(0)
    }

    fn update(&mut self, (): &()) {}

    fn change_line(&mut self, line: usize) {
        self.0 = line;
    }

    fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
        self.0 += 1;
        line.find('#').map(|at| (at..line.len(), ())).into_iter()
    }

    fn current_line(&self) -> usize {
        self.0
    }
}

fn colour((): &(), theme: &Theme) -> Format<Font> {
    let colors = Colors::of(theme);
    let grounds = [Role::Surface, Role::Selection].map(|role| colors.get(role));
    Format {
        color: Some(colors.get(Role::Success).readable(&grounds, TEXT).into()),
        font: None,
    }
}
```

`rcubes` knows no languages. The colours come from a `Highlighter` of iced: your own one, as above, or that of the package `iced_highlighter`, which knows many languages. It gets the lines one after the other from the first one, only down to those in sight, and again from a line that was changed. If that takes long, the lines show at once and their colours follow.

## The text

| Call | What it does |
| --- | --- |
| `Code::new(text)` | A `Code`: the text with its caret and its steps. It takes from the text how lines end and what they go in with, or `.with_indent(Indent)`. |
| `.act(action)` | Does an `Action` of the editor, and says whether the text is another one now |
| `.text()` | All of it, for the file |
| `.version()` | A number for each text. Undo brings it back, so it says whether something is to be saved. |
| `.count()`, `.line(number)` | How many lines there are, and one of them, counted from 0 |
| `.caret()`, `.anchor()`, `.selection()`, `.selected()` | Where the caret is and what is selected, as a `Place { line, byte }` |
| `.select(from, to)`, `.go_to(line)` | Selects, or goes to a line. The editor follows. |
| `.replace(range, text)` | Puts something there as one step to undo |
| `.can_undo()`, `.can_redo()` | For the buttons. `act(Action::Undo)` and `act(Action::Redo)` do it. |
| `.find(find, back)`, `.places(find)`, `.replace_next(find, with)`, `.replace_all(find, with)` | Finds and replaces, see [Find bar](Find-bar.md) |
| `.brackets()`, `.word_at(place)`, `.column_of(place)`, `.nearest(place)` | What the editor itself asks, for a program that shows more |

## Settings

| Call | What it does |
| --- | --- |
| `editor(label, code)` | An `Editor`. Nobody sees the label. |
| `.on_action(message)` | What is sent when somebody writes or moves the caret. Without it, the editor is disabled. |
| `.read_only(true)` | Nobody writes, but the caret goes and one can copy |
| `.highlight(settings, format)` | The colours, and the font where that is another one. The highlighter is named as above. |
| `.found(find)` | Marks all places where this stands |
| `.blanks(true)` | Spaces as dots and tabs as arrows |
| `.numbers(false)` | No numbers |
| `.width(Length)`, `.height(Length)` | All the room without a call |
| `.id(id)` | The name for `focus` |
| `.look(look::Code)` | [Your own look](Look-of-your-program.md) |

## Keyboard

| Key | What it does |
| --- | --- |
| Arrows, Home, End, Page Up, Page Down | As everywhere, with Ctrl by words and to the ends of the text, with Shift they select. Home goes to the first letter, and then to the edge. |
| Tab, Shift+Tab | The lines go in and out |
| Escape, then Tab | Leads out of the editor. In one to read only, Tab does so at once. |
| Enter | A new line that goes in as the one before, and farther behind an open bracket |
| Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z | Undo and redo |
| Ctrl+A, Ctrl+C, Ctrl+X, Ctrl+V | Select all, copy, cut, paste |
| Ctrl+Backspace, Ctrl+Delete | Delete by words |

On a Mac it is the command key, and Option for words. An `Action::Go` with a `Motion` is what the arrows send, if your program has keys of its own for it.

## Take care

- Shortcuts such as Ctrl+S and Ctrl+F are the program's. The editor leaves them alone.
- When a text is written, all its lines end as the first one that was read.
- A single line of more than a hundred thousand letters is slow, because it is laid out as a whole.
- The bracket that belongs to the one at the caret is found without knowing the language, so brackets in texts and notes count, too.
