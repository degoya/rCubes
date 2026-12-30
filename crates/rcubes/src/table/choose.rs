//! Which columns a table shows, and in which order.

use std::rc::Rc;

use iced_core::alignment::Vertical;
use iced_core::{Font, Length, text};
use iced_widget::{Column, Container, Row};

use crate::Element;
use crate::float::{Entry, Item, Tooltip};
use crate::focus::Marked;
use crate::icon::Glyph;
use crate::input::{self, icon_button};
use crate::list::{Arrows, Chosen, Event as Rows, Keys, List};
use crate::look;
use crate::text::shortened;
use crate::theme::Density;

/// The usual height of the list.
const HEIGHT: f32 = 240.0;

/// A column that somebody can choose, for [`column_items`] and [`Chooser`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice<Id> {
    /// What the program knows the column by.
    pub id: Id,
    /// What it is called.
    pub name: String,
    /// Whether the table shows it.
    pub shown: bool,
    fixed: bool,
}

impl<Id> Choice<Id> {
    /// The name is mostly the title of the column. One that shows only a sign needs a word here.
    pub fn new(id: Id, name: impl Into<String>, shown: bool) -> Self {
        Self {
            id,
            name: name.into(),
            shown,
            fixed: false,
        }
    }

    /// The table always shows it, such as the name of a file.
    #[must_use]
    pub fn fixed(mut self) -> Self {
        (self.fixed, self.shown) = (true, true);
        self
    }
}

/// Whether the column of this number can be hidden or shown. The last one that is left stays, or there
/// would be no title to click any more.
fn turns<Id>(choices: &[Choice<Id>], at: usize) -> bool {
    let is_last = || choices.iter().filter(|one| one.shown).count() == 1;
    let one = &choices[at];
    !one.fixed && !(one.shown && is_last())
}

/// The entries of a menu that show and hide columns, for the right click on a title that
/// [`Event::Menu`](super::Event::Menu) tells of. The menu stays open, so that somebody can turn several.
/// `on` gets the column and whether it is to be shown.
///
/// Put an entry for a dialog with a [`Chooser`] below them, where the order can be changed, too.
pub fn column_items<Id: Clone, Message>(
    choices: &[Choice<Id>],
    on: impl Fn(Id, bool) -> Message,
) -> Vec<Item<Message>> {
    let entry = |(at, one): (usize, &Choice<Id>)| {
        let message = turns(choices, at).then(|| on(one.id.clone(), !one.shown));
        // The name is as it is, no letter is marked in it.
        let name = one.name.replace('&', "&&");
        Entry::new(name, message).checked(one.shown).stays().into()
    };
    choices.iter().enumerate().map(entry).collect()
}

/// What somebody chooses in a dialog. The program makes one when the dialog opens, gives it what
/// [`choose_columns`] sends, and takes over what it [shows](Self::shown) when somebody says so.
#[derive(Debug, Clone)]
pub struct Chooser<Id> {
    /// Each with its number, by which the list knows it whatever its order.
    rows: Vec<(usize, Choice<Id>)>,
    usual: Option<Vec<Choice<Id>>>,
    chosen: Chosen<usize>,
}

/// What somebody did in a [`Chooser`], only for its [`update`](Chooser::update).
#[derive(Debug, Clone, PartialEq)]
pub struct ChooserEvent(Act);

#[derive(Debug, Clone, PartialEq)]
enum Act {
    List(Rows<usize>),
    Turn(usize),
    Move { up: bool },
    Usual,
}

impl<Id: Clone + PartialEq> Chooser<Id> {
    /// All columns there are, in the order of the table. Those that it does not show stand where they
    /// would be.
    pub fn new(choices: impl IntoIterator<Item = Choice<Id>>) -> Self {
        let rows: Vec<_> = choices.into_iter().enumerate().collect();
        let chosen = if rows.is_empty() {
            Chosen::default()
        } else {
            Chosen::one(0)
        };
        Self {
            rows,
            usual: None,
            chosen,
        }
    }

    /// What a button brings back: the columns as they were before anybody changed them.
    #[must_use]
    pub fn usual(mut self, choices: impl IntoIterator<Item = Choice<Id>>) -> Self {
        self.usual = Some(choices.into_iter().collect());
        self
    }

    /// All columns as they are now.
    pub fn choices(&self) -> impl Iterator<Item = &Choice<Id>> {
        self.rows.iter().map(|(_, one)| one)
    }

    /// The columns that the table shall show, in their order.
    pub fn shown(&self) -> Vec<Id> {
        let shown = self.choices().filter(|one| one.shown);
        shown.map(|one| one.id.clone()).collect()
    }

    /// The column that the keyboard is on, for something of the program about it, such as its width.
    pub fn cursor(&self) -> Option<&Id> {
        self.at().map(|at| &self.rows[at].1.id)
    }

    /// Puts the keyboard on this column, such as the one whose title was clicked.
    pub fn go_to(&mut self, id: &Id) {
        if let Some((number, _)) = self.rows.iter().find(|(_, one)| one.id == *id) {
            self.chosen.go_to(*number, Arrows::Choose);
        }
    }

    fn at(&self) -> Option<usize> {
        let cursor = self.chosen.cursor()?;
        self.rows.iter().position(|(number, _)| number == cursor)
    }

    fn turns(&self, at: usize) -> bool {
        let all: Vec<_> = self.choices().cloned().collect();
        turns(&all, at)
    }

    /// Does what somebody wants.
    pub fn update(&mut self, event: ChooserEvent) {
        match event.0 {
            Act::List(Rows::Move { keys, place }) => {
                place.bring(&mut self.rows, &keys, |(number, _)| *number);
            }
            Act::List(Rows::Toggle(number) | Rows::Open(number)) | Act::Turn(number) => {
                let at = self.rows.iter().position(|(other, _)| *other == number);
                if let Some(at) = at.filter(|at| self.turns(*at)) {
                    let one = &mut self.rows[at].1;
                    one.shown = !one.shown;
                }
                self.chosen.go_to(number, Arrows::Choose);
            }
            Act::List(event) => {
                let numbers: Vec<_> = self.rows.iter().map(|(number, _)| *number).collect();
                let keys = Keys::new(numbers.len(), |row| numbers[row]);
                self.chosen.follow(&event, Arrows::Choose, &keys);
            }
            Act::Move { up } => {
                let Some(at) = self.at() else {
                    return;
                };
                let to = if up { at.checked_sub(1) } else { Some(at + 1) };
                if let Some(to) = to.filter(|to| *to < self.rows.len()) {
                    self.rows.swap(at, to);
                }
            }
            Act::Usual => {
                let Some(usual) = &self.usual else {
                    return;
                };
                let mut rest = std::mem::take(&mut self.rows);
                for one in usual {
                    if let Some(at) = rest.iter().position(|(_, other)| other.id == one.id) {
                        self.rows.push((rest.remove(at).0, one.clone()));
                    }
                }
                self.rows.append(&mut rest);
            }
        }
    }
}

/// The words of [`choose_columns`], in the language of the program.
#[derive(Debug, Clone)]
pub struct ChooserWords {
    label: String,
    up: String,
    down: String,
    usual: Marked,
}

impl ChooserWords {
    /// "Columns", which nobody sees, and "Move up" and "Move down" for the two buttons.
    pub fn new(label: impl Into<String>, up: impl Into<String>, down: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            up: up.into(),
            down: down.into(),
            usual: Marked::from(""),
        }
    }

    /// "Standard columns", for the button that is there when [`Chooser::usual`] says what they are.
    #[must_use]
    pub fn usual(mut self, words: impl Into<Marked>) -> Self {
        self.usual = words.into();
        self
    }
}

/// The columns of a table to show, to hide and to put in order, made by [`choose_columns`].
pub struct ChooserView<'a, Id, Message> {
    chooser: &'a Chooser<Id>,
    words: ChooserWords,
    on_event: Rc<dyn Fn(ChooserEvent) -> Message + 'a>,
    height: Length,
    density: Density,
    look: look::Chooser,
}

/// A list of all columns, each with a box, and below it the buttons that move the chosen one. For a
/// [`dialog`](crate::layout::dialog), where OK takes it over and Cancel leaves the table as it was.
///
/// Space and a double click turn a column on and off. A column goes to another place with Alt and the
/// arrows, with the pointer, with a finger that rests on it first, or with the buttons.
pub fn choose_columns<'a, Id, Message>(
    words: ChooserWords,
    chooser: &'a Chooser<Id>,
    on_event: impl Fn(ChooserEvent) -> Message + 'a,
) -> ChooserView<'a, Id, Message> {
    ChooserView {
        chooser,
        words,
        on_event: Rc::new(on_event),
        height: HEIGHT.into(),
        density: Density::default(),
        look: look::Chooser::usual(Density::default()),
    }
}

impl<Id, Message> ChooserView<'_, Id, Message> {
    /// How high the list is, else 240. It scrolls when there are more columns.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// How high the rows and the buttons are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self.look.list = look::List::usual(density);
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Chooser) -> Self {
        self.look = look;
        self
    }
}

impl<'a, Id, Message, R> From<ChooserView<'a, Id, Message>> for Element<'a, Message, R>
where
    Id: Clone + PartialEq + 'a,
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(view: ChooserView<'a, Id, Message>) -> Self {
        let ChooserView {
            chooser,
            words,
            on_event,
            height,
            density,
            look,
        } = view;
        let send = move |act| on_event(ChooserEvent(act));
        let rows = &chooser.rows;
        let turn = send.clone();
        let (ticks, size, gap, frame) = (look.tick, look.text, look.gap, look.frame);
        let shaping = look.shaping;
        let row = move |at: usize| -> Element<'a, Message, R> {
            let (number, one) = &rows[at];
            let press = chooser.turns(at).then(|| turn(Act::Turn(*number)));
            let mut tick = input::checkbox("", one.shown, press).name(one.name.clone());
            if let Some(look) = &ticks {
                tick = tick.look(look.clone());
            }
            let name = shortened(one.name.clone()).shaping(shaping);
            let mut name = name.width(Length::Fill);
            if let Some(size) = size {
                name = name.points(size);
            }
            let line = Row::new().push(tick).push(name);
            line.spacing(gap).align_y(Vertical::Center).into()
        };
        let keys = Keys::new(rows.len(), move |at| rows[at].0);
        let name = move |at: usize| rows[at].1.name.clone();
        let tell = send.clone();
        let mut list = List::new(words.label, keys, &chooser.chosen, name, row)
            .on_event(move |event| tell(Act::List(event)))
            .sortable()
            .single()
            .look(look.list)
            .height(Length::Fill);
        list.space_toggles = true;
        let list = Container::new(list).padding(1).height(height);
        let list = list.style(move |theme| frame.style(theme, ()));
        let at = chooser.at();
        let [sign_up, sign_down] = look.signs;
        let arrow = |sign: Glyph, name: String, up: bool, can: bool| {
            let press = can.then(|| send(Act::Move { up }));
            let arrow = icon_button(sign, name.clone(), press);
            let arrow = match look.arrows.clone() {
                Some(look) => arrow.look(look),
                None => arrow.density(density),
            };
            Tooltip::new(arrow, name).look(look.tip.clone())
        };
        let up = at.is_some_and(|at| at > 0);
        let down = at.is_some_and(|at| at + 1 < rows.len());
        let usual = chooser.usual.is_some().then(|| {
            let press = Some(send(Act::Usual));
            let usual = input::button(words.usual, press);
            match look.usual.clone() {
                Some(look) => usual.look(look),
                None => usual.density(density),
            }
        });
        let buttons = Row::new()
            .push(arrow(sign_up, words.up, true, up))
            .push(arrow(sign_down, words.down, false, down))
            .push(usual);
        let buttons = buttons.spacing(look.between).align_y(Vertical::Center);
        Column::new()
            .push(list)
            .push(buttons.wrap())
            .spacing(look.spacing)
            .into()
    }
}

#[cfg(test)]
mod tests;
