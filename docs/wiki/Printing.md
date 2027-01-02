# Printing

A document as a PDF, opened in the viewer of the system. From there people print. The preview and the file come from the same function.

| Light | Dark |
| --- | --- |
| ![A bill on a page with a button to print it, in light colours](pictures/printing-light.png) | ![The same in dark colours](pictures/printing-dark.png) |
| ![The same in high contrast on white](pictures/printing-high-contrast-light.png) | ![The same in high contrast on black](pictures/printing-high-contrast.png) |

It needs two packages more, `krilla` that writes the PDF and `open` that opens it, and what they bring. So it is a feature that is off until you switch it on:

```toml
rcubes = { version = "0.11", features = ["pdf"] }
```

```rust
use std::io;
use std::path::{Path, PathBuf};

use iced::alignment::Horizontal;
use iced::widget::{column, container, row};
use iced::{Color, Point, Rectangle, Size, Task};
use rcubes::Element;
use rcubes::input;
use rcubes::print::pdf::{self, Document, Error, Saved};
use rcubes::print::{Event, Line, Page, Paper, Preview, Setup, Sheet, Style, mm, preview};

const ITEMS: [(&str, &str); 3] = [
    ("Pears, two baskets", "12,50 €"),
    ("Jam of quinces", "4,80 €"),
    ("Ladder, one day", "3,00 €"),
];
// fixed-colour: it is for paper
const GREEN: Color = Color::from_rgb8(0x2e, 0x6b, 0x3a);

/// What is on a page, for the preview and for the PDF.
fn bill(sheet: &Sheet, page: &mut Page) {
    let Rectangle { x, y, width, .. } = sheet.content;
    let (text, right) = (Style::new(11.0), x + width);

    let head = Rectangle::new(Point::new(x, y), Size::new(width, mm(14.0)));
    page.area(head, mm(2.0), GREEN);
    // fixed-colour: it lies on the green area
    let title = Style::new(18.0).color(Color::WHITE);
    page.text(
        "The garden club",
        Point::new(x + mm(4.0), y + mm(3.0)),
        title,
    );

    let mut y = y + mm(22.0);
    let words = "Dear neighbour, thank you for your help this autumn. This is what you took home:";
    y += page.paragraph(words, Point::new(x, y), width, text) + mm(6.0);

    for (item, price) in ITEMS {
        page.text(item, Point::new(x, y), text);
        page.text(price, Point::new(right, y), text.align(Horizontal::Right));
        y += mm(7.0);
        // fixed-colour: it lies on white paper
        let line = Line::new(0.5, Color::from_rgb8(120, 120, 120));
        page.line(
            Point::new(x, y - mm(1.0)),
            Point::new(right, y - mm(1.0)),
            line,
        );
    }

    let number = format!("{} / {}", sheet.page, sheet.count);
    let below = Point::new(sheet.size.width / 2.0, sheet.size.height - mm(12.0));
    page.text(&number, below, Style::new(9.0).align(Horizontal::Center));
}

struct App {
    seen: Preview,
    says: String,
    /// The files that are to go when the program ends.
    files: Vec<PathBuf>,
    /// A test puts something else here, so no viewer opens.
    open: fn(&Path) -> io::Result<()>,
}

#[derive(Debug, Clone)]
enum Message {
    Seen(Event),
    Print,
    Printed(Result<Saved, Error>),
}

impl App {
    fn new() -> Self {
        Self {
            seen: Preview::new(Setup::new(Paper::A5), 1),
            says: String::new(),
            files: Vec::new(),
            open: pdf::open,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let below = row![
            input::button("Print", Some(Message::Print)),
            iced::widget::text(&self.says),
        ];
        column![
            container(preview("Bill", &self.seen, Message::Seen).draw(bill)).height(420),
            below.spacing(12).align_y(iced::Center),
        ]
        .spacing(12)
        .into()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Seen(event) => self.seen.update(event),
            Message::Print => {
                self.says = "The PDF is being written.".to_owned();
                return Document::new("Bill", self.seen.setup(), self.seen.count(), bill)
                    .language("en")
                    .print(self.open)
                    .map(Message::Printed);
            }
            Message::Printed(Ok(saved)) => {
                self.says = "Print it in your viewer.".to_owned();
                self.files.push(saved.path);
            }
            Message::Printed(Err(Error::Open { path, .. })) => {
                self.says = format!("No program opens it: {}", path.display());
                self.files.push(path);
            }
            Message::Printed(Err(_)) => {
                self.says = "The PDF could not be written.".to_owned();
            }
        }
        Task::none()
    }
}

impl Drop for App {
    fn drop(&mut self) {
        for file in &self.files {
            let _ = std::fs::remove_file(file);
        }
    }
}
```

**Nothing here talks to a printer.** No printer, tray or number of copies is chosen by your program. The viewer asks for all that when somebody prints there.

## What is on a page

One function says what is on a page, and both `.draw(…)` of the [print preview](Print-preview.md) and `Document::new(title, &setup, count, …)` take it. All places are in points of the paper, 72 to the inch, from the upper left corner on. `mm(10.0)` makes points of millimetres. `sheet.page` and `sheet.count` are there for the number of the page.

The preview draws the pages in sight. The document draws them only when the file is made, and with `.print(…)` that is in a thread of its own. So its function takes along what it needs, with `move`: a copy, or an `Arc` of your data.

The preview calls the function for each page in sight whenever the window is drawn, so a change shows at once. On our machine it took 0.2 ms to break a page of 60 lines with `page.paragraph(…)`, and up to 3.6 ms when all of them are aligned to the middle or the right, because their width is measured each time. Break long texts once and keep the lines. Read no files there.

| Call | What it puts on the page |
| --- | --- |
| `page.text(text, at, style)` | A text whose lines end only where it says so |
| `page.paragraph(text, at, width, style)` | A text that is broken into lines no wider than `width` |
| `page.lines(lines, at, style)` | Lines that are broken already, such as a part of those of `style.lines(…)` |
| `page.line(from, to, Line::new(width, color))` | A straight line |
| `page.area(place, radius, color)` | A filled area, with round corners when `radius` is more than 0 |
| `page.outline(place, radius, line)` | A line round an area |
| `page.picture(handle, place)` | A picture, with the feature `image`. The program chooses the kinds of files with the features of iced |
| `page.clip(place, \|page\| …)` | Cuts off what goes beyond this place |

The first three return how high the text is. Texts lie above pictures, and pictures above areas and lines, in the preview and in the file.

| Part of a `Style` | What it does |
| --- | --- |
| `Style::new(11.0)` | Black letters of 11 points in the usual font |
| `.font(font)`, `.color(color)` | Another font or colour. Where no font is italic, an oblique one is taken. Where none is slanted or narrow at all, the letters are upright and of the usual width |
| `.line_height(16.0)` | How high a line is, in points. Without it, 1.2 times the size |
| `.align(Horizontal::Right)` | The text ends at its place, or has its middle there |
| `style.lines(text, width)` | The lines of a text. Count them for the number of pages, keep them, and hand each page its part |
| `style.height()`, `style.width(line)` | How high and how wide a line is |
| `style.fitted(line, width)` | One line, with an ellipsis where it has too little room |

Lines are broken once, by the text engine of iced, and the file has each letter where that engine put it. So the preview and the PDF have the same words on each line at every zoom.

## The file

| Call | What it does |
| --- | --- |
| `Document::new(title, &setup, count, draw)` | The pages, all of them or those that `setup.pages` asks for. Nothing is drawn yet |
| `.language("en")` | The language, for whoever has it read aloud |
| `.print(pdf::open)` | Draws the pages, writes the file to the temporary folder and opens it, all in a thread of its own. It begins at once and gives a `Task` with the result |
| `.save(path)` | Writes it to a place that somebody chose. What is there is replaced only when the new file is whole, and the new one has its rights. A link stays, and the file it leads to is replaced |
| `.save_temporarily()` | Writes it to the temporary folder and opens nothing |
| `.pdf()` | The bytes, as a `Pdf` |

`save`, `save_temporarily` and `pdf` draw the pages and wait until they are done. Call them in a thread of their own when there are many pages.

On Windows a file that is replaced has the rights that its folder gives. Those that were set for it alone are lost. On Linux and a Mac rights for single persons (an access control list) are lost, too, and what stood for them may then hold for the group of the file.

A photo in JPEG goes into the file as it is packed, so the file stays small. One that a camera wants to have turned and one in the four colours of a printer are unpacked, and are many times as large. So are all other pictures. A photo with a colour profile keeps it in the file, and the preview knows none, so its colours may differ a little.

The texts can be searched and copied. Each font is in the file, cut down to the letters that are used. Look whether the licence of your font allows that.

`missing` of `Saved` and `Pdf` has the letters that no font of the machine has. Mostly an empty box stands in their place, as in the preview. Coloured emoji are often pictures: they need the feature `image`, and count as missing without it.

## The temporary folder

Nobody can foresee the name of the file, it says nothing about the document, and nothing that is there already is overwritten. On Linux and a Mac only the same user can read it.

**Your program deletes the file**, because nobody else knows when. A viewer may read it again later, so do it when your program ends, as above. If it does not, the file stays until the system or somebody tidies the folder up. On Windows that may be never.

## What can go wrong

An `Error` says what happened, and your program says it in its own words.

| Error | When |
| --- | --- |
| `Error::Empty` | No page was asked for |
| `Error::Picture(…)` | A picture cannot be read |
| `Error::Pdf(…)` | The pages cannot be made into a PDF, or your function panics |
| `Error::Write(…)` | No right to write, or the disk is full. No half file is left |
| `Error::Open { path, … }` | The file is there, but no program opens it |

A viewer that breaks later is not noticed. On Linux the way goes through `xdg-open` or one of its like. The name of the file goes there as a value of its own, so it can never become a command. Linux within Windows (WSL) goes through PowerShell, which reads the name from a variable.

In a test hand something else to `.print(…)`, such as `|_| Ok(())`, and no viewer opens.

## What was not checked

The files were compared with the preview on Linux, with one PDF renderer. No real viewer and no printer was tried, and neither Windows nor a Mac. On Windows the call for the viewer is made without COM, which Microsoft advises for some viewers, and the thread waits a second after it for those of an old kind. A viewer that runs closed off from the system, as from Flatpak or Snap, may not see the temporary folder. The software renderer of iced does not cut texts and areas with `page.clip(…)` in the preview, the file does. It also moves a picture a little, by less than one of its own dots, and it blurs a picture of few dots that is shown large. In the file the dots stay sharp. A line that is written from the right looks right, but Latin words within it may come out letter by letter in the wrong order when they are copied. A disk that is really full and a font with coloured emoji were not tried.
