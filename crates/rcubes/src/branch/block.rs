//! How the field is put together.

use std::cell::Cell;
use std::rc::Rc;

use iced_core::keyboard::key::Named;
use iced_core::text::Renderer;
use iced_core::widget::Id;
use iced_core::{Alignment, Font, Length, Theme};
use iced_widget::text::Style;
use iced_widget::{Container, Row, button, space, text_input};

use super::{Branches, Event};
use crate::Element;
use crate::access::Role;
use crate::float::{Popover, arrow};
use crate::focus::{Live, Marked, Stop};
use crate::input;
use crate::led::Led;
use crate::list::{self, Keys};
use crate::look::{self, Focus};
use crate::notice::said;
use crate::search::Query;
use crate::text::{Cut, Shortened, Size, shortened};
use crate::theme::{Density, RADIUS, space as gap};
use crate::tree::Tree;

/// A closed field that opens a tree with a search. See the [module](super).
///
/// A click, Enter, Space, F4 or Alt with an arrow opens it. The field of the search has the keyboard then,
/// and the arrows lead through the tree all the same.
pub struct BranchField<'a, Key, Message> {
    label: Marked,
    clear: String,
    branches: &'a Branches<Key>,
    on_event: Rc<dyn Fn(Event<Key>) -> Message + 'a>,
    words: Option<String>,
    between: String,
    placeholder: String,
    search: &'a str,
    empty: String,
    loading: String,
    width: Length,
    enabled: bool,
    description: Option<String>,
    id: Option<Id>,
    look: look::Branches,
}

impl<'a, Key: Ord + Clone, Message> BranchField<'a, Key, Message> {
    /// The label names it for whoever cannot see it, and its letter reaches it. `clear` is the name of the
    /// cross that empties the search. The program gives each event to [`Branches::update`]. Without branches
    /// it is disabled.
    pub fn new(
        label: impl Into<Marked>,
        clear: impl Into<String>,
        branches: &'a Branches<Key>,
        on_event: impl Fn(Event<Key>) -> Message + 'a,
    ) -> Self {
        Self {
            label: label.into(),
            clear: clear.into(),
            branches,
            on_event: Rc::new(on_event),
            words: None,
            between: " / ".to_owned(),
            placeholder: String::new(),
            search: "",
            empty: String::new(),
            loading: String::new(),
            width: Length::Fill,
            enabled: branches.has_rows(),
            description: None,
            id: None,
            look: look::Branches::usual(Density::default()),
        }
    }

    /// What the closed field says, in the place of the way to the chosen one or the names of several: that
    /// it is `3 of 12`, or where something stands that is not loaded.
    #[must_use]
    pub fn words(mut self, words: impl Into<String>) -> Self {
        self.words = Some(words.into());
        self
    }

    /// What stands between the names of a way, ` / ` without a call.
    #[must_use]
    pub fn between(mut self, words: impl Into<String>) -> Self {
        self.between = words.into();
        self
    }

    /// What the closed field says while nothing is chosen.
    #[must_use]
    pub fn placeholder(mut self, words: impl Into<String>) -> Self {
        self.placeholder = words.into();
        self
    }

    /// What can be typed in the search, while it is empty.
    #[must_use]
    pub fn search(mut self, words: &'a str) -> Self {
        self.search = words;
        self
    }

    /// What stands there when nothing was found.
    #[must_use]
    pub fn empty(mut self, words: impl Into<String>) -> Self {
        self.empty = words.into();
        self
    }

    /// Stands behind the name of a branch while the program loads what is in it.
    #[must_use]
    pub fn loading(mut self, words: impl Into<String>) -> Self {
        self.loading = words.into();
        self
    }

    /// The width. Without this it takes all there is.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// How high it and its rows are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.look = look::Branches::usual(density);
        self
    }

    /// Looks as the program says, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Branches) -> Self {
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

/// What a key does in the tree, `None` where it is for the text.
fn leads<Key>(key: Named, repeat: bool, page: isize, typed: bool) -> Option<Option<Event<Key>>> {
    Some(match key {
        Named::ArrowUp => Some(Event::Step(-1)),
        Named::ArrowDown => Some(Event::Step(1)),
        Named::PageUp => Some(Event::Step(-page)),
        Named::PageDown => Some(Event::Step(page)),
        Named::ArrowLeft if !typed => Some(Event::Out),
        Named::ArrowRight if !typed => Some(Event::In),
        Named::Home if !typed => Some(Event::First),
        Named::End if !typed => Some(Event::Last),
        Named::Enter => (!repeat).then_some(Event::Take),
        _ => return None,
    })
}

fn quiet<'a, R>(words: impl Into<String>, look: &look::Branches) -> Shortened<'a, R>
where
    R: Renderer<Font = Font> + 'a,
{
    let color = look.quiet.clone();
    shortened(words.into()).style(move |theme: &Theme| Style {
        color: Some(color.style(theme, ())),
    })
}

/// The look of a field for something to press.
fn pressed(face: &look::Field, theme: &Theme, status: button::Status) -> button::Style {
    let face = face.paint.style(
        theme,
        match status {
            button::Status::Active => text_input::Status::Active,
            button::Status::Hovered | button::Status::Pressed => text_input::Status::Hovered,
            button::Status::Disabled => text_input::Status::Disabled,
        },
    );
    button::Style {
        background: Some(face.background),
        text_color: face.value,
        border: face.border,
        ..button::Style::default()
    }
}

impl<'a, Key, Message> BranchField<'a, Key, Message>
where
    Key: Ord + Clone + 'static,
    Message: Clone + 'a,
{
    /// The closed field.
    fn closed<R: Renderer<Font = Font> + 'a>(&self) -> Stop<'a, Message, R> {
        let (branches, look) = (self.branches, &self.look);
        let mut cut = Cut::End;
        let value = self.words.clone().unwrap_or_else(|| {
            if let Some(key) = branches.only() {
                // The end says which one it is.
                cut = Cut::Start;
                return branches.way(key).join(&self.between);
            }
            branches.names().join(", ")
        });
        let mut words = if value.is_empty() {
            quiet(self.placeholder.clone(), look)
        } else {
            shortened(value.clone()).cut(cut)
        };
        if let Some(size) = look.face.text {
            words = words.points(size);
        }
        if let Some(font) = look.face.font {
            words = words.font(font);
        }
        let line = look.face.line.map_or(Length::Shrink, Length::Fixed);
        let words = Container::new(words.width(Length::Fill)).center_y(line);
        let shown = Row::new()
            .push(words)
            .push(arrow(&look.arrow))
            .spacing(gap::SMALL)
            .align_y(Alignment::Center);
        let open = self.enabled.then(|| (self.on_event)(Event::Open));
        let face = look.face.clone();
        // no-keyboard: the stop goes round it
        let shown = button::Button::new(shown)
            .on_press_maybe(open.clone())
            .padding(look.face.padding)
            .width(self.width)
            .style(move |theme, status| pressed(&face, theme, status));
        let shown = input::dotted_if(!self.enabled && look.usual, RADIUS, shown);
        let mut stop = Stop::button(shown, self.label.text.clone(), open.clone())
            .role(Role::Select)
            .letter(self.label.letter)
            .opens(open)
            .value(value)
            .expanded(branches.is_open())
            .look(look.face.focus);
        if let Some(description) = &self.description {
            stop = stop.description(description.clone());
        }
        match &self.id {
            Some(id) => stop.id(id.clone()),
            None => stop,
        }
    }

    /// The search and the tree.
    fn panel<R: Renderer<Font = Font> + 'a>(&self) -> Element<'a, Message, R> {
        let (branches, look, on_event) = (self.branches, &self.look, &self.on_event);
        let (live, led) = (Rc::<Live>::default(), Rc::<Cell<bool>>::default());
        let label = self.label.text.clone();
        let typed = Rc::clone(on_event);
        let mut field = input::search(label.clone(), branches.typed(), self.clear.clone())
            .placeholder(self.search)
            .on_input(move |text| typed(Event::Typed(text)))
            .look(look.field.clone());
        field.live = Some(Rc::clone(&live));

        let loading = self.loading.clone();
        let told = move |at: usize| {
            let (key, name, _) = branches.row(at);
            if branches.is_waiting(key) && !loading.is_empty() {
                format!("{name}, {loading}")
            } else {
                name.to_owned()
            }
        };
        let (shape, loading, query) = (
            look.clone(),
            self.loading.clone(),
            Query::new(branches.typed()),
        );
        let row = move |at: usize| -> Element<'a, Message, R> {
            let (key, name, found) = branches.row(at);
            let words = if found {
                shortened(name)
            } else {
                quiet(name, &shape)
            };
            let words = words.found(query.as_ref().filter(|_| found));
            let waits = branches.is_waiting(key) && !loading.is_empty();
            let waits = waits.then(|| quiet(loading.clone(), &shape).size(Size::Note));
            Row::new()
                .push(words)
                .push(waits)
                .spacing(gap::SMALL)
                .align_y(Alignment::Center)
                .into()
        };
        let keys = Keys::new(branches.shows(), move |at| branches.row(at).0.clone());
        let level = move |at| branches.level(at);
        let mut tree = Tree::new(label.clone(), keys, &branches.cursor, level, told, row)
            // What was found begins at its top.
            .id(format!("{label}\n{}", branches.typed()))
            .keeps_choice()
            .single()
            .shape(look.tree)
            .look(look.list.clone().on_release().focus(Focus::Program));
        let heard = Rc::clone(on_event);
        tree.list.on_event = Some(Box::new(move |event| {
            Some(heard(match event {
                list::Event::Click { key, .. } | list::Event::Open(key) => Event::Pick(key),
                list::Event::Turn { key, open } => Event::Turn(key, open),
                _ => return None,
            }))
        }));
        tree.list.ways.led = Some(Rc::clone(&led));
        tree.list = tree
            .list
            .chosen_by(move |at| branches.is_picked(branches.row(at).0));
        if !self.empty.is_empty() {
            let words = quiet(self.empty.clone(), look).cut(Cut::Lines(u16::MAX));
            tree = tree.empty(said(words, Role::Status, self.empty.clone(), None, None));
        }

        // As high as all rows, so that it stays as it is while some are opened, closed or found.
        let all = look.list.row * branches.count().max(3) as f32;
        let height = look.height.min(all);
        let page = ((height / look.list.row) as isize - 1).max(1);
        let (has_text, any) = (!branches.typed().is_empty(), branches.shows() > 0);
        let on_event = Rc::clone(on_event);
        Led {
            parts: [field.into(), tree.into(), space().into()],
            height,
            width: Some(look.least),
            spacing: look.spacing,
            live,
            led,
            leads: Box::new(move |key, repeat, _| {
                let does = leads(key, repeat, page, has_text);
                let does = does.filter(|_| any || key == Named::Enter)?;
                Some(does.map(|event| on_event(event)))
            }),
        }
        .into()
    }
}

impl<'a, Key, Message, R> From<BranchField<'a, Key, Message>> for Element<'a, Message, R>
where
    Key: Ord + Clone + 'static,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(field: BranchField<'a, Key, Message>) -> Self {
        let panel = (field.enabled && field.branches.is_open()).then(|| field.panel());
        let close = (field.on_event)(Event::Close);
        Popover::new(field.closed::<R>(), field.label.text.clone(), panel, close)
            .as_wide()
            .look(field.look.popover.clone())
            .into()
    }
}
