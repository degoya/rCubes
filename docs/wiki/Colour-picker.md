# Colour picker

A colour picker takes any colour, with the mouse, with the keyboard or as text.

| Light | Dark |
| --- | --- |
| ![An area for saturation and brightness, a line with all hues, a field with #1f5fbf, and two rows of colours, one of them with a tick](pictures/colour-picker-light.png) | ![The same in dark colours](pictures/colour-picker-dark.png) |

```rust
use iced::widget::{container, scrollable};
use rcubes::Element;
use rcubes::float::Popover;
use rcubes::input::{self, ColorPicker, ColorWords, PickedColor};
use rcubes::theme::{Rgb, space};

struct Pen {
    color: PickedColor,
    used: Vec<Rgb>,
    open: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Pick(PickedColor),
    Open,
    Close,
}

fn picker(pen: &Pen) -> ColorPicker<'_, Message> {
    let words = ColorWords {
        shade: "Saturation and brightness".to_owned(),
        hue: "Hue".to_owned(),
        hex: "Hex value".into(),
        wrong: "Please a colour such as #1db954.".to_owned(),
    };
    let ours = [
        (Rgb([179, 38, 30]), "Red"),
        (Rgb([27, 112, 56]), "Green"),
        (Rgb([31, 95, 191]), "Blue"),
    ];
    let used = pen.used.iter().map(|color| (*color, color.to_string()));
    input::color_picker(words, &pen.color)
        .swatches("Suggestions", ours)
        .swatches("Used last", used)
        .on_change(Message::Pick)
}
```

Often it stands behind a `color_button`, which shows the colour, in a [popover](Popover.md):

| Light | Dark |
| --- | --- |
| ![A button with the colour and its value, below it the open picker with the focus on the area](pictures/colour-picker-open-light.png) | ![The same in dark colours](pictures/colour-picker-open-dark.png) |

```rust
fn behind_a_button(pen: &Pen) -> Element<'_, Message> {
    let (name, color) = ("Colour of the pen", pen.color.rgb());
    let button = input::color_button(name, color, color.to_string(), Some(Message::Open));
    let panel = pen.open.then(|| {
        // Room for the ring round the focus.
        scrollable(container(picker(pen)).padding(space::TINY)).into()
    });
    Popover::new(button, name, panel, Message::Close).into()
}

fn update(pen: &mut Pen, message: Message) {
    match message {
        Message::Pick(color) => pen.color = color,
        Message::Open => pen.open = true,
        Message::Close => {
            pen.open = false;
            input::remember_color(&mut pen.used, pen.color.rgb());
        }
    }
}
```

## Settings

| Call | What it does |
| --- | --- |
| `color_picker(words, picked)` | A `ColorPicker` as wide as eight swatches |
| `ColorWords` | Its words in the language of the program: `shade` and `hue` are names that nobody sees, `hex` is the label of the field, `wrong` stands below it when the text is no colour. |
| `.on_change(message)` | What is sent with each change, also in the middle of a drag, and with each letter. Without it the picker is disabled. |
| `.on_end(message)` | What is sent once after the colour has changed: when the hand lets go, after a swatch or Enter, or half a second after the last key. Good for one step to undo. |
| `.swatches(title, colours)` | Colours to choose from, each with its name. Call it again for another group. An empty group does not show. |
| `.density(Density)` | How high the field and the line are, see [Distances and density](Distances-and-density.md) |
| `.width(Length)` | Another width |
| `color_button(label, colour, words, message)` | A [button](Buttons.md) that shows a colour. Nobody sees the label, so write it beside the button, too. |
| `remember_color(used, colour)` | Puts a colour to the front of those used last. At most eight stay. |

The program keeps a `PickedColor` and gives it in again. It is more than the colour: it knows the hue of a grey, and a text that is half typed.

| Call | What it does |
| --- | --- |
| `PickedColor::from(Rgb)` | Begins with a colour |
| `.rgb()` | The colour, to use and to save |
| `.set(Rgb)` | Takes another colour, for example to undo |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go through the area, the line, the field and each swatch |
| in the area: Left and Right, Home and End | the saturation |
| in the area: Up and Down, Page up and Page down | the brightness |
| on the line: arrows, Page up and Page down, Home and End | the hue |
| Shift with an arrow | half a step, also a slower drag |
| in the field: Enter | says that the text is done |
| on a swatch: Space, Enter | take it |

## Take care

- There is no opacity, and no pipette that takes a colour from the screen.
- The field reads three or six digits, with or without `#`, and no names such as "blue". Half a colour is called wrong only after Enter. Until it is a whole one, the colour from before stays.
- `.on_end(message)` does not come when the picker leaves the view before. A program that closes a popover round it does the same then.
- Call `remember_color(used, colour)` when the picker closes. Earlier, the swatches would change their places under the hand.
- The picker is higher than a small window, so put it into a `scrollable` in a popover.
