//! What a table remembers whose cells are texts: the cursor, and a text that is being typed until the program
//! has it.

use iced_core::{Font, Length, Theme, text};
use iced_widget::{Column, Row, Space};

use crate::Element;
use crate::table::{CellChoice, CellEvent, CellTyping};
use crate::text::{Cut, Size, shortened};
use crate::theme::space;

/// Stands for a text that is hidden, always as long, so that it does not tell how long the text is.
pub(crate) const DOTS: &str = "••••••••";

/// Two lines in the size of a note.
const TWO_LINES: f32 = 37.0;

/// A text on its way into a cell.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Typed<Row, Of, With> {
    pub row: Row,
    pub of: Of,
    pub text: String,
    before: String,
    /// It began with a letter, so nothing is marked in the field.
    pub at_end: bool,
    /// Why the program did not take it.
    pub error: Option<String>,
    /// What the block has to know when it is taken.
    pub with: With,
}

#[derive(Debug, Clone)]
pub(crate) struct Sheet<Row, Of, With = ()> {
    pub choice: CellChoice<Row, Of>,
    pub edit: Option<Typed<Row, Of, With>>,
    /// What the program got last, in case that it refuses it.
    taken: Option<Typed<Row, Of, With>>,
}

impl<Row: Ord + Clone, Of, With> Default for Sheet<Row, Of, With> {
    fn default() -> Self {
        Self {
            choice: CellChoice::default(),
            edit: None,
            taken: None,
        }
    }
}

impl<Row: Ord + Clone, Of: Clone + PartialEq, With: Clone> Sheet<Row, Of, With> {
    /// Something new happens, so what was taken before can no longer be refused.
    pub fn forget(&mut self) {
        self.taken = None;
    }

    /// A text that was refused keeps the cursor.
    pub fn is_held(&self) -> bool {
        self.edit.as_ref().is_some_and(|edit| edit.error.is_some())
    }

    pub fn go(&mut self, row: Row, of: Of) {
        if !self.is_held() {
            self.choice = CellChoice::one(row, of);
        }
    }

    pub fn follow(&mut self, event: &CellEvent<Row, Of>) {
        if !self.is_held() {
            self.choice.follow(event);
        }
    }

    /// Begins with the text of a cell, or with what was typed in place of it. Gives back a text that was
    /// still on its way into another cell.
    pub fn begin(
        &mut self,
        (row, of): (Row, Of),
        before: String,
        typed: Option<String>,
        with: With,
    ) -> Option<Typed<Row, Of, With>> {
        if self.is_held() {
            return None;
        }
        self.go(row.clone(), of.clone());
        let is_here = |edit: &Typed<Row, Of, With>| edit.row == row && edit.of == of;
        let other = match self.edit.take() {
            Some(edit) if is_here(&edit) && typed.is_none() => {
                self.edit = Some(edit);
                return None;
            }
            Some(edit) if !is_here(&edit) => Some(edit),
            _ => None,
        };
        self.edit = Some(Typed {
            row,
            of,
            at_end: typed.is_some(),
            text: typed.unwrap_or_else(|| before.clone()),
            before,
            error: None,
            with,
        });
        other.and_then(|edit| self.took(edit))
    }

    /// What somebody does in the field. Gives back the text when it is to be taken and is another one.
    pub fn typing(&mut self, typing: CellTyping<Row, Of>) -> Option<Typed<Row, Of, With>> {
        match typing {
            CellTyping::Typed(text) => {
                if let Some(edit) = &mut self.edit {
                    edit.text = text;
                    edit.error = None;
                }
                None
            }
            CellTyping::Drop => {
                self.edit = None;
                None
            }
            CellTyping::Take { next: (row, of) } => {
                let edit = self.edit.take()?;
                self.go(row, of);
                self.took(edit)
            }
            CellTyping::Left => {
                let edit = self.edit.take()?;
                self.took(edit)
            }
            // It is out of sight. What was typed is still here.
            CellTyping::Gone => None,
        }
    }

    fn took(&mut self, edit: Typed<Row, Of, With>) -> Option<Typed<Row, Of, With>> {
        if edit.text == edit.before {
            return None;
        }
        self.taken = Some(edit.clone());
        Some(edit)
    }

    /// The text that the program got just now, if somebody typed it.
    pub fn just_typed(&self) -> Option<&Typed<Row, Of, With>> {
        self.taken.as_ref()
    }

    /// The text that was taken last is back in its field, and the words say why.
    pub fn refuse(&mut self, why: String) {
        if let Some(mut edit) = self.taken.take() {
            self.choice = CellChoice::one(edit.row.clone(), edit.of.clone());
            edit.error = Some(why);
            edit.at_end = true;
            self.edit = Some(edit);
        }
    }
}

/// Words below a table, about where the cursor is. There is always room for two lines, so the table does not
/// jump with every step.
pub(crate) fn explained<'a, Message, R>(
    table: Element<'a, Message, R>,
    words: String,
    ink: fn(&Theme) -> iced_widget::text::Style,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    let words = shortened(words).size(Size::Note).style(ink);
    let words = words.cut(Cut::Lines(u16::MAX)).width(Length::Fill);
    let words = Row::new().push(words).push(Space::new().height(TWO_LINES));
    Column::new()
        .push(table)
        .push(words.padding([0.0, space::SMALL]))
        .spacing(space::SMALL)
        .into()
}
