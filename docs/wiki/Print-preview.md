# Print preview

How a document looks on paper, before anybody prints it, with the settings beside it.

| Light | Dark |
| --- | --- |
| ![A letter on a page, and the settings for the printer beside it, in light colours](pictures/print-light.png) | ![The same in dark colours](pictures/print-dark.png) |
| ![The same in high contrast on white](pictures/print-high-contrast-light.png) | ![The same in high contrast on black](pictures/print-high-contrast.png) |

It needs the canvas of iced, so it is a feature:

```toml
rcubes = { version = "0.14", features = ["print"] }
```

```rust
use iced::widget::canvas::Text;
use iced::widget::{column, container, row};
use iced::{Font, Point, Task};
use rcubes::Element;
use rcubes::input::{self, Separators};
use rcubes::print::{
    Changed, Event, Form, Paper, Preview, Setup, Words, lines, preview, settings,
};

const LETTER: &str = "Dear neighbours,\n\n\
    The old pear tree at the pond has to be cut this autumn. Before that, everybody is invited \
    to pick what is left on it. Ladders are in the shed, and baskets are at the gate.\n\n\
    We meet on Saturday at nine. Whoever cannot come and would like some pears leaves a note.\n\n\
    The garden club";
const SIZE: f32 = 14.0;
const HIGH: f32 = 20.0;

struct App {
    seen: Preview,
    form: Form,
    /// The letter as it is broken for this paper.
    lines: Vec<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Seen(Event),
    Form(Changed),
    Print,
}

/// The lines of the letter, and how many pages they fill.
fn broken(setup: &Setup) -> (Vec<String>, usize) {
    let content = setup.content();
    let lines = lines::<iced::Renderer>(LETTER, content.width, SIZE, Font::DEFAULT);
    let pages = lines.len().div_ceil(room(content.height));
    (lines, pages)
}

/// How many lines a page has.
fn room(height: f32) -> usize {
    ((height / HIGH) as usize).max(1)
}

impl App {
    fn new() -> Self {
        let setup = Setup::new(Paper::A5);
        let (lines, pages) = broken(&setup);
        Self {
            form: Form::new(&setup, Separators::ENGLISH),
            seen: Preview::new(setup, pages),
            lines,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let words = Words {
            paper: "Paper",
            orientation: "Orientation",
            orientations: ["Portrait", "Landscape"],
            margins: ["Top (mm)", "Right (mm)", "Bottom (mm)", "Left (mm)"],
            pages: ["From page", "To page"],
            copies: "Copies",
            print: "Print",
            no_number: "This is no number.",
            beyond: "This is not possible here.",
        };
        let pages = preview("Letter", &self.seen, Message::Seen).paint(|sheet, frame| {
            let room = room(sheet.content.height);
            let lines = self.lines.iter().skip((sheet.page - 1) * room).take(room);
            let mut y = sheet.content.y;
            for line in lines {
                frame.fill_text(Text {
                    content: line.clone(),
                    position: Point::new(sheet.content.x, y),
                    size: SIZE.into(),
                    ..Text::default()
                });
                y += HIGH;
            }
        });
        let seen = &self.seen;
        let turn = |words, to: Option<usize>| {
            input::button(words, to.map(|page| Message::Seen(Event::go(page))))
        };
        let below = row![turn("Back", seen.back()), turn("Next", seen.next())];
        let form = settings(&self.form, seen.count(), words, Message::Form, Message::Print);
        row![
            column![pages, below.spacing(8)].spacing(8),
            container(form).width(240),
        ]
        .spacing(16)
        .into()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Seen(event) => self.seen.update(event),
            Message::Form(changed) => {
                self.form.update(changed);
                // Nothing while a number is wrong.
                if let Some(setup) = self.form.setup(self.seen.count()) {
                    let (lines, pages) = broken(&setup);
                    self.lines = lines;
                    self.seen.change(setup, pages);
                }
            }
            // The program writes its file for the printer here, as `form.setup(…)` says.
            Message::Print => {}
        }
        Task::none()
    }
}
```

**Nothing here prints.** Neither rCubes nor iced talks to a printer. The button sends your message, and `form.setup(count)` says what is wanted. [Printing](Printing.md) makes a PDF of the same pages and opens it, or your program writes a file itself.

## What is on a page

There are two ways. `.draw(|sheet, page| …)` puts texts, lines, areas and pictures on a `Page`, and the same function makes a PDF, see [Printing](Printing.md). `.paint(…)` is the canvas of iced, as above. With both, what is drawn lies above.

`.paint(|sheet, frame| …)` paints one page on the canvas of iced. Everything is in points of the paper, 72 to the inch, from the upper left corner of the page on. So a font of 12 points is as large as on paper, and the same numbers go into the file for the printer. Only the pages in sight are painted.

| Part of `Sheet` | What it is |
| --- | --- |
| `page`, `count` | Which page it is, from 1 on, and how many there are |
| `size` | The whole page |
| `content` | The part within the margins |

Your program says how many pages there are, so it has to know where the lines end. `lines::<iced::Renderer>(text, width, size, font)` breaks a text once. Paint each line by itself then, and the lines end at the same words at each zoom. A canvas that breaks the text itself may do it elsewhere when it is enlarged.

## What is in sight

Your program keeps a `Preview` and hands each `Event` to `seen.update(event)`.

| Call | What it does |
| --- | --- |
| `Preview::new(setup, count)` | The first of so many pages, as a whole |
| `seen.change(setup, count)` | Another paper or other margins, and so many pages now |
| `seen.go(page)`, `seen.page()` | Goes to a page, and says which one is seen |
| `seen.next()`, `seen.back()` | The page after and before, or `None` at the end, for buttons |
| `Event::go(page)` | The same as a message, for a button |
| `seen.lay(Pages::One)` | One page alone, `Pages::Two` beside each other, or `Pages::All` below each other |
| `seen.set_zoom(Zoom::Whole)` | The page as a whole, `Zoom::Wide` as wide as there is room, or `Zoom::At(1.0)` as large as on paper |
| `seen.percent()` | How large that is, as soon as it is known |

## Paper

A `Setup` is what is to be printed: the `paper`, whether it is `landscape`, the `margins`, from which page to which one, and how many `copies`. `Paper::A3`, `A4`, `A5`, `LETTER` and `LEGAL` are there, and `Paper::new(name, width, height)` is another one in millimetres. `Margins::all(20.0)` are the same on all sides. `setup.page()` and `setup.content()` are the page and the part within the margins in points.

## The settings

`settings(&form, count, words, on_change, print)` shows them below each other with the button at the end. The `Form` keeps what stands in the fields, also half typed. Hand each `Changed` to `form.update(changed)`. `form.setup(count)` is `None` while something is wrong, and the button is disabled then. All `Words` come from your program.

## Settings of the preview

`preview(label, &seen, on_event)` makes the pages. The label says what the document is to whoever cannot see it.

| Call | What it does |
| --- | --- |
| `.names(\|page, count\| …)` | What a page is called for a screen reader, in the language of your program |
| `.shows_margins(true)` | A fine line shows where the margins are |
| `.look(look)` | A `look::Board` for what lies around the pages, see [Look of your program](Look-of-your-program.md). The paper is white in every look. |
| `.id(id)`, `.width(…)`, `.height(…)` | As everywhere |

## Mouse, fingers and keys

The pointer and a finger move the page. The wheel does, too, and at the end of a page it goes to the next one. With Ctrl or Cmd it comes closer, and so do two fingers.

| Keys | What they do |
| --- | --- |
| Page Up, Page Down | Go to the page before and to the next one |
| Home, End | Go to the first and to the last page |
| Arrows | Move a large page, and at its end they turn it |
| `1`, `2` | The page as a whole, or as wide as there is room |
| `+`, `-`, `0` | Come closer, go away, 100 percent |
