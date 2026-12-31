use iced::widget::{column, row, text};
use iced::{Center, Font};
use rcubes::Element;
use rcubes::icon::{Glyph, Icon, icon, labelled};
use rcubes::input;
use rcubes::text::{Cut, shortened};
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Open,
}

fn view(file: &str) -> Element<'_, Message> {
    column![
        // Before a text, in the same size.
        labelled(Icon::Folder, 16, "Documents"),
        labelled(Icon::File, 16, shortened(file).cut(Cut::Middle)),
        // Alone, only where words stand near it.
        row![icon(Icon::Lock, 24), text("Only you can change this folder.")]
            .spacing(space::SMALL)
            .align_y(Center),
        input::button("Open", Some(Message::Open)).icon(Icon::Open),
    ]
    .spacing(space::MEDIUM)
    .into()
}

/// An icon of the program's own font, which has the name of its family.
const OWN: Glyph = Glyph {
    code: '\u{e000}',
    font: Font::with_name("My Icons"),
};

fn own_icon<'a>() -> Element<'a, Message> {
    labelled(OWN, 16, "Mix").into()
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use iced::widget::{Column, Row};
use rcubes::icon::COUNT;
use rcubes::text::note;
use rcubes_test::Rig;

use super::{Shoot, framed};

const ALL: [Icon; COUNT as usize] = {
    use Icon::*;
    [
Add, AlignCenter, AlignEnd, AlignStart, Assistant, Attach, Back, Bold, Borders, Bullets, Calendar, ClearFormat, Close, Collapse, ColumnAfter, ColumnBefore, ColumnDelete, Confirm, Copy, Cut, Delete, Download, Edit, Error, Expand, Export, File, Filter, Fit, Folder, FolderAdd, Forward, Help, Hide, History, Import, Indent, Info, Italic, Justify, Key, Keyboard, Language, Less, Link, Lock, Maximize, Menu, More, MoveDown, MoveUp, Notification, Numbers, Open, OpenExternal, Outdent, PaintFormat, Paste, Pause, Picture, Play, Plugin, Print, Quit, Quote, Redo, Refresh, Rename, Reset, Restore, RowAbove, RowBelow, RowDelete, Save, Search, Send, Settings, Share, Show, Sort, SortDown, SortUp, Stop, Strike, Subscript, Success, Superscript, Sync, Table, TableAdd, TableDelete, Theme, Turn, Underline, Undo, Unfold, Unlock, Upload, User, Warning,
    ]
};
const COLUMNS: usize = 4;

fn every<'a>() -> Element<'a, Message> {
    let columns = ALL.chunks(ALL.len().div_ceil(COLUMNS)).map(|part| {
        let part = part.iter().map(|one| {
            let name = note(format!("{one:?}"), 16);
            labelled(*one, 20, name).into()
        });
        Column::with_children(part)
            .spacing(space::SMALL)
            .width(116)
            .into()
    });
    Row::with_children(columns).into()
}

fn open(
    view: fn(&Vec<Message>) -> Element<'_, Message>,
    size: (f32, f32),
) -> Rig<Vec<Message>, Message> {
    let update = |sent: &mut Vec<Message>, message| {
        sent.push(message);
        Task::none()
    };
    Rig::new(Vec::new(), view, update, size)
}

fn example(_: &Vec<Message>) -> Element<'_, Message> {
    framed(view("Minutes of the meeting on Monday.docx"))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("icons", || open(example, (310.0, 172.0)));
    shoot.take("icons-all", || open(|_| framed(every()), (480.0, 740.0)));
}

#[test]
fn a_button_with_an_icon_is_found_by_its_words() {
    let mut rig = open(example, (310.0, 172.0));
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    let words = rig.find("Open");
    rig.click(words);
    assert_eq!(rig.app, [Message::Open, Message::Open]);
}

#[test]
fn an_icon_is_one_letter_of_its_font() {
    let mut rig = open(|_| own_icon(), (80.0, 40.0));
    assert!(rig.texts().iter().any(|(text, _)| text == "\u{e000}"));
    // The picture shows each of them once, in the order of the font.
    for (at, icon) in (0xE000..).zip(ALL) {
        assert_eq!(char::from_u32(at), Some(icon.glyph()), "{icon:?}");
    }
}
