# Card, frame, line

What belongs together, and what does not: a card, a frame round a group of fields, and a line between parts.

| Light | Dark |
| --- | --- |
| ![A card with the title "Customer" and a button "Edit" at its right. In it are two frames, "Address" with two fields and "News" with a checkbox. Below them are "Reset" and "Save", in light colours](pictures/card-light.png) | ![The same card in dark colours](pictures/card-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/card-high-contrast.png) | ![The same in light high contrast](pictures/card-high-contrast-light.png) |

```rust
use iced::widget::{column, row};
use rcubes::Element;
use rcubes::input;
use rcubes::layout::{Buttons, Divider, card, fields};
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Name(String),
    Town(String),
    Mails(bool),
    Edit,
    Save,
    Reset,
}

#[derive(Default)]
struct App {
    name: String,
    town: String,
    mails: bool,
}

fn view(app: &App) -> Element<'_, Message> {
    let address = column![
        input::field("Name", &app.name).on_input(Message::Name),
        input::field("Town", &app.town).on_input(Message::Town),
    ];
    let mails = input::checkbox("By mail", app.mails, Some(Message::Mails(!app.mails)));
    let content = column![
        fields("Address", address.spacing(space::SMALL)),
        fields("News", mails),
    ];
    let buttons = Buttons::new()
        .accept("Save", Some(Message::Save))
        .other("Reset", Some(Message::Reset));
    card(content.spacing(space::MEDIUM))
        .title("Customer")
        .head(input::button("Edit", Some(Message::Edit)))
        .actions(buttons)
        .into()
}
```

A line can have a word, in its middle or at its beginning, and it can stand upright:

| Light | Dark |
| --- | --- |
| ![Lines between buttons: one with the word "or" in its middle, one without a word, an upright one and one that begins with "Last week", in light colours](pictures/divider-light.png) | ![The same in dark colours](pictures/divider-dark.png) |

```rust
fn lines<'a>() -> Element<'a, Message> {
    let open = |words| input::button(words, Some(Message::Edit));
    column![
        open("Open a folder"),
        Divider::new().words("or"),
        open("Begin with an empty one"),
        Divider::new(),
        row![open("Help"), Divider::upright(), open("News")]
            .spacing(space::SMALL)
            .height(28),
        Divider::new().words("Last week").at_start(),
        open("Letters"),
    ]
    .spacing(space::MEDIUM)
    .into()
}
```

## Settings

| Call | What it does |
| --- | --- |
| `card(content)` | Something on a ground of its own |
| `fields(name, content)` | The same as a frame round fields that belong together, with their name |
| `.title(title)` | Its name, above the content |
| `.icon(icon)`, `.sign(content)` | An icon or something else before the title that only shows |
| `.folds(open, message)` | The title opens and closes it, see [Settings in cards](Settings-in-cards.md). Your program keeps whether it is open. |
| `.head(content)` | What stands at the right of the title: a button, a switch, a number |
| `.actions(content)` | What can be done with it, below the content, mostly a [row of buttons](Row-of-buttons.md) |
| `.scrolls()` | The content scrolls where the card has too little height. The title and the actions stay. |
| `.width(length)`, `.height(length)` | Without them it is as wide as its room and as high as what is in it |
| `.look(look::Card)` | Your own style and distances, see [Look of your program](Look-of-your-program.md). Its `.edge(thick, colour)` is an edge along the top. |

| `Divider` | What it does |
| --- | --- |
| `Divider::new()` | A line from one side to the other |
| `Divider::upright()` | A line from the top to the bottom |
| `.words(words)` | A word in the middle of it |
| `.at_start()` | The word stands at the beginning and names what follows |
| `.look(look::Divider)` | Your own colour, width and distances |

## Keyboard

Only the title of a card that folds takes keys: Enter and Space open and close it. Tab goes through the head, the content and the actions, in this order.

## Take care

- A card is a part of the page. For what lies above it and wants an answer there is the [Dialog](Dialog.md).
- An upright line is as high as what it stands in. Give the row a height, or the line has none.
- A title has at most three lines, the rest is cut. A word in a line goes on in the next one.
- `.scrolls()` needs a height from the card or from what is around it. Do not put a [List](List.md) into such a card, it scrolls by itself.
