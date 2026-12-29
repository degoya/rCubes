//! How a palette is put together.

use std::rc::Rc;

use iced_core::text::{Alignment, Renderer};
use iced_core::widget::Id;
use iced_core::{Color, Font, Length, Theme};
use iced_widget::text::Style;
use iced_widget::{Column, Container, opaque};

use super::keys::Keys;
use super::line::Line;
use super::page::{Page, Part};
use super::{Event, Finder};
use crate::Element;
use crate::access::Role;
use crate::focus::Area;
use crate::icon::{Icon, icon};
use crate::input::field;
use crate::look::{self, PaletteStyle};
use crate::notice::said;
use crate::text::{Cut, Shortened, Size, shortened};
use crate::theme::Density;

pub(super) type Tell<'a, Message> = Rc<dyn Fn(Event) -> Message + 'a>;
type Count<'a> = Box<dyn Fn(usize) -> String + 'a>;

/// Shows a [`Finder`]: its field and the entries that were found. See the [module](super).
///
/// As an element it lies over the window, for [`layout::over`](crate::layout::over), and the focus
/// goes into its field. [`panel`](Self::panel) is the same for a
/// [`Popover`](crate::float::Popover).
///
/// The arrows, Page Up and Page Down choose while the caret stays in the field, Enter takes the
/// chosen entry and Escape closes. The wheel and a finger move the entries. No key but Tab goes on
/// to what lies below.
pub struct Palette<'a, Action, Message> {
    label: String,
    finder: &'a Finder<Action>,
    on_event: Tell<'a, Message>,
    title: Option<String>,
    placeholder: &'a str,
    empty: String,
    parts: Option<(String, String)>,
    more: Option<Count<'a>>,
    choose_first: String,
    id: Option<Id>,
    look: look::Palette,
}

impl<'a, Action, Message> Palette<'a, Action, Message> {
    /// The label says what is looked for, to whoever cannot see it. The program gives each event to
    /// [`Finder::update`].
    pub fn new(
        label: impl Into<String>,
        finder: &'a Finder<Action>,
        on_event: impl Fn(Event) -> Message + 'a,
    ) -> Self {
        Self {
            label: label.into(),
            finder,
            on_event: Rc::new(on_event),
            title: None,
            placeholder: "",
            empty: String::new(),
            parts: None,
            more: None,
            choose_first: String::new(),
            id: None,
            look: look::Palette::usual(Density::default()),
        }
    }

    /// What it asks, above the field. Without a title nobody sees the label.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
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

    /// The headings above those that were [used last](Finder::recent) and above all others, while
    /// nothing is typed.
    #[must_use]
    pub fn parts(mut self, last: impl Into<String>, others: impl Into<String>) -> Self {
        self.parts = Some((last.into(), others.into()));
        self
    }

    /// Says below the entries how many follow.
    #[must_use]
    pub fn more(mut self, words: impl Fn(usize) -> String + 'a) -> Self {
        self.more = Some(Box::new(words));
        self
    }

    /// What Enter says while nothing is chosen, when the palette is [asking](Finder::asking).
    #[must_use]
    pub fn choose_first(mut self, words: impl Into<String>) -> Self {
        self.choose_first = words.into();
        self
    }

    /// The name of its field, for iced's `focus`.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How high its field and its entries are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.look = look::Palette::usual(density);
        self
    }

    /// Looks and behaves as the program says, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Palette) -> Self {
        self.look = look;
        self
    }

    /// Only what is in it, without a card, for a [`Popover`](crate::float::Popover) at the button
    /// that asked. It is as wide as its room, and has no title.
    pub fn panel<R>(mut self) -> Element<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        self.title = None;
        let (tell, look) = (Rc::clone(&self.on_event), self.look.clone());
        Keys::new(self.content(), tell, &look, false).into()
    }

    /// The title, the field and what is below it.
    fn content<R>(self) -> Element<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let Self {
            label,
            finder,
            on_event,
            title,
            placeholder,
            empty,
            parts,
            more,
            choose_first,
            id,
            look,
        } = self;
        let title = title.map(|title| {
            let mut words = set(title, &look).cut(Cut::Lines(3));
            if let Some(font) = look.title {
                words = words.font(font);
            }
            words
        });
        let typed = Rc::clone(&on_event);
        let mut field = field(label.as_str(), finder.typed())
            .placeholder(placeholder)
            .on_input(move |text| typed(Event::Typed(text)))
            .look(look.field.clone().focus(look.focus));
        if let Some(id) = id {
            field = field.id(id);
        }
        let nothing = finder.shown.is_empty() && !empty.is_empty();
        let nothing = nothing.then(|| {
            let words = set(empty.clone(), &look).cut(Cut::Lines(u16::MAX));
            said(
                colored(words, &look, quiet),
                Role::Status,
                empty,
                None,
                None,
            )
        });
        let first = (finder.unchosen && !choose_first.is_empty()).then(|| {
            let words = set(choose_first.clone(), &look).cut(Cut::Lines(u16::MAX));
            let sign = look.signs.then(|| {
                let paint = look.paint.clone();
                icon(Icon::Error, 14).style(move |theme: &Theme| Style {
                    color: Some(paint.style(theme, ()).danger),
                })
            });
            let row = iced_widget::Row::new()
                .push(sign)
                .push(colored(words, &look, |style| style.danger))
                .spacing(crate::theme::space::TINY)
                .align_y(iced_core::Alignment::Center);
            said(row, Role::Status, choose_first, None, None)
        });
        // Where nothing scrolls there is no room for entries when there are none.
        let page = (look.turns || !finder.shown.is_empty())
            .then(|| page(label, finder, &on_event, parts, more, &look));
        let below = Column::new()
            .push(field)
            .push(nothing)
            .push(first)
            .push(page)
            .spacing(look.spacing.1);
        Column::new()
            .push(title)
            .push(below)
            .spacing(look.spacing.0)
            .into()
    }
}

/// Words as the look sets them.
fn set<'a, R>(words: impl Into<String>, look: &look::Palette) -> Shortened<'a, R>
where
    R: Renderer<Font = Font> + 'a,
{
    let mut words = shortened(words.into()).shaping(look.shaping);
    if let Some(size) = look.text {
        words = words.points(size);
    }
    if let Some(font) = look.font {
        words = words.font(font);
    }
    words
}

fn quiet(style: PaletteStyle) -> Color {
    style.quiet
}

fn colored<'a, R: Renderer>(
    words: Shortened<'a, R>,
    look: &look::Palette,
    color: fn(PaletteStyle) -> Color,
) -> Shortened<'a, R> {
    let paint = look.paint.clone();
    words.style(move |theme| Style {
        color: Some(color(paint.style(theme, ()))),
    })
}

/// The entries in sight, with their headings and what follows.
fn page<'a, Action, Message, R>(
    label: String,
    finder: &'a Finder<Action>,
    on_event: &Tell<'a, Message>,
    headings: Option<(String, String)>,
    more: Option<Count<'a>>,
    look: &look::Palette,
) -> Page<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    let heading = |words: String, font: Option<Font>| {
        let size = look.heading.0;
        let mut shown = set(words.clone(), look).size(Size::Note);
        if let Some(size) = size {
            shown = shown.points(size);
        }
        if let Some(font) = font {
            shown = shown.font(font);
        }
        let shown = colored(shown, look, quiet);
        let shown = Container::new(shown)
            .padding([0.0, look.row.1])
            .center_y(Length::Fill);
        said(shown, Role::Heading, words, None, None)
    };
    let (parted, size) = (finder.parted(), finder.size());
    let (last, others) = headings.filter(|_| parted > 0).unzip();
    let reserved = usize::from(last.is_some()) * 2 + usize::from(more.is_some());
    let mut parts = Vec::new();
    for at in finder.first..finder.shown.len().min(finder.first + size) {
        let Some(entry) = finder.entry(at) else {
            break;
        };
        let words = match at {
            0 => &last,
            at if at == parted => &others,
            _ => &None,
        };
        if let Some(words) = words {
            parts.push(Part::Heading(heading(words.clone(), look.heading.1)));
        }
        let query = finder.query.as_ref().filter(|_| look.signs);
        let words = |words: &String| set(words, look).found(query);
        let name = words(&entry.label);
        let name = if entry.action.is_some() {
            name
        } else {
            colored(name, look, |style| style.disabled)
        };
        let small = |words: Shortened<'a, R>| colored(words, look, quiet);
        let content = [
            name.into(),
            small(words(&entry.group)).into(),
            // The colour of the entry, because it is about how it is and not how to reach it.
            set(&entry.note, look).into(),
            small(words(&entry.keys)).into(),
        ];
        let line = Line::new(content, look, Rc::clone(on_event));
        parts.push(Part::Entry(line.of(finder, at, entry).into()));
    }
    let left = finder.shown.len().saturating_sub(finder.first + size);
    if let Some(words) = more.filter(|_| left > 0) {
        parts.push(Part::Heading(heading(words(left), None)));
    }
    Page {
        label,
        parts,
        heights: (look.row.0, look.heading.2, look.gap),
        reserved,
        wanted: finder.wanted(),
        size,
        on_event: Rc::clone(on_event),
    }
}

impl<'a, Action, Message, R> From<Palette<'a, Action, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(palette: Palette<'a, Action, Message>) -> Self {
        let (tell, look) = (Rc::clone(&palette.on_event), palette.look.clone());
        let label = palette.title.clone();
        let label = label.unwrap_or_else(|| palette.label.clone());
        let (card, backdrop) = (look.paint.clone(), look.paint.clone());
        let content = Container::new(palette.content())
            .padding(look.padding)
            .width(Length::Fill)
            .max_width(look.width)
            .style(move |theme| card.style(theme, ()).card);
        let content = Container::new(content)
            .padding(look.margin)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center);
        let whole = Container::new(Area::new(Keys::new(content, tell, &look, true), label));
        opaque(whole.style(move |theme| backdrop.style(theme, ()).backdrop.into()))
    }
}
