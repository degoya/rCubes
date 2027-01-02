use iced::widget::{column, image, row, text};
use iced::{Center, Font};
use rcubes::Element;
use rcubes::icon::{Glyph, Icon, Pictures, icon, labelled};
use rcubes::image::Handle;
use rcubes::input;
use rcubes::text::{Cut, shortened};
use rcubes::theme::space;
use rcubes::toolbar::{Tool, toolbar};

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

/// The icons of other programs, which this one has loaded, in a bar and in the menu of what has no room.
fn programs(icons: &[Handle]) -> Element<'_, Message> {
    let pictures = Pictures::new(|number, size| {
        let icon = usize::try_from(number).ok().and_then(|at| icons.get(at));
        let icon = icon.map(|icon| image(icon.clone()).width(size).height(size));
        iced::widget::container(icon).into()
    });
    let program = |(number, name)| {
        let button = input::icon_button(Icon::Open, name, Some(Message::Open));
        Tool::new(button.picture(number))
    };
    let all = (0..).zip(["Painter", "Player", "Mail"]).map(program);
    toolbar("Programs", "More programs", all)
        .icon_size(32)
        .pictures(pictures)
        .into()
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
Add, AlignCenter, AlignEnd, AlignStart, Assistant, Attach, Back, Bold, Borders, Bullets, Calendar, ClearFormat, Close, Collapse, ColumnAfter, ColumnBefore, ColumnDelete, Confirm, Copy, Cut, Delete, Download, Edit, Error, Expand, Export, File, Filter, Fit, Folder, FolderAdd, Forbidden, Forward, Help, Hide, History, Import, Indent, Info, Italic, Justify, Key, Keyboard, Language, Less, Link, Lock, Maximize, Menu, More, Move, MoveDown, MoveUp, Notification, Numbers, Open, OpenExternal, Outdent, PaintFormat, Paste, Pause, Picture, Play, Plugin, Print, Quit, Quote, Redo, Refresh, Rename, Reset, Restore, RowAbove, RowBelow, RowDelete, Save, Search, Send, Settings, Share, Show, Sort, SortDown, SortUp, Star, StarFull, StarHalf, Stop, Strike, Subscript, Success, Superscript, Sync, Table, TableAdd, TableDelete, Theme, Turn, Underline, Undo, Unfold, Unlock, Upload, User, Warning,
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

/// A round spot, a pointed one and a square, each in a colour of its own.
fn invented() -> &'static [Handle] {
    static ALL: std::sync::LazyLock<Vec<Handle>> = std::sync::LazyLock::new(|| {
        let colors = [[200, 80, 40], [40, 130, 90], [70, 90, 200]]; // fixed-colour: invented icons
        let one = |(kind, [r, g, b]): (usize, [u8; 3])| {
            let dots = (0..64 * 64).flat_map(|at: i32| {
                let (x, y) = (at % 64 - 32, at / 64 - 32);
                let is_in = match kind {
                    0 => x * x + y * y < 900,
                    1 => x > -24 && x.abs() < 26 && y.abs() * 2 < 26 - x,
                    _ => x.abs() < 28 && y.abs() < 20,
                };
                [r, g, b, if is_in { 255 } else { 0 }]
            });
            Handle::from_rgba(64, 64, dots.collect::<Vec<u8>>())
        };
        colors.into_iter().enumerate().map(one).collect()
    });
    &ALL
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("icons", || open(example, (310.0, 172.0)));
    shoot.take("icons-pictures", || {
        open(|_| framed(programs(invented())), (190.0, 80.0))
    });
    shoot.take("icons-all", || open(|_| framed(every()), (480.0, 800.0)));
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
