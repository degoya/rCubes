# Dock

Columns at the left and at the right of the main part of a window. They can be switched on and off, and give way when the window is narrow.

| Light | Dark |
| --- | --- |
| ![Places at the left, files in the middle and a preview at the right, in light colours](pictures/dock-light.png) | ![The same in dark colours](pictures/dock-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/dock-high-contrast.png) | ![The same in light high contrast](pictures/dock-high-contrast-light.png) |

```rust
use iced::widget::{column, text};
use rcubes::Element;
use rcubes::dock::{Column, Dock, Event};
use rcubes::input;
use rcubes::theme::space;

#[derive(Debug, Clone)]
enum Message {
    Dock(Event),
    Places(bool),
    Width(f32),
    Store,
    Larger,
}

struct Window {
    /// What the user wants. It stays when there is no room.
    places: bool,
    preview: bool,
    width: f32,
    /// What would be in the settings of the program.
    stored: f32,
    /// Whether there is a preview to load.
    loads: bool,
}

impl Window {
    fn view(&self) -> Element<'_, Message> {
        let shown = input::switch("Places", self.places, Some(Message::Places(!self.places)));
        let files = column![shown, "The files"].spacing(space::MEDIUM);
        let places = self.places.then(|| {
            Column::new("Places", text("Home"), self.width)
                .movable("Places and files", 80.0..=200.0, Message::Width)
                .usual(120.0)
                .on_end(Message::Store)
        });
        let preview = self.preview.then(|| {
            let larger = input::button("Larger", Some(Message::Larger));
            let content = column!["A picture", larger].spacing(space::SMALL);
            Column::new("Preview", content, 160.0)
        });
        // The files keep at least 180.
        Dock::new(files, 180.0)
            .left(places)
            .right(preview)
            .on_event(Message::Dock)
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Dock(Event::Shown { right, .. }) => self.loads = right,
            Message::Places(places) => self.places = places,
            Message::Width(width) => self.width = width,
            Message::Store => self.stored = self.width,
            Message::Dock(_) | Message::Larger => {}
        }
    }
}
```

Your program keeps which columns the user wants. It gives in a `Column` for each of them, and `None` for one that is switched off. So a switch, a menu entry and a command all do the same: they change this wish. The dock never does.

## In a narrow window

The main part comes first and keeps its least width. When there is no room for both columns, the right one gives way, and when that is not enough, the left one too. With more room they are back.

| Light | Dark |
| --- | --- |
| ![The same window, but narrower: the preview is gone, in light colours](pictures/dock-narrow-light.png) | ![The same in dark colours](pictures/dock-narrow-dark.png) |

A column that has no room is really gone: it hears of nothing and nobody can reach it. `Event::Shown` tells which columns stand. Load what a column shows only while it does.

The main part does not notice any of this. It keeps its focus and stays where it is scrolled to.

## Settings

| Call | What it does |
| --- | --- |
| `Dock::new(main, least)` | The main part, and how narrow the columns may make it |
| `.left(column)`, `.right(column)` | A `Column`, or `None` while the user does not want it |
| `.gives_way(Side)` | Which column goes first, `Side::Left` or `Side::Right`. Without this it is the right one. |
| `.on_event(message)` | What is told, see below |
| `.look(look::Dock)` | Your own card, gap and padding, and how close the content comes to the edge, see [Look of your program](Look-of-your-program.md) |

| Call | What it does |
| --- | --- |
| `Column::new(label, content, width)` | The label says what the column holds. Nobody sees it. The column has this width or is not there. |
| `.movable(label, range, on_width)` | Its border can be moved within this range, as in a [Split](Split.md). In a narrow window the column then becomes narrow first and goes only after that. |
| `.usual(width)` | What a double click on the border and Delete bring back |
| `.on_end(message)` | Comes once when a move is over, also when the column goes before that. Store the width then, and not with each step. |
| `.active(bool)` | Draws the column as the one with the keyboard, for a program that leads the keys in there by itself |

| `Event` | When it comes |
| --- | --- |
| `Event::Shown` | Other columns stand than before, because of your program or of the width of the window |
| `Event::Focus` | The keyboard went into a column, or with `None` out of it. A popover or a question that was opened while the column had the keyboard still counts as in there. |

## Keyboard

| Light | Dark |
| --- | --- |
| ![The button in the preview has a ring, and its column an edge in the accent and a shadow, in light colours](pictures/dock-keyboard-light.png) | ![The same in dark colours](pictures/dock-keyboard-dark.png) |

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go through the left column, the main part and the right column |
| Escape | leads out of a column, back to where the keyboard was in the main part. What is open in the column, such as a menu, is closed first. |

When nothing in the main part takes the focus, such as a text or a list that your program leads by itself, Escape and Tab past the last stop take the focus away. The keys are then those of your program. With two columns Tab goes from one to the other, and only Escape leads to the main part. A program that leads the keys of its main part itself must use Tab before the window sees it.

The border of a column that can be moved is a stop beside its column and takes the keys of a [Split](Split.md).

When a column goes that has the keyboard, that is back in the main part, which does not scroll for it. While the column stands, the keyboard stays in it: when the control that has it goes or gets another name, the one at its place takes over. One that gives the keyboard up by itself, such as an eager combo box after a choice, does not get it back; then it is in the main part.

## Take care

- A dock takes all the room there is. Give it a height in a page that scrolls.
- A column that comes back begins anew: what it is scrolled to and what is half done in it are lost. Keep in your program what has to stay.
- Your program is not told when a column becomes narrow for want of room. Its stored width stays.
- When Escape closes a field in a column, such as a search, the keyboard goes to the main part. To keep it in the column, give the focus to something there in the same step.
- The messages of a dock are `'static`, as those of every program of iced: it keeps the one of `on_end` after its column is gone.
- A dock may lie in the main part of another dock, but not in a column.
- Only what is a stop can be reached with the keyboard. A column with nothing but text has none.
- A column cuts off what does not fit into it.
