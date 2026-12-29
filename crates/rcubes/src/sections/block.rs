//! Sections as a program puts them together.

use std::marker::PhantomData;
use std::rc::Rc;

use iced_core::mouse::Interaction;
use iced_core::widget::Id;
use iced_core::{Alignment, Font, Length, text};
use iced_widget::{Row as Line, container, mouse_area, space};

use super::row::in_size;
use super::{Event, Part, Row};
use crate::Element;
use crate::icon::icon;
use crate::list::{self, Chosen, Heights, Keys, List, Moves, Place, Pressed, count_tall};
use crate::look;
use crate::text::Size;
use crate::theme::Density;
use crate::tree::Level;

/// Rows below a heading.
#[derive(Debug, Clone)]
pub struct Section<Key, Row> {
    key: Key,
    title: String,
    open: Option<bool>,
    rows: Vec<Row>,
}

impl<Key, Row> Section<Key, Row> {
    /// What stands below this title. Give the rows also while it is closed: without any it is not shown,
    /// not even its heading.
    pub fn new(key: Key, title: impl Into<String>, rows: Vec<Row>) -> Self {
        Self {
            key,
            title: title.into(),
            open: None,
            rows,
        }
    }

    /// It can be folded, and this is how it is now. Without it the heading does nothing, and the section
    /// stays where it is.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }
}

/// A line of the list.
enum Shown<S, K, Message> {
    Heading(S, String, Option<bool>),
    Row(S, Row<K, Message>),
}

impl<S: Clone, K: Clone, Message> Shown<S, K, Message> {
    fn part(&self) -> Part<S, K> {
        match self {
            Self::Heading(section, ..) => Part::Heading(section.clone()),
            Self::Row(section, row) => Part::Row(section.clone(), row.key.clone()),
        }
    }

    fn is_heading(&self) -> bool {
        matches!(self, Self::Heading(..))
    }
}

type OnEvent<'a, S, K, Message> = Box<dyn Fn(Event<S, K>) -> Message + 'a>;

/// Sections below each other that fold and can be put in another order. See the [module](super).
///
/// They are one list for the keyboard: the arrows and letters lead to headings and rows, Right opens a
/// section and Left closes it. Only the rows in sight are built.
pub struct Sections<'a, S, K, Message, Renderer = iced_widget::Renderer> {
    label: String,
    sections: Vec<Section<S, Row<K, Message>>>,
    cursor: &'a Chosen<Part<S, K>>,
    on_event: Option<OnEvent<'a, S, K, Message>>,
    movable: bool,
    empty: Option<String>,
    renderer: PhantomData<Renderer>,
    facts: bool,
    density: Density,
    look: Option<look::Sections>,
    id: Option<Id>,
    size: (Length, Length),
}

impl<'a, S, K, Message, Renderer> Sections<'a, S, K, Message, Renderer> {
    /// The places of a side bar. The label says what they are. The `cursor` is where the keyboard is; what
    /// is [current](Row::current) has nothing to do with it.
    pub fn new(
        label: impl Into<String>,
        sections: impl IntoIterator<Item = Section<S, Row<K, Message>>>,
        cursor: &'a Chosen<Part<S, K>>,
    ) -> Self {
        Self {
            label: label.into(),
            sections: sections.into_iter().collect(),
            cursor,
            on_event: None,
            movable: false,
            empty: None,
            renderer: PhantomData,
            facts: false,
            density: Density::default(),
            look: None,
            id: None,
            size: (Length::Fill, Length::Fill),
        }
    }

    /// What is sent when somebody does something. Without it nothing folds.
    #[must_use]
    pub fn on_event(mut self, on_event: impl Fn(Event<S, K>) -> Message + 'a) -> Self {
        self.on_event = Some(Box::new(on_event));
        self
    }

    /// The sections can be put in another order: a heading that is held for 0.4 seconds is picked up, and
    /// let go on another one it takes the place of that one. Alt and the arrows do the same. A click on a
    /// heading then counts when the button comes up.
    #[must_use]
    pub fn movable(mut self) -> Self {
        self.movable = true;
        self
    }

    /// What stands there while no section has a row.
    #[must_use]
    pub fn empty(mut self, words: impl Into<String>) -> Self {
        self.empty = Some(words.into());
        self
    }

    /// Named, whatever the label says.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How wide it is, else all there is.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.size.0 = width.into();
        self
    }

    /// How high it is, else all there is. With `Shrink` as high as its parts, as far as there is room.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.size.1 = height.into();
        self
    }

    /// How high the headings and rows are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Drawn as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Sections) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, S, Message, Renderer> Sections<'a, S, String, Message, Renderer> {
    /// Facts about something, made of [`Row::fact`]. They are as high as their parts, as far as there is
    /// room. [`layout::beneath`](crate::layout::beneath) puts them below what they are about.
    pub fn facts(
        label: impl Into<String>,
        sections: impl IntoIterator<Item = Section<S, Row<String, Message>>>,
        cursor: &'a Chosen<Part<S, String>>,
    ) -> Self {
        Self {
            facts: true,
            ..Self::new(label, sections, cursor)
        }
        .height(Length::Shrink)
    }
}

/// The heading of a section.
fn heading<'a, Message: Clone + 'a, R>(
    title: String,
    open: Option<bool>,
    acts: bool,
    look: &look::Sections,
) -> Element<'a, Message, R>
where
    R: text::Renderer<Font = Font> + 'a,
{
    let words = look.heading_text;
    let usual = if words.small { Size::Note } else { Size::Body };
    let letter = look.sign_letters.zip(open);
    let title = match letter {
        Some(((sign, _), true) | ((_, sign), false)) => format!("{sign} {title}"),
        None => title,
    };
    let title = in_size(title, usual, words.size, look.shaping).width(Length::Fill);
    let title = match words.font {
        Some(font) => title.font(font),
        None => title,
    };
    let sign = open.filter(|_| letter.is_none()).map(|open| {
        let glyph = if open { look.signs.0 } else { look.signs.1 };
        let sign = icon(glyph, look.sign_size.unwrap_or(12.0.into()));
        let color = look.sign_color.clone();
        let sign = sign.style(move |theme| iced_widget::text::Style {
            color: color.as_ref().map(|color| color.style(theme, ())),
        });
        match look.sign_room.0 {
            Some(room) => container(sign).width(room),
            None => container(sign),
        }
    });
    let line = Line::new()
        .push(sign)
        .push(title)
        .spacing(look.sign_room.1)
        .height(Length::Fill)
        .padding([0.0, look.list.sides])
        .align_y(Alignment::Center);
    if open.is_none() || !acts {
        return line.into();
    }
    // no-keyboard: only the pointer, the list has the press and the keys
    mouse_area(line).interaction(Interaction::Pointer).into()
}

/// How high the headings and the rows are, `None` when there is no difference to tell.
fn heights<S, K, Message>(
    shown: &[Shown<S, K, Message>],
    (heading, row): (f32, f32),
) -> Heights<'static>
where
    S: Clone,
    K: Clone,
{
    let is_high = |one: &Shown<S, K, Message>| one.is_heading() == (heading > row);
    let tall = count_tall(shown.iter().map(is_high));
    Heights::some_higher_shared(heading.min(row), (heading - row).abs(), tall.into())
}

/// What a list tells, in the words of the sections. `None` for what means nothing here.
fn told<S, K, Message>(
    event: list::Event<Part<S, K>>,
    shown: &[Shown<S, K, Message>],
) -> Option<Event<S, K>>
where
    S: Clone + PartialEq,
    K: Clone + PartialEq,
{
    match event {
        list::Event::Go { key, .. } => Some(Event::Go(key)),
        list::Event::Click { key, .. } | list::Event::Open(key) => {
            match shown.iter().find(|one| one.part() == key)? {
                Shown::Heading(section, _, open) => open.map(|open| Event::Fold {
                    section: section.clone(),
                    open: !open,
                }),
                Shown::Row(section, row) => row.opens.then(|| Event::Open {
                    section: section.clone(),
                    key: row.key.clone(),
                }),
            }
        }
        list::Event::Turn {
            key: Part::Heading(section),
            open,
        } => Some(Event::Fold { section, open }),
        list::Event::Menu { key, at } => Some(Event::Menu { part: key, at }),
        list::Event::Move { keys, place } => {
            let Some(Part::Heading(section)) = keys.into_iter().next() else {
                return None;
            };
            let place = match place {
                Place::Before(Part::Heading(other)) => Place::Before(other),
                Place::After(Part::Heading(other)) => Place::After(other),
                _ => return None,
            };
            Some(Event::Move { section, place })
        }
        _ => None,
    }
}

impl<'a, S, K, Message, R> From<Sections<'a, S, K, Message, R>> for Element<'a, Message, R>
where
    S: Ord + Clone + 'static,
    K: Ord + Clone + 'static,
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(sections: Sections<'a, S, K, Message, R>) -> Self {
        let Sections {
            label,
            sections,
            cursor,
            on_event,
            movable,
            empty,
            facts,
            density,
            look,
            id,
            size,
            renderer: _,
        } = sections;
        let look = look.unwrap_or_else(|| {
            if facts {
                look::Sections::facts(density)
            } else {
                look::Sections::places(density)
            }
        });
        let mut shown = Vec::new();
        for Section {
            key,
            title,
            open,
            rows,
        } in sections
        {
            if rows.is_empty() {
                continue;
            }
            shown.push(Shown::Heading(key.clone(), title, open));
            if open != Some(false) {
                shown.extend(rows.into_iter().map(|row| Shown::Row(key.clone(), row)));
            }
        }
        if shown.is_empty() && empty.is_none() {
            return space().width(size.0).height(size.1).into();
        }

        let shown = Rc::new(shown);
        let heights = heights(&shown, (look.list.heading, look.list.row));
        // Its parts have the room at the sides themselves, so that all of a row has the same pointer.
        let mut list_look = look.list.clone();
        list_look.sides = 0.0;
        let of = |shown: &Rc<Vec<Shown<S, K, Message>>>| Rc::clone(shown);

        let keys = of(&shown);
        let keys = Keys::new(keys.len(), move |at| keys[at].part());
        let names = of(&shown);
        let name = move |at: usize| match &names[at] {
            Shown::Heading(_, title, _) => title.clone(),
            Shown::Row(_, row) => row.words(),
        };
        let (rows, acts) = (of(&shown), on_event.is_some());
        let empty = empty.map(|words| {
            let words =
                in_size(words, Size::Note, look.note, look.shaping).style(look.quiet_text());
            // The list puts it in its middle, and this belongs where the first section would be.
            let height = match size.1 {
                Length::Shrink => Length::Shrink,
                _ => Length::Fill,
            };
            Element::from(container(words).padding([6.0, 10.0]).height(height))
        });
        // The part itself leaves the room at its sides.
        let clear = look.bar_gap - look.list.sides;
        let (row_paint, heading_paint) = (look.list.paint.clone(), look.heading.clone());
        let view = move |at: usize| match &rows[at] {
            Shown::Heading(_, title, open) => heading(title.clone(), *open, acts, &look),
            Shown::Row(_, row) => row.view(acts, &look),
        };

        let mut list = List::new(label, keys, cursor, name, view)
            .single()
            .width(size.0)
            .height(size.1)
            .heights(heights)
            .look(list_look);
        list.clear = Some(clear);
        if let Some(id) = id {
            list = list.id(id);
        }
        if let Some(words) = empty {
            list = list.empty(words);
        }
        let level = of(&shown);
        let level = move |at: usize| match &level[at] {
            Shown::Heading(_, _, open) => Level {
                depth: 0,
                open: *open,
            },
            Shown::Row(..) => Level {
                depth: 1,
                open: None,
            },
        };
        // The sign is part of the heading, which is pressed as a whole.
        list.tree = Some((look::Tree::new(0.0, 0.0), Rc::new(level)));
        let (current, handle, kind) = (of(&shown), of(&shown), of(&shown));
        list.pressed = Some(Pressed {
            current: Rc::new(move |at| matches!(&current[at], Shown::Row(_, row) if row.current)),
            handle: Rc::new(move |at| {
                movable && matches!(handle[at], Shown::Heading(_, _, Some(_)))
            }),
            paint: Rc::new(move |at, theme, status| match &kind[at] {
                Shown::Heading(..) => heading_paint.style(theme, status),
                Shown::Row(..) => row_paint.style(theme, status),
            }),
        });
        list.moves = Moves {
            sorts: movable,
            ..Moves::default()
        };
        if let Some(on_event) = on_event {
            let shown = of(&shown);
            list.on_event = Some(Box::new(move |event| told(event, &shown).map(&on_event)));
        }
        list.into()
    }
}
