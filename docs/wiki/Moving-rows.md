# Moving rows

The rows of a [List](List.md) or a [Table](Table.md) go to another place, or into another list: with the mouse, a finger or the keyboard. Those of a [Tree](Tree.md) go into each other, too, as that page says.

| Light | Dark |
| --- | --- |
| ![A song is dragged. Its row is pale, a line shows where it would go, and its name with its new number stands at the pointer, in light colours](pictures/moving-light.png) | ![The same in dark colours](pictures/moving-dark.png) |

```rust
use iced::Length;
use iced::widget::{container, row, text};
use rcubes::Element;
use rcubes::list::{Arrows, Chosen, Event, Hand, Keys, List, goal};

struct Queue {
    songs: Vec<&'static str>,
    chosen: Chosen<&'static str>,
}

impl Queue {
    fn keys(&self) -> Keys<'_, &'static str> {
        Keys::from(&self.songs[..])
    }

    fn list(&self) -> List<'_, &'static str, Event<&'static str>> {
        let name = |row: usize| self.songs[row].to_owned();
        let row = |row: usize| text(self.songs[row]).into();
        List::new("Queue", self.keys(), &self.chosen, name, row)
            .on_event(|event| event)
            .sortable()
    }

    fn update(&mut self, event: &Event<&'static str>) {
        let mut chosen = self.chosen.clone();
        chosen.follow(event, Arrows::Choose, &self.keys());
        self.chosen = chosen;
        if let Event::Move { keys, place } = event {
            place.bring(&mut self.songs, keys, |song| *song);
        }
    }
}
```

The list never changes your rows. It says which ones go where, and `Place::bring` does it. When a row is dropped where it was, nothing is sent, also when a filter hides the rows between.

What a sign at the pointer says, such as "Copy to Pictures", and how Shift and Ctrl change it: [Dragging](Dragging.md).

## Between two lists

| Light | Dark |
| --- | --- |
| ![A song on its way from the left list into the right one, in light colours](pictures/moving-two-light.png) | ![The same in dark colours](pictures/moving-two-dark.png) |

```rust
/// Two lists. A song goes from one into the other.
struct Party {
    lists: [Queue; 2],
    songs: Vec<&'static str>,
    hand: Option<Hand>,
}

impl Party {
    fn view(&self) -> Element<'_, (usize, Event<&'static str>)> {
        let list = |at: usize| {
            let list = self.lists[at].list().id(["first", "second"][at]);
            let hand = self.hand.as_ref();
            Element::from(list.gives(hand).takes(hand)).map(move |event| (at, event))
        };
        row![list(0), list(1)].spacing(16).into()
    }

    fn update(&mut self, at: usize, event: &Event<&'static str>) {
        self.lists[at].update(event);
        match event {
            Event::Take { keys, hand } => {
                self.songs.clone_from(keys);
                self.hand = Some(hand.clone());
            }
            Event::Put(place) => {
                for list in &mut self.lists {
                    list.songs.retain(|song| !self.songs.contains(song));
                }
                let songs = &mut self.lists[at].songs;
                let to = place.index(songs, |song| *song);
                songs.splice(to..to, self.songs.drain(..));
                self.hand = None;
            }
            Event::Move { .. } | Event::LetGo => self.hand = None,
            _ => {}
        }
    }
}
```

Your program keeps what is in the hand while it is on its way, and gives it to all lists that take it. For something that comes from no list, make one with `Hand::new(name)` when the drag begins. The places of a [navigation bar](Navigation-bar.md) can take rows, too. Lists with the same label need an `.id(…)` of their own, or they take each other for one.

## Onto anything else

| Light | Dark |
| --- | --- |
| ![A song is dragged onto a player, which has an edge, in light colours](pictures/moving-goal-light.png) | ![The same in dark colours](pictures/moving-goal-dark.png) |

Any part of the window can be a goal for rows: a player, a bin, a card. It has an edge while a row is over it.

```rust
/// A player beside a queue. It plays the song that is put onto it.
struct Desk {
    queue: Queue,
    plays: &'static str,
    songs: Vec<&'static str>,
    hand: Option<Hand>,
}

#[derive(Debug, Clone)]
enum Told {
    Queue(Event<&'static str>),
    Play,
}

impl Desk {
    fn view(&self) -> Element<'_, Told> {
        let hand = self.hand.as_ref();
        let queue = Element::from(self.queue.list().gives(hand)).map(Told::Queue);
        let player = container(text(self.plays)).padding(24).width(Length::Fill);
        row![queue, goal(player, hand, Told::Play)]
            .spacing(16)
            .into()
    }

    fn update(&mut self, message: Told) {
        match message {
            Told::Play => {
                self.plays = self.songs[0];
                self.hand = None;
            }
            Told::Queue(event) => {
                self.queue.update(&event);
                match event {
                    Event::Take { keys, hand } => (self.songs, self.hand) = (keys, Some(hand)),
                    Event::Move { .. } | Event::LetGo => self.hand = None,
                    _ => {}
                }
            }
        }
    }
}
```

When a goal takes the rows, `Event::LetGo` does not come. So a `LetGo` always means that they go nowhere. Give the hand only to a goal that can take what is on its way.

## Settings

| Call | What it does |
| --- | --- |
| `.sortable()` | The rows can go to another place in their list |
| `.gives(hand)` | The rows can go into other lists |
| `.takes(hand)` | What is in the hand can be put between the rows |
| `goal(content, hand, message)` | A `Goal`: any other content takes what is in the hand. `.tint(Rgb)` and `.radius(points)` set the colour and the corners of its edge. |
| `.drag_words(words)` | Your own words at the pointer over the list, from the rows and the place. Without it they are the new number and the name, for several rows the first name and how many more. |
| `.tells_let_go()` | A list that only sorts tells `Event::LetGo`, too, when a dragged row goes nowhere |
| `look::List::around(above, below)` | Room above and below the rows that scrolls along. A drop below them goes to the last place, above them there is none. Less than nothing below takes away the gap after the last row. |
| `look::List::drag(look::Drag)` | How the line, the pale rows and the words look, see [Look of your program](Look-of-your-program.md) |

| `Event` | When it comes |
| --- | --- |
| `Event::Move` | Rows go to another place in their list |
| `Event::Take` | Rows are in the hand now |
| `Event::Put` | What is in the hand comes to this place of the list |
| `Event::LetGo` | It goes nowhere, the hand is empty. It may come twice, from each list. It does not come when a goal took it. |

`Place::Before` names the row that comes after, `Place::After` the last one that is shown, or the last of its group. `Place::Alone` is a list without rows. `Place::index` gives the number for something new.

## Keyboard

| Key | What happens |
| --- | --- |
| Alt+Up, Alt+Down | the chosen rows go one place on, over a folded group into the next one |
| Alt+Home, Alt+End | to the beginning, to the end |
| Ctrl+X | takes them, if the list gives |
| Ctrl+V | puts them behind the row of the cursor, in this list or another one |
| Ctrl+Shift+V | puts them before it |
| Ctrl+V in a goal | puts them there, while something in it has the keyboard |
| Escape | puts them back, also while the mouse drags |

On a Mac it is the command key in place of Ctrl.

## Take care

- All chosen rows go together and then stand side by side. A row that is not chosen goes alone. With `look::Drag::alone` it always goes alone.
- A drop below the list counts for nothing, unless `look::Drag::below` says how many dots below it belong to its end.
- A press with Ctrl or Shift only chooses. With `look::Drag::any_key` a row is dragged then, too.
- In a list without rows no line shows where the first one would come. `look::Drag::line_alone` draws it.
- What stands below the rows with `List::foot` belongs to the end: a drop there goes behind the last row.
- A finger has to rest on a row for half a second to take it. One that moves at once scrolls.
- Near the upper or lower edge the list scrolls on its own while something is dragged.
- A drop beside the lists, another window in front and Escape change nothing. With `look::Drag::goes_on` the hand keeps what it has while another window is in front.
- Do not make rows sortable that are sorted by a column.
- A folded group takes nothing.
- When the page with all these lists closes while something is dragged, empty the hand yourself.
- A finger that rests also opens a `Menu::context`. Do not put a list with rows to move into one; put it into each row, or open the menu from `Event::Menu`.
- Fingers are only tested in simulation.
