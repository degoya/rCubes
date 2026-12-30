# Choosing columns

Which columns a [Table](Table.md) shows and in which order: quickly in a menu, or in a dialog.

| Light | Dark |
| --- | --- |
| ![A dialog over a table. Its list has four columns with a tick for each that is shown; below it are two arrows and "Standard columns", in light colours](pictures/choosing-columns-light.png) | ![The same in dark colours](pictures/choosing-columns-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/choosing-columns-high-contrast.png) | ![The same in light high contrast](pictures/choosing-columns-high-contrast-light.png) |

The menu has a tick for each column and stays open, so that somebody can turn several:

| Light | Dark |
| --- | --- |
| ![A menu below the button "Columns", with ticks at Name, Size and Changed and none at Owner, in light colours](pictures/choosing-columns-menu-light.png) | ![The same in dark colours](pictures/choosing-columns-menu-dark.png) |

```rust
use iced::Fill;
use iced::widget::{column, text};
use rcubes::Element;
use rcubes::float::{Entry, Item, Menu};
use rcubes::focus::Window;
use rcubes::input;
use rcubes::layout::{Buttons, dialog, over};
use rcubes::list::{Chosen, Keys};
use rcubes::table::{
    Choice, Chooser, ChooserEvent, ChooserWords, Column, Event, Table, Width, choose_columns,
    column_items,
};
use rcubes::theme::space;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Of {
    Name,
    Size,
    Changed,
    Owner,
}

/// What the table shows as long as nobody has changed it.
const USUAL: [(Of, bool); 4] = [
    (Of::Name, true),
    (Of::Size, true),
    (Of::Changed, true),
    (Of::Owner, false),
];

fn choices(columns: &[(Of, bool)]) -> Vec<Choice<Of>> {
    let choice = |(of, shown): &(Of, bool)| match of {
        // A row without its name says nothing.
        Of::Name => Choice::new(*of, "Name", true).fixed(),
        Of::Size => Choice::new(*of, "Size", *shown),
        Of::Changed => Choice::new(*of, "Changed", *shown),
        Of::Owner => Choice::new(*of, "Owner", *shown),
    };
    columns.iter().map(choice).collect()
}

struct App {
    /// All columns in their order, and whether the table shows them.
    columns: Vec<(Of, bool)>,
    menu: bool,
    /// What the dialog has changed so far.
    chooser: Option<Chooser<Of>>,
    chosen: Chosen<usize>,
}

#[derive(Debug, Clone)]
enum Message {
    Column(Event<Of>),
    Menu(bool),
    Show(Of, bool),
    More,
    Chooser(ChooserEvent),
    Take,
    Cancel,
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            // A right click on a title.
            Message::Column(Event::Menu { .. }) => self.menu = true,
            Message::Column(_) => {}
            Message::Menu(open) => self.menu = open,
            Message::Show(of, shown) => {
                for column in &mut self.columns {
                    if column.0 == of {
                        column.1 = shown;
                    }
                }
            }
            Message::More => {
                let chooser = Chooser::new(choices(&self.columns));
                self.chooser = Some(chooser.usual(choices(&USUAL)));
            }
            Message::Chooser(event) => {
                if let Some(chooser) = &mut self.chooser {
                    chooser.update(event);
                }
            }
            Message::Take => {
                if let Some(chooser) = self.chooser.take() {
                    let columns = chooser.choices().map(|one| (one.id, one.shown));
                    self.columns = columns.collect();
                }
            }
            Message::Cancel => self.chooser = None,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let page = column![self.button(), self.table()].spacing(space::SMALL);
        let page = page.padding(space::MEDIUM).width(Fill).height(Fill);
        let dialog = self.chooser.as_ref().map(|chooser| {
            let words = ChooserWords::new("Columns", "Move up", "Move down");
            let words = words.usual("Standard columns");
            let list = choose_columns(words, chooser, Message::Chooser).height(128);
            let buttons = Buttons::new()
                .accept("OK", Some(Message::Take))
                .cancel("Cancel", Message::Cancel);
            let dialog = dialog("Columns", list).buttons(buttons);
            dialog.close("Close", Message::Cancel).width(320.0)
        });
        Window::new(over(page, dialog)).into()
    }

    /// The button that opens the menu, because nobody sees that a right click does.
    fn button(&self) -> Element<'_, Message> {
        let items = self.menu.then(|| {
            let mut items = column_items(&choices(&self.columns), Message::Show);
            let more = Entry::new("&More...", Some(Message::More));
            items.extend([Item::Line, more.into()]);
            items
        });
        let button = input::button("Columns", Some(Message::Menu(true))).stop();
        let button = button.expanded(self.menu);
        Menu::new(button, "Columns", items, Message::Menu(false)).into()
    }

    fn table(&self) -> Element<'_, Message> {
        let shown = self.columns.iter().filter(|(_, shown)| *shown);
        let columns = shown.map(|(of, _)| match of {
            Of::Name => Column::new(*of, "Name", Width::REST),
            Of::Size => Column::new(*of, "Size", Width::fixed(56.0)).right(),
            Of::Changed => Column::new(*of, "Changed", Width::fixed(88.0)),
            Of::Owner => Column::new(*of, "Owner", Width::fixed(72.0)),
        });
        let cell = |row: usize, of: &Of| {
            let (name, size, changed, owner) = FILES[row];
            text(match of {
                Of::Name => name,
                Of::Size => size,
                Of::Changed => changed,
                Of::Owner => owner,
            })
            .into()
        };
        let keys = Keys::new(FILES.len(), |row| row);
        let name = |row: usize| FILES[row].0.to_owned();
        Table::new("Files", keys, &self.chosen, columns.collect(), name, cell)
            .on_columns(Message::Column)
            .into()
    }
}

const FILES: [(&str, &str, &str, &str); 3] = [
    ("garden.jpg", "2.1 MB", "3 May", "Erika"),
    ("plan.pdf", "340 KB", "9 June", "Max"),
    ("seeds.txt", "2 KB", "1 April", "Erika"),
];
```

## Settings

| Call | What it does |
| --- | --- |
| `Choice::new(id, name, shown)` | A column, its name in the menu and in the dialog, and whether the table shows it |
| `.fixed()` | The table always shows it |
| `column_items(choices, message)` | The entries for a [Menu](Menu.md). The message gets the column and whether it is to be shown. |
| `Chooser::new(choices)` | What the dialog changes. Make it when the dialog opens and keep it as long. |
| `.usual(choices)` | What the button "Standard columns" brings back. Without it there is no such button. |
| `Chooser::update(event)` | Does what somebody did in the dialog. The event is a `ChooserEvent`. |
| `Chooser::choices()`, `Chooser::shown()` | All columns in their order, or only the ids of those to show |
| `Chooser::go_to(id)` | Puts the keyboard on this column, such as the one whose title was clicked |
| `Chooser::cursor()` | The column the keyboard is on, for something of your own below the list, such as its width |
| `choose_columns(words, chooser, message)` | A `ChooserView`: the list with its buttons, for the content of a [Dialog](Dialog.md) |
| `ChooserWords::new(label, up, down)`, `.usual(words)` | The words in your language |
| `.height(length)`, `.density(Density)` | How high the list is, 240 without a call, and how high its rows |
| `.look(look::Chooser)` | Your own style, see [Look of your program](Look-of-your-program.md) |

## Keyboard

| Key in the list | What happens |
| --- | --- |
| Up, Down, Home, End, letters | go to another column |
| Space, Enter | show the column, or hide it |
| Alt+Up, Alt+Down | move it by one |
| Alt+Home, Alt+End | move it to the top or to the end |

Tab goes on to the two arrows, which move the column that is chosen in the list.

## Take care

- The last column that is left cannot be hidden, or there would be no title to click any more. Its checkbox is grey then.
- Nothing changes in the table before OK. The menu changes it at once.
- A right click on a title sends `Event::Menu`. Nobody sees that it does, so give the same menu a button, as above.
- Saving the columns is up to your program. When a new version has more columns, put them into the choices, hidden.
- With a mouse a row is dragged to its place, with a finger after it rested on the row for a moment.
