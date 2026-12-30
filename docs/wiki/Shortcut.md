# Shortcut

Shows a shortcut and records another one.

| Light | Dark |
| --- | --- |
| ![Two fields, Search and New letter, with their shortcuts Ctrl+F and Ctrl+Shift+N, in light colours](pictures/shortcut-light.png) | ![The same in dark colours](pictures/shortcut-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/shortcut-high-contrast.png) | ![The same in light high contrast](pictures/shortcut-high-contrast-light.png) |

```rust
use iced::widget::column;
use rcubes::Element;
use rcubes::shortcut::{Chord, Shortcut};
use rcubes::theme::space;

const COMMANDS: [&str; 2] = ["Search", "New letter"];

#[derive(Debug, Clone)]
enum Message {
    Record(usize),
    Pressed(Chord),
    Cancel,
    Remove(usize),
}

#[derive(Default)]
struct Shortcuts {
    /// The one of each command.
    chords: [Option<Chord>; 2],
    /// The command whose next shortcut is recorded.
    records: Option<usize>,
    problem: Option<String>,
}

/// With signs on a Mac, in words elsewhere. The function gives the names of the keys in the language of
/// the program. This one speaks English.
fn shown(chord: &Chord) -> String {
    chord.shown(|_key| None)
}

impl Shortcuts {
    /// The program gives the `shown` above. A test gives one that is the same on every system.
    fn view(&self, shown: fn(&Chord) -> String) -> Element<'_, Message> {
        let field = |(command, title): (usize, &&'static str)| {
            let keys = self.chords[command].as_ref().map(shown);
            let records = self.records == Some(command);
            Shortcut::new(
                *title,
                keys.unwrap_or_default(),
                Some(Message::Record(command)),
                Message::Pressed,
                Message::Cancel,
            )
            .recording(records, "Press the keys")
            .problem(self.problem.as_ref().filter(|_| records))
            .clear("Remove", Message::Remove(command))
            .into()
        };
        let fields = COMMANDS.iter().enumerate().map(field);
        column(fields).spacing(space::MEDIUM).into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Record(command) => (self.records, self.problem) = (Some(command), None),
            Message::Cancel => (self.records, self.problem) = (None, None),
            Message::Remove(command) => self.chords[command] = None,
            Message::Pressed(chord) => {
                let Some(command) = self.records else {
                    return;
                };
                let has = |other: &Option<Chord>| other.as_ref() == Some(&chord);
                match self.chords.iter().position(has) {
                    // It is taken: say by which command, and go on.
                    Some(other) if other != command => {
                        self.problem = Some(format!("“{}” has it already.", COMMANDS[other]));
                    }
                    _ => {
                        self.chords[command] = Some(chord);
                        (self.records, self.problem) = (None, None);
                    }
                }
            }
        }
    }
}
```

A click, Enter or Space begins to record. The next shortcut that is pressed goes to your program. Your program takes it and ends the recording, or says why not and goes on:

| Light | Dark |
| --- | --- |
| ![The second field asks for the keys, and below it stands that Search has the shortcut already, in light colours](pictures/shortcut-recording-light.png) | ![The same in dark colours](pictures/shortcut-recording-dark.png) |

## Chord

A `Chord` is a key with what is held down with it.

| Call | What it does |
| --- | --- |
| `"Ctrl+Shift+F".parse::<Chord>()`, `chord.to_string()` | Read and write it. This text is the same in every language, so store it. A text that is none gives the error `NotAChord`. |
| `Chord::of(event)` | The chord of a pressed key, to find its command. `None` for Shift alone, a key that is held for long, or one with the Windows key. On a Mac Cmd is Ctrl. |
| `Chord::with(event, logo_is_ctrl)` | The same, and you say whether Cmd or the Windows key is Ctrl |
| `chord.shown(name)` | For a person: with signs on a Mac, in words elsewhere |
| `chord.words(name)` | In words, such as `Strg+Umschalt+Entf`. `name` gives the words of your language for `Ctrl`, `Shift`, `Alt` and keys such as `Delete`, or `None`. |
| `chord.signs(cmd, name)` | With the signs of a Mac, such as `⇧⌘F` |
| `chord.key()`, `chord.ctrl`, `chord.shift`, `chord.alt`, `chord.is_plain()` | Its parts |
| `chord.place()` | Where the key is, whatever is printed on it. `None` for a chord that was read from a text. |

### Another keyboard

The text of a chord has the character of the key and not its place. A shortcut with a letter such as `Ö` or with punctuation cannot be pressed any more when somebody changes to a keyboard that has no such key. A program whose shortcuts stay at their place then stores `place()`, too, and compares that. A key that only begins an accent has no character, so its text is its place, such as `[Quote]`, and it is shown like this unless your `name` says something better.

## Settings

| Call | What it does |
| --- | --- |
| `Shortcut::new(label, keys, on_record, on_chord, on_cancel)` | `keys` is the shortcut as it is shown, or empty. Without `on_record` the field is disabled. |
| `.recording(records, words)` | Whether it records now, and the words in the field meanwhile |
| `.problem(words)` | Why the last shortcut cannot be taken. Stands below the field. |
| `.clear(name, message)` | A small button in the field that takes the shortcut away |
| `.width(Length)`, `.density(Density)` | As for a [Text field](Text-field.md) |
| `.look(look::Field)` | The look of your fields, see [Look of your program](Look-of-your-program.md) |

`Record::new(content, records, on_chord, on_cancel)` does the recording alone, round anything of your own, such as a [Table](Table.md) of all shortcuts.

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the field and on |
| Enter, Space | begin to record |
| Escape, while it records | cancels |
| Every other key, while it records | is the new shortcut, also Tab and Alt with a letter |

To show a shortcut as keys in a text, or which keys come next, see [Drawn keys](Drawn-keys.md).

## Take care

- Compare what comes with all other shortcuts and name the command that has it, as in the example.
- Say no to what your program needs itself, such as Tab, Enter or a letter alone.
- When you close the dialog or popover that the field is in, end the recording, too.
- The system keeps some shortcuts for itself. Those never reach your program and cannot be recorded.
- The key beside Enter is always `\` and the four of the number block have names of their own, `NumAdd`, `NumSubtract`, `NumMultiply` and `NumDivide`, whatever is printed on them.
- While it records, letters with Alt and the arrows do nothing else in the window. Shortcuts that your program finds with `iced::event::listen` rest, too, when you listen only to what nobody used.
