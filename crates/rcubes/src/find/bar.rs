//! The bar that asks what is looked for.

use iced_core::text::Renderer;
use iced_core::widget::Id;
use iced_core::{Alignment, Font, Length};
use iced_widget::{Column, Row};

use super::Find;
use crate::Element;
use crate::icon::Icon;
use crate::input::{self, usual_field};
use crate::look::{self, Place};
use crate::text::{muted, shortened};
use crate::theme::space;

/// How wide its fields are.
const FIELD: f32 = 220.0;

/// What the bar says, in the language of the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    /// In the first field, such as "Find".
    pub find: String,
    /// In the second one, such as "Replace with".
    pub with: String,
    /// Such as "Previous".
    pub previous: String,
    /// Such as "Next".
    pub next: String,
    /// Such as "Replace".
    pub replace: String,
    /// Such as "Replace all".
    pub all: String,
    /// Such as "Match case".
    pub case: String,
    /// Such as "Whole words".
    pub whole: String,
    /// The button that closes the bar, such as "Close".
    pub close: String,
}

/// What somebody does with the bar.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Event {
    /// Something else is looked for.
    Text(String),
    /// Something else takes its place.
    With(String),
    /// Capital letters count, or no longer.
    Case(bool),
    /// Only whole words count, or no longer.
    Whole(bool),
    /// To the next one, also with Enter in the first field.
    Next,
    /// To the one before.
    Previous,
    /// This one is replaced, also with Enter in the second field.
    Replace,
    /// All are replaced.
    All,
    /// The bar goes, also with Escape in a field.
    Close,
}

/// A bar to find and to replace, made by [`find_bar`].
pub struct FindBar<'a, Message> {
    find: &'a Find,
    with: Option<&'a str>,
    words: Words,
    on_event: Box<dyn Fn(Event) -> Message + 'a>,
    found: Option<String>,
    ids: [Option<Id>; 2],
}

/// Asks what is looked for. The program keeps the [`Find`], changes it with each [`Event`] and asks the text
/// for the next one.
pub fn find_bar<'a, Message>(
    find: &'a Find,
    words: Words,
    on_event: impl Fn(Event) -> Message + 'a,
) -> FindBar<'a, Message> {
    FindBar {
        find,
        with: None,
        words,
        on_event: Box::new(on_event),
        found: None,
        ids: [None, None],
    }
}

impl<'a, Message> FindBar<'a, Message> {
    /// A second row, to replace what was found with this.
    #[must_use]
    pub fn replace(mut self, with: &'a str) -> Self {
        self.with = Some(with);
        self
    }

    /// How many there are, such as "2 of 5", or that there is none.
    #[must_use]
    pub fn found(mut self, words: impl Into<String>) -> Self {
        self.found = Some(words.into());
        self
    }

    /// The names of its two fields for iced's `focus`. A program that opens the bar puts the keyboard into
    /// the first one.
    #[must_use]
    pub fn ids(mut self, find: impl Into<Id>, with: impl Into<Id>) -> Self {
        self.ids = [Some(find.into()), Some(with.into())];
        self
    }
}

impl<'a, Message, R> From<FindBar<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(bar: FindBar<'a, Message>) -> Self {
        let FindBar {
            find,
            with,
            words,
            on_event: on,
            found,
            ids: [first, second],
        } = bar;
        // The words stand in the fields, so the bar stays low.
        let look = look::Field::new(usual_field).place(Place::Hidden);
        let shown = |mut field: input::Field<'a, Message>, words: String| {
            field.placeholder = words.into();
            field.width(FIELD).look(look.clone())
        };
        let there = !find.text.is_empty();
        let press = |event| there.then(|| on(event));
        let text = input::field(words.find.clone(), &find.text)
            .on_submit(on(Event::Next))
            .on_cancel(on(Event::Close));
        let mut text = shown(text, words.find);
        if let Some(id) = first {
            text = text.id(id);
        }
        let (case, whole) = (find.case, find.words);
        let buttons = [
            input::button(words.previous, press(Event::Previous)),
            input::button(words.next, press(Event::Next)),
        ];
        let ticks = [
            input::checkbox(words.case, case, Some(on(Event::Case(!case)))),
            input::checkbox(words.whole, whole, Some(on(Event::Whole(!whole)))),
        ];
        let close = input::icon_button(Icon::Close, words.close, Some(on(Event::Close)));
        let second = with.map(|with| {
            let field = input::field(words.with.clone(), with)
                .on_submit(on(Event::Replace))
                .on_cancel(on(Event::Close));
            let mut field = shown(field, words.with);
            if let Some(id) = second {
                field = field.id(id);
            }
            let buttons = [
                input::button(words.replace, press(Event::Replace)),
                input::button(words.all, press(Event::All)),
            ];
            (field, buttons)
        });
        let on = std::rc::Rc::new(on);
        let (typed, replaced) = (std::rc::Rc::clone(&on), on);
        let row = || Row::new().spacing(space::SMALL).align_y(Alignment::Center);
        let mut one = row().push(text.on_input(move |text| typed(Event::Text(text))));
        for button in buttons {
            one = one.push(button);
        }
        for tick in ticks {
            one = one.push(tick);
        }
        let found = found.map(|found| shortened(found).style(muted));
        let rows = Column::new().spacing(space::SMALL).width(Length::Fill);
        let rows = match second {
            Some((field, buttons)) => {
                let mut two = row().push(field.on_input(move |text| replaced(Event::With(text))));
                for button in buttons {
                    two = two.push(button);
                }
                rows.push(one.wrap()).push(two.push(found).wrap())
            }
            None => rows.push(one.push(found).wrap()),
        };
        Row::new()
            .push(rows)
            .push(close)
            .spacing(space::SMALL)
            .into()
    }
}
