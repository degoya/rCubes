# Grid

A window in several areas. Somebody moves the borders between them, and drags pages to where they are needed.

| Light | Dark |
| --- | --- |
| ![The files at the left, and at the right an area with two tabs, preview and notes, in light colours](pictures/grid-light.png) | ![The same in dark colours](pictures/grid-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/grid-high-contrast.png) | ![The same in light high contrast](pictures/grid-high-contrast-light.png) |

```rust
use iced::widget::{column, text};
use rcubes::Element;
use rcubes::dock::{Areas, Edge, Grid, GridEvent, Part, To};
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::tabs::Tab;
use rcubes::theme::space;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Files,
    Notes,
    Preview,
}

#[derive(Debug, Clone)]
enum Message {
    Grid(GridEvent<Page>),
    Open,
}

struct Window {
    areas: Areas<Page>,
    /// What would be in the settings of the program.
    stored: Option<Part<Page>>,
}

impl Window {
    /// The files at the left, and beside them the preview with the notes as a second tab.
    fn new() -> Self {
        let mut areas = Areas::new(Page::Files);
        areas.put(Page::Preview, &To::Beside(Page::Files, Edge::Right));
        areas.put(Page::Notes, &To::Tab(Page::Preview, 1));
        Self {
            areas,
            stored: None,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let tab = |page: &Page| match page {
            Page::Files => Tab::new(*page, "Files").icon(Icon::Folder),
            Page::Notes => Tab::new(*page, "Notes").icon(Icon::Edit),
            Page::Preview => Tab::new(*page, "Preview").icon(Icon::Picture),
        };
        let page = |page: &Page| match page {
            Page::Files => text("Letters, pictures").into(),
            Page::Notes => {
                let open = input::button("Show the preview", Some(Message::Open));
                column!["Call the garden shop.", open]
                    .spacing(space::SMALL)
                    .into()
            }
            Page::Preview => text("A picture").into(),
        };
        Grid::new("Areas", &self.areas, tab, page, Message::Grid)
            .tabbed()
            .close("Close")
            .enlarge("Enlarge")
            .more("All tabs")
            .least(140.0, 80.0)
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Grid(event) => {
                if self.areas.follow(&event) {
                    self.stored = self.areas.part().cloned();
                }
            }
            Message::Open => self.areas.open(Page::Preview),
        }
    }
}
```

Your program keeps the `Areas` and lets them follow each event. `follow` says whether there is something new to store. A page is any value of yours that can be compared, such as an enum or a number.

## Dragging a page

| Light | Dark |
| --- | --- |
| ![The tab of the notes is dragged over the lower part of the files, where a tinted place shows, in light colours](pictures/grid-drag-light.png) | ![The same in dark colours](pictures/grid-drag-dark.png) |

The tinted place is where the page will be. After letting go:

| Light | Dark |
| --- | --- |
| ![The notes have an area of their own below the files, in light colours](pictures/grid-divided-light.png) | ![The same in dark colours](pictures/grid-divided-dark.png) |

| Let go | What happens |
| --- | --- |
| close to an edge of an area | That area is divided, and the page gets the half at this edge |
| at the edge of the whole grid | The page gets all of that edge |
| in the middle of another area | With `.tabbed()` the page becomes the last tab there. Without it the two areas change places. |
| between the tabs of another area, with `.tabbed()` | It becomes a tab at this place |
| anywhere else, or after Escape | nothing |

An area goes with its last page, and the part beside it gets the room.

Without `.tabbed()` a grid is for windows whose areas have one page each, such as views beside each other.

## Storing and restoring

`areas.part()` gives the whole division as a `Part` with public fields. Write it in the form that your program uses, and make the areas from it again:

```rust
/// When the program starts again.
fn restored(stored: Option<Part<Page>>) -> Areas<Page> {
    stored.map(Areas::of).unwrap_or_default()
}
```

`Areas::of` puts right what cannot be: a page that is in there twice, an area without pages, a share that is no number.

| `Part` | What it is |
| --- | --- |
| `Part::Area { pages, chosen }` | The pages in the order of their tabs, and the number of the one that shows, from 0 |
| `Part::Split { stacked, share, parts }` | Two parts, the second one below the first or at its right, and how much of the room the first one has, from 0 to 1 |

## Areas

| Call | What it does |
| --- | --- |
| `Areas::new(page)` | One area with one page. `Areas::default()` has none. |
| `areas.open(page)` | Shows a page: where it is, else as a new tab in the area where somebody worked last |
| `areas.put(page, &to)` | Moves a page, or adds it there, see below. `false` when that changes nothing or cannot be. |
| `areas.close(&page)`, `areas.choose(&page)` | Takes it away, or shows it in its area |
| `areas.active()` | The page that somebody worked in last. A command such as "Close" means this one. |
| `areas.pages()`, `areas.shown()`, `areas.has(&page)`, `areas.is_empty()` | What there is. An empty grid shows nothing, so show something else then. |
| `areas.enlarged()` | A page of the area that has the whole grid now |
| `areas.share(&border, share)` | Moves a `Border`, as `GridEvent::Border` names it |

| `To` | Where the page goes |
| --- | --- |
| `To::Tab(other, at)` | Into the area of the other page, as the tab with this number. `usize::MAX` is the last one. |
| `To::Beside(other, Edge)` | Into an area of its own at this edge of the area of the other page: `Edge::Left`, `Edge::Right`, `Edge::Top` or `Edge::Bottom` |
| `To::Outer(Edge)` | Into an area along the whole edge of the grid |
| `To::Swap(other)` | The two areas change places |

## Settings

| Call | What it does |
| --- | --- |
| `Grid::new(label, &areas, tab, page, on_event)` | The label says what the tabs are for. `tab` gives the [Tab](Tabs.md) of a page, and `page` what shows in it. |
| `.tabbed()` | The middle of an area takes a tab instead of changing places |
| `.close(words)` | Pages can be closed. A tab that is `.fixed()` stays. |
| `.enlarge(words)` | A button in each area that gives it the whole grid for a while |
| `.more(words)` | Tabs without room go into a list behind them |
| `.least(width, height)` | How small an area may become, 160 by 120 without this |
| `.bare()` | No tabs and no button, for pages with a head of their own. Your program moves and closes them then. |
| `.density(Density)` | How high the tabs are |
| `.look(look::Grid)` | Your own card, tabs, borders and tinted place, see [Look of your program](Look-of-your-program.md) |

| `GridEvent` | When it comes |
| --- | --- |
| `GridEvent::Chosen` | A tab was pressed |
| `GridEvent::Closed` | A page is to be closed. To ask first, do not let the areas follow it, and close the page later. |
| `GridEvent::Moved` | A page goes somewhere else |
| `GridEvent::Border`, `GridEvent::Settled` | A border moves, step by step, and then the move is over |
| `GridEvent::Enlarged` | An area gets the whole grid or gives it back |
| `GridEvent::Active` | Somebody went into another area, with the keyboard or a press |
| `GridEvent::Menu` | A right click on a tab, or the menu key. The areas do nothing with it. |

## Keyboard

Tab goes from area to area: its tabs, its button, its page, then the border to the next one. On a Mac it is Cmd instead of Ctrl.

| Key on the tabs | What happens |
| --- | --- |
| the keys of [Tabs](Tabs.md) | choose, close, and move a tab in its row |
| Shift+Ctrl and an arrow, with `.tabbed()` | A page with others beside it gets an area of its own at that side. One that is alone goes to the area there, and when there is none, to the edge of the grid. |
| Shift+Ctrl and an arrow, without it | The area changes places with the one there, or goes to the edge of the grid |
| Shift+Ctrl+Enter | enlarges the area, with `.enlarge()`, and back |
| Escape | ends a drag as if it had not been |

The keyboard goes with the page, so the same key takes it on. A border takes the keys of a [Split](Split.md); a double click or Delete makes both parts equal.

## Take care

- A grid takes all the room there is. Give it a height in a page that scrolls.
- A page keeps what it is scrolled to and what is half done in it, wherever it goes and while another tab covers it. When it is closed, that is lost.
- A page behind another tab is not built and hears of nothing.
- When the window becomes too small, the areas give way, and the shares stay as they are. An area without room for two is not divided by a drag.
- What is enlarged is not a part of what you store.
- For columns that come and go beside one main part, take a [Dock](Dock.md). A grid may lie in its main part. For just two parts take a [Split](Split.md).
