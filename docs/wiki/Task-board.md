# Task board

Cards in columns, such as tasks that are open, begun and done. Somebody moves them with the mouse, a finger or the keyboard, within a column and from one to another.

| Light | Dark |
| --- | --- |
| ![Three columns, Open, In work and Done. The card Measure the kitchen is on its way to the end of Done. In work has a sign and 3 / 2](pictures/kanban-light.png) | ![The same in dark colours](pictures/kanban-dark.png) |
| ![The same in high contrast](pictures/kanban-high-contrast.png) | ![The same in high contrast on light ground](pictures/kanban-high-contrast-light.png) |

Your program keeps the columns and the cards in their order, and one `State` beside them. `State::update` takes each event and gives a `Change` when there is something to do. `Move::bring` does the usual one in your data; a program with a server or a database does it there.

```rust
use iced::Task;
use iced::widget::column;
use rcubes::Element;
use rcubes::kanban::{Change, Event, Kanban, Lane, State, Words};
use rcubes::list::Keys;
use rcubes::text::{Size, muted, shortened};

#[derive(Clone)]
struct Work {
    number: u32,
    title: &'static str,
    who: &'static str,
}

struct Column {
    name: &'static str,
    cards: Vec<Work>,
    /// So many cards are meant to be in it.
    limit: Option<usize>,
    open: bool,
}

struct App {
    columns: Vec<Column>,
    state: State<&'static str, u32>,
}

#[derive(Debug, Clone)]
enum Message {
    Board(Event<&'static str, u32>),
}

impl App {
    fn work(&self, number: u32) -> &Work {
        let mut all = self.columns.iter().flat_map(|column| &column.cards);
        all.find(|work| work.number == number).expect("a card")
    }
}

fn view(app: &App) -> Element<'_, Message> {
    let words = Words {
        fold: ["Fold".to_owned(), "Unfold".to_owned()],
        over: "More than planned".to_owned(),
        empty: "Nothing here".to_owned(),
    };
    let lanes = app.columns.iter().map(|one| {
        let cards = Keys::new(one.cards.len(), |row| one.cards[row].number);
        Lane::new(one.name, one.name, cards)
            .limit(one.limit)
            .open(one.open)
    });
    Kanban::new(
        "Work on the house",
        words,
        lanes,
        &app.state,
        |card| app.work(*card).title.to_owned(),
        |card| {
            let work = app.work(*card);
            let who = shortened(work.who).size(Size::Note).style(muted);
            column![shortened(work.title), who].into()
        },
        Message::Board,
    )
    // What is done stays done.
    .may(|card, lane| *lane != "Open" || !is_done(app, *card))
    .into()
}

fn is_done(app: &App, card: u32) -> bool {
    let done = &app.columns[2].cards;
    done.iter().any(|work| work.number == card)
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    let Message::Board(event) = message;
    match app.state.update(event) {
        Some(Change::Move(to)) => {
            let is_done = to.bring(
                &mut app.columns,
                |one| one.name,
                |one| &mut one.cards,
                |work| work.number,
            );
            let cards = app.columns.iter().find(|one| one.name == to.to);
            let cards = cards.map_or(&[][..], |one| &one.cards);
            let at = cards.iter().position(|work| work.number == to.card);
            if let Some(at) = at.filter(|_| is_done) {
                let (title, of) = (cards[at].title, cards.len());
                let words = format!("{title} is now in {}, {} of {of}", to.to, at + 1);
                app.state.tell(words);
            }
        }
        Some(Change::Fold { lane, open }) => {
            for one in &mut app.columns {
                if one.name == lane {
                    one.open = open;
                }
            }
        }
        // `Change::Open` and `Change::Menu`: a window and a menu for the card.
        _ => {}
    }
    Task::none()
}
```

For things that lie freely beside each other there is the [Board](Board.md).

## Settings

| Setting | Effect |
| --- | --- |
| `Kanban::new(label, words, lanes, state, name, card, on_event)` | The label says what it is. `name` gives the words of a card, `card` builds what is on it. |
| `.may(may)` | Whether a card may go to another column. One that does not take it shows no place for it. Within its column a card always moves. |
| `.card_height(points)` | How high a card is, with the 8 between it and the next one. Without it 64, for two lines. |
| `.lane_width(points)` | The least width of a column, else 240. With more room they share it, with less they scroll to the side. |
| `.look(look::List)` | How the cards look, see [Look of your program](Look-of-your-program.md) |
| `.id(id)` | A name of its own, for two with the same label in one window |

| `Lane` | A column |
| --- | --- |
| `Lane::new(key, title, cards)` | The keys of its cards in their order. Leave out what a filter hides. |
| `.limit(Some(count))` | Shows `3 / 5`, and a sign when there are more. It refuses nothing; `Kanban::may` does. |
| `.open(bool)` | It can be folded, and whether it is open. Without it there is no button. |
| `.beside(build)` | Something at the end of its head, such as a button for a new card |
| `.foot(build)` | Something below its cards that scrolls with them |
| `.heights(heights)` | How high its cards are, if not all the same |

`Words` has the few words of the board: for the button that folds and unfolds, for too many cards and for an empty column.

## What happens

| `Change` | What is to do |
| --- | --- |
| `Change::Move` | A `Move`: the `card` goes from one column to another, or within one, to a `place` beside another card |
| `Change::Open` | A double click, or Enter |
| `Change::Menu` | A right click or the menu key, with the place for a menu |
| `Change::Fold` | A column is to be folded or opened |

`State::tell` says what was done to whoever cannot see it, in your words: "Paint the door is now in Done". `State::chosen` is the card with the keyboard, `State::choose` chooses one and brings it into sight in its column, `State::held` is the one on its way.

## Keyboard

| Key | What happens |
| --- | --- |
| Up, Down, Home, End, letters | another card in the column, as in a [list](List.md) |
| Left, Right | to the next open column |
| Alt+Up, Alt+Down, Alt+Home, Alt+End | the card moves in its column |
| Alt+Left, Alt+Right | the card goes to the next open column that takes it |
| Ctrl+X, Ctrl+V | takes the card, and puts it behind the one that is chosen in any column |
| Escape | puts it back, also while the mouse drags |

On a Mac it is the command key in place of Ctrl.

## Take care

- Only the cards in sight are built, so a column may have a hundred thousand.
- One card is chosen at a time, and one moves at a time.
- Near an edge the column scrolls on its own while a card is dragged, and near a side the columns do.
- A finger has to rest on a card for half a second to take it. One that moves at once scrolls: up and down the cards, to the side the columns.
- A folded column takes a card from the pointer, at its end. The keyboard goes past it.
- When your program refuses a `Move`, the card stays where it was, and so does the keyboard. Nothing is lost. A program that does it only later, such as after a server has answered, should show the card in its new place at once.
- `Move::bring` says whether it moved the card. It did not when the card or its column is gone by then.
- Say with `State::tell` also the place, as the example does. A screen reader does not say the same words twice.
- It fills the room that it gets. Give it a height in something that scrolls.
- Fingers are only tested in simulation.
