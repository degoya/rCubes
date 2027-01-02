//! The formats as the tools of a bar.

use super::doc::{Align, List};
use super::edit::{Change, Switch, TableChange};
use super::{Action, Event, Rich};
use crate::icon::Icon;
use crate::input::icon_button;
use crate::shortcut::Chord;
use crate::toolbar::Tool;

/// What the [`tools`] are called, in the language of the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    /// Such as "Undo".
    pub undo: String,
    /// Such as "Redo".
    pub redo: String,
    /// Takes the format here to other words, such as "Copy format".
    pub painter: String,
    /// Such as "Bold".
    pub bold: String,
    /// Such as "Italic".
    pub italic: String,
    /// Such as "Underline".
    pub underline: String,
    /// Such as "Strikethrough".
    pub strike: String,
    /// Such as "Superscript".
    pub superscript: String,
    /// Such as "Subscript".
    pub subscript: String,
    /// Such as "Clear formats".
    pub clear: String,
    /// Such as "Bullets".
    pub bullets: String,
    /// Such as "Numbers".
    pub numbers: String,
    /// Such as "Quote".
    pub quote: String,
    /// Such as "Indent less".
    pub outdent: String,
    /// Such as "Indent more".
    pub indent: String,
    /// Such as "Left".
    pub left: String,
    /// Such as "Centre".
    pub center: String,
    /// Such as "Right".
    pub right: String,
    /// Such as "Justify".
    pub justify: String,
    /// Such as "Link".
    pub link: String,
}

/// The formats, and undo and redo, for a [`toolbar`](crate::toolbar::toolbar). Each is on where
/// the caret is in text that has it. A program adds tools of its own, or leaves some out.
///
/// `key` names the keys for the hints, as [`Chord::shown`] asks for them. `on_event` is the one of
/// the [`editor`](super::editor). A click takes the keyboard to the bar; a program that wants to
/// go on writing gives it back to the [`id`](super::Editor::id) of the editor.
#[must_use]
pub fn tools<Message>(
    rich: &Rich,
    words: Words,
    key: impl Fn(&str) -> Option<String>,
    on_event: impl Fn(Event) -> Message,
) -> Vec<Tool<Message>> {
    let editor = rich.editor();
    // Plain text takes no formats.
    let takes = |event: &Event| {
        let turns = matches!(event, Event::Act(Action::Undo | Action::Redo));
        turns || !rich.is_plain()
    };
    let tool = |icon, name: String, keys: &str, event: Option<Event>, on: Option<bool>| {
        let event = event.filter(takes);
        let mut button = icon_button(icon, name, event.map(&on_event));
        if let Some(on) = on {
            button = button.on(on);
        }
        let keys = keys.parse::<Chord>().map(|chord| chord.shown(&key));
        Tool::new(button).keys(keys.unwrap_or_default())
    };
    let does = |icon, name, keys, change, on| {
        let event = Event::Act(Action::Change(change));
        tool(icon, name, keys, Some(event), on)
    };
    let switch = |icon, name, keys, switch| {
        let on = Some(editor.is_on(switch));
        does(icon, name, keys, Change::Switch(switch), on)
    };
    let list = |icon, name, keys, list| {
        let on = Some(editor.is_list(list));
        does(icon, name, keys, Change::List(list), on)
    };
    let align = |icon, name, keys, align| {
        let on = Some(editor.is_aligned(align));
        does(icon, name, keys, Change::Align(align), on)
    };
    let turn = |back, action| editor.can_turn(back).then_some(Event::Act(action));
    let redo = if crate::MAC { "Ctrl+Shift+Z" } else { "Ctrl+Y" };
    let quoted = Some(editor.is_quote());
    let paints = Some(rich.is_painting());
    let paint = Some(Event::Act(Action::Painter));
    let clear = if crate::MAC {
        "Ctrl+Shift+Space"
    } else {
        "Ctrl+Space"
    };
    vec![
        tool(
            Icon::Undo,
            words.undo,
            "Ctrl+Z",
            turn(true, Action::Undo),
            None,
        ),
        tool(
            Icon::Redo,
            words.redo,
            redo,
            turn(false, Action::Redo),
            None,
        ),
        Tool::line(),
        tool(Icon::PaintFormat, words.painter, "", paint, paints),
        switch(Icon::Bold, words.bold, "Ctrl+B", Switch::Bold),
        switch(Icon::Italic, words.italic, "Ctrl+I", Switch::Italic),
        switch(
            Icon::Underline,
            words.underline,
            "Ctrl+U",
            Switch::Underline,
        ),
        switch(Icon::Strike, words.strike, "", Switch::Strike),
        switch(Icon::Superscript, words.superscript, "", Switch::Super),
        switch(Icon::Subscript, words.subscript, "", Switch::Sub),
        does(Icon::ClearFormat, words.clear, clear, Change::Clear, None),
        Tool::line(),
        list(Icon::Bullets, words.bullets, "Ctrl+Shift+L", List::Bullets),
        list(Icon::Numbers, words.numbers, "", List::Numbers),
        does(Icon::Quote, words.quote, "", Change::Quote, quoted),
        does(Icon::Outdent, words.outdent, "", Change::Outdent, None),
        does(Icon::Indent, words.indent, "", Change::Indent, None),
        Tool::line(),
        align(Icon::AlignStart, words.left, "Ctrl+L", Align::Left),
        align(Icon::AlignCenter, words.center, "Ctrl+E", Align::Center),
        align(Icon::AlignEnd, words.right, "Ctrl+R", Align::Right),
        align(Icon::Justify, words.justify, "Ctrl+J", Align::Justify),
        Tool::line(),
        tool(Icon::Link, words.link, "Ctrl+K", Some(Event::Link), None),
    ]
}

/// Chooses the column of the table here from top to bottom, or all that the selection touches, for a
/// [`toolbar`](crate::toolbar::toolbar) beside the [`table_tools`]. It is on while columns are chosen. `name`
/// is such as "Select column", `key` and `on_event` as with the [`tools`].
#[must_use]
pub fn select_column<Message>(
    rich: &Rich,
    name: impl Into<String>,
    key: impl Fn(&str) -> Option<String>,
    on_event: impl Fn(Event) -> Message,
) -> Tool<Message> {
    let editor = rich.editor();
    let act = Event::Act(Action::Table(TableChange::SelectColumn));
    let event = editor.table_here().map(|_| on_event(act));
    let button = icon_button(Icon::Table, name, event).on(editor.columns_here().is_some());
    let keys = "Alt+Shift+PageDown".parse::<Chord>();
    Tool::new(button).keys(keys.map(|chord| chord.shown(key)).unwrap_or_default())
}

/// What the [`table_tools`] are called, in the language of the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableWords {
    /// Such as "Insert table".
    pub insert: String,
    /// Such as "Row above".
    pub row_above: String,
    /// Such as "Row below".
    pub row_below: String,
    /// Such as "Column before".
    pub column_before: String,
    /// Such as "Column after".
    pub column_after: String,
    /// Such as "Delete row".
    pub delete_row: String,
    /// Such as "Delete column".
    pub delete_column: String,
    /// Such as "Lines".
    pub borders: String,
    /// Such as "Delete table".
    pub delete: String,
}

/// What a table is made and changed with, for a [`toolbar`](crate::toolbar::toolbar): a table of
/// three rows and three columns outside of one, and the rest in it. `on_event` as with the [`tools`].
#[must_use]
pub fn table_tools<Message>(
    rich: &Rich,
    words: TableWords,
    on_event: impl Fn(Event) -> Message,
) -> Vec<Tool<Message>> {
    let table = rich.editor().table_here();
    let insert = Action::InsertTable {
        rows: 3,
        columns: 3,
    };
    // A table in a cell there is not.
    let insert =
        (!rich.editor().in_cell() && !rich.is_plain()).then(|| on_event(Event::Act(insert)));
    let change = |icon, name, what| {
        let event = table.map(|_| on_event(Event::Act(Action::Table(what))));
        icon_button(icon, name, event)
    };
    let does = |icon, name, what| Tool::new(change(icon, name, what));
    let lines = change(Icon::Borders, words.borders, TableChange::Borders);
    vec![
        Tool::new(icon_button(Icon::TableAdd, words.insert, insert)),
        Tool::line(),
        does(Icon::RowAbove, words.row_above, TableChange::RowAbove),
        does(Icon::RowBelow, words.row_below, TableChange::RowBelow),
        does(
            Icon::ColumnBefore,
            words.column_before,
            TableChange::ColumnBefore,
        ),
        does(
            Icon::ColumnAfter,
            words.column_after,
            TableChange::ColumnAfter,
        ),
        Tool::line(),
        Tool::new(lines.on(table.is_some_and(|table| table.border))),
        does(Icon::RowDelete, words.delete_row, TableChange::DeleteRow),
        does(
            Icon::ColumnDelete,
            words.delete_column,
            TableChange::DeleteColumn,
        ),
        does(Icon::TableDelete, words.delete, TableChange::Delete),
    ]
}
