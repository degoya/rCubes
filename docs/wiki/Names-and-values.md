# Names and values

A table that somebody adds to: the heads of a request, variables, what a program has stored. What is typed in the empty last row becomes a new pair. Pairs are switched off with a tick, moved and removed.

| Light | Dark |
| --- | --- |
| ![Four heads of a request. One is switched off, one has a hidden value, and one name is there twice, which a sign and words below the table say](pictures/pairs-light.png) | ![The same in dark colours](pictures/pairs-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/pairs-high-contrast.png) | ![The same in light high contrast](pictures/pairs-high-contrast-light.png) |

A name that the program does not take stays in its field and says why:

| Light | Dark |
| --- | --- |
| ![In the last row stands "Accept", with "This name is there twice" below it](pictures/pairs-new-light.png) | ![The same in dark colours](pictures/pairs-new-dark.png) |

```rust
use rcubes::Element;
use rcubes::pairs::{Change, Event, New, Of, Pair, Pairs, State, Words};

struct Head {
    key: u32,
    name: String,
    value: String,
    is_on: bool,
}

struct Request {
    heads: Vec<Head>,
    /// The key of the next new head.
    next: u32,
    shows_secrets: bool,
    state: State<u32>,
}

impl Request {
    fn view(&self) -> Element<'_, Event<u32>> {
        let heads = self.heads.iter().map(|head| {
            let pair = Pair::new(head.key, &head.name, &head.value)
                .on(head.is_on)
                .wrong(self.wrong(head.key, &head.name));
            if head.name == "Authorization" {
                pair.secret(self.shows_secrets)
            } else {
                pair
            }
        });
        Pairs::new("Heads", words(), heads, self.next, &self.state, |event| {
            event
        })
        .into()
    }

    /// What the program has against a name.
    fn wrong(&self, key: u32, name: &str) -> Option<&'static str> {
        let is_other = |head: &&Head| head.key != key && head.name == name;
        if name.is_empty() {
            Some("The name is missing")
        } else {
            let other = self.heads.iter().find(is_other);
            other.map(|_| "This name is there twice")
        }
    }

    fn update(&mut self, event: Event<u32>) {
        match self.state.update(event) {
            Some(Change::Write { texts, ticks, new }) => {
                // What somebody types is refused at once. What comes from the clipboard is marked.
                if let Some((key, Of::Name, name)) = self.state.typed()
                    && let Some(why) = self.wrong(*key, name)
                {
                    self.state.refuse(why);
                    return;
                }
                for (key, of, text) in texts {
                    self.change(key, |head| match of {
                        Of::Name => head.name = text,
                        Of::Value => head.value = text,
                    });
                }
                for (key, is_on) in ticks {
                    self.change(key, |head| head.is_on = is_on);
                }
                for one in new {
                    self.add(one);
                }
            }
            Some(Change::Turn { keys, on }) => {
                for key in keys {
                    self.change(key, |head| head.is_on = on);
                }
            }
            Some(Change::Move { keys, place }) => {
                place.bring(&mut self.heads, &keys, |head| head.key);
            }
            Some(Change::Remove(keys)) => self.heads.retain(|head| !keys.contains(&head.key)),
            Some(Change::Show { shown, .. }) => self.shows_secrets = shown,
            _ => {}
        }
    }

    fn change(&mut self, key: u32, change: impl FnOnce(&mut Head)) {
        if let Some(head) = self.heads.iter_mut().find(|head| head.key == key) {
            change(head);
        }
    }

    fn add(&mut self, New { name, value, on }: New) {
        self.heads.push(Head {
            key: self.next,
            name,
            value,
            is_on: on,
        });
        self.next += 1;
    }
}

fn words() -> Words {
    Words {
        name: "Name".to_owned(),
        value: "Value".to_owned(),
        on: "On".to_owned(),
        off: "Off".to_owned(),
        new: "New name".to_owned(),
        tools: "Change heads".to_owned(),
        up: "Move up".to_owned(),
        down: "Move down".to_owned(),
        remove: "Remove".to_owned(),
        more: "More".to_owned(),
        secret: ["Show", "hidden", "Hide"].map(str::to_owned),
    }
}
```

The program keeps the pairs and the `State`. It gives each `Event` to `State::update` and does the `Change` that may come of it.

## Settings

| Call | What it does |
| --- | --- |
| `Pair::new(key, name, value)` | A pair. The program knows it by its key, because two may have the same name. |
| `.on(bool)` | Whether it counts, else it is only kept |
| `.wrong(Option<words>)` | A sign at the name, and the words below the table while the cursor is there. Nothing is changed by that. |
| `.secret(shown)` | The value is a secret, and `shown` says whether it is to be seen |
| `Pairs::new(label, words, pairs, next, &state, on_event)` | The table. `next` is the key that the next new pair gets. `Words` are all words that it needs. |
| `.ticks(bool)` | Without it there is no column with ticks |
| `.density(Density)` | How high the controls are. A row is 4 higher. |
| `.look(look::List)`, `.head(look::Head)`, `.cells(look::Cells)` | Rows, head and the cell of the cursor look as the program says |

| `State` | |
| --- | --- |
| `State::at(key, Of::Name)` | The cursor is on the name of this pair. `State::default()` is nowhere. |
| `State::update(event)` | Does what an event asks for and gives back the `Change` for the program |
| `State::typed()` | Right after that: the key, the part and the text, if somebody has typed it |
| `State::refuse(words)` | What was typed is not taken. It is back in its field and says why. |
| `State::cursor()` | The pair where the cursor is |

## What the program does

| `Change` | When |
| --- | --- |
| `Write { texts, ticks, new }` | texts were typed, emptied or put in. The first `New` pair gets the key `next`, the others keys of their own. |
| `Turn { keys, on }` | pairs are switched on or off |
| `Show { key, shown }` | a secret is to be seen, or no longer |
| `Move { keys, place }` | pairs go to another place. `place.bring` does it. |
| `Remove(keys)` | pairs are to go |
| `Menu { key, at }` | a right click or the menu key, for a [menu](Menu.md) of the program |

## Keyboard

The keys are those of [cells](Cells.md), and these:

| Key | What happens |
| --- | --- |
| Alt with Up or Down, on a Mac Option | moves the chosen pairs |
| Space, Enter on a tick | switches a pair on or off |
| Tab | leads to the tick and the button in the row, then to the buttons below the table |

## Take care

- Two ways to say that a name is wrong: `State::refuse` keeps it in its field, `.wrong` marks a pair that is there. What comes from the clipboard cannot be refused, so mark it. Neither loses what was typed.
- When a new pair gets another key than `next`, the cursor is lost.
- Several lines come from a table or from any text with a tab between name and value. Empty lines are left out.
- A hidden secret is neither copied nor read out, and neither Delete nor cutting empties it. Its field shows dots, too.
- Pairs are not dragged, because the pointer chooses several cells. The buttons and the keys move them.
