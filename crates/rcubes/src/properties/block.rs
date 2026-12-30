//! The table of properties as a program puts it together.

use std::rc::Rc;

use iced_core::{Alignment, Font, Length, text};
use iced_widget::{Row, Space, container, scrollable};

use super::Value;
use super::state::{Did, Event, Line, Of, State};
use crate::Element;
use crate::float::{Popover, Select, Tooltip};
use crate::icon::Icon;
use crate::input::{self, Check, ColorWords};
use crate::list::Keys;
use crate::look;
use crate::notice::folding;
use crate::sheet::{DOTS, explained};
use crate::table::{CellEvent, CellTyping, Cells, Column, Edit, Table, Width};
use crate::text::{muted, shortened};
use crate::theme::{Density, space};

/// The words of [`Properties`], in the language of the program.
#[derive(Debug, Clone)]
pub struct Words {
    /// Above the names.
    pub name: String,
    /// Above the values.
    pub value: String,
    /// The button that gives a property its usual value back.
    pub reset: String,
    /// Said of a property that has another value than usual.
    pub changed: String,
    /// Said of a group that is closed.
    pub folded: String,
    /// A tick that is on, in what is copied and read out.
    pub on: String,
    /// One that is off.
    pub off: String,
    /// The button that shows a secret, said of a hidden value, and the button that hides it again.
    pub secret: [String; 3],
    /// Below a text that is no number, or none that is allowed.
    pub wrong: String,
    /// Those of a colour.
    pub color: ColorWords,
}

impl Words {
    fn ticks(&self) -> [&str; 2] {
        [&self.on, &self.off]
    }
}

/// One line: a name and its value.
#[derive(Debug, Clone)]
pub struct Property<Key> {
    key: Key,
    name: String,
    value: Value,
    help: String,
    wrong: Option<String>,
    is_changed: bool,
    is_enabled: bool,
    /// Whether it is a secret, and whether that is seen.
    secret: Option<bool>,
}

impl<Key> Property<Key> {
    /// The program knows it by its key.
    pub fn new(key: Key, name: impl Into<String>, value: Value) -> Self {
        Self {
            key,
            name: name.into(),
            value,
            help: String::new(),
            wrong: None,
            is_changed: false,
            is_enabled: true,
            secret: None,
        }
    }

    /// What it is for. It stands below the table while the cursor is there.
    #[must_use]
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = help.into();
        self
    }

    /// It has another value than usual. That is seen, and it can be reset.
    #[must_use]
    pub fn changed(mut self, changed: bool) -> Self {
        self.is_changed = changed;
        self
    }

    /// Without it the value is only shown.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.is_enabled = enabled;
        self
    }

    /// The words below a wrong number, such as "From 1 to 100", in place of the usual ones.
    #[must_use]
    pub fn wrong(mut self, words: impl Into<String>) -> Self {
        self.wrong = Some(words.into());
        self
    }

    /// The text is a secret. While it is not `shown`, dots stand there, and it is neither copied nor read
    /// out nor emptied.
    #[must_use]
    pub fn secret(mut self, shown: bool) -> Self {
        self.secret = Some(shown);
        self
    }

    fn is_hidden(&self) -> bool {
        self.secret == Some(false)
    }
}

/// Properties that belong together, below a heading that folds.
#[derive(Debug, Clone)]
pub struct Group<Key> {
    key: Key,
    title: String,
    properties: Vec<Property<Key>>,
    is_open: bool,
}

impl<Key> Group<Key> {
    /// Its key may be that of a property. With an empty title there is no heading.
    pub fn new(
        key: Key,
        title: impl Into<String>,
        properties: impl IntoIterator<Item = Property<Key>>,
    ) -> Self {
        Self {
            key,
            title: title.into(),
            properties: properties.into_iter().collect(),
            is_open: true,
        }
    }

    /// Whether its properties show, else only the heading.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.is_open = open;
        self
    }
}

type Say<'a, Key, Message> = Rc<dyn Fn(Event<Key>) -> Message + 'a>;

/// Names and values below each other. See the [module](super).
pub struct Properties<'a, Key, Message> {
    label: String,
    words: Words,
    groups: Vec<Group<Key>>,
    state: &'a State<Key>,
    on_event: Say<'a, Key, Message>,
    density: Density,
    look: Option<look::List>,
    head: Option<look::Head>,
    cells: look::Cells,
}

impl<'a, Key, Message> Properties<'a, Key, Message> {
    /// The label says what has these properties. It takes all the room there is.
    pub fn new(
        label: impl Into<String>,
        words: Words,
        groups: impl IntoIterator<Item = Group<Key>>,
        state: &'a State<Key>,
        on_event: impl Fn(Event<Key>) -> Message + 'a,
    ) -> Self {
        Self {
            label: label.into(),
            words,
            groups: groups.into_iter().collect(),
            state,
            on_event: Rc::new(on_event),
            density: Density::default(),
            look: None,
            head: None,
            cells: look::Cells::default(),
        }
    }

    /// How high the controls are. A row is 4 higher.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// The rows look as the program says.
    #[must_use]
    pub fn look(mut self, look: look::List) -> Self {
        self.look = Some(look);
        self
    }

    /// The head looks as the program says.
    #[must_use]
    pub fn head(mut self, look: look::Head) -> Self {
        self.head = Some(look);
        self
    }

    /// The cell of the cursor and the chosen ones look as the program says.
    #[must_use]
    pub fn cells(mut self, look: look::Cells) -> Self {
        self.cells = look;
        self
    }
}

/// What the parts of the table ask while it is laid out.
struct Shown<'a, Key, Message> {
    groups: Vec<Group<Key>>,
    /// The number of the group and of the property in it, without one the heading.
    lines: Vec<(usize, Option<usize>)>,
    words: Words,
    state: &'a State<Key>,
    say: Say<'a, Key, Message>,
    density: Density,
}

/// A line as it is looked at.
enum At<'b, Key> {
    Heading(&'b Group<Key>),
    Property(&'b Property<Key>),
}

impl<'a, Key, Message> Shown<'a, Key, Message>
where
    Key: Ord + Clone + 'static,
    Message: Clone + 'a,
{
    fn at(&self, line: usize) -> At<'_, Key> {
        let (group, property) = self.lines[line];
        let group = &self.groups[group];
        match property {
            Some(at) => At::Property(&group.properties[at]),
            None => At::Heading(group),
        }
    }

    fn key(&self, line: usize) -> Line<Key> {
        match self.at(line) {
            At::Heading(group) => Line::Heading(group.key.clone()),
            At::Property(property) => Line::Property(property.key.clone()),
        }
    }

    fn property(&self, key: &Key) -> Option<&Property<Key>> {
        let mut all = self.groups.iter().flat_map(|group| &group.properties);
        all.find(|property| property.key == *key)
    }

    fn say(&self, did: Did<Key>) -> Message {
        (self.say)(Event(did))
    }

    /// All about a line, for whoever cannot see it.
    fn name(&self, line: usize) -> String {
        match self.at(line) {
            At::Heading(group) if group.is_open => group.title.clone(),
            At::Heading(group) => format!("{}, {}", group.title, self.words.folded),
            At::Property(property) => {
                let mut name = property.name.clone();
                let said = [
                    (property.is_changed, ", ", &self.words.changed),
                    (property.is_hidden(), ", ", &self.words.secret[1]),
                    (!property.help.is_empty(), ". ", &property.help),
                ];
                for (_, between, words) in said.into_iter().filter(|(is, ..)| *is) {
                    name = name + between + words;
                }
                name
            }
        }
    }

    /// What is copied and read out.
    fn text(&self, line: usize, of: Of) -> String {
        match (self.at(line), of) {
            (At::Heading(group), Of::Name) => group.title.clone(),
            (At::Property(property), Of::Name) => property.name.clone(),
            (At::Property(property), Of::Value) if !property.is_hidden() => {
                property.value.write(self.words.ticks())
            }
            _ => String::new(),
        }
    }

    /// What an event of the table means for the property.
    fn heard(&self, event: CellEvent<Line<Key>, Of>) -> Did<Key> {
        let open = |line: &Line<Key>| match line {
            Line::Property(key) => self.property(key).filter(|property| property.is_enabled),
            Line::Heading(_) => None,
        };
        match event {
            CellEvent::Edit {
                row: Line::Heading(key),
                ..
            } => {
                let group = self.groups.iter().find(|group| group.key == key);
                group.map_or(Did::Nothing, |group| Did::Fold(key, !group.is_open))
            }
            CellEvent::Edit { row, column, typed } => {
                let Some(property) = open(&row) else {
                    return Did::Nothing;
                };
                if column != Of::Reset {
                    self.begins(property, typed)
                } else if property.is_changed {
                    Did::Reset(property.key.clone())
                } else {
                    Did::Nothing
                }
            }
            CellEvent::Clear { rows, columns } => {
                let of = |property: &&Property<Key>| {
                    let is_text = matches!(&property.value, Value::Text(text) if !text.is_empty());
                    is_text && !property.is_hidden()
                };
                let rows = rows.iter().filter(|_| columns.contains(&Of::Value));
                let empty = |one: &Property<Key>| (one.key.clone(), Value::Text(String::new()));
                Did::Set(rows.filter_map(open).filter(of).map(empty).collect())
            }
            CellEvent::Paste { cells, .. } => {
                let values = cells.iter().filter(|(_, of, _)| *of == Of::Value);
                let values = values.filter_map(|(line, _, text)| {
                    let property = open(line)?;
                    let value = property.value.read(text, self.words.ticks()).ok()?;
                    Some((property.key.clone(), value))
                });
                Did::Set(values.collect())
            }
            event => Did::Go(event),
        }
    }

    /// Enter, a double click or a letter on a property.
    fn begins(&self, property: &Property<Key>, typed: Option<String>) -> Did<Key> {
        let (key, value) = (property.key.clone(), property.value.clone());
        let turns = typed.as_deref().is_none_or(|typed| typed == " ");
        match (&property.value, typed) {
            (Value::Tick(on), _) if turns => Did::Press(key, Value::Tick(!on)),
            (Value::Color(color), _) if turns => Did::Open(key, *color),
            (Value::Tick(_) | Value::Color(_), _) => Did::Nothing,
            (Value::Choice(..), Some(typed)) if !turns => {
                let value = value.leads_to(&typed);
                value.map_or(Did::Nothing, |value| Did::Press(key, value))
            }
            (_, typed) => Did::Edit {
                text: match &value {
                    Value::Text(text) => text.clone(),
                    Value::Number(number, numbers) => numbers.write(*number),
                    _ => String::new(),
                },
                typed: typed.filter(|_| !matches!(value, Value::Choice(..))),
                wrong: (property.wrong.as_ref())
                    .unwrap_or(&self.words.wrong)
                    .clone(),
                key,
                value,
            },
        }
    }

    fn select<'b>(&self, property: &Property<Key>) -> Option<Select<'b, Choice, Message>>
    where
        'a: 'b,
    {
        let Value::Choice(options, chosen) = &property.value else {
            return None;
        };
        let choices = options.iter().cloned().enumerate();
        let choices: Vec<_> = choices.map(|(at, words)| Choice(at, words)).collect();
        let now = chosen.and_then(|at| choices.get(at).cloned());
        let (say, key, options) = (Rc::clone(&self.say), property.key.clone(), options.clone());
        let select = Select::new(property.name.clone(), choices, now, move |choice| {
            let value = Value::Choice(options.clone(), Some(choice.0));
            say(Event(Did::Press(key.clone(), value)))
        });
        Some(select.density(self.density))
    }

    fn cell<R>(&self, line: usize, of: Of) -> Element<'a, Message, R>
    where
        R: text::Renderer<Font = Font> + 'a,
    {
        match (self.at(line), of) {
            (At::Heading(group), Of::Name) => {
                let fold = self.say(Did::Fold(group.key.clone(), !group.is_open));
                folding(group.title.clone(), group.is_open, self.density, Some(fold)).into()
            }
            (At::Property(property), Of::Name) => {
                // Below the words of the heading.
                let words = shortened(property.name.clone()).width(Length::Fill);
                let mark = property.is_changed.then(|| shortened("•"));
                let row = Row::new()
                    .push(words)
                    .push(mark)
                    .padding([0.0, space::SMALL]);
                row.into()
            }
            (At::Property(property), Of::Value) => self.value(property),
            (At::Property(property), Of::Reset) if property.is_changed && property.is_enabled => {
                let reset = self.say(Did::Reset(property.key.clone()));
                self.button(Icon::Reset, &self.words.reset, reset)
            }
            _ => Space::new().into(),
        }
    }

    fn button<R>(&self, icon: Icon, words: &str, message: Message) -> Element<'a, Message, R>
    where
        R: text::Renderer<Font = Font> + 'a,
    {
        let button = input::icon_button(icon, words, Some(message)).density(self.density);
        Tooltip::new(button, words.to_owned()).into()
    }

    fn value<R>(&self, property: &Property<Key>) -> Element<'a, Message, R>
    where
        R: text::Renderer<Font = Font> + 'a,
    {
        let (key, name) = (property.key.clone(), property.name.clone());
        let is_enabled = property.is_enabled;
        match &property.value {
            Value::Tick(on) => {
                let check = if *on { Check::On } else { Check::Off };
                let turn = is_enabled.then(|| self.say(Did::Press(key, Value::Tick(!on))));
                let tick = input::checkbox("", check, turn).name(name);
                Row::new().push(tick).padding([0.0, space::SMALL]).into()
            }
            Value::Choice(..) if is_enabled => {
                let select = self.select(property);
                select.map_or_else(|| Space::new().into(), Into::into)
            }
            Value::Color(color) if is_enabled => {
                let open = self.say(Did::Open(key.clone(), *color));
                let picking = self.state.picking.as_ref().filter(|one| one.key == key);
                let shown = picking.map_or(*color, |one| one.color.rgb());
                // Its value stands beside it, where it gets shorter and does not break.
                let button = input::color_button(name.clone(), shown, "", Some(open));
                let button = button.density(self.density).stop().value(shown.to_string());
                let panel = picking.map(|one| {
                    let say = Rc::clone(&self.say);
                    let picker = input::color_picker(self.words.color.clone(), &one.color)
                        .on_change(move |color| say(Event(Did::Pick(color))))
                        .on_end(self.say(Did::Picked))
                        .density(self.density);
                    // Room for the ring round the focus.
                    let picker = container(picker).padding(space::TINY);
                    scrollable(picker).into()
                });
                let popover = Popover::new(button, name, panel, self.say(Did::Close));
                let value = shortened(shown.to_string()).width(Length::Fill);
                let row = Row::new().push(popover).push(value);
                row.spacing(space::SMALL).align_y(Alignment::Center).into()
            }
            value => {
                let words = if property.is_hidden() {
                    DOTS.to_owned()
                } else {
                    value.write(self.words.ticks())
                };
                let words = shortened(words).width(Length::Fill);
                let words = if is_enabled {
                    words
                } else {
                    words.style(muted)
                };
                let eye = property.secret.map(|shown| {
                    let [show, _, hide] = &self.words.secret;
                    let (icon, words) = if shown {
                        (Icon::Hide, hide)
                    } else {
                        (Icon::Show, show)
                    };
                    self.button(icon, words, self.say(Did::Show(key, !shown)))
                });
                let row = Row::new().push(words).push(eye);
                let padding = iced_core::Padding::ZERO.left(space::SMALL);
                row.padding(padding).align_y(Alignment::Center).into()
            }
        }
    }

    /// The field for a text or a number, or the list of a choice, already open.
    fn edit<R>(self: &Rc<Self>) -> Option<Edit<'a, Line<Key>, Of, Message, R>>
    where
        R: text::Renderer<Font = Font> + 'a,
    {
        let state: &'a State<Key> = self.state;
        let typed = state.sheet.edit.as_ref()?;
        let Line::Property(key) = &typed.row else {
            return None;
        };
        self.property(key)?;
        let say = Rc::clone(&self.say);
        let say = move |typing| say(Event(Did::Typing(typing)));
        let (shown, key) = (Rc::clone(self), key.clone());
        let own = move || -> Element<'a, Message, R> {
            let Some(property) = shown.property(&key) else {
                return Space::new().into();
            };
            if let Some(select) = shown.select(property) {
                let close = shown.say(Did::Typing(CellTyping::Drop));
                return select.begins_open().on_close(close).into();
            }
            let field = match property.value {
                Value::Number(_, numbers) => {
                    input::number(property.name.clone(), &*typed.text, numbers)
                }
                _ => input::field(property.name.clone(), &*typed.text),
            };
            let say = Rc::clone(&shown.say);
            let field = field
                .on_input(move |text| {
                    let typed = CellTyping::Typed(text);
                    say(Event(Did::Typing(typed)))
                })
                .density(shown.density)
                .look(look::Field::inside(None));
            if property.is_hidden() {
                field.secret().into()
            } else {
                field.into()
            }
        };
        let edit = Edit::with(typed.row.clone(), typed.of, own, say);
        Some(edit.at_end(typed.at_end).error(typed.error.clone()))
    }
}

/// An option by its number, since two may have the same words.
#[derive(Clone, PartialEq)]
struct Choice(usize, String);

impl std::fmt::Display for Choice {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(&self.1)
    }
}

impl<'a, Key, Message, R> From<Properties<'a, Key, Message>> for Element<'a, Message, R>
where
    Key: Ord + Clone + 'static,
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(properties: Properties<'a, Key, Message>) -> Self {
        let Properties {
            label,
            words,
            groups,
            state,
            on_event,
            density,
            look,
            head,
            cells,
        } = properties;
        let lines = groups.iter().enumerate().flat_map(|(at, group)| {
            let heading = (!group.title.is_empty()).then_some((at, None));
            let shown = if group.is_open || heading.is_none() {
                group.properties.len()
            } else {
                0
            };
            heading
                .into_iter()
                .chain((0..shown).map(move |one| (at, Some(one))))
        });
        let shown = Rc::new(Shown {
            lines: lines.collect(),
            groups,
            words,
            state,
            say: on_event,
            density,
        });
        let columns = vec![
            Column::new(Of::Name, shown.words.name.clone(), Width::REST).unsorted(),
            Column::new(Of::Value, shown.words.value.clone(), Width::REST).unsorted(),
            Column::new(
                Of::Reset,
                shown.words.reset.clone(),
                Width::fixed(density.control()),
            )
            .sign(Icon::Reset, 14.0)
            .leaves(None)
            .unsorted(),
        ];
        let help = state.cursor().and_then(|key| shown.property(key));
        let help = help.map_or_else(String::new, |property| property.help.clone());
        let [keys, name, cell, text, tell] = [(); 5].map(|()| Rc::clone(&shown));
        let keys = Keys::new(shown.lines.len(), move |line| keys.key(line));
        let table_cells = Cells::new(
            &state.sheet.choice,
            move |line, of| text.text(line, *of),
            move |event| tell.say(tell.heard(event)),
        );
        let mut table = Table::new(
            label,
            keys,
            state.sheet.choice.rows(),
            columns,
            move |line| name.name(line),
            move |line, of| cell.cell(line, *of),
        )
        .look(look.unwrap_or_else(|| {
            let mut look = look::List::usual(density);
            look.row += space::TINY;
            look
        }))
        .cells(table_cells.look(cells).edit(shown.edit()));
        table = table.head(head.unwrap_or_else(|| look::Head::usual(density)));
        explained(table.into(), help, muted)
    }
}
