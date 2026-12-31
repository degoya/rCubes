# Empty view, count and fold

Three small parts: `empty` for a pane with nothing in it, `badge` for a count, and `collapsible` for a part that folds.

| Light | Dark |
| --- | --- |
| ![The open part "Folders" with the counts 3 and 99+, below it a pane that says "No letter is chosen." and has a button, in light colours](pictures/empty-view-count-and-fold-light.png) | ![The same in dark colours](pictures/empty-view-count-and-fold-dark.png) |

```rust
use iced::Center;
use iced::widget::{column, row};
use rcubes::Element;
use rcubes::focus::Marked;
use rcubes::notice::{badge, collapsible, empty};
use rcubes::theme::{Density, space};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Fold,
    Write,
}

fn view(open: &bool) -> Element<'_, Message> {
    let folder = |name, unread| {
        row![name, badge(unread, 99, "unread")]
            .spacing(space::SMALL)
            .align_y(Center)
    };
    // The content is given only while it is open.
    let folders = open.then(|| {
        column![folder("Inbox", 3), folder("Lists", 1240), folder("Sent", 0)]
            .spacing(space::TINY)
            .into()
    });
    let write = (Marked::parse("&Write a letter"), Message::Write);
    column![
        collapsible("Folders", folders, Density::Normal, Message::Fold),
        empty("No letter is chosen.", Some(write), Density::Normal),
    ]
    .into()
}
```

Folded:

| Light | Dark |
| --- | --- |
| ![Only the header "Folders" and the empty pane, in light colours](pictures/empty-view-count-and-fold-closed-light.png) | ![Only the header "Folders" and the empty pane, in dark colours](pictures/empty-view-count-and-fold-closed-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `empty(words, button, density)` | One sentence in the middle of the pane. `button` is `None` or its words and its message. |
| `badge(count, limit, label)` | The number on the accent colour. Above `limit` it shows the limit and a plus, and 0 shows nothing. |
| `collapsible(words, content, density, message)` | A header and what belongs to it. It is open when `content` is `Some`. The program keeps whether it is open. |

The `density` is the height of the button and of the header, see [Distances and density](Distances-and-density.md).

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the header of a `collapsible` and to the button of an `empty` pane; a `badge` takes no focus |
| Space, Enter | open and close the part, or press the button |
| Alt and a letter, on a Mac Ctrl+Option | press the button, when its words mark a letter: `Marked::parse("&Write a letter")` |

## Take care

- The header of a `collapsible` cannot have a letter, only Tab leads there.
- Its words stay on one line. What does not fit ends in "…".
- While the content is on its way, or when it could not be loaded, a pane shows something else: [Loading, empty, error](Loading-empty-error.md).
- An `empty` pane fills its room. Inside of a `scrollable` put it into a `container` with a height.
- In a pane that is too low for the words and the button, it scrolls.
- The label of a `badge` says what is counted, but nobody sees it. So a word or an icon beside the number has to say it too.
- Above its limit nobody sees the exact number of a `badge`. A [tooltip](Tooltip.md) can tell it.
