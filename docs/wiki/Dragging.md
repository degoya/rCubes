# Dragging

Whoever drags something always sees what it is, what letting go does, where it goes, and when it cannot go there. A sign at the pointer says so, the pointer changes, and what takes it is marked. Your program only says what is dragged, what may be done with it, and what takes it.

| Light | Dark |
| --- | --- |
| ![A file is dragged onto a folder. The sign at the pointer says "Lake.png" and "Copy to Pictures", and the folder has an edge, in light colours](pictures/dragging-light.png) | ![The same in dark colours](pictures/dragging-dark.png) |

```rust
use iced::Length;
use iced::widget::{column, container, row, text};
use rcubes::Element;
use rcubes::carry::{Effect, Words};
use rcubes::focus::Window;
use rcubes::icon::Icon;
use rcubes::list::{Arrows, Chosen, Event, Hand, Keys, List, goal};

struct Files {
    files: Vec<&'static str>,
    chosen: Chosen<&'static str>,
    /// What is on its way.
    taken: Vec<&'static str>,
    hand: Option<Hand>,
    done: Vec<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Files(Event<&'static str>),
    Put(Effect),
    Nothing,
}

impl Files {
    fn view(&self) -> Element<'_, Message> {
        let hand = self.hand.as_ref();
        let name = |row: usize| self.files[row].to_owned();
        let row_of = |row: usize| text(self.files[row]).into();
        let keys = Keys::from(&self.files[..]);
        let files = List::new("Files", keys, &self.chosen, name, row_of)
            .on_event(Message::Files)
            .gives(hand);

        let folder = |name| {
            let inside = container(text(name)).padding(16).width(Length::Fill);
            goal(inside, hand, Message::Nothing).name(name)
        };
        let folders = column![
            folder("Pictures").effects([Effect::Copy, Effect::Move], Message::Put),
            folder("Archive").refuses(Some("It can only be read")),
        ];
        let content = row![files, folders.spacing(8)].spacing(16);
        Window::new(container(content).padding(16))
            .drag_words(&Words::default())
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Files(event) => {
                let keys = Keys::from(&self.files[..]);
                self.chosen.follow(&event, Arrows::Choose, &keys);
                match event {
                    Event::Take { keys, hand } => {
                        self.taken = keys;
                        let hand = hand.icon(Icon::File);
                        self.hand = Some(hand.effects([Effect::Copy, Effect::Move]));
                    }
                    Event::LetGo => self.hand = None,
                    _ => {}
                }
            }
            Message::Put(effect) => {
                self.done.push(format!("{effect:?} {}", self.taken.join(", ")));
                self.hand = None;
            }
            Message::Nothing => {}
        }
    }
}
```

`focus::Window` goes round the content of every window, see [Keyboard and focus](Keyboard-and-focus.md). It shows the sign for all blocks, above everything in the window and also between two of them. Nothing has to be passed on.

## What happens

Give the `Hand` the effects that are possible, the usual one first. Shift and Ctrl change it at once, also while the pointer rests:

| Keys | Effect | On a Mac |
| --- | --- | --- |
| Shift | `Effect::Move` | Command |
| Ctrl | `Effect::Copy` | Option |
| Shift and Ctrl | `Effect::Link` | Command and Option |
| none | the first one that the goal can do | the same |

| Light | Dark |
| --- | --- |
| ![With Shift the sign says "Move to Pictures", in light colours](pictures/dragging-moves-light.png) | ![The same in dark colours](pictures/dragging-moves-dark.png) |

A key for something that is not possible changes nothing. A goal that can do none of the effects takes nothing. Without effects the sign only names what is dragged and where it goes. `Effect::Order` is for what only changes its place; the blocks say it themselves.

## Where it does not go

| Light | Dark |
| --- | --- |
| ![The sign says "It can only be read", and the folder has no edge, in light colours](pictures/dragging-refused-light.png) | ![The same in dark colours](pictures/dragging-refused-dark.png) |

Everywhere that takes nothing the pointer says so. With `.refuses(Some(reason))` a goal also says why. A long reason has two lines before it is shortened.

## What your program drags itself

Your program may follow the pointer with code of its own and know best what is below it. Then it tells the window what is in the hand and what letting go does there:

```rust,ignore
Window::new(content)
    .drag_words(&words)
    .drags(self.hand.as_ref(), self.there.as_ref())
```

| `There` | What the sign says |
| --- | --- |
| `There::new(Effect::Move).named("Pictures")` | "Move to Pictures" |
| `There::says(Icon::Add, "Make a note of it")` | Your own words, with your own icon |
| `There::refuses("It is locked")` | Why it does not go. With an empty reason it says "Not possible here". |
| `There::rests()` | Only what is dragged, because it is where it was |

With `None` in place of a `There` the blocks under the pointer say what they do with it. The sign shows while the button or the finger is down.

A program that leads the keyboard itself, too, puts its whole window into `Window::new(content).leads(false)`. Then the window has the sign and the menu of the fields, and leaves Tab, Escape, Alt and the focus alone.

## Settings

| Call | What it does |
| --- | --- |
| `Hand::icon(icon)` | A picture of what is dragged. When an effect is known, its picture stands there. |
| `Hand::count(number)` | How many things it is. Out of a list it is the number of the rows. |
| `Hand::effects(effects)` | What may be done with it, the usual first |
| `goal(…).name(name)` | What the goal is called, for "Copy to Pictures" |
| `goal(…).effects(effects, message)` | What the goal can do. The message comes with the effect that the sign showed. |
| `goal(…).refuses(reason)` | It takes nothing now, and why |
| `Window::drag_words(words)` | The words in the sign. Without them it has pictures and names alone. `language.drag_words()` has them ready, see [Ready words](Ready-words.md). |
| `Window::on_effect(message)` | Says what letting go does now, and `None` where nothing can go or where your program has said itself what happens, with `There::says` or `There::rests`. It comes before the message of the block that takes it. For a [list](List.md), [tabs](Tabs.md), [chips](Moving-chips.md) and the [navigation bar](Navigation-bar.md), when a hand has several effects. |
| `Window::drags(hand, there)` | What your program drags itself, see [above](#what-your-program-drags-itself) |
| `Window::drag_sign(false)` | No sign, for a program that has one of its own. `on_effect` goes on. |
| `look::Drag::no_words` | No sign for what comes out of this list. The pointer still says what happens. |

## What takes part

[Lists, tables](Moving-rows.md) and [trees](Tree.md), the titles of a table, the [task board](Task-board.md), [rules](Rules.md), [tabs](Tabs.md), the [grid](Grid.md), [chips](Moving-chips.md), the [navigation bar](Navigation-bar.md), the [calendar](Calendar.md) and every `goal`.

On a [board](Board.md) and a [timeline](Timeline.md) the thing itself goes along with the pointer, so there is no sign. The pointer says whether it can go there, and on a timeline whether it is copied.

## Keyboard and screen readers

Each way with the pointer has one with the keys, which the page of the block names: mostly Ctrl+X and Ctrl+V, or Alt with an arrow. Escape puts everything back. A screen reader gets the same words as the sign has.

## Take care

- Something that a program drags on its own is not in the sign. Make a `Hand` with `Hand::new(name)` when the drag begins, and give it to the goals.
- [Files of another program](Place-for-files.md) have no sign: the system says which files come, but not where the pointer is. With Wayland a window hears nothing of them.
- Nothing can be dragged out of the window into another program.
- Fingers are only tested in simulation.
