# Board

Items that lie freely on a large surface, such as notes, the parts of a plan or the rooms of a house.

| Light | Dark |
| --- | --- |
| ![Some items on a grid with an overview in the corner, in light colours](pictures/board-light.png) | ![The same in dark colours](pictures/board-dark.png) |
| ![The same in high contrast on white](pictures/board-high-contrast-light.png) | ![The same in high contrast on black](pictures/board-high-contrast.png) |
| ![An item is dragged. A frame shows where it came from, and lines show what pulls. In light colours](pictures/board-drag-light.png) | ![The same in dark colours](pictures/board-drag-dark.png) |

What is no box, and what your program paints itself, needs the canvas of iced, so `board` is a feature:

```toml
rcubes = { version = "0.10", features = ["board"] }
```

```rust
use iced::{Point, Rectangle, Size};
use rcubes::Element;
use rcubes::board::{Event, Item, Shape, View, board};
use rcubes::theme::Rgb;

struct Bed {
    name: &'static str,
    place: Rectangle,
    color: Rgb,
    shape: Shape,
}

#[derive(Debug, Clone)]
enum Message {
    Board(Event<usize>),
    ShowAll,
}

struct Garden {
    beds: Vec<Bed>,
    chosen: Vec<usize>,
    view: View,
}

impl Garden {
    fn new() -> Self {
        // fixed-colour: they belong to the plants, not to the look
        let [green, blue, red] = [[58, 140, 70], [50, 120, 190], [190, 70, 60]].map(Rgb);
        let bed = |name, (x, y): (f32, f32), (width, height): (f32, f32), color, shape| Bed {
            name,
            place: Rectangle::new(Point::new(x, y), Size::new(width, height)),
            color,
            shape,
        };
        Self {
            beds: vec![
                bed("Vegetable patch", (0.0, 0.0), (160.0, 100.0), green, Shape::Box),
                bed("Pond", (200.0, 20.0), (140.0, 100.0), blue, Shape::Round),
                bed("Roses", (40.0, 140.0), (120.0, 80.0), red, Shape::Box),
                bed("Bee house", (380.0, 10.0), (140.0, 140.0), green, Shape::Diamond),
                bed("Compost", (820.0, 340.0), (120.0, 80.0), red, Shape::Box),
            ],
            chosen: vec![2],
            view: View::At {
                middle: Point::new(264.0, 134.0),
                zoom: 1.0,
            },
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let beds = self.beds.iter().enumerate();
        let beds = beds.map(|(key, bed)| {
            Item::new(key, bed.name, bed.place)
                .color(bed.color)
                .shape(bed.shape)
        });
        board("Garden", self.view, beds)
            .chosen(self.chosen.iter().copied())
            .grid(20.0, true)
            .overview("The whole garden")
            // Nothing goes beyond the fence on the left.
            .rule(|change| {
                let is_inside = change.items.iter().all(|bed| bed.place.x >= -100.0);
                is_inside.then_some(change)
            })
            .on_event(Message::Board)
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Board(Event::View(view)) => self.view = view,
            Message::Board(Event::Choose(chosen)) => self.chosen = chosen,
            Message::Board(Event::Change(change)) => {
                for bed in change.items {
                    self.beds[bed.item].place = bed.place;
                }
            }
            // A double click, or a menu. This program has none.
            Message::Board(_) => {}
            // For a button. The board answers with what came of it.
            Message::ShowAll => {
                let all = rcubes::board::around(self.beds.iter().map(|bed| bed.place));
                self.view = all.map_or(View::START, View::Fit);
            }
        }
    }
}
```

Your program keeps the items, what is chosen and the `View`. The board sends an `Event` for everything that somebody wants. While something is dragged it shows what letting go would do, and only then it sends the `Change`. That holds the `Deed`, which is a move or another size by one `Grip`, the item that is held, and the new place of each item as `Placed`. For a line that holds its new `points`.

## Items

| Call | What it does |
| --- | --- |
| `Item::new(key, name, place)` | A box at this place. The numbers are points at 100 percent. |
| `.shape(Shape::Round)`, `.shape(Shape::Diamond)` | Another form |
| `Item::along(key, name, points)` | A line. One with two points is taken at its ends. `.shape(Shape::Arrow)` gives it a head. |
| `.fill(Fill::Full)`, `.fill(Fill::Clear)` | Its own colour all over, or nothing within its edge. A clear one is pressed at its edge. |
| `.line(width)` | How wide its line or edge is. It grows with the zoom. |
| `.shows_name(false)` | The name is only for screen readers |
| `.color(rgb)` | Its edge has this colour, and its ground a little of it |
| `.icon(icon)` | A sign above the name |

The last item lies on top.

## What is in sight

| Call | What it does |
| --- | --- |
| `View::START` | The beginning of the board at 100 percent |
| `View::At { middle, zoom }` | This point in the middle, so large |
| `View::Fit(area)` | The whole area. The board answers with an `Event::View` that says what came of it, so keep that. In a window of another size it still shows the whole area, until somebody goes elsewhere. |
| `View::Top { area, zoom }` | The area from its upper edge on, as wide as there is room, or so large. The board answers, too. |
| `around(places)` | The area around some items, for `View::Fit` |
| `view.zoomed(by)`, `view.at_zoom(zoom)` | For buttons that come closer, and for one with 100 percent |

A part of the items always stays in sight, so nobody gets lost.

## Settings

| Call | What it does |
| --- | --- |
| `.chosen(keys)` | The items that are chosen |
| `.on_event(message)` | Without it the board only shows its items |
| `.rule(\|change\| …)` | What is allowed: the same change, another one, or `None` |
| `.grid(apart, is_seen)` | What is dragged comes to these lines, unless a neighbour pulls |
| `.snapping(false)` | Nothing pulls, for a switch of your program |
| `.overview(label)` | A small map in the corner. A board narrower than 320 or lower than 220 does not show it, nor one with all its items in sight. |
| `.area(area)` | A part that belongs to the board also without items, such as a sheet of paper |
| `.rulers(true)` | A ruler above and one on the left, with a mark for the pointer |
| `.tells_size(true)` | The size stands beside an item while it changes |
| `.pen(\|drawn\| …)` | The pointer draws something new, see below |
| `.zooms(0.1..=4.0)` | From how far to how close one can go |
| `.least(size)` | Nobody makes an item smaller, else 16 by 16 |
| `.paint(\|part, frame, theme, plan\| …)` | Your program paints below the items, on them and over them, such as lines from one to another. `plan` says where everything is seen. |
| `.words(\|place\| …)` | The place of an item in words, for screen readers |
| `.width(width)`, `.height(height)`, `.id(id)` | As with iced |
| `.look(look::Board)` | Your own colours and font, see [Look of your program](Look-of-your-program.md) |

## Mouse and fingers

| | What happens |
| --- | --- |
| A click, or a tap | chooses an item. With Shift, Ctrl or Cmd it adds one or takes one away. |
| Dragging an item | moves all that are chosen. With Alt nothing pulls. |
| Dragging a grip | changes the size of the only chosen item |
| Dragging beside the items | chooses all that the frame touches |
| The wheel | moves the board, with Shift sideways. With Ctrl or Cmd it comes closer. |
| The middle button, or one finger | moves the board. On a chosen item the finger moves that. |
| Two fingers | move the board and come closer |
| A double click | sends `Event::Open`, also for a free place |
| A right click | sends `Event::Menu` |
| Escape | puts back what is held |

## Keyboard

The board is one stop for Tab.

| Key | What it does |
| --- | --- |
| The arrows | go to the next item in this direction and choose it, with Shift they add it |
| Home, End | go to the first and the last item |
| Space | chooses the item or takes it out |
| Alt with an arrow | moves what is chosen by a step of the grid, or by 10 |
| Alt and Shift with an arrow | makes the item larger or smaller |
| Ctrl or Cmd with an arrow, Page Up, Page Down | move the board |
| `+`, `-`, `0` | come closer, go away, 100 percent |
| `1`, `2` | show all, show what is chosen |
| Ctrl or Cmd with A | chooses all |
| Enter, the menu key | send `Event::Open` and `Event::Menu` |
| Delete, Backspace | send `Event::Remove`. Your program takes away what is chosen. |

## Drawing

With `.pen(…)` the pointer draws instead of choosing. Your closure gets a `Drawn` and says which item comes of it, or `None`. That item is seen until the pointer lets go, and then `Event::Draw` brings the same `Drawn` to your program.

| Part of `Drawn` | What it is |
| --- | --- |
| `place()` | The box between where it began and where it is now. With Shift it is a square. |
| `ends()` | Both ends for a line. With Shift it goes straight or at half a right angle. |
| `points` | The whole way, for free lines |
| `is_click()` | The pointer did not move, for things with a size of their own |

By keyboard, Enter draws a small box in the middle, and the arrows with Alt bring it to its place. The [picture with notes](Picture-with-notes.md) is made of this.

## Take care

- The items are painted. Buttons and fields cannot lie on the board.
- Your program saves the places. `Event::Change` holds the new place of each item, so an undo is easy to keep.
- With thousands of items a small zoom shows only their colours. Names that would be too small to read are not written.
- What `paint` does happens with each picture, so keep it short.
- For blocks along a time use the [timeline](Timeline.md), for parts that divide a window the [grid](Grid.md).
