//! The table of pairs as a program puts it together.

use std::ops::Range;
use std::rc::Rc;

use iced_core::{Alignment, Font, Length, Padding, Theme, text};
use iced_widget::{Column as Below, Row};

use super::keys::Moving;
use super::state::{Change, Did, Event, Line, Of, Part, State, pasted};
use crate::Element;
use crate::float::Tooltip;
use crate::icon::{Icon, icon};
use crate::input::{self, Check, icon_button};
use crate::list::{self, Keys, Place};
use crate::look;
use crate::sheet::{DOTS, explained};
use crate::table::{CellEvent, CellTyping, Cells, Column, Edit, Table, Width};
use crate::text::{muted, shortened};
use crate::theme::{Density, space};
use crate::toolbar::{Tool, toolbar};

/// The words of [`Pairs`], in the language of the program.
#[derive(Debug, Clone)]
pub struct Words {
    /// Above the names.
    pub name: String,
    /// Above the values.
    pub value: String,
    /// Above the ticks, in the hint of their sign, and said of a pair that is on.
    pub on: String,
    /// Said of a pair that is off.
    pub off: String,
    /// In the empty row, where a new name goes, such as "New name".
    pub new: String,
    /// The bar with the buttons below the table.
    pub tools: String,
    /// One of them: moves a pair up.
    pub up: String,
    /// Moves it down.
    pub down: String,
    /// Removes it.
    pub remove: String,
    /// The last button of the bar, for those without room.
    pub more: String,
    /// The button that shows a secret, said of a hidden value, and the button that hides it again.
    pub secret: [String; 3],
}

impl Words {
    fn ticks(&self) -> [&str; 2] {
        [&self.on, &self.off]
    }
}

/// A name and its value.
#[derive(Debug, Clone)]
pub struct Pair<Key> {
    key: Key,
    name: String,
    value: String,
    is_on: bool,
    wrong: Option<String>,
    /// Whether it is a secret, and whether that is seen.
    secret: Option<bool>,
}

impl<Key> Pair<Key> {
    /// The program knows it by its key, because two may have the same name.
    pub fn new(key: Key, name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key,
            name: name.into(),
            value: value.into(),
            is_on: true,
            wrong: None,
            secret: None,
        }
    }

    /// Whether it counts, else it is only kept.
    #[must_use]
    pub fn on(mut self, on: bool) -> Self {
        self.is_on = on;
        self
    }

    /// What is wrong with it, such as a name that is there twice. It gets a sign, and the words stand below
    /// the table while the cursor is there. Nothing is changed by that.
    #[must_use]
    pub fn wrong(mut self, words: Option<impl Into<String>>) -> Self {
        self.wrong = words.map(Into::into);
        self
    }

    /// The value is a secret. While it is not `shown`, dots stand there, and it is neither copied nor read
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

type Say<'a, Key, Message> = Rc<dyn Fn(Event<Key>) -> Message + 'a>;

/// Names and values that somebody adds to. See the [module](super).
pub struct Pairs<'a, Key, Message> {
    label: String,
    words: Words,
    pairs: Vec<Pair<Key>>,
    next: Key,
    state: &'a State<Key>,
    on_event: Say<'a, Key, Message>,
    has_ticks: bool,
    density: Density,
    look: Option<look::List>,
    head: Option<look::Head>,
    cells: look::Cells,
}

impl<'a, Key, Message> Pairs<'a, Key, Message> {
    /// The label says what the pairs are. `next` is the key that the next new pair gets, so that the cursor
    /// can stay in it while it becomes one. It takes all the room there is.
    pub fn new(
        label: impl Into<String>,
        words: Words,
        pairs: impl IntoIterator<Item = Pair<Key>>,
        next: Key,
        state: &'a State<Key>,
        on_event: impl Fn(Event<Key>) -> Message + 'a,
    ) -> Self {
        Self {
            label: label.into(),
            words,
            pairs: pairs.into_iter().collect(),
            next,
            state,
            on_event: Rc::new(on_event),
            has_ticks: true,
            density: Density::default(),
            look: None,
            head: None,
            cells: look::Cells::default(),
        }
    }

    /// Whether pairs can be switched off, each with a tick.
    #[must_use]
    pub fn ticks(mut self, ticks: bool) -> Self {
        self.has_ticks = ticks;
        self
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
    pairs: Vec<Pair<Key>>,
    next: Key,
    /// A pair is being typed that is not there yet. It stands between the others and the empty row.
    is_typed: bool,
    words: Words,
    state: &'a State<Key>,
    say: Say<'a, Key, Message>,
    density: Density,
}

impl<'a, Key, Message> Shown<'a, Key, Message>
where
    Key: Ord + Clone + 'static,
    Message: Clone + 'a,
{
    fn len(&self) -> usize {
        self.pairs.len() + usize::from(self.is_typed) + 1
    }

    fn line(&self, row: usize) -> Line<Key> {
        match self.pairs.get(row) {
            Some(pair) => Line::Pair(pair.key.clone()),
            None if self.is_typed && row == self.pairs.len() => Line::Pair(self.next.clone()),
            None => Line::Empty,
        }
    }

    fn pair(&self, key: &Key) -> Option<&Pair<Key>> {
        self.pairs.iter().find(|pair| pair.key == *key)
    }

    fn say(&self, did: Did<Key>) -> Message {
        (self.say)(Event(did))
    }

    fn change(&self, change: Change<Key>) -> Message {
        self.say(Did::Change(change))
    }

    /// The pairs that are chosen, by their places.
    fn chosen(&self) -> Range<usize> {
        let place = |line: &Line<Key>| match line {
            Line::Pair(key) => self.pairs.iter().position(|pair| pair.key == *key),
            Line::Empty => Some(self.pairs.len()),
        };
        let ends = self.state.rows.as_ref();
        let ends = ends.and_then(|[from, to]| Some((place(from)?, place(to)?)));
        ends.map_or(0..0, |(from, to)| {
            from.min(to)..(from.max(to) + 1).min(self.pairs.len())
        })
    }

    fn keys(&self, rows: Range<usize>) -> Vec<Key> {
        let pairs = self.pairs.get(rows).unwrap_or_default();
        pairs.iter().map(|pair| pair.key.clone()).collect()
    }

    /// One step up and one down for the chosen pairs.
    fn steps(&self) -> [Option<Message>; 2] {
        let rows = self.chosen();
        let to = |place| {
            let keys = self.keys(rows.clone());
            self.change(Change::Move { keys, place })
        };
        if rows.is_empty() {
            return [None, None];
        }
        let above = rows.start.checked_sub(1).map(|at| &self.pairs[at]);
        let below = self.pairs.get(rows.end);
        [
            above.map(|pair| to(Place::Before(pair.key.clone()))),
            below.map(|pair| to(Place::After(pair.key.clone()))),
        ]
    }

    fn removes(&self) -> Option<Message> {
        let rows = self.chosen();
        let next = self.line(rows.end);
        let keys = self.keys(rows);
        (!keys.is_empty()).then(|| self.say(Did::Remove(keys, next)))
    }

    /// All about a row, for whoever cannot see it.
    fn name(&self, row: usize) -> String {
        let Some(pair) = self.pairs.get(row) else {
            return self.words.new.clone();
        };
        let said = [
            (!pair.is_on).then_some(&self.words.off),
            pair.is_hidden().then_some(&self.words.secret[1]),
            pair.wrong.as_ref(),
        ];
        said.into_iter()
            .flatten()
            .fold(pair.name.clone(), |name, words| name + ", " + words)
    }

    /// What is copied and read out.
    fn text(&self, row: usize, part: Part) -> String {
        let Some(pair) = self.pairs.get(row) else {
            return String::new();
        };
        match part {
            Part::Tick => self.words.ticks()[usize::from(!pair.is_on)].to_owned(),
            Part::Text(Of::Name) => pair.name.clone(),
            Part::Text(Of::Value) if pair.is_hidden() => String::new(),
            Part::Text(Of::Value) => pair.value.clone(),
        }
    }

    /// What an event of the table means for the pairs.
    fn heard(&self, event: CellEvent<Line<Key>, Part>) -> Did<Key> {
        match event {
            CellEvent::Edit { row, column, typed } => {
                let pair = match &row {
                    Line::Pair(key) => self.pair(key),
                    Line::Empty => None,
                };
                let turns = typed.as_deref().is_none_or(|typed| typed == " ");
                match (column, pair) {
                    (Part::Tick, Some(pair)) if turns => {
                        let keys = vec![pair.key.clone()];
                        Did::Change(Change::Turn {
                            keys,
                            on: !pair.is_on,
                        })
                    }
                    (Part::Tick, _) => Did::Nothing,
                    (Part::Text(of), pair) => Did::Edit {
                        key: pair.map_or(&self.next, |pair| &pair.key).clone(),
                        is_new: pair.is_none(),
                        of,
                        text: pair.map_or_else(String::new, |pair| match of {
                            Of::Name => pair.name.clone(),
                            Of::Value => pair.value.clone(),
                        }),
                        typed,
                    },
                }
            }
            CellEvent::Clear { rows, columns } => {
                let mut texts = Vec::new();
                let pairs = rows.iter().filter_map(|row| match row {
                    Line::Pair(key) => self.pair(key),
                    Line::Empty => None,
                });
                for pair in pairs {
                    let mut empty = |of, is: bool| {
                        if is && columns.contains(&Part::Text(of)) {
                            texts.push((pair.key.clone(), of, String::new()));
                        }
                    };
                    empty(Of::Name, !pair.name.is_empty());
                    // What nobody sees and nobody copied would be lost.
                    empty(Of::Value, !pair.value.is_empty() && !pair.is_hidden());
                }
                Did::Change(Change::Write {
                    texts,
                    ticks: Vec::new(),
                    new: Vec::new(),
                })
            }
            CellEvent::Paste { cells, rest, .. } => {
                Did::Change(pasted(cells, rest, self.words.ticks()))
            }
            event => Did::Go(event),
        }
    }

    fn cell<R>(&self, row: usize, part: Part) -> Element<'a, Message, R>
    where
        R: text::Renderer<Font = Font> + 'a,
    {
        let room = Padding::ZERO.left(space::SMALL);
        let Some(pair) = self.pairs.get(row) else {
            let is_typed = self.is_typed && row == self.pairs.len();
            let words = match part {
                Part::Text(Of::Name) if !is_typed => &*self.words.new,
                _ => "",
            };
            let words = shortened(words.to_owned()).style(muted).width(Length::Fill);
            return Row::new().push(words).padding(room).into();
        };
        let words = |words: String| {
            let words = shortened(words).width(Length::Fill);
            if pair.is_on {
                words
            } else {
                words.style(muted)
            }
        };
        let row = Row::new().align_y(Alignment::Center).padding(room);
        match part {
            Part::Tick => {
                let check = if pair.is_on { Check::On } else { Check::Off };
                let turn = self.change(Change::Turn {
                    keys: vec![pair.key.clone()],
                    on: !pair.is_on,
                });
                input::checkbox("", check, Some(turn))
                    .name(self.words.on.clone())
                    .into()
            }
            Part::Text(Of::Name) => {
                let sign = pair.wrong.as_ref().map(|wrong| {
                    let sign: Element<'a, Message, R> = icon(Icon::Warning, 16).into();
                    Tooltip::new(sign, wrong.clone())
                });
                row.push(words(pair.name.clone())).push(sign).into()
            }
            Part::Text(Of::Value) => {
                let hidden = pair.is_hidden();
                let value = if hidden {
                    DOTS.to_owned()
                } else {
                    pair.value.clone()
                };
                let eye = pair.secret.map(|shown| {
                    let [show, _, hide] = &self.words.secret;
                    let (sign, words) = if shown {
                        (Icon::Hide, hide)
                    } else {
                        (Icon::Show, show)
                    };
                    let turn = self.change(Change::Show {
                        key: pair.key.clone(),
                        shown: !shown,
                    });
                    let button = icon_button(sign, words, Some(turn)).density(self.density);
                    Tooltip::new(button, words.clone())
                });
                row.push(words(value)).push(eye).into()
            }
        }
    }

    fn edit<R>(self: &Rc<Self>) -> Option<Edit<'a, Line<Key>, Part, Message, R>>
    where
        R: text::Renderer<Font = Font> + 'a,
    {
        let state: &'a State<Key> = self.state;
        let typed = state.sheet.edit.as_ref()?;
        let (Line::Pair(key), Part::Text(of)) = (&typed.row, typed.of) else {
            return None;
        };
        let is_hidden = self.pair(key).is_some_and(Pair::is_hidden) && of == Of::Value;
        let say = Rc::clone(&self.say);
        let say = move |typing| say(Event(Did::Typing(typing)));
        let shown = Rc::clone(self);
        let own = move || -> Element<'a, Message, R> {
            let label = match of {
                Of::Name => &shown.words.name,
                Of::Value => &shown.words.value,
            };
            let say = Rc::clone(&shown.say);
            let field = input::field(label.clone(), &*typed.text)
                .on_input(move |text| say(Event(Did::Typing(CellTyping::Typed(text)))))
                .density(shown.density)
                .look(look::Field::inside(None));
            if is_hidden {
                field.secret().into()
            } else {
                field.into()
            }
        };
        let edit = Edit::with(typed.row.clone(), typed.of, own, say);
        Some(edit.at_end(typed.at_end).error(typed.error.clone()))
    }
}

fn plain(_: &Theme) -> iced_widget::text::Style {
    iced_widget::text::Style::default()
}

impl<'a, Key, Message, R> From<Pairs<'a, Key, Message>> for Element<'a, Message, R>
where
    Key: Ord + Clone + 'static,
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(pairs: Pairs<'a, Key, Message>) -> Self {
        let Pairs {
            label,
            words,
            pairs,
            next,
            state,
            on_event,
            has_ticks,
            density,
            look,
            head,
            cells,
        } = pairs;
        let is_new =
            state.sheet.edit.as_ref().is_some_and(|edit| {
                edit.with && matches!(&edit.row, Line::Pair(key) if *key == next)
            });
        let shown = Rc::new(Shown {
            is_typed: is_new && pairs.iter().all(|pair| pair.key != next),
            pairs,
            next,
            words,
            state,
            say: on_event,
            density,
        });
        let ticks = has_ticks.then(|| {
            Column::new(
                Part::Tick,
                shown.words.on.clone(),
                Width::fixed(density.control()),
            )
            .sign(Icon::Confirm, 14.0)
            .leaves(None)
        });
        let columns = [
            (Of::Name, shown.words.name.clone()),
            (Of::Value, shown.words.value.clone()),
        ];
        let columns = columns.map(|(of, words)| Column::new(Part::Text(of), words, Width::REST));
        let columns = ticks.into_iter().chain(columns).map(Column::unsorted);
        let wrong = state.cursor().and_then(|key| shown.pair(key));
        let wrong = wrong.and_then(|pair| pair.wrong.clone());

        let [keys, name, cell, text, tell] = [(); 5].map(|()| Rc::clone(&shown));
        let lines = Keys::new(shown.len(), move |row| keys.line(row));
        let table_cells = Cells::new(
            &state.sheet.choice,
            move |row, part| text.text(row, *part),
            move |event| tell.say(tell.heard(event)),
        );
        let menu = Rc::clone(&shown);
        let table = Table::new(
            label,
            lines,
            state.sheet.choice.rows(),
            columns.collect(),
            move |row| name.name(row),
            move |row, part| cell.cell(row, *part),
        )
        .on_event(move |event| {
            menu.say(match event {
                list::Event::Menu {
                    key: Line::Pair(key),
                    at,
                } => Did::Change(Change::Menu { key, at }),
                _ => Did::Nothing,
            })
        })
        .look(look.unwrap_or_else(|| {
            let mut look = look::List::usual(density);
            look.row += space::TINY;
            look
        }))
        .head(head.unwrap_or_else(|| look::Head::usual(density)))
        .cells(table_cells.look(cells).edit(shown.edit()));
        let steps = shown.steps();
        let words = &shown.words;
        let tool = |icon, words: &String, message| Tool::new(icon_button(icon, words, message));
        let [up, down] = steps.clone();
        let tools = [
            tool(Icon::MoveUp, &words.up, up),
            tool(Icon::MoveDown, &words.down, down),
            Tool::line(),
            tool(Icon::Delete, &words.remove, shown.removes()),
        ];
        let tools = toolbar(words.tools.clone(), words.more.clone(), tools).density(density);
        let table = Moving {
            content: table.into(),
            steps,
        };
        Below::new()
            .push(explained(table.into(), wrong.unwrap_or_default(), plain))
            .push(tools)
            .into()
    }
}
