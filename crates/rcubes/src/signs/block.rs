//! How a choice of signs is put together.

use std::cell::Cell;
use std::rc::Rc;

use iced_core::keyboard::key::Named;
use iced_core::text::{Renderer, Shaping, Wrapping};
use iced_core::widget::Id;
use iced_core::{Font, Length, Size, Theme};
use iced_widget::text::Style;
use iced_widget::{Container, Text};

use super::{Event, Picker};
use crate::Element;
use crate::access::Role;
use crate::float::Tooltip;
use crate::focus::Live;
use crate::input;
use crate::led::Led;
use crate::list::{self, Keys, Lines};
use crate::look::{self, Focus};
use crate::notice::said;
use crate::text::{Cut, Shortened, Size as Step, shortened};
use crate::theme::Density;
use crate::tiles::{Tiles, fit};

type Tell<'a, Message> = Rc<dyn Fn(Event) -> Message + 'a>;

/// Shows a [`Picker`]: a field for the search, the signs in their groups, and the name of the one that the
/// keyboard is on. See the [module](super).
///
/// It is as wide as its room. The field keeps the keyboard, and the arrows lead through the signs all the
/// same, also from one group into the next. Only the signs in sight are laid out.
pub struct Signs<'a, Message> {
    label: String,
    clear: String,
    picker: &'a Picker,
    on_event: Tell<'a, Message>,
    placeholder: &'a str,
    empty: String,
    id: Option<Id>,
    look: look::Signs,
}

impl<'a, Message> Signs<'a, Message> {
    /// The label says what there is to choose, to whoever cannot see it, and `clear` is the name of the cross
    /// that empties the search. The program gives each event to [`Picker::update`].
    pub fn new(
        label: impl Into<String>,
        clear: impl Into<String>,
        picker: &'a Picker,
        on_event: impl Fn(Event) -> Message + 'a,
    ) -> Self {
        Self {
            label: label.into(),
            clear: clear.into(),
            picker,
            on_event: Rc::new(on_event),
            placeholder: "",
            empty: String::new(),
            id: None,
            look: look::Signs::usual(Density::default()),
        }
    }

    /// What can be typed, while the field is empty.
    #[must_use]
    pub fn placeholder(mut self, words: &'a str) -> Self {
        self.placeholder = words;
        self
    }

    /// What stands there when nothing was found.
    #[must_use]
    pub fn empty(mut self, words: impl Into<String>) -> Self {
        self.empty = words.into();
        self
    }

    /// The name of its field, for iced's `focus`.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How high its field and its headings are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.look = look::Signs::usual(density);
        self
    }

    /// Looks as the program says, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Signs) -> Self {
        self.look = look;
        self
    }
}

/// So many lines is a page on or back, with the headings between them, as in [`Tiles`]. While no sign has
/// the keyboard it is only the way.
fn page(picker: &Picker, look: &look::Signs, size: Size, on: bool) -> isize {
    let Some(at) = picker.at() else {
        return if on { 1 } else { -1 };
    };
    let (columns, width) = fit(&look.list, &look.tiles, size.width);
    let lines = Lines::of(&picker.groups, columns);
    let lines = Lines {
        tiles: &picker.groups,
        lines: &lines,
        columns,
    };
    let (line, _) = lines.place(at);
    let to = lines.page(line, on, &look.list, width + look.tiles.gap, size.height);
    to as isize - line as isize
}

/// What a key does among the signs, `None` where it is for the text. A part of this size shows them.
fn leads(
    key: Named,
    repeat: bool,
    picker: &Picker,
    look: &look::Signs,
    size: Size,
) -> Option<Option<Event>> {
    let typed = !picker.typed().is_empty();
    let down = |by| {
        let (columns, _) = fit(&look.list, &look.tiles, size.width);
        Some(Event::Line { by, columns })
    };
    Some(match key {
        Named::ArrowLeft => Some(Event::Step(-1)),
        Named::ArrowRight => Some(Event::Step(1)),
        Named::ArrowUp => down(-1),
        Named::ArrowDown => down(1),
        Named::PageUp => down(page(picker, look, size, false)),
        Named::PageDown => down(page(picker, look, size, true)),
        Named::Home if !typed => Some(Event::First),
        Named::End if !typed => Some(Event::Last),
        Named::Enter => (!repeat).then_some(Event::Take),
        _ => return None,
    })
}

fn quiet<'a, R>(words: impl Into<String>, look: &look::Signs) -> Shortened<'a, R>
where
    R: Renderer<Font = Font> + 'a,
{
    let color = look.quiet.clone();
    shortened(words.into()).style(move |theme: &Theme| Style {
        color: Some(color.style(theme, ())),
    })
}

impl<'a, Message, R> From<Signs<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(signs: Signs<'a, Message>) -> Self {
        let Signs {
            label,
            clear,
            picker,
            on_event,
            placeholder,
            empty,
            id,
            look,
        } = signs;
        let (live, led) = (Rc::<Live>::default(), Rc::<Cell<bool>>::default());
        let typed = Rc::clone(&on_event);
        let mut field = input::search(label.clone(), picker.typed(), clear)
            .placeholder(placeholder)
            .on_input(move |text| typed(Event::Typed(text)))
            .look(look.field.clone());
        field.live = Some(Rc::clone(&live));
        if let Some(id) = id {
            field = field.id(id);
        }

        let (size, font) = look.sign;
        let tile = move |at: usize, _| {
            let key = picker.shown[at];
            let mut sign = Text::new(picker.sign(key))
                .size(size)
                .shaping(Shaping::Advanced)
                .wrapping(Wrapping::None)
                .center();
            if let Some(font) = font {
                sign = sign.font(font);
            }
            let sign = Container::new(sign).center(Length::Fill).clip(true);
            Tooltip::new(sign, picker.name_of(key)).into()
        };
        let pick = Rc::clone(&on_event);
        let keys = Keys::new(picker.shown.len(), move |at| picker.shown[at]);
        let name = move |at: usize| picker.name_of(picker.shown[at]).to_owned();
        let mut tiles = Tiles::new(label.clone(), keys, &picker.chosen, name, tile)
            // What was found begins at its top.
            .id(format!("{label}\n{}", picker.typed()))
            .on_event_maybe(move |event| {
                let (list::Event::Click { key, .. } | list::Event::Open(key)) = event else {
                    return None;
                };
                let at = picker.shown.binary_search(&key).ok()?;
                Some(pick(Event::Pick(at)))
            })
            .led(Rc::clone(&led))
            .single()
            .keeps_choice()
            .shape(look.tiles)
            .look(look.list.clone().on_release().focus(Focus::Program));
        if !picker.groups.is_empty() {
            let look = look.clone();
            tiles = tiles.groups(picker.groups.as_slice(), move |group| {
                let words = picker.heading(group);
                let shown = Container::new(quiet(words, &look).size(Step::Note));
                said(
                    shown.center_y(Length::Fill),
                    Role::Heading,
                    words,
                    None,
                    None,
                )
            });
        }
        if !empty.is_empty() {
            let look = look.clone();
            tiles = tiles.empty(move || {
                let words = quiet(empty.clone(), &look).cut(Cut::Lines(u16::MAX));
                said(words, Role::Status, empty.clone(), None, None)
            });
        }

        // It keeps its room, or the signs would move when one gets the keyboard.
        let name = quiet(picker.name().unwrap_or(" "), &look).width(Length::Fill);
        let any = !picker.shown.is_empty();
        Led {
            parts: [field.into(), tiles.into(), name.into()],
            height: look.height,
            width: None,
            spacing: look.spacing,
            live,
            led,
            leads: Box::new(move |key, repeat, size| {
                // Without a sign all keys but Enter are for the text.
                let does = leads(key, repeat, picker, &look, size);
                let does = does.filter(|_| any || key == Named::Enter)?;
                Some(does.map(|event| on_event(event)))
            }),
        }
        .into()
    }
}
