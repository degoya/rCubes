//! Draws data as a tree with two columns.

use std::rc::Rc;

use iced_core::widget::Id as Name;
use iced_core::{Font, Length, text};
use iced_widget::container;

use super::explorer::{Did, Refused, written};
use super::{Data, Event, Explorer, Id, Node, Part, Value, json};
use crate::Element;
use crate::list::Keys;
use crate::look;
use crate::table::{Cells, Column, Edit, Table, Width};
use crate::text::{muted, shortened};
use crate::theme::Density;
use crate::tree::Level;

/// What a [`DataTree`] says, in the language of the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    /// What the whole holds, such as "Answer".
    pub label: String,
    /// The outermost entry, such as "All".
    pub root: String,
    /// Above the names.
    pub name: String,
    /// Above the values.
    pub value: String,
    /// How many are in an entry, such as "{} entries".
    pub entries: String,
    /// The same when it is one, such as "1 entry".
    pub entry: String,
    /// What a field is for, to whoever cannot see it, such as "New text".
    pub typed: String,
    /// Another entry has this name, such as "There is one with this name".
    pub taken: String,
    /// It is no value, such as "A number, true, false or null, please".
    pub unfit: String,
    /// It is no text or name, because a `\` begins something that there is not, such as
    /// "Write \\ for \".
    pub sign: String,
}

/// So many characters of a text are shown. More have no room in a row, and would take long to measure.
const SHOWN: usize = 1000;

fn clipped(text: &str) -> &str {
    text.char_indices()
        .nth(SHOWN)
        .map_or(text, |(end, _)| &text[..end])
}

impl Words {
    fn count(&self, count: usize) -> String {
        match count {
            1 => self.entry.clone(),
            _ => self.entries.replace("{}", &count.to_string()),
        }
    }

    /// What stands in a row for a value.
    fn shown(&self, node: &Node) -> String {
        match &node.value {
            Value::Object => format!("{{ }} {}", self.count(node.count)),
            Value::List => format!("[ ] {}", self.count(node.count)),
            Value::Text(text) => json::quoted(clipped(text)),
            Value::Number(number) => clipped(number).to_owned(),
            value => written(value),
        }
    }
}

/// [`Data`] as a tree: the names with arrows, and the values beside them.
///
/// It only shows and copies them until it is [`editable`](Self::editable).
pub struct DataTree<'a, Message> {
    data: &'a Data,
    explorer: &'a Explorer,
    words: &'a Words,
    on_event: Rc<dyn Fn(Event) -> Message + 'a>,
    can_change: bool,
    id: Option<Name>,
    density: Density,
    look: Option<look::List>,
    height: Length,
}

impl<'a, Message> DataTree<'a, Message> {
    /// The program gives each event to [`Explorer::follow`].
    pub fn new(
        data: &'a Data,
        explorer: &'a Explorer,
        words: &'a Words,
        on_event: impl Fn(Event) -> Message + 'a,
    ) -> Self {
        Self {
            data,
            explorer,
            words,
            on_event: Rc::new(on_event),
            can_change: false,
            id: None,
            density: Density::default(),
            look: None,
            height: Length::Fill,
        }
    }

    /// Names and values can be changed, entries can be pasted and removed.
    #[must_use]
    pub fn editable(mut self) -> Self {
        self.can_change = true;
        self
    }

    /// Names the rows whatever the words say, as with [`Table::id`].
    #[must_use]
    pub fn id(mut self, id: impl Into<Name>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How high the rows are.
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

    /// How high it is, else all there is.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }
}

impl<'a, Message, R> From<DataTree<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(tree: DataTree<'a, Message>) -> Self {
        let DataTree {
            data,
            explorer,
            words,
            on_event,
            can_change,
            ..
        } = tree;
        let rows = explorer.rows(data);
        let (names, copied) = (Rc::clone(&rows), Rc::clone(&rows));
        let (shown, levels) = (Rc::clone(&rows), Rc::clone(&rows));
        let said = move |rows: &[super::explorer::Row], row: usize, part: Part| {
            let one = rows[row];
            let node = &data.nodes[one.at];
            match (part, &node.name) {
                (Part::Value, _) => words.shown(node),
                (_, Some(name)) => clipped(name).to_owned(),
                (_, None) if one.at == 0 => words.root.clone(),
                (_, None) => one.place.to_string(),
            }
        };
        let whole = move |row: usize, part: &Part| {
            let node = &data.nodes[copied[row].at];
            match (part, &node.value) {
                (Part::Name, _) => match &node.name {
                    Some(name) => name.clone(),
                    None => said(&copied, row, Part::Name),
                },
                (_, Value::Text(text)) => text.clone(),
                (_, value) if value.holds() => data.json(node.id, false).unwrap_or_default(),
                (_, value) => written(value),
            }
        };
        let cell = move |row: usize, part: &Part| -> Element<'a, Message, R> {
            let node = &data.nodes[shown[row].at];
            let words = shortened(said(&shown, row, *part)).found(explorer.query.as_ref());
            let is_quiet = match part {
                Part::Name => node.name.is_none(),
                Part::Value => node.value.holds() || node.value == Value::Null,
            };
            if is_quiet {
                words.style(muted).into()
            } else {
                words.into()
            }
        };
        let send = |did: fn(crate::table::CellTyping<Id, Part>) -> Did| {
            let on_event = Rc::clone(&on_event);
            move |typing| on_event(Event(did(typing)))
        };
        let edit = explorer.typed.as_ref().map(|typed| {
            let error = typed.change(data).err().map(|why| {
                let is_text = matches!(data.value(typed.id), Some(Value::Text(_)));
                match why {
                    Refused::Taken => words.taken.clone(),
                    Refused::Unfit if typed.part == Part::Name || is_text => words.sign.clone(),
                    Refused::Unfit => words.unfit.clone(),
                }
            });
            let say = send(Did::Typing);
            Edit::new(typed.id, typed.part, words.typed.clone(), &typed.text, say)
                .at_end(typed.at_end)
                .error(error)
        });
        let (tell, tell_rows) = (Rc::clone(&on_event), Rc::clone(&on_event));
        let spoken = Rc::clone(&names);
        let texts = move |row: usize, part: &Part| said(&spoken, row, *part);
        let cells = Cells::new(&explorer.choice, texts, move |event| {
            tell(Event(Did::Cell(event, can_change)))
        });
        let keys = Rc::clone(&names);
        let keys = Keys::new(keys.len(), move |row| data.nodes[keys[row].at].id);
        let width = Width::Fixed {
            now: explorer.name_width.unwrap_or(200.0),
            least: 80.0,
            most: 640.0,
        };
        let name = Column::new(Part::Name, words.name.clone(), width);
        let value = Column::new(Part::Value, words.value.clone(), Width::REST);
        let mut table = Table::new(
            words.label.clone(),
            keys,
            explorer.choice.rows(),
            vec![name.unsorted().leaves(None), value.unsorted()],
            move |row| said(&names, row, Part::Name),
            cell,
        )
        .density(tree.density)
        .tree(move |row| {
            let node = &data.nodes[levels[row].at];
            let open = (node.count > 0).then(|| explorer.is_open(node.id));
            let depth = node.depth;
            Level { depth, open }
        })
        .on_event(move |event| tell_rows(Event(Did::Row(event))))
        .on_columns(move |event| on_event(Event(Did::Column(event))))
        .cells(cells.copies(whole).edit(edit));
        if let Some(look) = tree.look {
            table = table.look(look);
        }
        if let Some(id) = tree.id {
            table = table.id(id);
        }
        container(table).height(tree.height).into()
    }
}
