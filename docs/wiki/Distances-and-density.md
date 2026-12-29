# Distances and density

Shared measures keep a window calm. The density says how much room controls take.

| Light | Dark |
| --- | --- |
| ![A field and a button in three heights, in light colours](pictures/distances-light.png) | ![The same in dark colours](pictures/distances-dark.png) |

```rust
use iced::widget::{Row, column, text};
use rcubes::Element;
use rcubes::input::{self, Kind, field};
use rcubes::theme::{Density, space};

/// The same group in all three densities. A program takes one of them for a whole window.
fn view<'a>() -> Element<'a, ()> {
    let groups = Density::ALL.map(|density| {
        column![
            text(format!("{density:?}")),
            field("Name", "Mia Example")
                .density(density)
                .on_input(|_| ()),
            input::button("Save", Some(())).kind(Kind::Main).density(density),
        ]
        .spacing(space::MEDIUM)
        .width(136)
        .into()
    });
    Row::with_children(groups).spacing(space::HUGE).into()
}
```

## Density

| `Density` | Height of a control and a row | For |
| --- | --- | --- |
| `Compact` | 24 | more on the screen |
| `Normal` | 28 | the usual, also without a call |
| `Comfortable` | 32 | more room, easier to hit |

Blocks with a height have `.density(Density)`. `.control()` and `.row()` give the height for widgets of your own. Words that need more lines make a button higher.

When the user chooses the size of the text, `row_height(size)` gives the height of a row for it: 24 for 13 and 28 for 16. [List](List.md#room-between-the-rows) shows how to add more room.

## Distances

| `space` | Points | Where |
| --- | --- | --- |
| `space::TINY` | 4 | inside of a thing, such as between an icon and its words |
| `space::SMALL` | 8 | between things of one group |
| `space::MEDIUM` | 12 | between things that belong together |
| `space::LARGE` | 16 | inside of a card |
| `space::HUGE` | 24 | between groups, and at the edge of a page |

## Corners and the ring

| Name | Points | Where |
| --- | --- | --- |
| `RADIUS` | 4 | corners of buttons and fields |
| `RADIUS_LARGE` | 8 | corners of cards, dialogs and menus |
| `RING_GAP`, `RING_WIDTH` | 2 and 2 | the ring that shows the focus |

## Take care

- The ring lies 4 points outside of its control. Leave that much room at the edge of what scrolls or clips.
- All measures are for 100 percent. iced scales them with the window.
- Nothing is global: give the density to each block, best from one value in your state.
