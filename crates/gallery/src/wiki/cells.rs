use iced::widget::text;
use rcubes::Element;
use rcubes::list::Keys;
use rcubes::table::{CellChoice, CellEvent, CellTyping, Cells, Column, Edit, Table, Width};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Of {
    Plant,
    Count,
}

struct Garden {
    beds: Vec<(String, u32)>,
    choice: CellChoice<usize, Of>,
    /// The cell that is being edited, what is typed so far, and whether it began with a letter.
    edit: Option<(usize, Of, String, bool)>,
}

#[derive(Debug, Clone)]
enum Message {
    Cell(CellEvent<usize, Of>),
    Typing(CellTyping<usize, Of>),
}

impl Garden {
    fn words(&self, row: usize, of: Of) -> String {
        match of {
            Of::Plant => self.beds[row].0.clone(),
            Of::Count => self.beds[row].1.to_string(),
        }
    }

    /// Takes a text into a cell, or says why not.
    fn set(&mut self, row: usize, of: Of, typed: &str) -> Result<(), &'static str> {
        match of {
            Of::Plant => self.beds[row].0 = typed.to_owned(),
            Of::Count => self.beds[row].1 = count(typed)?,
        }
        Ok(())
    }

    fn view(&self) -> Element<'_, Message> {
        let edit = self.edit.as_ref().map(|(row, of, typed, by_letter)| {
            let wrong = (*of == Of::Count).then(|| count(typed).err()).flatten();
            Edit::new(*row, *of, "New text", typed, Message::Typing)
                .at_end(*by_letter)
                .error(wrong)
        });
        let cells = Cells::new(&self.choice, |row, of| self.words(row, *of), Message::Cell);
        Table::new(
            "Beds",
            Keys::new(self.beds.len(), |row| row),
            self.choice.rows(),
            vec![
                Column::new(Of::Plant, "Plant", Width::REST),
                Column::new(Of::Count, "Count", Width::fixed(80.0)).right(),
            ],
            |row| self.beds[row].0.clone(),
            |row, of| text(self.words(row, *of)).into(),
        )
        .cells(cells.edit(edit))
        .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Cell(event) => {
                self.choice.follow(&event);
                match event {
                    CellEvent::Edit { row, column, typed } => {
                        let by_letter = typed.is_some();
                        let text = typed.unwrap_or_else(|| self.words(row, column));
                        self.edit = Some((row, column, text, by_letter));
                    }
                    CellEvent::Clear { rows, columns } => {
                        for (row, of) in pairs(&rows, &columns) {
                            // A count cannot be empty, so it stays.
                            let _ = self.set(row, of, "");
                        }
                    }
                    CellEvent::Paste { cells, .. } => {
                        for (row, of, text) in cells {
                            let _ = self.set(row, of, &text);
                        }
                    }
                    _ => {}
                }
            }
            Message::Typing(CellTyping::Typed(text)) => {
                if let Some(edit) = &mut self.edit {
                    edit.2 = text;
                }
            }
            Message::Typing(CellTyping::Drop) => self.edit = None,
            Message::Typing(CellTyping::Take { next }) => {
                if self.take() {
                    self.choice = CellChoice::one(next.0, next.1);
                }
            }
            Message::Typing(CellTyping::Left) => {
                self.take();
            }
            // It is out of sight. What was typed is still here.
            Message::Typing(_) => {}
        }
    }

    /// Whether the text could be taken. Else the edit stays, and says why.
    fn take(&mut self) -> bool {
        let Some((row, of, typed, by_letter)) = self.edit.take() else {
            return false;
        };
        let is_taken = self.set(row, of, &typed).is_ok();
        if !is_taken {
            self.edit = Some((row, of, typed, by_letter));
        }
        is_taken
    }
}

fn count(typed: &str) -> Result<u32, &'static str> {
    typed.trim().parse().map_err(|_| "A whole number, please")
}

fn pairs<'a>(rows: &'a [usize], columns: &'a [Of]) -> impl Iterator<Item = (usize, Of)> + 'a {
    rows.iter().flat_map(|row| columns.iter().map(move |of| (*row, *of)))
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::Modifiers;
use iced::keyboard::Key;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<Garden, Message> {
    let beds = [("Beans", 24), ("Carrots", 120), ("Leeks", 60), ("Peas", 48), ("Tomatoes", 9)];
    let garden = Garden {
        beds: beds.map(|(plant, count)| (plant.to_owned(), count)).into(),
        choice: CellChoice::one(1, Of::Plant),
        edit: None,
    };
    let update = |garden: &mut Garden, message| {
        garden.update(message);
        Task::none()
    };
    let mut rig = Rig::new(garden, |garden| framed(garden.view()), update, (300.0, 216.0));
    rig.named(Named::Tab);
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("cells", || {
        let mut rig = open();
        rig.named(Named::ArrowRight);
        rig.press(Key::Named(Named::ArrowDown), Modifiers::SHIFT);
        rig
    });
    shoot.take("cells-edit", || {
        let mut rig = open();
        rig.named(Named::ArrowRight);
        rig.write("12x");
        rig.frame();
        rig
    });
}

#[test]
fn a_count_has_to_be_a_number() {
    let mut rig = open();
    rig.named(Named::ArrowRight);
    rig.write("12x");
    rig.named(Named::Enter);
    assert_eq!((rig.app.beds[1].1, rig.app.edit.is_some()), (120, true));
    rig.named(Named::Backspace);
    rig.named(Named::Enter);
    assert_eq!((rig.app.beds[1].1, rig.app.edit.is_none()), (12, true));
    assert_eq!(rig.app.choice.cursor(), Some((&2, &Of::Count)));
    // The names go and the numbers stay.
    rig.press(Key::Character("a".into()), Modifiers::COMMAND);
    rig.named(Named::Delete);
    assert_eq!(rig.app.beds[2], (String::new(), 60));
}
