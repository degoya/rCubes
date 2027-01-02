# Picture with notes

A picture on which somebody marks places, writes, numbers and covers, and from which a part is cut out.

| Light | Dark |
| --- | --- |
| ![A picture of hills with a circle round the sun, an arrow, words and a number, in light colours](pictures/annotate-light.png) | ![The same in dark colours](pictures/annotate-dark.png) |
| ![The same in high contrast on white](pictures/annotate-high-contrast-light.png) | ![The same in high contrast on black](pictures/annotate-high-contrast.png) |
| ![A part is cut out, and what lies around it is dark. In light colours](pictures/annotate-crop-light.png) | ![The same in dark colours](pictures/annotate-crop-dark.png) |

It needs the pictures and the canvas of iced, so it is a feature:

```toml
rcubes = { version = "0.15", features = ["annotate"] }
```

```rust
use iced::Task;
use iced::widget::{column, row};
use rcubes::Element;
use rcubes::annotate::{Event, Kind, Mark, Notes, Tool, annotate};
use rcubes::image::Handle;
use rcubes::input;
use rcubes::theme::Rgb;

struct App {
    /// The program has opened the file and made this of it.
    photo: Handle,
    notes: Notes,
}

#[derive(Debug, Clone)]
enum Message {
    Notes(Event),
    Take(Tool),
    Write(String),
    Undo,
}

impl App {
    fn new(photo: Handle, width: u32, height: u32) -> Self {
        // fixed-colour: it is seen on this photo in every look
        let red = Rgb([200, 30, 40]);
        // What the program has stored.
        let stored = [
            (Kind::Round, [(300.0, 66.0), (372.0, 138.0)], ""),
            (Kind::Arrow, [(222.0, 70.0), (294.0, 94.0)], ""),
            (Kind::Text, [(78.0, 40.0), (218.0, 78.0)], "Evening sun"),
            (Kind::Number, [(170.0, 236.0), (202.0, 268.0)], "1"),
        ];
        let marks = stored.map(|(kind, ends, words)| Mark {
            kind,
            points: ends.map(Into::into).to_vec(),
            color: red,
            width: 4.0,
            words: words.to_owned(),
        });
        Self {
            photo,
            notes: Notes::new(width, height).with(marks),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let notes = &self.notes;
        let tool = |words, tool| {
            input::button(words, Some(Message::Take(tool))).on(notes.tool() == tool)
        };
        let tools = row![
            tool("Choose", Tool::Choose),
            tool("Cut out", Tool::Crop),
            tool("Arrow", Tool::Draw(Kind::Arrow)),
            tool("Text", Tool::Draw(Kind::Text)),
            tool("Cover", Tool::Draw(Kind::Cover)),
            input::button("Undo", notes.can_undo().then_some(Message::Undo)),
        ];
        let words = notes.only().filter(|mark| mark.kind == Kind::Text);
        let words = words.map(|mark| input::field("Words", &mark.words).on_input(Message::Write));
        let photo = annotate("Hills", self.photo.clone(), notes, Message::Notes);
        column![tools.spacing(4), photo].push(words).spacing(8).into()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Notes(event) => self.notes.update(event),
            Message::Take(tool) => self.notes.take(tool),
            Message::Write(words) => self.notes.write(words),
            Message::Undo => self.notes.undo(),
        }
        Task::none()
    }
}
```

**A covered place is covered only on the screen.** The picture below is still whole. When your program saves it, it has to paint over the place in the file, too, or everybody can see what was to be hidden. The same goes for a part that is cut out: what is dark on the screen is still in the picture.

## Notes

Your program keeps the `Notes` and hands each `Event` to `notes.update(event)`. All places are in dots of the picture, so a note stays where it is at each zoom.

| Call | What it does |
| --- | --- |
| `Notes::new(width, height)` | No notes yet, on a picture of so many dots |
| `.with(marks)` | With the notes that your program stored |
| `notes.marks()` | All of them with their numbers, the last one on top. Paint these into the file. |
| `notes.only()`, `notes.chosen()` | The note that is chosen, if it is only one, and the numbers of all that are |
| `notes.take(tool)`, `notes.tool()` | `Tool::Choose`, `Tool::Crop`, or `Tool::Draw(kind)` for a new note |
| `notes.set_color(rgb)`, `notes.set_width(width)` | For what is chosen and for all that comes |
| `notes.write(words)` | Other words on the chosen note. All letters one after the other are one step. |
| `notes.remove()` | Takes away what is chosen. Delete does the same. |
| `notes.undo()`, `notes.redo()`, `notes.can_undo()`, `notes.can_redo()` | One step back or forth, up to 200 |
| `notes.show(notes.whole())` | Shows the whole picture again |

A `Mark` is one note with its `kind`, `points`, `color`, `width` and `words`. `mark.place()` is the area around it.

| Kind | How it is made |
| --- | --- |
| `Kind::Box`, `Kind::Round` | From one corner to the other. With Shift both sides are the same. |
| `Kind::Line`, `Kind::Arrow` | From one end to the other. With Shift it is straight or goes at half a right angle. |
| `Kind::Pen` | Along the whole way |
| `Kind::Text` | A click, or a box as large as somebody likes. The words come from your program. |
| `Kind::Number` | A click. Each has the next number. |
| `Kind::Cover` | From one corner to the other, black |

## Cutting out

With `Tool::Crop` the pointer draws a frame that is moved and changed like a note. It stays within the picture, and what lies around it is dark.

| Call | What it does |
| --- | --- |
| `notes.crop()` | The part in whole dots of the picture, if there is one |
| `notes.set_crop(part)` | Another part, or none |
| `notes.set_ratio(ratio)`, `notes.ratio()` | Always so wide for its height, such as `Some(16.0 / 9.0)` |

## Settings

`annotate(label, picture, &notes, on_event)` makes an `Annotate`. The label says what the picture shows to whoever cannot see it.

| Call | What it does |
| --- | --- |
| `.names(\|kind\| …)` | What each kind is called in the language of your program, for screen readers |
| `.crop_name(name)` | The same for the frame that cuts out |
| `.rulers(false)` | Without the rulers |
| `.text(size)` | How large words are, in dots of the picture. A large photo needs large ones. |
| `.look(look)` | A `look::Board`, see [Look of your program](Look-of-your-program.md) |
| `.id(id)`, `.width(…)`, `.height(…)` | As everywhere |

`event.opened()` is the note that was opened with a double click or with Enter, to show the field for its words. `event.asked()` is where somebody asked for a menu, and for which note.

## Keyboard

It moves and comes closer like a [board](Board.md), and has the same keys.

| Keys | What they do |
| --- | --- |
| Enter while a tool draws | Puts a note in the middle of what is in sight |
| Arrows | Go to the next note in this direction. Tab leaves the picture. |
| Alt with an arrow | Moves what is chosen, with Shift it changes the size |
| Delete, Backspace | Take away what is chosen |
| Escape | Drops what is being dragged |

A screen reader hears each note with its kind, its words and its place.
