use std::collections::BTreeSet;

use iced::widget::text;
use rcubes::Element;
use rcubes::list::{Arrows, Chosen, Event, Keys};
use rcubes::table::{Column, Table, Width};
use rcubes::tree::{Level, open_rows};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Of {
    Work,
    Days,
}

/// What it is, how deep it stands, and how many days it takes.
const WORK: [(&str, usize, u32); 7] = [
    ("House", 0, 95),
    ("Ground", 1, 20),
    ("Roof", 1, 32),
    ("Beams", 2, 14),
    ("Tiles", 2, 18),
    ("Garden", 0, 12),
    ("Fence", 1, 4),
];

struct Plan {
    open: BTreeSet<usize>,
    chosen: Chosen<usize>,
}

impl Plan {
    /// The rows that are to be seen.
    fn shown(&self) -> Vec<usize> {
        open_rows(WORK.len(), |at| WORK[at].1, |at| self.open.contains(&at))
    }

    fn view(&self) -> Element<'_, Event<usize>> {
        let shown = self.shown();
        let [keys, names, cells, levels] = std::array::from_fn(|_| shown.clone());
        let has_more = |at: usize| WORK.get(at + 1).is_some_and(|next| next.1 > WORK[at].1);
        Table::new(
            "Work",
            Keys::new(shown.len(), move |row| keys[row]),
            &self.chosen,
            vec![
                Column::new(Of::Work, "Work", Width::REST),
                Column::new(Of::Days, "Days", Width::fixed(70.0)).right(),
            ],
            move |row| WORK[names[row]].0.to_owned(),
            move |row, of| {
                let (name, _, days) = WORK[cells[row]];
                match of {
                    Of::Work => text(name).into(),
                    Of::Days => text(days).into(),
                }
            },
        )
        .tree(move |row| {
            let at = levels[row];
            let open = has_more(at).then(|| self.open.contains(&at));
            let depth = WORK[at].1;
            Level { depth, open }
        })
        .on_event(|event| event)
        .into()
    }

    fn update(&mut self, event: Event<usize>) {
        let shown = self.shown();
        let keys = Keys::new(shown.len(), |row| shown[row]);
        self.chosen.follow(&event, Arrows::Choose, &keys);
        match event {
            Event::Turn { key, open: true } => {
                self.open.insert(key);
            }
            Event::Turn { key, open: false } => {
                self.open.remove(&key);
            }
            _ => {}
        }
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<Plan, Event<usize>> {
    let plan = Plan {
        open: [0, 2].into(),
        chosen: Chosen::one(2),
    };
    let update = |plan: &mut Plan, event| {
        plan.update(event);
        Task::none()
    };
    let mut rig = Rig::new(plan, |plan| framed(plan.view()), update, (300.0, 244.0));
    rig.named(Named::Tab);
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("nested", open);
}

#[test]
fn the_arrows_open_and_close() {
    let mut rig = open();
    rig.named(Named::ArrowLeft);
    assert_eq!(rig.app.shown(), [0, 1, 2, 5]);
    rig.named(Named::ArrowRight);
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.chosen.cursor(), Some(&3));
}
