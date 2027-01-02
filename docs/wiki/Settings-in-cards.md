# Settings in cards

Each setting in a line, with its name at the left and its control at the right. The groups are cards in two columns, and the areas of the window stand in its header.

| Light | Dark |
| --- | --- |
| ![Two areas with icons, Look is chosen and has a bar below it. Two cards stand side by side, "Window" with a list and a switch, "Messages" with a switch, in light colours](pictures/settings-cards-light.png) | ![The same in dark colours](pictures/settings-cards-dark.png) |

```rust
use iced::widget::{column, container, scrollable};
use rcubes::float::Select;
use rcubes::focus::Label;
use rcubes::icon::Icon;
use rcubes::input::{self, switch};
use rcubes::layout::{Entry, Group, Settings, card, columns, lines};
use rcubes::notice::{Kind, note};
use rcubes::tabs::{Tab, Tabs};
use rcubes::theme::space;
use rcubes::{Element, look};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Area {
    Look,
    Keys,
}

#[derive(Debug, Clone)]
enum Message {
    Area(Area),
    Look(&'static str),
    Stripes(bool),
    Sound(bool),
    Snap(bool),
    Open(bool),
    /// The program listens to the device, or stops that.
    Listen(bool),
}

struct App {
    area: Area,
    look: &'static str,
    stripes: bool,
    sound: bool,
    snap: bool,
    open: bool,
    listens: bool,
}

fn look_page(app: &App) -> Element<'_, Message> {
    let look = Select::new("Colours", ["Light", "Dark"], Some(app.look), Message::Look);
    let stripes = switch("Stripes", app.stripes, Some(Message::Stripes(!app.stripes)));
    let sound = switch("Sounds", app.sound, Some(Message::Sound(!app.sound)));
    Settings::new([
        Group::new("Window", [Entry::select(look), Entry::tick(stripes)]).icon(Icon::Theme),
        Group::new(
            "Messages",
            [Entry::tick(sound).about("When a letter comes in.")],
        )
        .icon(Icon::Notification),
    ])
    .cards(320.0)
    .into()
}

fn view(app: &App) -> Element<'_, Message> {
    let areas = vec![
        Tab::new(Area::Look, "Look").icon(Icon::Theme),
        Tab::new(Area::Keys, "Keys").icon(Icon::Keyboard),
    ];
    let areas = Tabs::new("Areas", areas, app.area, Message::Area)
        .more("All areas")
        .look(look::Tabs::areas());
    let page = match app.area {
        Area::Look => look_page(app),
        Area::Keys => keys_page(app),
    };
    let page = scrollable(container(page).padding(space::MEDIUM));
    column![areas, page].into()
}
```

Where a card would be narrower than the number in `.cards(…)`, all stand in one column in their order. Where a name and its control have no room beside each other, the control goes below:

| Light | Dark |
| --- | --- |
| ![The same two cards below each other, in light colours](pictures/settings-cards-narrow-light.png) | ![The same in dark colours](pictures/settings-cards-narrow-dark.png) |

A card can fold at its title, and a line can wait for something from outside:

| Light | Dark |
| --- | --- |
| ![A lit line says "Press a button of the device" and has the button "Cancel". Below it is a hint with a coloured edge. Beside it is a card with a switch and an arrow in its head, in light colours](pictures/settings-cards-waits-light.png) | ![The same in dark colours](pictures/settings-cards-waits-dark.png) |

```rust
fn keys_page(app: &App) -> Element<'_, Message> {
    let assign = input::button("Assign", Some(Message::Listen(true)));
    let play = Entry::button("Play", assign).waits(
        app.listens,
        "Press a button of the device",
        "Cancel",
        Message::Listen(false),
    );
    let stop = Entry::content("Stop", Label::new("Button 4".into()));
    let hint = note(Kind::Info, "Hint", "What the button did before is forgotten.");
    let device = card(column![lines([play, stop]), hint].spacing(space::SMALL)).title("Device");

    let snap = switch("Grid", app.snap, Some(Message::Snap(!app.snap)));
    let grid = card("The lines are 8 dots apart.")
        .title("Grid")
        .icon(Icon::Table)
        .head(snap.bare())
        .folds(app.open, Message::Open(!app.open));
    columns([device, grid], 320.0).into()
}
```

## Settings

| Call | What it does |
| --- | --- |
| `Settings::cards(least)` | Each `Group` of a [page of settings](Settings-page.md) is a card, in two columns or in one. The search stays. |
| `Settings::lines()` | The same lines without cards |
| `Group::icon(icon)` | An icon before the name of the card |
| `Entry` as an element | One line of its own. `.density(Density)` gives its height. |
| `.waits(waits, words, cancel, message)` | The line is lit while `waits` is true, with these words and a button with the words `cancel`. The button and Escape send the message. |
| `lines(parts)` | Parts below each other with a line between two of them |
| `columns(parts, least)` | `Columns` with any parts, in turn. `.most(count)` allows more than two, `.gap(distance)` is the room between them. |
| `.folds(open, message)` of a [card](Card.md) | Its title opens and closes it |
| `.bare()` of a [switch](Checkbox-radio-switch.md) | Shows only the switch, where its name stands beside it |
| `look::Tabs::areas()` | The look of the areas for [tabs](Tabs.md) |
| `note(kind, kind_words, words)` | A hint that stays in the page, see [Message bar](Message-bar.md) |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go through the cards in their order, however many columns there are |
| Left, Right, Home, End | choose an area, when the header has the keyboard |
| Enter, Space | open or close a card, when its title has the keyboard |
| Escape | ends the waiting, also when the keyboard is elsewhere. In a text field and in an open list the first Escape is for these. |

## Take care

- Always call `.waits(…)` for a line that can wait, also with `false`. So the keyboard stays in the line when its control changes.
- While a line waits, no key is taken for the answer. Your program hears of the device by itself and then says that nobody waits any more.
- The cards take turns: the first goes to the left, the second to the right. No card changes its column when another one gets higher.
- A card that folds needs a title. What stands in its `.head(…)` stays and works while it is closed.
