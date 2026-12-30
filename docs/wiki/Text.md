# Text

Sizes of text, text that shortens itself to its room, and names that hide something.

| Light | Dark |
| --- | --- |
| ![A title, a heading, a text and a pale note, in light colours](pictures/text-light.png) | ![The same texts in dark colours](pictures/text-dark.png) |

```rust
use iced::widget::{column, container, text};
use rcubes::Element;
use rcubes::text::{Cut, heading, muted, note, reveal, reveal_lines, shortened, title};
use rcubes::theme::space;

/// The size of the text in the settings of the program. This is the one of iced.
const BODY: f32 = 16.0;

fn sizes<'a>() -> Element<'a, ()> {
    column![
        title("Settings", BODY),
        heading("Folders", BODY),
        text("New files go into this folder."),
        note("The folder has to exist.", BODY).style(muted),
    ]
    .spacing(space::SMALL)
    .into()
}
```

## Shortened text

A text of iced goes on in the next line where it has no room, or is cut when it has to stay on one. A `shortened` one ends in an ellipsis:

| Light | Dark |
| --- | --- |
| ![Four texts in a narrow column: the end, the middle or the start is missing, the last one has two lines, in light colours](pictures/text-shortened-light.png) | ![The same four texts in dark colours](pictures/text-shortened-dark.png) |

```rust
fn cuts<'a>() -> Element<'a, ()> {
    let file = "Minutes of the meeting on Monday.docx";
    let words = "The report of the third quarter lies in the folder of the department.";
    let parts = column![
        shortened(words),
        shortened(file).cut(Cut::Middle),
        shortened(words).cut(Cut::Start),
        shortened(words).cut(Cut::Lines(2)),
    ];
    container(parts.spacing(space::SMALL)).width(200).into()
}
```

| `Cut` | What goes |
| --- | --- |
| `Cut::End` | The end, for sentences. This is so without a call. |
| `Cut::Middle` | The middle, for names of files and paths. The ending of a file stays longest. |
| `Cut::Start` | The start, where the end tells more |
| `Cut::Lines(count)` | The end, after so many lines |

## Names that hide something

A name can hold characters that nobody sees. One of them turns the direction of the rest, so `photo\u{202e}gpj.exe` would look like a picture. `reveal` writes them out:

| Light | Dark |
| --- | --- |
| ![The hidden characters of a name and of a message are written out, in light colours](pictures/text-hidden-light.png) | ![The same texts in dark colours](pictures/text-hidden-dark.png) |

```rust
fn names<'a>() -> Element<'a, ()> {
    // It hides a mark that turns the direction of what follows.
    let name = "photo\u{202e}gpj.exe";
    let message = "Two lines,\nand a blank without a width:\u{200b}";
    column![
        text(reveal(name)),
        text(reveal_lines(message)),
        // This one does it by itself.
        shortened(name).cut(Cut::Middle),
    ]
    .spacing(space::SMALL)
    .into()
}
```

## Settings

| Call | What it does |
| --- | --- |
| `title(words, body)`, `heading(words, body)`, `note(words, body)` | A text of iced in that size. `body` is the size of the text in the settings of your program. |
| `.style(muted)` | The colour of explanations, also for a text of iced |
| `Size::Heading.of(body)` | The size as a number: with a body of 16 a `Size::Note` is 14, a `Size::Heading` 20 and a `Size::Title` 26 |
| `shortened(words)` | Makes a `Shortened`. It has the calls below. |
| `.cut(Cut)` | What goes when there is no room |
| `.size(Size)` | Beside the size of the text in the window, so it needs no `body` |
| `.font(font)` | Another font |
| `.notes_short(cell)` | Writes into an `Rc<Cell<bool>>` whether it is short, each time it is laid out |
| `.as_is()` | Leaves hidden characters hidden. Only for words that nobody else can choose. |
| `.width(Length)` | As wide as its text without a call, and at most as wide as its room |
| `reveal(words)` | For one line: also writes out line breaks and tabs, and a long row of blanks as one |
| `reveal_lines(words)` | For text over several lines: breaks, tabs and blanks stay |

## Captions of controls

- A [text field](Text-field.md) and a [slider](Slider.md) show their label themselves, checkboxes and buttons have their words.
- A [select](Select.md) shows none. Put a `Label` of `rcubes::focus` above it, which underlines its letter while Alt is held, on a Mac Ctrl+Option.
- A [page of settings](Settings-page.md) puts the name above each control and the explanation below.

## Take care

- Put a [tooltip](Tooltip.md) round a shortened text, so that all of it can be read. It finds the text by the name `SHORTENED`, which your own operation can ask for, too.
- Show names from outside with `shortened` or `reveal`, such as those of files. A text of iced shows them as they are, and so do buttons, menus, lists, toasts and the message bar: give them `reveal(name)`.
- `reveal` is only for showing. Go on working with the name itself.
- A text takes no focus and cannot be selected.
