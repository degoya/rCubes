use iced::widget::text;
use rcubes::Element;
use rcubes::list::{self, Arrows, Chosen, Keys};
use rcubes::table::{self, Column, Table, Width};
use rcubes::text::shortened;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Of {
    House,
    Month(usize),
}

#[derive(Debug, Clone)]
enum Message {
    Row(list::Event<usize>),
    Column(table::Event<Of>),
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// How much water each house took in each month.
struct Water {
    houses: Vec<(&'static str, [u32; 12])>,
    chosen: Chosen<usize>,
    /// How wide the column of each month is.
    widths: [f32; 12],
}

impl Water {
    fn view(&self) -> Element<'_, Message> {
        let months = MONTHS.iter().enumerate();
        let months = months.map(|(at, month)| {
            let width = Width::fixed(self.widths[at]);
            Column::new(Of::Month(at), *month, width).right().unsorted()
        });
        let house = Column::new(Of::House, "House", Width::fixed(120.0)).unsorted().fixed_width();
        let cell = |row: usize, of: &Of| {
            let (house, water) = &self.houses[row];
            match of {
                Of::House => shortened(*house).into(),
                Of::Month(at) => text(water[*at]).into(),
            }
        };
        let keys = Keys::new(self.houses.len(), |row| row);
        let name = |row: usize| self.houses[row].0.to_owned();
        let columns = std::iter::once(house).chain(months).collect();
        Table::new("Water", keys, &self.chosen, columns, name, cell)
            // The houses stay, and the months scroll.
            .wide(1)
            .fixed_order()
            .on_event(Message::Row)
            .on_columns(Message::Column)
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Row(event) => {
                let keys = Keys::new(self.houses.len(), |row| row);
                self.chosen.follow(&event, Arrows::Choose, &keys);
            }
            Message::Column(table::Event::Width(Of::Month(at), width)) => {
                self.widths[at] = width.unwrap_or(64.0);
            }
            Message::Column(_) => {}
        }
    }
}

// Below: only for the picture and the test.

use iced::keyboard::{Key, Modifiers, key::Named};
use iced::Task;
use rcubes::access::{self, Role};
use rcubes_test::Rig;

use super::{Shoot, framed};

const HOUSES: [&str; 7] = [
    "Mill Lane 1",
    "Mill Lane 3",
    "Mill Lane 5",
    "Station Road 2",
    "Station Road 4",
    "Church Square 1",
    "Church Square 2",
];

fn open() -> Rig<Water, Message> {
    let water = |house: usize| std::array::from_fn(|month| {
        // Invented, with more of it in summer.
        8 + (house * 7 + month * 5) as u32 % 6 + 6 - (month as i32 - 6).unsigned_abs()
    });
    let houses = HOUSES.iter().enumerate();
    let app = Water {
        houses: houses.map(|(at, house)| (*house, water(at))).collect(),
        chosen: Chosen::one(2),
        widths: [64.0; 12],
    };
    let update = |app: &mut Water, message| {
        app.update(message);
        Task::none()
    };
    Rig::new(app, |app| framed(app.view()), update, (520.0, 270.0))
}

/// The months in the middle of the year are in sight.
fn moved() -> Rig<Water, Message> {
    let mut rig = open();
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    for _ in 0..4 {
        rig.named(Named::ArrowRight);
    }
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("wide-table", open);
    shoot.take("wide-table-moved", moved);
}

#[test]
fn the_months_move_and_the_houses_stay() {
    let mut rig = open();
    let place = |rig: &mut Rig<Water, Message>, title: &str| {
        let nodes = rig.result(access::tree()).unwrap_or_default().into_iter();
        let mut titles = nodes.filter(|node| node.info.role == Role::Column);
        titles.find(|node| node.info.label == title).expect("a title").bounds
    };
    let (house, january) = (place(&mut rig, "House"), place(&mut rig, "Jan"));
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::COMMAND);
    assert_eq!(place(&mut rig, "House"), house);
    assert!(place(&mut rig, "Jan").x < january.x);
    let december = place(&mut rig, "Dec");
    assert!(december.x + december.width <= 520.0, "{december:?}");
}
