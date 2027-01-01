# Signs

Emojis or symbols to choose from, in groups and with a search. What was used last stands first.

| Light | Dark |
| --- | --- |
| ![An open popover below a button. Under a field for the search stand signs in squares, below the headings Used last, Arrows, Mathematics and Money. One arrow has an edge, and its name stands at the bottom, in light colours](pictures/signs-light.png) | ![The same in dark colours](pictures/signs-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/signs-high-contrast.png) | ![The same in light high contrast](pictures/signs-high-contrast-light.png) |

```rust
use iced::widget::{column, container, text};
use rcubes::Element;
use rcubes::float::Popover;
use rcubes::input;
use rcubes::signs::{Event, Picker, Sign, Signs};
use rcubes::theme::space;

#[derive(Default)]
struct App {
    text: String,
    /// There only while somebody chooses.
    picker: Option<Picker>,
    /// What was used, the last one first. Save it with your settings.
    last: Vec<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Open,
    Close,
    Signs(Event),
}

/// Your signs with their names, in your language.
fn all() -> Vec<(String, Vec<Sign>)> {
    let arrows = vec![
        Sign::new("←", "Arrow to the left").keywords("back west"),
        Sign::new("→", "Arrow to the right").keywords("next east"),
        Sign::new("↑", "Arrow up").keywords("north"),
        Sign::new("↓", "Arrow down").keywords("south"),
    ];
    let maths = vec![
        Sign::new("≈", "About the same").keywords("almost equal"),
        Sign::new("≠", "Not the same").keywords("unequal"),
        Sign::new("≤", "At most").keywords("less equal"),
        Sign::new("≥", "At least").keywords("more equal"),
        Sign::new("±", "More or less").keywords("plus minus"),
        Sign::new("∞", "Without end").keywords("infinite"),
        Sign::new("√", "Root"),
        Sign::new("∑", "Sum"),
    ];
    let money = vec![
        Sign::new("€", "Euro"),
        Sign::new("£", "Pound"),
        Sign::new("¥", "Yen"),
        Sign::new("¢", "Cent"),
    ];
    [("Arrows", arrows), ("Mathematics", maths), ("Money", money)]
        .map(|(name, signs)| (name.to_owned(), signs))
        .into()
}

fn view(app: &App) -> Element<'_, Message> {
    let button = input::button("Insert a sign", Some(Message::Open)).stop();
    let panel = app.picker.as_ref().map(|picker| {
        let signs = Signs::new("Signs", "Clear the search", picker, Message::Signs)
            .placeholder("Search")
            .empty("Nothing found");
        // As wide as it is to be, it takes all there is.
        container(signs).width(280).into()
    });
    let button = button.expanded(app.picker.is_some());
    let button = Popover::new(button, "Insert a sign", panel, Message::Close);
    column![text(&app.text), button].spacing(space::SMALL).into()
}

fn update(app: &mut App, message: Message) {
    match message {
        Message::Open => {
            let picker = Picker::new(all()).recent("Used last", &app.last);
            app.picker = Some(picker);
        }
        Message::Close => app.picker = None,
        Message::Signs(event) => {
            let chosen = app.picker.as_mut().and_then(|picker| picker.update(event));
            if let Some(sign) = chosen {
                app.picker = None;
                app.text.push_str(&sign);
                app.last.retain(|other| *other != sign);
                app.last.insert(0, sign);
                app.last.truncate(16);
            }
        }
    }
}
```

The library has no list of emojis. Your program says which signs there are, what they are called in its language and in which groups they stand. It keeps a `Picker` while somebody chooses and gives it each `Event`. `update` gives the sign that was taken.

Each typed word has to stand in the name or in the keywords of a sign, in any order. Capitals do not matter. While something is typed, only groups in which something was found have a heading, and those used last do not show:

| Light | Dark |
| --- | --- |
| ![The word equal is typed, and four signs of Mathematics are left. The first one has an edge and its name stands below, in light colours](pictures/signs-search-light.png) | ![The same in dark colours](pictures/signs-search-dark.png) |

## Signs that a font does not have

A sign that no font has shows as an empty box or as nothing. Only your program can prevent that:

- iced also looks in the fonts of the system. Whether there is one with emojis, and which emojis it knows, differs from machine to machine. Do not rely on it.
- To be sure, bring a font along: load it with `.font(bytes)` of `iced::application`, and name it with `look::Signs::sign(size, font)`. Look at its licence first.
- iced draws coloured signs that are pictures in the font or simple coloured shapes. A font in the newer format with colour gradients (COLR version 1) or with SVG stays without colours or empty. Look at your font in a window before you decide.
- Only offer signs that your font has. An emoji made of several parts, such as a family, falls into its parts where the font does not have it as a whole.
- The text into which the sign goes needs the same font, or the sign shows here and not there.

## The picker

| Call | What it does |
| --- | --- |
| `Sign::new(sign, name)` | A sign, which may also be several letters, and what it is called |
| `.keywords(words)` | Words that find it and do not show, such as its name in another language |
| `.variants(signs)` | The same sign in other ways, such as the tones of the skin, always in the same order. All of them have the name of the sign. |
| `Picker::new(groups)` | The groups in their order, each a name and its signs. They stay as they are. |
| `.recent(heading, signs)` | These stand first: what `update` gave before. A sign that is in no group is passed over. |
| `.set_recent(heading, signs)` | The same for one that stays in the page. Call it when the person is done, such as with the next search. |
| `.variant(number)`, `.set_variant(number)` | Which of the `variants` shows, counted from 1, and 0 for the sign itself. A sign without so many shows itself. |
| `.typed()`, `.found()`, `.on()`, `.name()` | How it stands: the text, the signs that show, the one with the keyboard and its name |

For the tones of the skin, put a [choice](Toggle-group-segments.md) of your own beside the signs and give its number to `.set_variant(number)`. There is no menu at a single sign. A screen reader, the hint and the line below the signs say the same name for each tone.

When the groups change, make a new `Picker`. Nothing is typed in that. To keep the text, give it `Event::Typed` with the text of the old one.

## Settings

| Call | What it does |
| --- | --- |
| `Signs::new(label, clear, picker, on_event)` | The label is for whoever cannot see it, and `clear` is the name of the cross in the field |
| `.placeholder(words)` | What can be typed |
| `.empty(words)` | Stands there when nothing was found |
| `.density(Density)`, `.id(id)` | The height of the field and the headings, and the name of the field |
| `.look(look::Signs)` | Your own style, squares, size and font of the signs, and the height, see [Look of your program](Look-of-your-program.md) |

## Keyboard

The field keeps the keyboard all the time.

| Key | What happens |
| --- | --- |
| Letters | belong to the field, and the first sign that is found is chosen |
| Left, Right | one sign back or on, also into the next group |
| Up, Down | the sign above or below, also in the next group |
| Page Up, Page Down | go on by what is in sight, and no sign is left out |
| Home, End | the first and the last sign, and in the text when something is typed |
| Enter | takes the sign |
| Escape | empties the field, and then closes the [popover](Popover.md) |

With Shift or Ctrl the arrows belong to the text. So they do when nothing was found.

## Take care

- It is as wide as its room. The part with the signs is 280 high, less in a low window, and the field and the name come on top of that. In a popover say how wide it is, as in the example.
- When it opens, no sign is chosen, so Enter takes nothing before somebody types or takes an arrow.
- It scrolls by itself. Only the signs in sight are laid out. It looks through all signs with each letter.
- A click takes a sign when the button comes up again. A double click takes it twice, as long as the signs stay where they are.
- Those used last stand first, so each change of them moves the signs. Call `.set_recent(…)` only when the person is done: after each sign, the second of two quick clicks would take another one.
- A screen reader hears the name of a sign, so write names and not only the sign.
