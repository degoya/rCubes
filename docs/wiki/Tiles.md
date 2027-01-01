# Tiles

Pictures beside and below each other, as many in a line as there is room for.

| Light | Dark |
| --- | --- |
| ![Eight pictures in three columns, each with its name below. The second one is chosen, in light colours](pictures/tiles-light.png) | ![The same in dark colours](pictures/tiles-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/tiles-high-contrast.png) | ![The same in light high contrast](pictures/tiles-high-contrast-light.png) |

```rust
use iced::widget::{column, container, space};
use iced::{Color, Element};
use rcubes::list::{Arrows, Chosen, Event, Keys};
use rcubes::text::shortened;
use rcubes::tiles::Tiles;

struct Pictures {
    names: Vec<String>,
    chosen: Chosen<usize>,
}

impl Pictures {
    fn keys(&self) -> Keys<'_, usize> {
        Keys::new(self.names.len(), |at| at)
    }

    fn view(&self) -> Element<'_, Event<usize>> {
        let tile = |at: usize, width: f32| {
            // Here is your picture, as high as it is wide.
            let picture = container(space()).width(width).height(width);
            let picture = picture.style(move |_| container::background(color(at)));
            column![picture, shortened(&*self.names[at])].into()
        };
        let name = |at: usize| self.names[at].clone();
        Tiles::new("Pictures", self.keys(), &self.chosen, name, tile)
            .on_event(|event| event)
            .into()
    }

    fn update(&mut self, event: &Event<usize>) {
        let mut chosen = self.chosen.clone();
        chosen.follow(event, Arrows::Choose, &self.keys());
        self.chosen = chosen;
    }
}

fn color(at: usize) -> Color {
    // fixed-colour: it stands for a photo
    Color::from_rgb8(90, 90 + (at * 37 % 110) as u8, 150)
}
```

A tile gets the width that it has. With less room there are fewer in a line:

| Light | Dark |
| --- | --- |
| ![The same pictures in a narrow window, one in a line, in light colours](pictures/tiles-narrow-light.png) | ![The same in dark colours](pictures/tiles-narrow-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `Tiles::new(label, keys, chosen, name, tile)` | As a [List](List.md). `tile` gets the number of the tile and its width. |
| `.on_event(message)` | The events of a [List](List.md) |
| `.on_sight(message)` | Tells which tiles are built and how many stand in a line, to load only the pictures that are needed |
| `.on_scroll(message)` | As for a [List](List.md): how far they are scrolled, how high the part in sight is and how high all of it |
| `.starts_at(dots)` | Where they begin when they come into the view, such as where they were last |
| `.like_scrollable()` | They stay where they are in dots, whatever comes, goes or gets another width, as in a scrollable of iced. An operation hears how far they are moved. |
| `.shape(look::Tiles)` | How wide a tile is at least, how much higher than wide, and the gaps, see [Look of your program](Look-of-your-program.md) |
| `.groups(groups, heading)` | The tiles stand in groups, each on lines of its own below a heading, as in a [List](List.md). The headings are as high as the look of the list says. Folded groups keep their headings, and without any group `.empty(…)` stands there. |
| `.top(tile, message)`, `.on_room(message)`, `.chosen_by(is_chosen)`, `.keeps_choice()`, `.tells_beside()` | As for a [List](List.md) |
| `.empty(content)` | What stands there while there are no tiles, a function |
| `.single()`, `.id(id)`, `.look(look::List)` | As for a [List](List.md) |
| `.tile_style(style)` | Changes the style of single tiles, by their numbers |

## Keyboard

| Key | What happens |
| --- | --- |
| Left, Right | one tile back or on, also into the next line. With one tile in a line they do nothing. |
| Up, Down | the tile above or below. From above a shorter last line Down leads to the last tile. |

All other keys are those of a [List](List.md).

## Take care

- The tiles scroll by themselves and fill the room they get. Do not put them into a scrollable.
- Only the lines in sight and one more on each side are built. Load a picture when `on_sight` names it. It also comes when other tiles stand at the same places.
- When the window gets wider or narrower, the picture at the top stays at the top. With `.like_scrollable()` it does not.
- Tiles cannot be moved yet.
- In groups the arrows go from one group into the next, and Down from above a shorter last line leads to the last tile of that group.
