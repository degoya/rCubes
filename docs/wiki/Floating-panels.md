# Floating panels

Small panels with tools or facts that lie over the content of a window. What is beside them can be used as before.

| Light | Dark |
| --- | --- |
| ![A panel with two buttons and one with a text, over a page, in light colours](pictures/floating-panels-light.png) | ![The same in dark colours](pictures/floating-panels-dark.png) |
| ![The same in high contrast on white](pictures/floating-panels-high-contrast-light.png) | ![The same in high contrast on black](pictures/floating-panels-high-contrast.png) |
| ![One panel has the keyboard, the other is folded, in light colours](pictures/floating-panels-folded-light.png) | ![The same in dark colours](pictures/floating-panels-folded-dark.png) |

```rust
use iced::Point;
use iced::widget::{column, container, scrollable, text};
use rcubes::Element;
use rcubes::focus::Window;
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::panels::{Panel, PanelEvent, Panels, Place, Places, Words};
use rcubes::theme::space;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tool {
    Pens,
    Facts,
}

struct App {
    places: Places<Tool>,
    stored: Vec<Place<Tool>>,
    pen: &'static str,
}

#[derive(Debug, Clone)]
enum Message {
    Panel(PanelEvent<Tool>),
    Pen(&'static str),
    Open(Tool),
}

impl App {
    fn new() -> Self {
        let mut places = Places::new();
        places.open(Place::new(Tool::Pens, Point::new(24.0, 60.0)));
        places.open(Place::new(Tool::Facts, Point::new(260.0, 32.0)).size(220.0, 150.0));
        Self {
            stored: places.all(),
            pen: "Thin",
            places,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let words = Words {
            grip: "The arrows move it, with Shift they change its size".into(),
            fold: "Fold".into(),
            unfold: "Unfold".into(),
            close: "Close".into(),
        };
        let page = container(input::button("Show the pens", Some(Message::Open(Tool::Pens))));
        let page = page.padding(space::MEDIUM).width(iced::Fill).height(iced::Fill);
        let panels = Panels::new(page, &self.places, words, panel, Message::Panel);
        Window::new(panels.snap(8.0)).into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Panel(event) => {
                if self.places.follow(&event) {
                    self.stored = self.places.all();
                }
            }
            Message::Open(tool) => self.places.open(Place::new(tool, Point::new(24.0, 60.0))),
            Message::Pen(pen) => self.pen = pen,
        }
    }
}

fn panel<'a>(tool: &Tool) -> Panel<'a, Message> {
    match tool {
        Tool::Pens => {
            let pen = |name| input::button(name, Some(Message::Pen(name)));
            let pens = column![pen("Thin"), pen("Thick")].spacing(space::SMALL);
            Panel::new("Pens", pens).icon(Icon::Edit)
        }
        Tool::Facts => {
            let facts = text("A garden with twelve beds, seen from above. North is at the top.");
            Panel::new("Facts", scrollable(facts)).sizable(140.0, 90.0)
        }
    }
}

/// When the program starts again.
fn restored(stored: &[Place<Tool>]) -> Places<Tool> {
    Places::of(stored.iter().copied())
}
```

Your program keeps the `Places`: which panels are open, where, how large and how far above the others. They `follow` each event, and that says when there is something to store.

## Places

| Call | What it does |
| --- | --- |
| `Place::new(key, at)` | A panel as large as what it shows, `at` from the upper left corner of the content |
| `.size(width, height)` | With a size of its own |
| `Places::new()` | None is open |
| `places.open(place)` | Opens a panel above the others. One that is open stays where it is and only comes up. |
| `places.close(&key)`, `places.raise(&key)` | Closes it, puts it above the others |
| `places.get(&key)` | Where it is, if it is open |
| `places.all()`, `Places::of(stored)` | All of them to store, and back |
| `places.follow(&event)` | Does what the event says. True when there is something to store. |

## Panels

| Call | What it does |
| --- | --- |
| `Panels::new(content, &places, words, panel, on_event)` | `panel` gives a `Panel` for each key that is open. `Words` are the names of the buttons and what the keys do, in the language of your program. |
| `.snap(reach)` | A panel that is dragged this close to an edge goes to the edge |
| `.look(look::Panels)` | Your own card, head and buttons, see [Look of your program](Look-of-your-program.md) |
| `Panel::new(title, content)` | What one panel shows |
| `.icon(icon)` | A sign before the title |
| `.sizable(width, height)` | Somebody can change its size, down to this one |
| `.unfolded()`, `.fixed()` | It cannot be folded, it has no button to close it |

| `PanelEvent` | When it comes |
| --- | --- |
| `Placed` | It moves or gets another size, step by step |
| `Settled` | That is over |
| `Raised` | Somebody pressed it or went into it with the keyboard |
| `Folded`, `Closed` | One of its buttons was pressed |

## Mouse and keyboard

| | What happens |
| --- | --- |
| Drag the head | moves the panel. Escape puts it back. |
| Drag the right or the lower edge, or the corner between them | changes the size |
| Double click on the head | folds it, and unfolds it again |
| Tab | from the content through the panels: the head, its buttons, what the panel shows |
| Arrows on the head | move the panel by 10, with Ctrl (Cmd on a Mac) by 1 |
| Shift with an arrow | changes the size, where that is possible |
| Enter or Space on the head | folds it, and unfolds it again |
| Escape | leads back to the content and closes nothing |

## Take care

- In a small window the panels move in, so that every head can be reached. The `Places` do not change, and in a large window everything is where it was.
- A panel hides what lies below it. For what is always needed, a [dock](Dock.md) or a [grid](Grid.md) is better.
- For a short choice at a button take a [popover](Popover.md). It closes by itself.
