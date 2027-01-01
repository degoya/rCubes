# Number field

A number field is a [text field](Text-field.md) for a number, with buttons for one step up and one step down.

| Light | Dark |
| --- | --- |
| ![A field with 1,250.5, two arrows inside at the right, GB behind it, and a button to save](pictures/number-field-light.png) | ![The same in dark colours](pictures/number-field-dark.png) |

```rust
use iced::widget::column;
use rcubes::Element;
use rcubes::input::{self, NumberError, Numbers, Separators};
use rcubes::theme::space;

struct Limit {
    /// What stands in the field, also half typed.
    size: String,
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Size(String),
    Save(f64),
}

fn sizes() -> Numbers<'static> {
    Numbers::new(Separators::ENGLISH)
        .between(1.0..=2000.0)
        .step(0.5)
        .units(&["GB"])
}

fn view(limit: &Limit) -> Element<'_, Message> {
    let size = sizes().read(&limit.size);
    let wrong = match size {
        // While somebody types, half a number is no mistake.
        Ok(_) | Err(NumberError::Unfinished) => None,
        Err(NumberError::Unreadable) => Some("Please a number such as 12.5."),
        Err(NumberError::TooSmall) => Some("At least 1 GB."),
        Err(NumberError::TooLarge) => Some("At most 2,000 GB."),
    };
    column![
        input::number("Largest size", &limit.size, sizes())
            .error(wrong)
            .width(200)
            .on_input(Message::Size),
        input::button("Save", size.ok().map(Message::Save)),
    ]
    .spacing(space::MEDIUM)
    .into()
}
```

The program keeps the text and not the number, so what is half typed stays as it is. `Numbers` makes the number of it or says what is wrong. The words for that are yours:

| Light | Dark |
| --- | --- |
| ![2,500 with a red edge and the words: At most 2,000 GB. The arrow up and the button to save are disabled.](pictures/number-field-error-light.png) | ![The same in dark colours](pictures/number-field-error-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `number(label, text, numbers)` | A `Field`. It takes everything that a [text field](Text-field.md) takes, such as `.on_input(message)` and `.help(words)`. |
| `Numbers::new(separators)` | Every number, in steps of 1 |
| `.between(limits)` | The lowest and the highest one: `1.0..=2000.0` |
| `.step(size)` | How far one step goes |
| `Numbers::units(names)` | The units that somebody may write behind the number. The first one stands behind the field. |
| `.read(text)` | The number, or a `NumberError` |
| `.write(number)` | The text for a number, to fill the field. It has no signs between thousands. |

`Separators` say how a language writes numbers: `Separators::ENGLISH` (1,234.5), `Separators::GERMAN` and `Separators::SPANISH` (1.234,5), `Separators::FRENCH` (1 234,5), `Separators::SWISS` (1'234.5). For others fill in `point` and `group`. A space between thousands is read in each of them, and for an apostrophe both the straight and the curly one.

| `NumberError` | When |
| --- | --- |
| `Unfinished` | Empty, or only a sign, a point or a unit |
| `Unreadable` | No number in this language, or an unknown unit |
| `TooSmall`, `TooLarge` | Outside of the limits |

## Keyboard

| Key | What happens |
| --- | --- |
| Up, Down | one step, always within the limits; from outside to the limit |
| Tab, Shift+Tab | go to the next and the previous control; the two buttons are passed over |
| all others | as in a [text field](Text-field.md) |

## Take care

- The field does not tell the program that somebody has left it. So the text stays as it was typed, and a number outside of the limits is not put right by itself. Save only what `.read(text)` gives, as the button in the example does.
- A button for a step goes one step for each click. It does not go on while it is held, but a held arrow key does. The wheel does nothing.
- A step writes the number anew: "1,250 GB" becomes "1250.5". In an empty field it gives 0, or the limit next to it.
- An empty field is `Unfinished`, too. The program decides whether it may stay empty.
- Units are not converted, and nobody says which one was typed. List only names of the same unit, such as "Go" and "GB".
- `.step(size)` does not forbid what lies between: with steps of 1 somebody can still type 1.5. Check that yourself where only whole numbers make sense.
