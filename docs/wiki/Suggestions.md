# Suggestions

A field that helps with typing, and in which a text of one's own counts too. For a value that has to be one of those in the list take a [choice with a search](Choice-with-search.md).

| Light | Dark |
| --- | --- |
| ![A field with "ro" typed into it. Its list shows "Meeting room" and "Small meeting room", and the first of them is lit](pictures/suggestions-light.png) | ![The same in dark colours](pictures/suggestions-dark.png) |

```rust
use iced::Task;
use rcubes::Element;
use rcubes::float::{Suggest, Suggestions};
use rcubes::input;

struct App {
    places: Vec<String>,
    place: String,
}

#[derive(Debug, Clone)]
enum Message {
    Place(String),
}

fn view(app: &App) -> Element<'_, Message> {
    let field = input::field("Place", &app.place)
        .help("Choose a place or type one of your own.")
        .on_input(Message::Place);
    Suggest::new(field, Suggestions::of(&app.places)).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    // The same for a place that was typed and for one that was taken from the list.
    let Message::Place(place) = message;
    app.place = place;
    Task::none()
}
```

What is typed stays as it is until somebody takes a suggestion. The program keeps the text, as with every [text field](Text-field.md).

## Where they come from

| Call | What it offers |
| --- | --- |
| `Suggestions::of(options)` | All there are. The field finds those in which each typed word stands, and has an arrow that shows all. Lend thousands of them, as here, and they are not copied. |
| `Suggestions::to(typed, options)` | What the program found for this text, such as from a server. It is shown as it is. When something else was typed by the time it arrives, nobody sees it. |
| `.sole(bool)` | The first one is surely what is meant, so Enter takes it at once. Say so only where nothing else fits. |
| `.more(Option<words>)` | A line below the suggestions, such as how many more there are |

An option is anything with `ToString` and `Clone`.

## Settings

| Call | What it does |
| --- | --- |
| `Suggest::new(field, suggestions)` | The list below a [text field](Text-field.md). All its settings stay. |
| `Suggest::chips(chips, suggestions)` | The list below a [field with chips](Chips.md). A suggestion that is taken becomes a chip. |
| `.on_choose(message)` | Hears of the suggestion that was taken, in the place of the field |
| `.on_remove(message)` | Delete on a suggestion that the arrows went to sends this, for a list of what was used last |
| `.density(Density)` | The height of the suggestions |
| `.look(look::Combo)` | Your own style and distances of the list and the arrow, see [Look of your program](Look-of-your-program.md) |

## Keyboard

| Key | What happens |
| --- | --- |
| Letters | go into the field and open the list with what they find |
| Down, Up, F4 | open the list, then Down and Up go through it |
| Enter | takes the suggestion that the arrows went to, or the sole one; else the field sends its `.on_submit` for the text itself |
| Escape | closes the list; the text stays |
| Tab | closes the list and goes on in the window |
| Delete | with `.on_remove`, forgets the suggestion that the arrows went to |

## Take care

- Enter never takes a row that the pointer only rests on, and never one that belongs to an older text, however fast somebody types.
- The field cannot know whether a text of one's own makes sense. Say it with `.error(…)` where it does not.
- With a hundred thousand options one search takes about 15 to 22 milliseconds, and a letter may need a few of them. For more of them, or for some that are far away, search in the program and take `Suggestions::to`.
