# Person

A round picture of a person. Without one, the first letters of the name stand on a colour that belongs to it.

| Light | Dark |
| --- | --- |
| ![Four names. Beside them two letters, a round sunset, two Cyrillic letters and the sign of a person](pictures/person-light.png) | ![The same in dark colours](pictures/person-dark.png) |

```toml
rcubes = { version = "0.13", features = ["image"] }
```

```rust
use iced::Center;
use iced::widget::{column, row, text};
use rcubes::Element;
use rcubes::image::Handle;
use rcubes::person::{person, photo};
use rcubes::theme::space;

struct Contact {
    name: &'static str,
    /// Made once, when the picture was read.
    picture: Option<Handle>,
}

fn view(contacts: &[Contact]) -> Element<'_, Message> {
    let rows = contacts.iter().map(|contact| {
        // The name stands beside it, so a screen reader need not say it twice.
        let face = person(contact.name).size(40.0).beside_name();
        row![face.picture(contact.picture.clone()), text(contact.name)]
            .spacing(space::MEDIUM)
            .align_y(Center)
            .into()
    });
    column(rows).spacing(space::SMALL).into()
}

/// The dots of a file that the program has read, each red, green, blue and how opaque it is.
fn read(width: u32, height: u32, dots: &[u8]) -> Option<Handle> {
    // Twice as large as it is shown, for windows at 200 percent.
    photo(width, height, dots, 80)
}
```

Without the feature `image` there are the letters only, and no `.picture(handle)`.

## Letters and colours

The letters are the first ones of the first and of the last word: "Mia van Example" is ME. One word gives one letter, and so does a name in a script without capital letters, such as Chinese or Arabic. Emoji and what stands in brackets behind the first word are passed over: "Mia (Mimi) Example" is ME, too. A name without any letter has the sign of a person.

The same characters have the same colour in every run, on every system and in every version. There are ten, so two people may have the same one. The letters have a contrast of at least 7:1 in every look.

| Light | Dark |
| --- | --- |
| ![Twelve circles with letters in many colours, below them four sizes](pictures/person-colours-light.png) | ![The same in dark colours](pictures/person-colours-dark.png) |
| ![The same in light colours with high contrast](pictures/person-colours-high-contrast-light.png) | ![The same in dark colours with high contrast](pictures/person-colours-high-contrast.png) |

## Settings

| Call | What it does |
| --- | --- |
| `person(name)` | A `Person`: a circle with letters |
| `.size(points)` | How wide and high it is, 32 without a call. The letters grow with it |
| `.tint(Rgb)` | Another colour, such as that of a group. It is made darker or lighter until the letters can be read |
| `.beside_name()` | The name stands beside it. Without this a screen reader says it twice |
| `.picture(handle)` | The picture, or `None`. It makes a `Pictured` of it and is the last call. The letters stand there until the picture is loaded, and when it cannot be read |
| `photo(width, height, dots, side)` | A round picture of the dots that a program has read: its middle, made smaller |
| `initials(name)`, `color(name)` | The letters and the colour alone, for a drawing of your own |

## Take care

- Give it the bare name, without titles and additions. "Dr. Mia Example" is DE, and has another colour than "Mia Example".
- A program with names from several sources brings them into one form first. An é can be one character or two, which look the same and give two colours, and capital letters count, too.
- Make a round picture of a large one in a task in the background, where the file was read. 24 million dots took almost four seconds in a build that is not optimised.
- Take `photo` for pictures. Another handle is round only where a graphics card draws the window. The software renderer of iced shows it as a square.
- Make the handle once and keep it. One that is new in every view is loaded every time.
- The library reads no files. The program reads the picture and hands over its dots.
- It is nothing to press. For a button, put it into a `Stop`, see [Keyboard and focus](Keyboard-and-focus.md).
