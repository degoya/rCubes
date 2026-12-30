# Chips

Entries that stand as small chips in a field, such as labels or guests. Each can be taken out by itself.

| Light | Dark |
| --- | --- |
| ![A field with the chips Ada, Ben and Dora. Dora is red and says "unknown". Behind them stands "Cl", still being typed](pictures/chips-light.png) | ![The same in dark colours](pictures/chips-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/chips-high-contrast.png) | ![The same in light high contrast](pictures/chips-high-contrast-light.png) |

```rust
use iced::Task;
use rcubes::Element;
use rcubes::chips::{Chip, Chips, Event};

#[derive(Default)]
struct App {
    guests: Vec<String>,
    typed: String,
}

#[derive(Debug, Clone)]
enum Message {
    Guests(Event),
}

fn view(app: &App) -> Element<'_, Message> {
    let guests = app.guests.iter().map(|guest| match app.is_known(guest) {
        true => Chip::new(guest),
        false => Chip::new(guest).wrong("unknown"),
    });
    let chips: Vec<_> = guests.collect();
    Chips::new("Guests", chips, &app.typed, Message::Guests)
        .cross("Remove")
        .help("Enter or a comma ends a name.")
        .into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    let Message::Guests(event) = message;
    // Does everything the event says. A program that keeps more than words takes it apart itself.
    event.apply(&mut app.guests, &mut app.typed);
    Task::none()
}

impl App {
    fn is_known(&self, guest: &str) -> bool {
        ["Ada", "Ben", "Cleo"].contains(&guest)
    }
}
```

The program says what an entry is. The field knows no addresses and no labels, only words.

The arrows go through the chips:

| Light | Dark |
| --- | --- |
| ![The chip Ben has a thick edge, because the keyboard is on it](pictures/chips-keyboard-light.png) | ![The same in dark colours](pictures/chips-keyboard-dark.png) |

## A chip

| Call | What it does |
| --- | --- |
| `Chip::new(words)` | An entry with these words |
| `.note(words)` | Something to know about it, in a word or two behind its own |
| `.wrong(words)` | Something is wrong with it. The words say what, because a colour alone does not. |
| `.fixed()` | It cannot be taken out, [moved](Moving-chips.md) or opened |
| `.color(Color)` | A small square of this colour before the words |

## What happens

`Event::apply` does it to a list of words, as in the example. A program that keeps more than words takes the event apart:

| Event | What happened |
| --- | --- |
| `Event::Typed(text)` | This stands in the field now |
| `Event::Added { words, typed }` | These become chips behind the others, and `typed` stands in the field from now on |
| `Event::Removed(at)` | The chip with this number goes |
| `Event::Opened(at)` | The chip with this number goes, and its words stand in the field to be changed. What was typed there becomes a chip. |

## Settings

| Call | What it does |
| --- | --- |
| `Chips::new(label, chips, text, on_event)` | The label stands above the field. The text is what is typed. |
| `.cross(name)` | Each chip has a cross that takes it out. The name is for the keyboard and for tests. |
| `.separators(signs)` | What ends an entry, without a call `;` and `,`. Line ends and tabs always do. |
| `.placeholder(words)` | Stands there while the field is empty |
| `.help(words)`, `.error(Option<words>)` | A line below the field. A single chip says itself what is wrong with it. |
| `.width(Length)` | All there is without a call |
| `.enabled(bool)` | `false` disables it |
| `.moves(hand)` | Its chips can go to another field and others come here, see [Moving chips](Moving-chips.md) |
| `.id(id)` | Keeps it the same control when its label changes, and lets an operation find it |
| `.density(Density)` | The height with one line of chips, see [Distances and density](Distances-and-density.md) |
| `.look(look::Chips)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |

For a list of what fits below the field, see [suggestions](Suggestions.md). To show entries in a row of a list, see [chips in a line](Chips-in-a-line.md).

## Keyboard

| Key | What happens |
| --- | --- |
| Enter, or one of the separators | makes a chip of what is typed |
| Left or Backspace at the start of the text | goes to the last chip |
| Enter with nothing typed | opens the last chip |
| Tab | leaves the field; it passes the chips over |

On a chip:

| Key | What happens |
| --- | --- |
| Left, Right, Home, End | go to another chip; Right on the last one goes back into the text |
| Delete, Backspace | take it out; the keyboard stays on its neighbour, else in the field |
| Enter, F2, or a double click | open it to be changed |
| Escape | goes back into the text |
| Letters | go on in the text |

## Take care

- What is pasted with line ends, tabs or separators in it becomes one chip for each part. What was typed before stays. Ten thousand at once take about a tenth of a second.
- The field does not look for an entry that is there twice. That is for the program to say.
- A chip that is wider than the field is shortened, and a hint shows all of it.
