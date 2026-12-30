# Font

A choice of fonts with a search. Each is written in itself in the list. A field for the size and a sample belong to it, if you want them.

| Light | Dark |
| --- | --- |
| ![A choice of fonts with its list open, one of the names is slanted](pictures/font-light.png) | ![The same in dark colours](pictures/font-dark.png) |
| ![The choice shows Gill Sans (not installed), beside it the size 24, below it a sample](pictures/font-missing-light.png) | ![The same in dark colours](pictures/font-missing-dark.png) |

```rust
use iced::advanced::graphics::text::font_system;
use iced::font::Font;
use rcubes::Element;
use rcubes::input::{self, Numbers, Separators};
use rcubes::pick::{self, Face};

struct Letter {
    /// Read once, when the program starts.
    fonts: Vec<Face>,
    font: String,
    size: String,
}

#[derive(Debug, Clone)]
enum Message {
    Font(Face),
    Size(String),
}

/// The fonts of the system. This takes a moment, so a program does it in a thread.
fn families() -> Vec<String> {
    let mut system = font_system().write().expect("the fonts");
    let faces = system.raw().db().faces();
    let mut families: Vec<String> = faces
        .filter_map(|face| Some(face.families.first()?.0.clone()))
        // Hidden ones, and those for writing downwards.
        .filter(|name| !name.starts_with(['.', '@']))
        .collect();
    families.sort_by_cached_key(|name| (name.to_lowercase(), name.clone()));
    families.dedup();
    families
}

/// All families, in the order of the list. iced wants names that live as long as the program, so they
/// are read once and never again.
fn faces(families: Vec<String>) -> Vec<Face> {
    let face = |name: String| {
        let name: &'static str = name.leak();
        Face::new(name, Font::with_name(name))
    };
    families.into_iter().map(face).collect()
}

/// The size to draw with: what was typed, held to its range.
fn points(size: &str) -> f64 {
    let typed = Numbers::new(Separators::ENGLISH).read(size);
    typed.map_or(12.0, |points| points.clamp(6.0, 72.0))
}

fn view(letter: &Letter) -> Element<'_, Message> {
    let numbers = Numbers::new(Separators::ENGLISH).between(6.0..=72.0);
    pick::font("Font", &letter.fonts, &letter.font, Message::Font)
        .placeholder("Search for a font")
        .empty("Nothing found")
        .missing("not installed")
        .size(input::number("Size", &letter.size, numbers).on_input(Message::Size))
        .sample("Portez ce vieux whisky", points(&letter.size) as f32)
        .into()
}

fn update(letter: &mut Letter, message: Message) {
    match message {
        Message::Font(face) => letter.font = face.name().to_owned(),
        Message::Size(size) => letter.size = size,
    }
}
```

## The list of fonts

The library reads no fonts. Your program gives the list and its order. iced has the fonts of the system, and `families` above asks for them. It needs the feature `advanced` of iced.

For fonts of equal width alone, keep those with `face.monospaced`. The font of your own program can be the first one, with a name of your choice.

Only the rows in sight are drawn and only their fonts are loaded, so thousands are as quick as ten.

## Settings

| Call | What it does |
| --- | --- |
| `pick::font(label, fonts, chosen, message)` | A `FontPicker`. `chosen` is the name of a font, and the message gets the `Face` that somebody took. |
| `Face::new(name, Font)` | One font, written in itself |
| `.symbols()` on a `Face` | It has signs and no letters, so its name is written in the font of the program |
| `.missing(words)` | What stands behind the name of a chosen font that is not in the list |
| `.placeholder(words)`, `.empty(words)` | What the field says without a font, and the list when nothing was found |
| `.size(Field)` | A field behind the name, best a [number](Number-field.md); in a narrow place below it |
| `.sample(words, size)` | Words in the chosen font below, so large. The room stays the same, and letters above 72 are drawn with 72. |
| `.enabled(bool)`, `.id(Id)`, `.density(Density)`, `.width(Length)` | As with a [choice with a search](Choice-with-search.md) |
| `.beside(Tick)` | A checkbox or a switch behind the name, such as "Only fonts of equal width". Give another list then. |
| `.note(words)` | A line below the name, such as which font is drawn in place of a missing one |
| `.look(look::Combo)` | The choice in the style of your program, without the label. With `look::Select` it is a [select](Select.md) without a search, and its names are in the font of the program. |
| `look::Fonts::from(…)` | A look for all parts, made of a `look::Combo` or a `look::Select`. `.name(width)` sets the width of the name, `.gap(gap)` the distance of the parts, `.note(size, colour)` the note, and `.plain()` draws the sample as a bare text. |

The keys are those of a [choice with a search](Choice-with-search.md).

## Take care

- Save the name, not the place in the list: on another machine other fonts are installed.
- In the field the name always has the font of the program. So it can be read whatever was chosen.
- When a font lacks a letter of its own name, that one comes from another font. Only your program can know that a font has signs in the place of letters: say `.symbols()` then.
