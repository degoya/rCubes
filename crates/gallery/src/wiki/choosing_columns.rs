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

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, shows};

fn open() -> Rig<App, Message> {
    let app = App {
        columns: USUAL.to_vec(),
        menu: false,
        chooser: None,
        chosen: Chosen::one(0),
    };
    let update = |app: &mut App, message| {
        app.update(message);
        Task::none()
    };
    Rig::new(app, App::view, update, (400.0, 330.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("choosing-columns-menu", || {
        let mut rig = open();
        rig.app.update(Message::Menu(true));
        rig.frame();
        rig
    });
    shoot.all_looks("choosing-columns", || {
        let mut rig = open();
        rig.app.update(Message::More);
        rig.frame();
        rig.named(Named::ArrowDown);
        rig
    });
}

#[test]
fn ok_takes_what_the_dialog_shows_and_cancel_drops_it() {
    let mut rig = open();
    for (way, there) in [(Message::Cancel, true), (Message::Take, false)] {
        rig.app.update(Message::More);
        rig.frame();
        // The keyboard is on the list: the size goes.
        rig.named(Named::ArrowDown);
        rig.press(iced::keyboard::Key::Named(Named::Enter), Default::default());
        rig.app.update(way);
        rig.frame();
        assert_eq!(shows(&mut rig, "Size"), there);
    }
}
