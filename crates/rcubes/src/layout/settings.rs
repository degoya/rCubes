//! A page of settings as a list of entries.

use iced_core::layout::Limits;
use iced_core::text::{Alignment, Renderer};
use iced_core::{Color, Font, Length, Padding, Point, Size, Theme};
use iced_widget::{Column, Container, MouseArea, Row, container};

use super::card::card;
use super::columns::{columns, in_columns, lined};
use super::placed::{Lay, Placed};
use super::waits::Waits;
use crate::Element;
use crate::access::Role;
use crate::float::{Combo, Select};
use crate::focus::{Label, Marked, complete, key};
use crate::icon::Glyph;
use crate::input::{self, Button, Field, Tick};
use crate::notice::{empty, said};
use crate::search::Query;
use crate::text::Size as Step;
use crate::theme::{Colors, Density, RADIUS, Role as Ink, TEXT, space};

/// How wide a field and a list get, so that they still belong to their words.
const CONTROL: f32 = 360.0;
/// What a name has at least beside its control, if it is that long.
const NAME: f32 = 120.0;
/// A field or a list beside its name is at least so wide, or nobody can read what is in it.
const FIELD: f32 = 160.0;
/// The words of a tick begin so far behind it.
const BESIDE_SWITCH: f32 = 32.0 + space::SMALL;
const BESIDE_BOX: f32 = 16.0 + space::SMALL;

/// A list of values, whatever they are.
trait Choice<'a, Message, R> {
    fn label(&mut self) -> &mut Marked;
    fn options(&self) -> Vec<String>;
    fn view(self: Box<Self>, density: Density, about: Option<String>) -> Element<'a, Message, R>;
}

impl<'a, T, Message, R> Choice<'a, Message, R> for Select<'a, T, Message>
where
    T: ToString + Clone + PartialEq + 'a,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn label(&mut self) -> &mut Marked {
        &mut self.label
    }

    fn options(&self) -> Vec<String> {
        self.options.iter().map(ToString::to_string).collect()
    }

    fn view(self: Box<Self>, density: Density, about: Option<String>) -> Element<'a, Message, R> {
        let select = self.density(density);
        match about {
            Some(about) => select.description(about).into(),
            None => select.into(),
        }
    }
}

impl<'a, T, Message, R> Choice<'a, Message, R> for Combo<'a, T, Message, R>
where
    T: ToString + Clone + PartialEq + 'a,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn label(&mut self) -> &mut Marked {
        &mut self.label
    }

    fn options(&self) -> Vec<String> {
        self.options.iter().map(ToString::to_string).collect()
    }

    fn view(self: Box<Self>, density: Density, about: Option<String>) -> Element<'a, Message, R> {
        let combo = self.density(density);
        match about {
            Some(about) => combo.description(about).into(),
            None => combo.into(),
        }
    }
}

enum What<'a, Message, R> {
    Tick(Tick<Message>),
    Select(Box<dyn Choice<'a, Message, R> + 'a>),
    Field(Box<Field<'a, Message>>),
    Button(Marked, Button<Message>),
    Content(Marked, Element<'a, Message, R>),
}

/// What it says while it waits, and what ends that.
struct Waiting<Message> {
    now: bool,
    words: String,
    cancel: Marked,
    on_cancel: Message,
}

/// One setting: its name, its control and what is said about it.
///
/// Alone, as an element, it is one line: the name at the left with what is said about it below, and the control at
/// the right. Where both have no room beside each other, the control goes below. Several of them stand in
/// [`lines`](super::lines).
pub struct Entry<'a, Message, R = iced_widget::Renderer> {
    what: What<'a, Message, R>,
    about: Option<String>,
    keywords: String,
    density: Density,
    waits: Option<Waiting<Message>>,
}

impl<'a, Message, R> Entry<'a, Message, R> {
    fn new(what: What<'a, Message, R>) -> Self {
        Self {
            what,
            about: None,
            keywords: String::new(),
            density: Density::default(),
            waits: None,
        }
    }

    /// A [`switch`](crate::input::switch), or a [`checkbox`](crate::input::checkbox) where a button
    /// confirms the page.
    pub fn tick(tick: Tick<Message>) -> Self {
        Self::new(What::Tick(tick))
    }

    /// One of several values, with its label above it.
    pub fn select<T>(select: Select<'a, T, Message>) -> Self
    where
        T: ToString + Clone + PartialEq + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        Self::new(What::Select(Box::new(select)))
    }

    /// One of many values, found by typing, with its label above it.
    pub fn combo<T>(combo: Combo<'a, T, Message, R>) -> Self
    where
        T: ToString + Clone + PartialEq + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        Self::new(What::Select(Box::new(combo)))
    }

    /// A line of text or a [`number`](crate::input::number).
    pub fn field(field: Field<'a, Message>) -> Self {
        Self::new(What::Field(Box::new(field)))
    }

    /// Something to do, with a name above its button.
    pub fn button(name: impl Into<String>, button: Button<Message>) -> Self {
        Self::new(What::Button(name.into().into(), button))
    }

    /// Anything else, below its name. Its controls say by themselves what they are.
    pub fn content(name: impl Into<String>, content: impl Into<Element<'a, Message, R>>) -> Self {
        Self::new(What::Content(name.into().into(), content.into()))
    }

    /// What it does, in small words below it.
    #[must_use]
    pub fn about(mut self, words: impl Into<String>) -> Self {
        self.about = Some(words.into());
        self
    }

    /// More words that find it, which nobody sees, such as what other programs call it.
    #[must_use]
    pub fn keywords(mut self, words: impl Into<String>) -> Self {
        self.keywords = words.into();
        self
    }

    /// How high its control is where it stands alone. On a page that is [`Settings::density`].
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// It can wait for something from outside, such as a key of another device that somebody presses. While it
    /// `waits` it is lit, says so with `words`, and has a button with the words `cancel` in the place of its
    /// control. That button and Escape send `on_cancel`, also when the keyboard is elsewhere in the window. Only an
    /// open list and a text field that has the keyboard use the first Escape for themselves. It is always a line.
    ///
    /// The program knows when what it waits for has come. Say `waits(false, ...)` then, and not nothing: so the
    /// keyboard stays in the line when its control changes.
    #[must_use]
    pub fn waits(
        mut self,
        waits: bool,
        words: impl Into<String>,
        cancel: impl Into<Marked>,
        on_cancel: Message,
    ) -> Self {
        self.waits = Some(Waiting {
            now: waits,
            words: words.into(),
            cancel: cancel.into(),
            on_cancel,
        });
        self
    }

    fn name(&mut self) -> &mut Marked {
        match &mut self.what {
            What::Tick(tick) => &mut tick.words,
            What::Select(select) => select.label(),
            What::Field(field) => &mut field.label,
            What::Button(name, _) | What::Content(name, _) => name,
        }
    }

    /// The text whose letter reaches it.
    fn control(&mut self) -> Option<&mut Marked> {
        match &mut self.what {
            What::Button(_, button) => Some(&mut button.label),
            What::Tick(tick) => Some(&mut tick.words),
            What::Select(select) => Some(select.label()),
            What::Field(field) => Some(&mut field.label),
            What::Content(..) => None,
        }
    }

    /// Whether the search finds it, by itself or by its group. Then its name is marked.
    fn found(&mut self, query: &Query, group: &[&str]) -> bool {
        let mut texts = match &self.what {
            What::Select(select) => select.options(),
            What::Button(_, button) => vec![button.label.text.clone()],
            _ => Vec::new(),
        };
        texts.push(self.name().text.clone());
        let more = [Some(&*self.keywords), self.about.as_deref()];
        let texts = texts.iter().map(String::as_str);
        let found = query.finds(
            texts
                .chain(more.into_iter().flatten())
                .chain(group.iter().copied()),
        );
        if found {
            let name = self.name();
            name.found = query.marks(&name.text);
        }
        found
    }

    fn view(self, density: Density, query: Option<&Query>) -> Element<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        if self.waits.is_some() {
            return self.density(density).line(query);
        }
        let Self { what, about, .. } = self;
        let explained = |indent: f32| {
            let words = about.clone().map(|about| small(about, query));
            words.map(|words| Container::new(words).padding(Padding::ZERO.left(indent)))
        };
        let column = match what {
            What::Tick(tick) => {
                let indent = if tick.is_switch {
                    BESIDE_SWITCH
                } else {
                    BESIDE_BOX
                };
                let mut stop = tick.density(density).stop();
                if let Some(about) = &about {
                    stop = stop.description(about);
                }
                Column::new().push(stop).push(explained(indent))
            }
            What::Select(mut select) => Column::new()
                .push(Label::new(select.label().clone()).wrap(Alignment::Default))
                .push(narrow(select.view(density, about.clone())))
                .push(explained(0.0)),
            What::Field(mut field) => {
                field.about.clone_from(&about);
                Column::new()
                    .push(narrow(field.density(density).into()))
                    .push(explained(0.0))
            }
            What::Button(name, button) => {
                let mut said = vec![name.text.clone()];
                said.extend(about.clone());
                let stop = button.density(density).stop();
                Column::new()
                    .push(Label::new(name).wrap(Alignment::Default))
                    .push(explained(0.0))
                    .push(stop.description(said.join("\n")))
            }
            What::Content(name, content) => {
                let name =
                    (!name.text.is_empty()).then(|| Label::new(name).wrap(Alignment::Default));
                Column::new().push(name).push(explained(0.0)).push(content)
            }
        };
        column.spacing(space::TINY).width(Length::Fill).into()
    }

    /// The name at the left, the control at the right.
    fn line(self, query: Option<&Query>) -> Element<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let Self {
            what,
            about,
            density,
            waits,
            ..
        } = self;
        // A click on the name does what the control does.
        let mut on_press = None;
        let (name, control): (Marked, Element<'a, Message, R>) = match what {
            What::Tick(mut tick) => {
                let (name, message) = tick.alone();
                on_press = message;
                let mut stop = tick.density(density).stop();
                if let Some(about) = &about {
                    stop = stop.description(about);
                }
                (name, stop.into())
            }
            What::Select(mut select) => {
                let name = select.label().clone();
                (name, select.view(density, about.clone()))
            }
            What::Field(mut field) => {
                field.about.clone_from(&about);
                field.bare = true;
                (field.label.clone(), field.density(density).into())
            }
            What::Button(name, button) => {
                let mut said = vec![name.text.clone()];
                said.extend(about.clone());
                let stop = button.density(density).stop();
                (name, stop.description(said.join("\n")).into())
            }
            What::Content(name, content) => (name, content),
        };
        let now = waits.as_ref().is_some_and(|waits| waits.now);
        let is_named = !name.text.is_empty();
        let text = name.text.clone();
        let label = is_named.then(|| {
            let label = Label::new(name).wrap(Alignment::Default);
            // no-keyboard: the control does the same
            let label = MouseArea::new(label);
            match on_press.filter(|_| !now) {
                Some(message) => label.on_press(message),
                None => label,
            }
        });
        let words = Column::new()
            .push(label)
            .push(about.map(|about| small(about, query)))
            .spacing(space::TINY / 2.0);
        let control = match &waits {
            Some(waits) if now => {
                let said_so = said(
                    Label::new(waits.words.clone().into()).wrap(Alignment::Default),
                    Role::Status,
                    format!("{text}: {}", waits.words),
                    None,
                    None,
                );
                let cancel = input::button(waits.cancel.clone(), Some(waits.on_cancel.clone()));
                let line = Row::new().push(said_so).push(cancel.density(density));
                let line = line.spacing(space::MEDIUM);
                // The button keeps its words whole and goes below where there is no room.
                line.align_y(iced_core::Alignment::Center)
                    .wrap()
                    .vertical_spacing(space::TINY)
                    .into()
            }
            _ => control,
        };
        let fills = !now && control.as_widget().size().width.is_fill();
        let place = Box::new(move |lay: Lay<'_>, room| across(lay, room, is_named, fills));
        let line = Element::new(Placed {
            parts: vec![words.into(), control],
            place,
            keys: vec![0, 1],
            row: false,
            width: Length::Fill,
        });
        let sides = if now { space::SMALL } else { 0.0 };
        let line =
            Container::new(line)
                .padding([space::SMALL, sides])
                .style(move |theme: &Theme| {
                    if now {
                        lit(theme)
                    } else {
                        container::Style::default()
                    }
                });
        match waits {
            Some(waits) => Element::new(Waits {
                content: line.into(),
                on_cancel: waits.now.then_some(waits.on_cancel),
            }),
            None => line.into(),
        }
    }
}

impl<'a, Message, R> From<Entry<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(entry: Entry<'a, Message, R>) -> Self {
        entry.line(None)
    }
}

/// A line that waits.
fn lit(theme: &Theme) -> container::Style {
    let colors = Colors::of(theme);
    let ground = colors.get(Ink::Selection);
    let ink = colors.get(Ink::Accent).readable(&[ground], TEXT);
    container::background(Color::from(ground))
        .color(ink)
        .border(iced_core::border::rounded(RADIUS))
}

/// The words at the left and the control at the right, or below where there is too little room. A control that
/// takes all there is gets half, or what it needs to be read.
fn across(lay: Lay<'_>, room: Size, is_named: bool, fills: bool) -> (Size, Vec<Point>) {
    let most = |width: f32| {
        // In the height it is only as high as what is in it, also where there is no end.
        let room = Size::new(width.max(0.0), room.height);
        Limits::with_compression(Size::ZERO, room, Size::new(false, true))
    };
    if !is_named {
        // Something of its own, which has the whole line, below what is said about it.
        let words = lay(0, most(room.width));
        let y = if words.height > 0.0 {
            words.height + space::TINY
        } else {
            0.0
        };
        let control = lay(1, most(room.width));
        let places = vec![Point::ORIGIN, Point::new(0.0, y)];
        return (Size::new(room.width, y + control.height), places);
    }
    let wish = lay(0, most(room.width)).width;
    let half = if fills {
        // Beside a short name it may have more than half.
        let rest = room.width - wish.min(NAME) - space::MEDIUM;
        CONTROL.min(room.width / 2.0).max(FIELD.min(rest))
    } else {
        room.width
    };
    let control = lay(1, most(half));
    let left = room.width - control.width - space::MEDIUM;
    if left >= wish.min(NAME) && !(fills && half < FIELD) {
        let words = lay(0, most(left));
        let height = words.height.max(control.height);
        let middle = |size: Size| ((height - size.height) / 2.0).round();
        let places = vec![
            Point::new(0.0, middle(words)),
            Point::new(room.width - control.width, middle(control)),
        ];
        return (Size::new(room.width, height), places);
    }
    let words = lay(0, most(room.width));
    let control = lay(
        1,
        most(if fills {
            CONTROL.min(room.width)
        } else {
            room.width
        }),
    );
    let y = words.height + space::TINY;
    (
        Size::new(room.width, y + control.height),
        vec![Point::ORIGIN, Point::new(0.0, y)],
    )
}

/// Entries that belong together, under one name.
pub struct Group<'a, Message, R = iced_widget::Renderer> {
    name: String,
    icon: Option<Glyph>,
    about: Option<String>,
    entries: Vec<Entry<'a, Message, R>>,
}

impl<'a, Message, R> Group<'a, Message, R> {
    /// An empty name is not shown.
    pub fn new(
        name: impl Into<String>,
        entries: impl IntoIterator<Item = Entry<'a, Message, R>>,
    ) -> Self {
        Self {
            name: name.into(),
            icon: None,
            about: None,
            entries: entries.into_iter().collect(),
        }
    }

    /// Stands before the name where the groups are [cards](Settings::cards).
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Glyph>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// What holds for all of them, below the name.
    #[must_use]
    pub fn about(mut self, words: impl Into<String>) -> Self {
        self.about = Some(words.into());
        self
    }
}

/// A page of settings. The program gives the list with the values of now, and gets a message for
/// each change; the page draws the entries, leads the keyboard and searches.
///
/// It is as high as its entries, so the program puts it into a `scrollable`. The content of a
/// [`dialog`](super::dialog) scrolls by itself.
///
/// ```
/// # use rcubes::layout::{Entry, Group, Settings};
/// # use rcubes::{float::Select, input};
/// # #[derive(Clone)] enum Message { Look(&'static str), Sound(bool), Search(String) }
/// # fn view(typed: &str) -> rcubes::Element<'_, Message> {
/// let look = Select::new("Colours", ["Light", "Dark"], Some("Dark"), Message::Look);
/// let sound = input::switch("Sounds", true, Some(Message::Sound(false)));
/// let entries = [
///     Entry::select(look).keywords("theme night"),
///     Entry::tick(sound).about("When a job is done."),
/// ];
/// let search = input::field("Search", typed).on_input(Message::Search);
/// Settings::new([Group::new("General", entries)])
///     .search(search, "No setting has these words.")
///     .into()
/// # }
/// ```
pub struct Settings<'a, Message, R = iced_widget::Renderer> {
    groups: Vec<Group<'a, Message, R>>,
    search: Option<(Field<'a, Message>, String)>,
    letters: bool,
    density: Density,
    form: Form,
}

/// How the entries of a page stand.
#[derive(Clone, Copy, PartialEq)]
enum Form {
    /// The control below its name.
    Below,
    /// The control at the right, with lines between the entries.
    Lines,
    /// The same, and each group is a card. A column is at least so wide.
    Cards(f32),
}

impl<'a, Message, R> Settings<'a, Message, R> {
    /// All groups in their order.
    pub fn new(groups: impl IntoIterator<Item = Group<'a, Message, R>>) -> Self {
        Self {
            groups: groups.into_iter().collect(),
            search: None,
            letters: false,
            density: Density::default(),
            form: Form::Below,
        }
    }

    /// A field above the entries. While something stands in it, only the entries are there in which
    /// each word is found: in the name, the explanation, the values of a list, the
    /// [`keywords`](Entry::keywords) or the name of the group. What somebody typed into a setting is
    /// never looked through. `nothing` says that no entry was found.
    #[must_use]
    pub fn search(mut self, field: Field<'a, Message>, nothing: impl Into<String>) -> Self {
        self.search = Some((field, nothing.into()));
        self
    }

    /// Gives each entry without a letter one that no other entry has. The page does not know the
    /// letters of the rest of the window; where they matter use [`assign`](crate::focus::assign).
    #[must_use]
    pub fn letters(mut self) -> Self {
        self.letters = true;
        self
    }

    /// Each entry is one line, with its name at the left, its control at the right, and a line to the next one.
    /// Where both have no room beside each other, the control goes below.
    #[must_use]
    pub fn lines(mut self) -> Self {
        self.form = Form::Lines;
        self
    }

    /// The same, and each group is a [`card`](super::card). They stand in two [`columns`](super::columns), or in
    /// one where a column would be narrower than `least`.
    #[must_use]
    pub fn cards(mut self, least: f32) -> Self {
        self.form = Form::Cards(least);
        self
    }

    /// How high the controls are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }
}

impl<'a, Message, R> From<Settings<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(settings: Settings<'a, Message, R>) -> Self {
        let Settings {
            mut groups,
            mut search,
            letters,
            density,
            form,
        } = settings;
        if letters {
            let field = search.iter_mut().map(|(field, _)| &mut field.label);
            let entries = groups.iter_mut().flat_map(|group| &mut group.entries);
            let mut all: Vec<_> = field.chain(entries.filter_map(Entry::control)).collect();
            complete(&mut all);
        }
        let typed = search.as_ref().map_or("", |(field, _)| &*field.value);
        let query = Query::new(typed);
        let query = query.as_ref();

        // By its name each entry keeps its state when others come and go.
        let (mut keys, mut parts) = (Vec::new(), Vec::new());
        let (mut names, mut cards) = (Vec::new(), Vec::new());
        let mut add = |name, part| {
            keys.push(name);
            parts.push(part);
        };
        let mut any = false;
        let mut nothing = None;
        if let Some((field, words)) = search {
            let field = Element::from(field.density(density));
            add(key("search"), narrow(field).into());
            nothing = Some(words);
        }
        for (at, group) in groups.into_iter().enumerate() {
            let Group {
                name,
                icon,
                about,
                mut entries,
            } = group;
            if let Some(query) = query {
                let group = [Some(&*name), about.as_deref()];
                let group: Vec<_> = group.into_iter().flatten().collect();
                entries.retain_mut(|entry| entry.found(query, &group));
            }
            if entries.is_empty() {
                continue;
            }
            let lined_up = |entries: Vec<Entry<'a, Message, R>>| {
                let entries = entries.into_iter().map(|mut entry| {
                    let key = key((at, &entry.name().text));
                    (key, entry.density(density).line(query))
                });
                lined(entries)
            };
            if let Form::Cards(_) = form {
                let about = about.map(|about| small(about, query));
                let content = Column::new().push(about).push(lined_up(entries));
                let mut card = card(content.spacing(space::SMALL));
                if !name.is_empty() {
                    let words = marked(name.clone(), query).step(Step::Heading);
                    let words = said(words, Role::Heading, name.clone(), None, None);
                    card = card.title(name).words(words);
                }
                if let Some(icon) = icon {
                    card = card.icon(icon);
                }
                names.push(key((at, "")));
                cards.push(Element::from(card));
                any = true;
                continue;
            }
            if !name.is_empty() {
                let row = heading(name.clone(), about, any, query);
                add(key((at, "")), row);
            }
            any = true;
            if form == Form::Lines {
                add(key((at, "lines")), lined_up(entries));
                continue;
            }
            for mut entry in entries {
                let row = key((at, &entry.name().text));
                add(row, entry.view(density, query));
            }
        }
        if let Form::Cards(least) = form
            && any
        {
            add(key("cards"), columns(cards, least).keys(names).into());
        }
        if let Some(words) = nothing.filter(|_| !any && query.is_some()) {
            add(key("nothing"), empty(words, None, density));
        }
        let count = parts.len();
        Self::new(Placed {
            parts,
            place: Box::new(move |lay, room| in_columns(lay, room, (count, 1), space::LARGE)),
            keys,
            row: false,
            width: Length::Fill,
        })
    }
}

fn narrow<'a, Message, R>(control: Element<'a, Message, R>) -> Container<'a, Message, Theme, R>
where
    Message: 'a,
    R: iced_core::Renderer + 'a,
{
    Container::new(control).max_width(CONTROL)
}

/// The name of a group, further away from what stands above it.
fn heading<'a, Message, R>(
    name: String,
    about: Option<String>,
    below: bool,
    query: Option<&Query>,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    let words = marked(name.clone(), query).step(Step::Heading);
    let words = said(words, Role::Heading, name, about.clone(), None);
    let column = Column::new()
        .push(words)
        .push(about.map(|about| small(about, query)))
        .spacing(space::TINY);
    let above = if below { space::SMALL } else { 0.0 };
    Container::new(column)
        .padding(Padding::ZERO.top(above))
        .into()
}

fn marked(words: String, query: Option<&Query>) -> Label {
    let mut words = Marked::from(words);
    words.found = query.map_or_else(Vec::new, |query| query.marks(&words.text));
    Label::new(words).wrap(Alignment::Default)
}

/// An explanation.
fn small<'a, Message, R>(words: String, query: Option<&Query>) -> Element<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    let words = marked(words, query).step(Step::Note);
    let style = |theme: &Theme| container::Style {
        text_color: Some(Color::from(Colors::of(theme).get(Ink::TextMuted))),
        ..container::Style::default()
    };
    Container::new(words).style(style).into()
}
