//! The conditions as lines with their controls.

use std::hash::Hash;
use std::rc::Rc;
use std::sync::Arc;

use iced_core::keyboard::{Key as Pressed, Modifiers, key::Named};
use iced_core::widget::Id;
use iced_core::{Alignment, Font, Length, Theme, text};
use iced_widget::{Column, Row, Text, responsive, space as gap};

use super::data::{Group, Key, Line, Node, Rule, Value};
use super::fields::{Compare, Fault, Field, Kind, fault, field};
use super::state::{Did, Event, Goal, State};
use super::touched::Touched;
use crate::Element;
use crate::date::{self, Dates, Month};
use crate::float::{Select, Tooltip};
use crate::focus::key;
use crate::form::{Part, tells_error};
use crate::guide::{Guide, part};
use crate::icon::Icon;
use crate::input::{self, field_style, icon_button, segments};
use crate::list::{Heights, Keys, count_tall};
use crate::look;
use crate::text::{Size, muted, shortened};
use crate::theme::{Colors, Density, Role, space};
use crate::tree::{Level, Spot, Tree};

/// How wide the word before a line is.
const JOIN: f32 = 36.0;
/// The most that a group is moved in, and the room of the sign that closes it.
const INDENT: f32 = 24.0;
const SIGN: f32 = 20.0;
/// With less room than this for a condition its parts stand below each other.
/// The buttons for more have no words then.
const NARROW: f32 = 480.0;
/// With less than this the buttons of a group stand below its choice.
const TIGHT: f32 = 280.0;
/// The line that says what is missing.
const FAULT: f32 = 24.0;

/// The words of [`Rules`], in the language of the program.
#[derive(Debug, Clone)]
pub struct Words {
    /// Between two conditions that both have to hold.
    pub and: String,
    /// Between two of which one is enough.
    pub or: String,
    /// Names the choice between these two, such as "Joined by".
    pub joined: String,
    /// The button for another condition.
    pub add: String,
    /// The button for another group.
    pub add_group: String,
    /// The button that takes a condition or a group away.
    pub remove: String,
    /// Said of a group.
    pub group: String,
    /// Names the choice of a field.
    pub field: String,
    /// Names the choice of a comparison.
    pub compare: String,
    /// Names the control for a value.
    pub value: String,
    /// Both answers of [`Kind::YesNo`].
    pub yes_no: [String; 2],
    /// Stands where nothing is chosen yet.
    pub choose: String,
    /// What is missing: a field, a comparison, a value.
    pub missing: [String; 3],
    /// A number or a day that cannot be read, or is not allowed.
    pub unreadable: String,
    /// While there are no conditions.
    pub empty: String,
}

impl Words {
    fn join(&self, any: bool) -> &str {
        if any { &self.or } else { &self.and }
    }

    fn fault(&self, fault: Fault, typed: bool) -> String {
        match fault {
            Fault::Field => self.missing[0].clone(),
            Fault::Compare => self.missing[1].clone(),
            Fault::Value if typed => self.unreadable.clone(),
            Fault::Value => self.missing[2].clone(),
            Fault::Own(words) => words,
        }
    }
}

type Days<'a, Message> = (Dates, Rc<dyn Fn() -> Month<'a, Message> + 'a>);
type Own<'a, Message, R> = Rc<dyn Fn(&Rule) -> Element<'a, Message, R> + 'a>;

/// Conditions and groups that somebody puts together. See the [module](super).
///
/// The arrows go through the lines, and Tab into the controls of the line that is chosen. Alt with Up and Down
/// moves a line, with Right into the group beside it and with Left out of its group. Enter goes to the first
/// control, Delete takes the line away. With a finger or the mouse a line is dragged where it has no control.
pub struct Rules<'a, Message, Renderer = iced_widget::Renderer> {
    label: String,
    who: u64,
    words: Words,
    fields: &'a [Field],
    rules: &'a Group,
    state: &'a State,
    say: Rc<dyn Fn(Event) -> Message + 'a>,
    days: Option<Days<'a, Message>>,
    own: Option<Own<'a, Message, Renderer>>,
    deepest: usize,
    density: Density,
    height: Length,
    look: Option<look::List>,
}

impl<'a, Message, Renderer> Rules<'a, Message, Renderer> {
    /// The label says what the conditions are for.
    pub fn new(
        label: impl Into<String>,
        words: Words,
        fields: &'a [Field],
        rules: &'a Group,
        state: &'a State,
        on_event: impl Fn(Event) -> Message + 'a,
    ) -> Self {
        let label = label.into();
        Self {
            who: key(&label),
            label,
            words,
            fields,
            rules,
            state,
            say: Rc::new(on_event),
            days: None,
            own: None,
            deepest: usize::MAX,
            density: Density::default(),
            height: Length::Fill,
            look: None,
        }
    }

    /// How a day is written, and the month to choose one in, for [`Kind::Day`]. Without it the field for a day is
    /// disabled.
    #[must_use]
    pub fn days(mut self, dates: Dates, month: impl Fn() -> Month<'a, Message> + 'a) -> Self {
        self.days = Some((dates, Rc::new(month)));
        self
    }

    /// The control for a value of [`Kind::Own`]. It sends messages of the program, which changes the value with
    /// [`Group::rule_mut`].
    #[must_use]
    pub fn own(mut self, control: impl Fn(&Rule) -> Element<'a, Message, Renderer> + 'a) -> Self {
        self.own = Some(Rc::new(control));
        self
    }

    /// So many groups can stand in each other at most, and with 0 there are none. Deeper ones that are there already
    /// stay.
    #[must_use]
    pub fn deepest(mut self, groups: usize) -> Self {
        self.deepest = groups;
        self
    }

    /// How high the controls are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// How high all of it is, else all there is. The lines scroll in what the buttons above them leave.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// The lines look as the program says. Their height follows from the controls.
    #[must_use]
    pub fn look(mut self, look: look::List) -> Self {
        self.look = Some(look);
        self
    }

    /// Names it whatever its label says, for two with the same label in one window.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.who = key(id.into());
        self
    }
}

/// An option by its name in the program, since two may have the same words.
#[derive(Clone, PartialEq)]
struct Pick(String, String);

impl std::fmt::Display for Pick {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(&self.1)
    }
}

/// What the room allows.
#[derive(Clone, Copy)]
struct Room {
    indent: f32,
    narrow: bool,
    tight: bool,
}

impl Room {
    fn of(width: f32, deepest: usize) -> Self {
        // However deep they are, two thirds stay for the controls.
        let most = (width / 3.0 - SIGN).max(0.0);
        let indent = INDENT.min(most / deepest.max(1) as f32);
        let inside = width - indent * deepest as f32 - SIGN - 2.0 * space::LARGE;
        Self {
            indent,
            narrow: inside < NARROW,
            tight: inside < TIGHT,
        }
    }
}

fn part_of(who: u64, goal: impl Hash) -> u64 {
    key((who, goal))
}

impl<'a, Message, R> Rules<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn say(&self, did: Did) -> Message {
        (self.say)(Event(did))
    }

    fn lines(&self) -> Vec<Line<'a>> {
        self.rules
            .lines(&|group| !self.state.closed.contains(&group))
    }

    /// What is to be said of a condition now.
    fn wrong(&self, rule: &Rule) -> Option<Fault> {
        let is_left = self.state.left.contains(&rule.key());
        is_left.then(|| fault(rule, self.fields)).flatten()
    }

    fn wrong_words(&self, rule: &Rule) -> Option<String> {
        let fault = self.wrong(rule)?;
        // Also a saved one that is not allowed.
        let stands = !self.written(rule).trim().is_empty();
        Some(self.words.fault(fault, stands))
    }

    /// What stands in the field for a value.
    fn written(&self, rule: &Rule) -> String {
        if let Some((typed, value)) = self.state.typed.get(&rule.key())
            && *value == rule.value
        {
            return typed.clone();
        }
        let compare = |field: &'a Field| Some((field, field.compare(&rule.compare)?));
        let kind = field(rule, self.fields).and_then(compare);
        let kind = kind.and_then(|(field, compare)| field.kind(compare));
        match (&rule.value, kind) {
            (Value::Text(text) | Value::Own(text), _) => text.clone(),
            (Value::Number(number), Some(Kind::Number(numbers))) => numbers.write(*number),
            (Value::Number(number), _) => number.to_string(),
            (Value::Day(day), _) => {
                let dates = self.days.as_ref().map(|(dates, _)| dates.clone());
                dates.unwrap_or_else(|| Dates::new("")).write(*day)
            }
            (Value::Choice(chosen), Some(Kind::Choice(options))) => {
                let option = options.iter().find(|(name, _)| name == chosen);
                option.map_or_else(|| chosen.clone(), |(_, words)| words.clone())
            }
            (Value::Choice(chosen), _) => chosen.clone(),
            (Value::Yes(yes), _) => self.words.yes_no[usize::from(!yes)].clone(),
            (Value::Nothing, _) => String::new(),
        }
    }

    /// All about a line in words, for whoever cannot see it and for the pointer that drags it.
    fn name(&self, line: &Line<'_>) -> String {
        let join = if line.first {
            String::new()
        } else {
            format!("{} ", self.words.join(line.any))
        };
        match line.node {
            Node::Group(group) => {
                format!("{join}{}, {}", self.words.group, self.words.join(group.any))
            }
            Node::Rule(rule) => {
                let field = field(rule, self.fields);
                let compare = field.and_then(|field| field.compare(&rule.compare));
                let known = field.zip(compare);
                let field = field.map_or(&rule.field, |field| &field.name);
                // One that needs no value may have one from a file.
                let shows = known.is_none_or(|(field, compare)| field.kind(compare).is_some());
                let value = if shows {
                    self.written(rule)
                } else {
                    String::new()
                };
                let compare = compare.map_or(&rule.compare, |compare| &compare.name);
                let mut name = format!("{join}{field} {compare} {value}");
                name.truncate(name.trim_end().len());
                if let Some(words) = self.wrong_words(rule) {
                    name = format!("{name}. {words}");
                }
                name
            }
        }
    }

    /// A condition as a new one begins.
    fn fresh(&self) -> Option<Rule> {
        let first = self.fields.first()?;
        Some(first.turn(&Rule::new("", "", Value::Nothing), ""))
    }

    /// The choice between "and" and "or" with the buttons for more, of a group that stands in so many others.
    fn joined(&self, group: Option<&Group>, level: usize, room: Room) -> Element<'a, Message, R> {
        let to = group.map(Group::key);
        let words = &self.words;
        let any = group.unwrap_or(self.rules).any;
        let options = [(false, words.and.clone()), (true, words.or.clone())];
        let say = Rc::clone(&self.say);
        let join = segments(words.joined.clone(), options, Some(any))
            .density(self.density)
            .on_choose(move |any| say(Event(Did::Any(to, any))));
        let add = |grouped| {
            let rule = Box::new(self.fresh()?);
            Some(self.say(Did::Add { to, rule, grouped }))
        };
        let more = |sign: Icon, words: &str, message| -> Element<'a, Message, R> {
            if !room.narrow {
                let more = input::button(words.to_owned(), message).icon(sign);
                more.kind(input::Kind::Quiet).density(self.density).into()
            } else {
                let more = icon_button(sign, words, message).density(self.density);
                Tooltip::new(more, words.to_owned()).into()
            }
        };
        let deeper =
            (level < self.deepest).then(|| more(Icon::FolderAdd, &words.add_group, add(true)));
        let more = more(Icon::Add, &words.add, add(false));
        if room.tight && group.is_some() {
            let more = Row::new().push(more).push(deeper).spacing(space::SMALL);
            let all = Column::new().push(join).push(more).spacing(space::TINY);
            return all.width(Length::Fill).into();
        }
        Row::new()
            .push(join)
            .push(gap().width(Length::Fill))
            .push(more)
            .push(deeper)
            .spacing(space::SMALL)
            .align_y(Alignment::Center)
            .into()
    }

    /// One of several by their names in the program.
    fn select(
        &self,
        label: &str,
        options: Vec<Pick>,
        chosen: &str,
        set: impl Fn(String) -> Message + 'a,
    ) -> Element<'a, Message, R> {
        let now = options.iter().find(|pick| pick.0 == chosen).cloned();
        let words = if chosen.is_empty() {
            &self.words.choose
        } else {
            chosen
        };
        Select::new(label.to_owned(), options, now, move |pick| set(pick.0))
            .placeholder(words)
            .density(self.density)
            .into()
    }

    fn fields(&self, rule: &Rule) -> Element<'a, Message, R> {
        let pick = |field: &Field| Pick(field.key.clone(), field.name.clone());
        let options = self.fields.iter().map(pick).collect();
        let (say, fields, old) = (Rc::clone(&self.say), self.fields, rule.clone());
        self.select(&self.words.field, options, &rule.field, move |key| {
            let to = fields.iter().find(|field| field.key == key);
            let new = to.map_or_else(|| old.clone(), |to| to.turn(&old, &old.compare));
            say(Event(Did::Set(Box::new(new), None)))
        })
    }

    fn compares(&self, rule: &Rule, field: Option<&'a Field>) -> Element<'a, Message, R> {
        let pick = |compare: &Compare| Pick(compare.key.clone(), compare.name.clone());
        let options = field.map(|field| field.compares.iter().map(pick).collect());
        let (say, old) = (Rc::clone(&self.say), rule.clone());
        let options = options.unwrap_or_default();
        self.select(&self.words.compare, options, &rule.compare, move |key| {
            let new = field.map_or_else(|| old.clone(), |field| field.turn(&old, &key));
            say(Event(Did::Set(Box::new(new), None)))
        })
    }

    /// The control for the value.
    fn value(&self, rule: &Rule, kind: &'a Kind, wrong: bool) -> Element<'a, Message, R> {
        let label = &self.words.value;
        let (say, old) = (Rc::clone(&self.say), rule.clone());
        let set = move |value, typed| {
            let mut new = old.clone();
            new.value = value;
            say(Event(Did::Set(Box::new(new), typed)))
        };
        let look =
            look::Field::new(move |theme, status| field_style(&Colors::of(theme), wrong, status));
        let look = look
            .padding([2.0, space::SMALL])
            .line(self.density.control() - 4.0)
            .place(look::Place::Hidden);
        let written = self.written(rule);
        match kind {
            Kind::Text => input::field(label.clone(), written)
                .on_input(move |text| set(Value::Text(text), None))
                .density(self.density)
                .look(look)
                .into(),
            Kind::Number(numbers) => {
                let read = move |text: String| {
                    let number = numbers.read(&text);
                    set(number.map_or(Value::Nothing, Value::Number), Some(text))
                };
                input::number(label.clone(), written, *numbers)
                    .on_input(read)
                    .density(self.density)
                    .look(look)
                    .into()
            }
            Kind::Day => {
                let Some((dates, month)) = &self.days else {
                    let field = input::field(label.clone(), written);
                    return field.density(self.density).look(look).into();
                };
                let month = month();
                let (reads, today) = (dates.clone(), month.today);
                date::field(label.clone(), written, dates.clone(), month)
                    .on_input(move |text| {
                        let day = reads.read(&text, today);
                        set(day.map_or(Value::Nothing, Value::Day), Some(text))
                    })
                    .density(self.density)
                    .look(look)
                    .into()
            }
            Kind::Choice(options) => {
                let picks = options.iter();
                let picks = picks.map(|(name, words)| Pick(name.clone(), words.clone()));
                let chosen = match &rule.value {
                    Value::Choice(chosen) => chosen,
                    _ => "",
                };
                self.select(label, picks.collect(), chosen, move |name| {
                    set(Value::Choice(name), None)
                })
            }
            Kind::YesNo => {
                let [yes, no] = self.words.yes_no.clone();
                let picks = vec![Pick("yes".to_owned(), yes), Pick("no".to_owned(), no)];
                let chosen = match rule.value {
                    Value::Yes(true) => "yes",
                    Value::Yes(false) => "no",
                    _ => "",
                };
                self.select(label, picks, chosen, move |name| {
                    set(Value::Yes(name == "yes"), None)
                })
            }
            Kind::Own => {
                let own = self.own.as_ref();
                own.map_or_else(|| gap().into(), |own| own(rule))
            }
        }
    }

    /// The word before a line, which stays free before the first one.
    fn join(&self, line: &Line<'_>) -> Element<'a, Message, R> {
        let words = if line.first {
            String::new()
        } else {
            self.words.join(line.any).to_owned()
        };
        let words = shortened(words).size(Size::Note).style(muted);
        // The line has its name already, with this word in it.
        words.silent().width(JOIN).into()
    }

    fn remove(&self, key: Key) -> Element<'a, Message, R> {
        let words = &self.words.remove;
        let remove = icon_button(Icon::Close, words, Some(self.say(Did::Remove(key))));
        Tooltip::new(remove.density(self.density), words.clone()).into()
    }

    fn rule(&self, line: &Line<'_>, rule: &Rule, room: Room) -> Element<'a, Message, R> {
        let of = field(rule, self.fields);
        let compare = of.and_then(|field| field.compare(&rule.compare));
        let kind = of.zip(compare);
        let kind = kind.and_then(|(field, compare)| field.kind(compare));
        let fault = self.wrong(rule);
        let words = self.wrong_words(rule);
        // The control that it is about says so, too.
        let at = match (&fault, kind) {
            (Some(Fault::Field), _) => Some(0),
            (Some(Fault::Compare) | Some(Fault::Own(_)), None) | (Some(Fault::Compare), _) => {
                Some(1)
            }
            (Some(_), Some(_)) => Some(2),
            (Some(Fault::Value), None) | (None, _) => None,
        };
        let left = self.say(Did::Left(rule.key()));
        let name = part_of(self.who, Goal::Line(rule.key()));
        let cell = |nth: usize, control: Element<'a, Message, R>| {
            let error = words.clone().filter(|_| at == Some(nth));
            tells_error(control, error)
        };
        let value = kind.map_or_else(
            || gap().width(Length::Fill).into(),
            |kind| cell(2, self.value(rule, kind, at == Some(2))),
        );
        let cells = [
            (cell(0, self.fields(rule)), 3),
            (cell(1, self.compares(rule, of)), 3),
            (value, 4),
        ];
        let cells: Element<'a, Message, R> = if room.narrow {
            let cells = cells.into_iter().map(|(cell, _)| cell);
            Column::with_children(cells).spacing(space::TINY).into()
        } else {
            let cells = cells.into_iter().map(|(cell, share)| {
                let cell = iced_widget::container(cell);
                cell.width(Length::FillPortion(share)).into()
            });
            Row::with_children(cells).spacing(space::SMALL).into()
        };
        let control = self.density.control();
        let join = iced_widget::container(self.join(line)).center_y(control);
        let row = Row::new()
            .push(join)
            .push(cells)
            .push(self.remove(rule.key()))
            .spacing(space::SMALL);
        let wrong = words.map(|words| {
            let danger = |theme: &Theme| iced_widget::text::Style {
                color: Some(Colors::of(theme).get(Role::Danger).into()),
            };
            // Without the sign it would be only the colour that tells it from an explanation.
            let sign = crate::icon::icon(Icon::Error, 16).style(danger);
            let words = shortened(words).size(Size::Note).style(danger);
            Row::new()
                .push(gap().width(JOIN))
                .push(sign)
                .push(words)
                .spacing(space::SMALL)
                .align_y(Alignment::Center)
        });
        let all = Column::new().push(row).push(wrong).spacing(space::TINY);
        Part::new(name, all.into(), left, None).into()
    }

    fn line(&self, line: &Line<'_>, room: Room) -> Element<'a, Message, R> {
        let key = line.node.key();
        let content = match line.node {
            Node::Rule(rule) => self.rule(line, rule, room),
            Node::Group(group) => {
                let joined = self.joined(Some(group), line.depth + 1, room);
                let join = iced_widget::container(self.join(line));
                let row = Row::new()
                    .push(join.center_y(self.density.control()))
                    .push(joined)
                    .push(self.remove(key))
                    .spacing(space::SMALL);
                part(part_of(self.who, Goal::Line(key)), row)
            }
        };
        let is_chosen = self.state.chosen() == Some(key);
        Touched {
            content,
            on_press: (!is_chosen).then(|| self.say(Did::Go(key))),
        }
        .into()
    }

    /// Whether a line may go there.
    fn may(&self, key: Key, spot: &Spot<Key>) -> bool {
        let level = match spot.parent {
            None => 0,
            Some(parent) => match self.rules.find(parent) {
                Some((Node::Group(_), depth)) => depth + 1,
                _ => return false,
            },
        };
        let Some((node, now)) = self.rules.find(key) else {
            return false;
        };
        let deep = node.levels();
        // One that is too deep already may go where it is no deeper.
        deep == 0 || level + deep <= self.deepest || level <= now
    }
}

/// What the parts ask while they are laid out.
fn view<'a, Message, R>(all: &Rc<Rules<'a, Message, R>>, width: f32) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    let lines: Rc<[Line<'a>]> = all.lines().into();
    let deepest = lines.iter().map(|line| line.depth).max().unwrap_or(0);
    let room = Room::of(width, deepest);
    let control = all.density.control();
    let is_wrong = |line: &Line<'_>| match line.node {
        Node::Rule(rule) => all.wrong(rule).is_some(),
        Node::Group(_) => false,
    };
    // Rows have one of two heights. In a narrow window that is a group and a condition.
    let (more, tall) = if room.narrow {
        let wrong = lines.iter().any(is_wrong);
        let more = 2.0 * (control + space::TINY) + if wrong { FAULT } else { 0.0 };
        let is_tall = |line: &Line<'_>| room.tight || matches!(line.node, Node::Rule(_));
        (more, count_tall(lines.iter().map(is_tall)))
    } else {
        (FAULT, count_tall(lines.iter().map(is_wrong)))
    };
    let heights = Heights::some_higher_shared(control + space::SMALL, more, Arc::from(tall));
    let [levels, names, rows, keys] = [(); 4].map(|()| Rc::clone(&lines));
    let [name, row, may] = [(); 3].map(|()| Rc::clone(all));
    let say = Rc::clone(&all.say);
    let state: &'a State = all.state;
    let empty = Text::new(all.words.empty.clone()).style(muted);
    let height = match all.height {
        Length::Shrink => Length::Shrink,
        _ => Length::Fill,
    };
    let tree = Tree::new(
        all.label.clone(),
        Keys::new(keys.len(), move |at| keys[at].node.key()),
        &state.chosen,
        move |at| {
            let Line { node, depth, .. } = levels[at];
            let open = match node {
                Node::Group(group) if !group.nodes.is_empty() => {
                    Some(!state.closed.contains(&group.key()))
                }
                _ => None,
            };
            Level { depth, open }
        },
        move |at| name.name(&names[at]),
        move |at| row.line(&rows[at], room),
    )
    .id(format!("rules-{}", all.who))
    // It may lead to the line that is chosen already and was scrolled away.
    .shows(Some(state.goes.0))
    .single()
    .height(height)
    .look(
        all.look
            .clone()
            .unwrap_or_else(|| look::List::usual(all.density)),
    )
    .shape(look::Tree::new(room.indent, SIGN).gaps(0.0, space::TINY))
    .heights(heights)
    .empty(empty)
    .on_event(move |event| say(Event(Did::Tree(event))))
    .sortable(move |keys, spot| keys.iter().all(|key| may.may(*key, spot)));
    let head = all.joined(None, 0, room);
    Column::new()
        .push(part(part_of(all.who, Goal::Head), head))
        .push(part(part_of(all.who, Goal::Lines), tree))
        .spacing(space::SMALL)
        .into()
}

impl<'a, Message, R> From<Rules<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(rules: Rules<'a, Message, R>) -> Self {
        let (number, goal) = rules.state.goes;
        let to = (number, goal.map(|goal| part_of(rules.who, goal)));
        let lines = part_of(rules.who, Goal::Lines);
        let height = rules.height;
        let chosen = rules.state.chosen();
        let say = Rc::clone(&rules.say);
        let rules = Rc::new(rules);
        // Whether the parts have room beside each other is known only when they are laid out.
        let content = responsive::<Message, Theme, R>(move |size| view(&rules, size.width))
            .width(Length::Fill)
            .height(height);
        let on_key = move |part, pressed: &Pressed, modifiers: Modifiers| {
            let is_delete = *pressed == Pressed::Named(Named::Delete) && modifiers.is_empty();
            let key = chosen.filter(|_| is_delete && part == lines)?;
            Some(say(Event(Did::Remove(key))))
        };
        Guide {
            content: content.into(),
            to,
            on_key: Box::new(on_key),
        }
        .into()
    }
}
