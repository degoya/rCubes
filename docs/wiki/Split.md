# Split

Two parts beside or above each other, with a border that can be moved.

| Light | Dark |
| --- | --- |
| ![A list at the left and a letter at the right with a thin line between them, in light colours](pictures/split-light.png) | ![The same in dark colours](pictures/split-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/split-high-contrast.png) | ![The same in light high contrast](pictures/split-high-contrast-light.png) |

```rust
use iced::Fill;
use iced::widget::{container, text};
use rcubes::Element;
use rcubes::split::{At, Split};

/// The list is 200 wide, and the letter has the rest.
const USUAL: At = At::First(200.0);

#[derive(Debug, Clone)]
enum Message {
    Border(At),
    Store,
}

struct Window {
    border: At,
    /// What would be in the settings of the program.
    stored: At,
}

impl Window {
    fn view(&self) -> Element<'_, Message> {
        let list = container(text("The letters")).center(Fill);
        let letter = container(text("The chosen one")).center(Fill);
        Split::new(
            "Border between letters and text",
            list,
            letter,
            self.border,
            Message::Border,
        )
        .least(120.0, 160.0)
        .usual(USUAL)
        .on_end(Message::Store)
        .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Border(at) => self.border = at,
            Message::Store => self.stored = self.border,
        }
    }
}
```

Your program keeps where the border is, as an `At`:

| Value | What it means |
| --- | --- |
| `At::Share(0.4)` | The first part has 40 percent of the room. Both grow with the window. |
| `At::First(200.0)` | The first part is 200 wide, the second one has the rest |
| `At::Second(200.0)` | The second part is 200 wide, the first one has the rest |

With the keyboard, a ring lies in the gap:

| Light | Dark |
| --- | --- |
| ![The border has the ring of the keyboard, in light colours](pictures/split-keyboard-light.png) | ![The same in dark colours](pictures/split-keyboard-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `Split::new(label, first, second, at, on_change)` | The label says what the border is between. Nobody sees it. `on_change` gets each new place, in the same kind as `at`. |
| `.stacked()` | The first part above the second one |
| `.least(first, second)` | How small the parts may become. Without this they can go to nothing. |
| `.most(first, second)` | How large they may become |
| `.shares(0.1..=0.9)` | The least and the most that the first part may have as a share of the room. Where `least` and `most` say something else, they win. |
| `.before(block, size)` | Stands between the first part and the border and is always so wide, or so high when the parts are stacked: an upright bar of buttons, for example. It moves with the border and does not count for the share. |
| `.behind(block, size)` | The same between the border and the second part |
| `.usual(at)` | Where a double click and Delete bring the border |
| `.on_end(message)` | Comes once when a move is over. Store the place then, and not with each step. |
| `.id(id)` | Lets an operation find the border |
| `.look(look::Split)` | Your own line and gap, see [Look of your program](Look-of-your-program.md) |

## Keyboard

The border is a stop between the two parts.

| Key | What happens |
| --- | --- |
| Left, Right, or Up, Down when the parts are stacked | move the border by 8, or by one percent of the room |
| The same with Shift | move it by 1, or by a tenth of a percent |
| Page up, Page down | move it ten times as far as an arrow |
| Home, End | go as far as possible |
| Delete | brings the border back to its usual place |
| Escape | ends a drag as if it had not been |

## Take care

- A split takes all the room there is. Give it a height in a page that scrolls.
- When the window becomes too small, the parts give way, and your program is not told. Neither is it when somebody tries to move the border and it cannot go anywhere. With more room they are as before.
- Where there is no room for both least sizes, the parts share it as those sizes do.
- What stands before or behind the border gives way last: first the two parts go to nothing.
- A finger takes the border also a little beside the gap, but not on what stands before or behind it.
- For a column that can be switched off or gives way, take a [Dock](Dock.md).
- For three parts, put a split into another one. The least size of the part that holds the inner one has to have room for both parts in it and for the gap, which is 8 wide.
