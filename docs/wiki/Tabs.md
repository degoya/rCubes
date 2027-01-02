# Tabs

Titles of pages, of which one shows. They can be closed and moved.

| Light | Dark |
| --- | --- |
| ![Five tabs with their crosses. Invitation is chosen, has a bar below it and the ring of the keyboard, in light colours](pictures/tabs-light.png) | ![The same in dark colours](pictures/tabs-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/tabs-high-contrast.png) | ![The same in light high contrast](pictures/tabs-high-contrast-light.png) |

```rust
use rcubes::Element;
use rcubes::tabs::{Tab, Tabs};

#[derive(Debug, Clone)]
enum Message {
    Show(u32),
    Close(u32),
    Move(u32, usize),
}

struct Letters {
    /// The number of each letter, which stays, and its title.
    open: Vec<(u32, String)>,
    shown: u32,
}

impl Letters {
    fn view(&self) -> Element<'_, Message> {
        let tab = |(number, title): &(u32, String)| Tab::new(*number, title);
        let tabs = self.open.iter().map(tab).collect();
        Tabs::new("Open letters", tabs, self.shown, Message::Show)
            .on_close("Close", Message::Close)
            .on_move(Message::Move)
            .more("All open letters")
            .into()
    }

    fn update(&mut self, message: Message) {
        let at = |open: &[(u32, String)], letter| open.iter().position(|(one, _)| *one == letter);
        match message {
            Message::Show(letter) => self.shown = letter,
            Message::Close(letter) => {
                let Some(from) = at(&self.open, letter) else {
                    return;
                };
                self.open.remove(from);
                // The next one takes its place, or the last one.
                let next = self.open.get(from).or(self.open.last());
                if let Some((next, _)) = next.filter(|_| self.shown == letter) {
                    self.shown = *next;
                }
            }
            Message::Move(letter, to) => {
                if let Some(from) = at(&self.open, letter) {
                    let letter = self.open.remove(from);
                    self.open.insert(to, letter);
                }
            }
        }
    }
}
```

Your program keeps the tabs, their order and which one is chosen, and shows the page below them itself.

With `.more(words)` the tabs stay in one line. When not all have room, a button behind them shows the list of all. The chosen tab always shows. Without `.more` they go on in a second line.

| Light | Dark |
| --- | --- |
| ![Two of the five tabs have room. The list behind them is open and shows all of them, the chosen one has a tick, in light colours](pictures/tabs-more-light.png) | ![The same in dark colours](pictures/tabs-more-dark.png) |

A tab is dragged to its new place. A bar shows where it will go:

| Light | Dark |
| --- | --- |
| ![The tab Harbour is dragged, and a bar stands behind the tab Rent, in light colours](pictures/tabs-move-light.png) | ![The same in dark colours](pictures/tabs-move-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `Tabs::new(label, tabs, chosen, on_select)` | The label says what all tabs are for. Nobody sees it. `chosen` is the key of the tab whose page shows. |
| `Tab::new(key, title)` | The key tells the tab from the others and stays the same when the title changes |
| `.on_close(words, message)` | Lets tabs be closed. The words explain the cross. |
| `.on_close_without_cross(message)` | The same with the middle button and Delete alone |
| `.on_move(message)` | Lets tabs be moved. The message gets the key and the number that the tab has then. |
| `.goals(hand, takes, message)` | Tabs take rows that are dragged out of a list, see [Moving rows](Moving-rows.md). `takes` says for each key whether it can take what is in the hand now. |
| `.on_menu(message)` | A right click on a tab, and the menu key. Show your own [Menu](Menu.md) then. |
| `.more(words)` | One line, with a list of all tabs when not all have room |
| `.on_more(words, message)` | The same, but your program shows the list |
| `.width(Length)` | All there is without a call |
| `.density(Density)` | The height, see [Distances and density](Distances-and-density.md) |
| `.look(look::Tabs)` | Your own style and distances, see [Look of your program](Look-of-your-program.md). `look::Tabs::areas()` is for the areas in the header of a window, see [Settings in cards](Settings-in-cards.md). |

For one tab:

| Call | What it does |
| --- | --- |
| `.icon(icon)` | A picture before the title |
| `.sign(element)` | Something else before the title that only shows, such as a count. A button has no place there. |
| `.hint(words)` | Explains the tab while the pointer rests on it |
| `.whole(words)` | What the hint says when the title is shortened, such as a path. Else it says the whole title. |
| `.fixed()` | This tab cannot be closed |
| `.style(style)` | Painted in another way than the others |

## Keyboard

All tabs together are one stop.

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the tabs and on |
| Left, Right, Up, Down | choose the tab before or behind |
| Home, End | choose the first or the last tab |
| Ctrl and Left or Right, on a Mac Cmd | move the chosen tab |
| Ctrl and Home or End, on a Mac Cmd | move it to the beginning or the end |
| Delete | closes the chosen tab |
| Enter, Space, F4, Alt+Down | open the list of all tabs, when not all have room |
| Menu key, Shift+F10 | ask for the menu of the chosen tab |
| Escape | ends a drag as if it had not been |

Ctrl+Tab should work in the whole window and not only here, so it belongs to your program. `tabs::turn` finds the next tab.

## Take care

- When the chosen tab is closed, choose another one, as in the example.
- A tab is chosen when the button comes up. A press that goes on is a drag.
- The mark of the drag shows only where letting go changes something. Beside the row nothing happens.
- The arrows choose at once. When a page costs much to build, build it a little later.
- A title is shortened when it is wider than 200. The hint says all of it then.
- The cross is no stop of its own, Delete does the same.
