# Navigation bar

The places of a program, one below the other at the edge of its window.

| Light | Dark |
| --- | --- |
| ![Icons below each other, one with a dot, in light colours](pictures/navigation-bar-light.png) | ![The same in dark colours](pictures/navigation-bar-dark.png) |
| ![The same with names, in light colours](pictures/navigation-bar-names-light.png) | ![The same in dark colours](pictures/navigation-bar-names-dark.png) |

```rust
use iced::widget::{row, text};
use rcubes::Element;
use rcubes::icon::Icon;
use rcubes::list::{Arrows, Chosen, Event, Hand, Keys, List};
use rcubes::rail::{Place, rail};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    Files,
    Search,
    People,
    Settings,
}

struct App {
    page: Page,
    /// The search has found something that nobody has seen yet.
    found: bool,
    named: bool,
}

fn view(app: &App) -> Element<'_, Page> {
    let place = |icon, name, page| Place::new(icon, name, Some(page)).chosen(app.page == page);
    let search = place(Icon::Search, "Search", Page::Search);
    rail(
        "Pages",
        "More pages",
        [
            place(Icon::Folder, "Files", Page::Files),
            search.dot(app.found.then_some("new results")),
            place(Icon::User, "People", Page::People),
        ],
    )
    .apart([place(Icon::Settings, "Settings", Page::Settings)])
    .named(app.named)
    .into()
}
```

It is as high as its room. In a low window the places without room are in the menu of a last button.

## Putting something onto a place

| Light | Dark |
| --- | --- |
| ![A letter is dragged onto the calendar, which has a thick border, in light colours](pictures/navigation-bar-put-light.png) | ![The same in dark colours](pictures/navigation-bar-put-dark.png) |

```rust
/// Letters beside the places. One that is dragged onto the calendar becomes a date.
struct Letters {
    names: Vec<&'static str>,
    chosen: Chosen<&'static str>,
    held: Vec<&'static str>,
    hand: Option<Hand>,
    dates: Vec<&'static str>,
}

#[derive(Debug, Clone)]
enum Message {
    Letters(Event<&'static str>),
    Go,
    ToCalendar,
    LetGo,
}

impl Letters {
    fn view(&self) -> Element<'_, Message> {
        let hand = self.hand.as_ref();
        let places = [
            Place::new(Icon::Send, "Letters", Some(Message::Go)).chosen(true),
            Place::new(Icon::Calendar, "Calendar", Some(Message::Go)).on_put(Message::ToCalendar),
            Place::new(Icon::User, "People", Some(Message::Go)),
        ];
        let keys = Keys::from(&self.names[..]);
        let name = |row: usize| self.names[row].to_owned();
        let letter = |row: usize| text(self.names[row]).into();
        let letters = List::new("Letters", keys, &self.chosen, name, letter);
        row![
            rail("Places", "More places", places).takes(hand, Message::LetGo),
            letters.on_event(Message::Letters).gives(hand),
        ]
        .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Letters(Event::Take { keys, hand }) => {
                (self.held, self.hand) = (keys, Some(hand));
            }
            Message::ToCalendar => {
                self.dates.append(&mut self.held);
                self.hand = None;
            }
            Message::Letters(Event::LetGo) | Message::LetGo => self.hand = None,
            Message::Letters(event) => {
                let keys = Keys::from(&self.names[..]);
                self.chosen.follow(&event, Arrows::Choose, &keys);
            }
            Message::Go => {}
        }
    }
}
```

What is dragged out of a [list](Moving-rows.md) can be put onto a place with `.on_put(message)`. That place has a thick border while something is over it. Over the others the pointer says that they take nothing. Give `on_put` only to places that can take what is in the hand now.

It goes with the mouse and with a finger that rested on a row. With the keyboard: Ctrl+X in the list, then to the place, then Ctrl+V. Put the same into a menu, too, for everybody who does not think of it.

## Settings

| Call | What it does |
| --- | --- |
| `rail(label, more, places)` | Makes a `Rail`. Nobody sees the label. `more` names the last button. |
| `Place::new(icon, name, message)` | One `Place`. Without a message it is disabled. |
| `.chosen(bool)` | It is the one that shows |
| `.dot(Some(words))` | A dot at the icon, and what it means |
| `.marked(bool)` | The icon in the colour of the accent, because something is there. The name has to say it, too. |
| `.keys(words)` | The keys that do the same. The program makes them work. |
| `.hint(words)` | Other words in the hint |
| `.menu(label, entries, open, close)` | A menu of the place at a right click, a resting finger and the menu key. The program keeps whether it is open. |
| `.on_put(message)` | The place takes what is in the hand of the bar |
| `.on_aim(over, left)` | Two messages: something comes over a place that takes it, and leaves it again. For words of your own at the pointer. |
| `.takes(hand, let_go)` | What is in the hand now, from `Event::Take` of a list or from `Hand::new(name)`. `let_go` comes when it goes nowhere, and may come twice. |
| `.apart(places)` | These stand at the bottom and stay for longest, such as the settings |
| `.named(bool)` | The names stand below the icons and not in hints |
| `.density(Density)` | How large the places are |
| `.look(look::Rail)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | into the bar and out of it: all of it is one stop |
| Up, Down | to the next place, from the last one to the first |
| Home, End | to the first and to the last place |
| Space, Enter | lead there |
| Ctrl+V, Escape | put what was cut in a list onto the place, or put it back |

A key that jumps into the bar from anywhere, such as F6, is up to the program.

## Take care

- Three to seven places. More belong into a [tree](Tree.md).
- A place that has no room and stands in the menu takes nothing, and neither does a disabled one.
- With names it takes more width, and nobody has to learn the icons.
- The dot has to mean something that its words say. A screen reader reads them.
