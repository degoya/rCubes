# Navigation bar

The places of a program, one below the other at the edge of its window.

| Light | Dark |
| --- | --- |
| ![Icons below each other, one with a dot, in light colours](pictures/navigation-bar-light.png) | ![The same in dark colours](pictures/navigation-bar-dark.png) |
| ![The same with names, in light colours](pictures/navigation-bar-names-light.png) | ![The same in dark colours](pictures/navigation-bar-names-dark.png) |

```rust
use iced::Fill;
use iced::widget::{container, mouse_area, row, text};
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

## A program that has the keyboard or drags things itself

| Light | Dark |
| --- | --- |
| ![Three places. The one under what is dragged has a thick border, another one has the ring of the keyboard, in light colours](pictures/navigation-bar-driven-light.png) | ![The same in dark colours](pictures/navigation-bar-driven-dark.png) |
| ![The same in high contrast](pictures/navigation-bar-driven-high-contrast.png) | ![The same in light high contrast](pictures/navigation-bar-driven-high-contrast-light.png) |

```rust
/// A program that has the keyboard and drags things itself.
struct Driven {
    /// The place that the keyboard is on.
    keyboard: Option<usize>,
    /// The place that the pointer is on.
    over: Option<usize>,
    /// The same, but a finger that is lifted leaves it here until the drop is done.
    last: Option<usize>,
    /// Something is on its way.
    drags: bool,
    /// The place where it was put.
    put: Option<usize>,
}

#[derive(Debug, Clone)]
enum Moves {
    Go,
    Over(Option<usize>),
    Moved,
    Drop,
}

impl Driven {
    fn view(&self) -> Element<'_, Moves> {
        let places = [
            (Icon::Send, "Letters"),
            (Icon::Calendar, "Calendar"),
            (Icon::User, "People"),
        ];
        let place = |(at, (icon, name))| {
            Place::new(icon, name, Some(Moves::Go))
                .chosen(at == 0)
                .lit(self.keyboard == Some(at))
                .on_hover(Moves::Over(Some(at)), Moves::Over(None))
                .aimed(self.drags && self.over == Some(at))
        };
        let rail = rail("Places", "More places", places.into_iter().enumerate().map(place));
        // no-keyboard: it only hears the pointer. It goes round the whole window and speaks after the bar.
        mouse_area(container(rail).width(Fill).height(Fill))
            .on_move(|_| Moves::Moved)
            .on_release(Moves::Drop)
            .into()
    }

    fn update(&mut self, moves: Moves) {
        match moves {
            Moves::Go => {}
            Moves::Over(place) => {
                self.over = place;
                // It may be a finger that is lifted, and then the drop comes next.
                self.last = place.or(self.last);
            }
            Moves::Moved => self.last = self.over,
            Moves::Drop => {
                if std::mem::take(&mut self.drags) {
                    self.put = self.last;
                }
            }
        }
    }
}
```

As soon as one place is told `.lit(…)`, also with `false`, the bar uses no key and Tab passes it by. The place with `true` has the ring, and a screen reader hears that the keyboard is there. When it has no room, the last button has the ring. One thing stays with the bar: the menu key and Shift+F10 open the `.menu(…)` of the place that is lit.

The menus go the same way. `.menu_lit(way)` says which entry of the menu of a place has the light, as `.lit` of a [menu](Menu.md) does, and `.menu_on_lit(…)` says where the pointer goes.

With `.leads_more(open, message)` your program opens and closes the menu of the last button. The message brings a `More`: `Hides` says which places have no room now, by their number in the bar, those of `.apart` behind all others. `Open` says that somebody opened or closed it with the pointer, and `Lit` which place the pointer is on. While the menu is open, a place in it that is `.lit(true)` has the light there.

- A finger that is lifted is nowhere, so `left` comes with the lift, before your program hears of that itself. Keep the last place until your own drop is done, as `last` above does. The mouse stays where it is, and nothing leaves.
- When your program takes a place away or gives it another name while the pointer is on it, `left` does not come. Forget it together with the place.

What comes from a [list](Moving-rows.md) of `rcubes` needs none of `.aimed` and `.on_hover`: there `.on_put` does it.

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
| `.lit(bool)` | Your program has the keyboard, and whether it is on this place |
| `.aimed(bool)` | Something that your program drags is over the place and can be put there |
| `.on_hover(over, left)` | Two messages: the pointer or a finger comes over the place, and leaves it. The one that is left speaks first. A finger also leaves it when it is lifted, see above. |
| `.menu_lit(way)`, `.menu_on_lit(message)` | Your program has the keyboard of the `.menu`, and hears where the pointer goes in it |
| `.leads_more(open, message)` | Your program says whether the menu of the last button is open, and hears which places are in it, see above |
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
