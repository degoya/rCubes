//! Several of many values, found by typing.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::HashSet;
use std::hash::Hash;
use std::marker::PhantomData;
use std::rc::Rc;

use iced_core::text::Renderer;
use iced_core::widget::Id;
use iced_core::{Font, Length};

use super::combo::{Rows, Whole, arrow};
use super::typing::Typing;
use crate::Element;
use crate::access::Role;
use crate::focus::{Live, Marked, Stop};
use crate::look;
use crate::theme::Density;

/// Any number of many values, each with a tick in the list. It is found and opened as in a
/// [`Combo`](super::Combo), but Enter and a click switch a value on or off and the list stays open for
/// the next one. Escape, Tab and a click beside it close it.
///
/// The closed field says which ones are chosen, shortened where they have too little room.
pub struct Several<'a, T: Clone, Message> {
    label: Marked,
    options: Cow<'a, [T]>,
    chosen: Cow<'a, [T]>,
    on_toggle: Box<dyn Fn(T, bool) -> Message + 'a>,
    words: Option<String>,
    placeholder: String,
    empty: String,
    width: Length,
    enabled: bool,
    description: Option<String>,
    id: Option<Id>,
    look: look::Combo,
}

impl<'a, T: Clone, Message> Several<'a, T, Message> {
    /// The label names it for whoever cannot see it, and its letter reaches it. Without options it is
    /// disabled. The message hears which value it is and whether it is chosen from now on.
    pub fn new(
        label: impl Into<Marked>,
        options: impl Into<Cow<'a, [T]>>,
        chosen: impl Into<Cow<'a, [T]>>,
        on_toggle: impl Fn(T, bool) -> Message + 'a,
    ) -> Self {
        let options = options.into();
        Self {
            label: label.into(),
            enabled: !options.is_empty(),
            options,
            chosen: chosen.into(),
            on_toggle: Box::new(on_toggle),
            words: None,
            placeholder: String::new(),
            empty: String::new(),
            width: Length::Fill,
            description: None,
            id: None,
            look: look::Combo::usual(Density::default()),
        }
    }

    /// What the closed field says in the place of the names, such as `3 of 12`.
    #[must_use]
    pub fn words(mut self, words: impl Into<String>) -> Self {
        self.words = Some(words.into());
        self
    }

    /// What the field says while nothing is chosen.
    #[must_use]
    pub fn placeholder(mut self, words: impl Into<String>) -> Self {
        self.placeholder = words.into();
        self
    }

    /// What the list says when nothing was found. Without it there is no list then.
    #[must_use]
    pub fn empty(mut self, words: impl Into<String>) -> Self {
        self.empty = words.into();
        self
    }

    /// The width. Without this it takes all there is.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// How high it and its entries are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.look = look::Combo::usual(density);
        self
    }

    /// Draws it as the program does, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Combo) -> Self {
        self.look = look;
        self
    }

    /// Whether it can be used.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled &= enabled;
        self
    }

    /// What more there is to say than the label.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Names it whatever its label says, and lets an operation find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl<'a, T, Message, R> From<Several<'a, T, Message>> for Element<'a, Message, R>
where
    T: ToString + Clone + Eq + Hash + 'a,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(several: Several<'a, T, Message>) -> Self {
        let (chosen, on_toggle) = (several.chosen, several.on_toggle);
        let names = || {
            let names: Vec<_> = chosen.iter().map(ToString::to_string).collect();
            names.join(", ")
        };
        let value = several.words.unwrap_or_else(names);
        let shows = if value.is_empty() {
            several.placeholder
        } else {
            value.clone()
        };
        let typing = Typing {
            input: None,
            value: value.clone(),
            given: None,
            placeholder: shows,
            enabled: several.enabled,
            width: several.width,
            id: several.id.clone(),
            look: several.look.field.clone(),
            arrow: several.look.room(),
            short: true,
            says: PhantomData,
        };
        let live = Rc::<Live>::default();
        let mut content = Stop::field(typing, several.label.text)
            .role(Role::Select)
            .live(Some(Rc::clone(&live)))
            .letter(several.label.letter)
            .enabled(several.enabled)
            .look(several.look.field.focus);
        if let Some(description) = several.description {
            content = content.description(description);
        }
        if let Some(id) = several.id {
            content = content.id(id);
        }
        let options = Rc::new(several.options);
        let of = Rc::clone(&options);
        // Made only for an open list: there each option is looked up.
        let set = Rc::new(OnceCell::<HashSet<T>>::new());
        let is_chosen: Rc<dyn Fn(&T) -> bool + 'a> = Rc::new(move |option| {
            let set = set.get_or_init(|| chosen.iter().cloned().collect());
            set.contains(option)
        });
        let ticked = Rc::clone(&is_chosen);
        Self::new(Whole {
            at_once: false,
            fonts: None,
            rows: Rows::default(),
            pictures: None,
            content,
            sign: (several.look.signs).then(|| arrow(&several.look.arrow)),
            options,
            is_chosen: Box::new(move |option| ticked(option)),
            value,
            live,
            stays: true,
            select: Box::new(move |at| {
                let option = of[at].clone();
                let on = !is_chosen(&option);
                on_toggle(option, on)
            }),
            empty: several.empty,
            look: several.look,
        })
    }
}
