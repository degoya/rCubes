use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::{Event, Point, Rectangle, keyboard};
use iced_runtime::Task;
use iced_widget::text;
use rcubes_test::{Element, Rig};

use super::super::{Column, Table, Width};
use super::*;
use crate::access::{self, Role};
use crate::focus::Window;
use crate::theme::Density;

const COLUMNS: [&str; 3] = ["Name", "Size", "Kind"];

struct Sheet {
    rows: Vec<[String; 3]>,
    choice: CellChoice<usize, &'static str>,
    edit: Option<(usize, &'static str, String, bool)>,
    heard: Vec<String>,
    /// Texts that the program does not take.
    wrong: &'static str,
    density: Density,
}

#[derive(Debug, Clone)]
enum Said {
    Cell(CellEvent<usize, &'static str>),
    Typing(CellTyping<usize, &'static str>),
    Row(crate::list::Event<usize>),
}

fn at(of: &str) -> usize {
    COLUMNS.iter().position(|column| *column == of).unwrap()
}

fn sheet(rows: usize) -> Sheet {
    let row = |row| ["n", "s", "k"].map(|of| format!("{of}{row}"));
    Sheet {
        rows: (0..rows).map(row).collect(),
        choice: CellChoice::one(0, "Name"),
        edit: None,
        heard: Vec::new(),
        wrong: "!",
        density: Density::Normal,
    }
}

fn view(sheet: &Sheet) -> Element<'_, Said> {
    let edit = sheet.edit.as_ref().map(|(row, of, typed, by_letter)| {
        let wrong = (typed == sheet.wrong).then_some("Not this one");
        Edit::new(*row, *of, "Cell", typed, Said::Typing)
            .at_end(*by_letter)
            .error(wrong)
    });
    let words = |row: usize, of: &&'static str| sheet.rows[row][at(of)].clone();
    let columns = COLUMNS.map(|of| Column::new(of, of, Width::fixed(80.0)));
    let table = Table::new(
        "Sheet",
        Keys::new(sheet.rows.len(), |row| row),
        sheet.choice.rows(),
        columns.into(),
        |row| sheet.rows[row][0].clone(),
        move |row, of| text(words(row, of)).into(),
    )
    .on_event(Said::Row)
    .density(sheet.density)
    .cells(Cells::new(&sheet.choice, words, Said::Cell).edit(edit));
    Window::new(table).into()
}

fn update(sheet: &mut Sheet, said: Said) -> Task<Said> {
    match said {
        Said::Cell(event) => {
            sheet.choice.follow(&event);
            match event {
                CellEvent::Edit { row, column, typed } => {
                    let by_letter = typed.is_some();
                    let text = typed.unwrap_or_else(|| sheet.rows[row][at(column)].clone());
                    sheet.edit = Some((row, column, text, by_letter));
                }
                CellEvent::Clear { rows, columns } => {
                    for row in rows {
                        for of in &columns {
                            sheet.rows[row][at(of)].clear();
                        }
                    }
                }
                CellEvent::Paste { cells, rest, .. } => {
                    for (row, of, text) in cells {
                        sheet.rows[row][at(of)] = text;
                    }
                    sheet.heard.push(format!("rest {}", rest.len()));
                }
                CellEvent::Go { .. } | CellEvent::All { .. } => {}
            }
        }
        Said::Typing(typing) => match typing {
            CellTyping::Typed(text) => sheet.edit.as_mut().unwrap().2 = text,
            CellTyping::Drop => sheet.edit = None,
            CellTyping::Gone => sheet.heard.push("gone".into()),
            CellTyping::Take { .. } | CellTyping::Left => {
                let Some((row, of, text, _)) = &sheet.edit else {
                    return Task::none();
                };
                if text == sheet.wrong {
                    return Task::none();
                }
                sheet.rows[*row][at(of)] = text.clone();
                sheet.edit = None;
                if let CellTyping::Take { next: (row, of) } = typing {
                    sheet.choice = CellChoice::one(row, of);
                }
            }
        },
        Said::Row(event) => sheet.heard.push(format!("{event:?}")),
    }
    Task::none()
}

type SheetRig = Rig<Sheet, Said>;

fn rig(rows: usize) -> SheetRig {
    let mut rig = Rig::new(sheet(rows), view, update, (300.0, 240.0));
    rig.named(Named::Tab);
    // Past the titles of the columns.
    while !has_grid(&mut rig) {
        rig.named(Named::Tab);
    }
    rig
}

fn nodes(rig: &mut SheetRig) -> Vec<access::Node> {
    rig.result(access::tree()).unwrap()
}

fn has_grid(rig: &mut SheetRig) -> bool {
    let mut nodes = nodes(rig).into_iter();
    nodes.any(|node| node.info.role == Role::GridCell && node.focused)
}

fn cursor(rig: &SheetRig) -> (usize, &'static str) {
    let (row, of) = rig.app.choice.cursor().unwrap();
    (*row, *of)
}

fn key(rig: &mut SheetRig, key: Named, modifiers: Modifiers) -> (usize, &'static str) {
    rig.press(Key::Named(key), modifiers);
    cursor(rig)
}

fn letter(rig: &mut SheetRig, letter: &str) {
    rig.press(Key::Character(letter.into()), Modifiers::COMMAND);
}

const NONE: Modifiers = Modifiers::empty();

#[test]
fn keys_lead_from_cell_to_cell() {
    let mut rig = rig(50);
    let rig = &mut rig;
    assert_eq!(key(rig, Named::ArrowRight, NONE), (0, "Size"));
    assert_eq!(key(rig, Named::ArrowDown, NONE), (1, "Size"));
    assert_eq!(key(rig, Named::End, NONE), (1, "Kind"));
    assert_eq!(key(rig, Named::ArrowRight, NONE), (1, "Kind"), "the end");
    assert_eq!(key(rig, Named::Home, NONE), (1, "Name"));
    assert_eq!(key(rig, Named::End, Modifiers::COMMAND), (49, "Kind"));
    assert!(
        rig.texts().iter().any(|(text, _)| text == "k49"),
        "in sight"
    );
    assert_eq!(key(rig, Named::ArrowUp, Modifiers::COMMAND), (0, "Kind"));
    assert_eq!(key(rig, Named::ArrowLeft, Modifiers::COMMAND), (0, "Name"));
    let page = key(rig, Named::PageDown, NONE);
    assert!(page.0 > 3 && page.1 == "Name", "{page:?}");
}

#[test]
fn several_cells_are_chosen_and_copied() {
    let mut rig = rig(50);
    key(&mut rig, Named::ArrowRight, NONE);
    key(&mut rig, Named::ArrowRight, Modifiers::SHIFT);
    key(&mut rig, Named::ArrowDown, Modifiers::SHIFT);
    letter(&mut rig, "c");
    assert_eq!(rig.copied(), Some("s0\tk0\ns1\tk1"));
    // Back over the first one: the corner stays.
    key(&mut rig, Named::Home, Modifiers::SHIFT);
    letter(&mut rig, "c");
    assert_eq!(rig.copied(), Some("n0\ts0\nn1\ts1"));
    key(&mut rig, Named::ArrowUp, NONE);
    letter(&mut rig, "x");
    assert_eq!(rig.copied(), Some("n0"));
    assert_eq!(rig.app.rows[0], ["", "s0", "k0"]);
    letter(&mut rig, "a");
    letter(&mut rig, "c");
    let copied = rig.copied().unwrap();
    assert!(copied.lines().count() == 50 && copied.ends_with("n49\ts49\tk49"));
    assert_eq!(cursor(&rig), (0, "Name"), "the cursor stays");
}

#[test]
fn what_was_copied_comes_into_the_cells() {
    let mut rig = rig(3);
    key(&mut rig, Named::ArrowDown, NONE);
    key(&mut rig, Named::ArrowRight, NONE);
    // Wider and longer than the room there is.
    rig.copy("a\tb\tc\nd\te\nf\n");
    letter(&mut rig, "v");
    assert_eq!(rig.app.rows[1], ["n1", "a", "b"]);
    assert_eq!(rig.app.rows[2], ["n2", "d", "e"]);
    assert_eq!(rig.app.heard, ["rest 1"]);
    rig.copy("z");
    key(&mut rig, Named::ArrowUp, Modifiers::SHIFT);
    letter(&mut rig, "v");
    assert_eq!((&*rig.app.rows[0][1], &*rig.app.rows[1][1]), ("z", "z"));
    rig.named(Named::Delete);
    assert_eq!((&*rig.app.rows[0][1], &*rig.app.rows[1][1]), ("", ""));
}

#[test]
fn a_cell_is_edited_where_it_stands() {
    let mut rig = rig(5);
    rig.named(Named::F2);
    rig.write("x");
    assert_eq!(rig.app.edit.as_ref().unwrap().2, "x", "all was marked");
    rig.named(Named::Escape);
    assert_eq!(
        (rig.app.rows[0][0].as_str(), rig.app.edit.is_none()),
        ("n0", true)
    );
    // A letter takes the place of what is there, and goes on behind it.
    rig.write("abc");
    assert_eq!(rig.app.edit.as_ref().unwrap().2, "abc");
    rig.named(Named::Enter);
    assert_eq!(
        (rig.app.rows[0][0].as_str(), cursor(&rig)),
        ("abc", (1, "Name"))
    );
    rig.write("d");
    rig.named(Named::Tab);
    assert_eq!(
        (rig.app.rows[1][0].as_str(), cursor(&rig)),
        ("d", (1, "Size"))
    );
    assert!(has_grid(&mut rig), "the keyboard is in the table again");
    rig.write("e");
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    assert_eq!(
        (rig.app.rows[1][1].as_str(), cursor(&rig)),
        ("e", (1, "Name"))
    );
}

#[test]
fn letters_in_one_moment_are_all_there() {
    let mut rig = rig(5);
    let press = |letter: &str| {
        let key = Key::Character(letter.into());
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers: NONE,
            text: Some(letter.into()),
            repeat: false,
        })
    };
    rig.together(&[press("a"), press("b"), press("c")]);
    rig.write("d");
    assert_eq!(rig.app.edit.as_ref().unwrap().2, "abcd");
}

#[test]
fn a_wrong_text_stays_and_says_why() {
    let mut rig = rig(5);
    rig.write("?");
    rig.named(Named::Backspace);
    rig.write("!");
    rig.frame();
    let said = |rig: &mut SheetRig| rig.texts().iter().any(|(text, _)| text == "Not this one");
    assert!(said(&mut rig), "at once, also when it was right before");
    rig.named(Named::Enter);
    rig.frame();
    assert!(said(&mut rig));
    // Neither Enter nor a press elsewhere loses it.
    let other = rig.find("k3");
    rig.click(other);
    assert_eq!(cursor(&rig), (0, "Name"));
    rig.write("?");
    assert_eq!(rig.app.edit.as_ref().unwrap().2, "!?");
    rig.frame();
    assert!(!said(&mut rig));
    rig.click(other);
    assert_eq!(
        (rig.app.rows[0][0].as_str(), cursor(&rig)),
        ("!?", (3, "Kind"))
    );
}

#[test]
fn what_is_typed_outlives_scrolling_and_other_rows() {
    let mut rig = rig(80);
    rig.write("kept");
    rig.wheel(Point::new(100.0, 150.0), -40.0);
    assert_eq!(rig.app.heard, ["gone"]);
    rig.wheel(Point::new(100.0, 150.0), 80.0);
    rig.app.rows.truncate(20);
    rig.frame();
    assert_eq!(rig.app.edit.as_ref().unwrap().2, "kept");
    rig.frame();
    rig.write("!");
    assert_eq!(rig.app.edit.as_ref().unwrap().2, "kept!");
}

#[test]
fn the_pointer_chooses_one_cell_or_several() {
    let mut rig = rig(20);
    let (from, to) = (rig.find("s1"), rig.find("k3"));
    rig.hold(from, Button::Left);
    rig.point(to);
    rig.let_go(Button::Left);
    rig.point(rig_corner());
    letter(&mut rig, "c");
    assert_eq!(rig.copied(), Some("s1\tk1\ns2\tk2\ns3\tk3"));
    // A right click in the middle of them keeps them, one beside them does not.
    let menu = |rig: &mut SheetRig, words: &str| {
        let at = rig.find(words);
        rig.hold(at, Button::Right);
        rig.let_go(Button::Right);
        letter(rig, "c");
        rig.copied().unwrap().to_owned()
    };
    assert_eq!(menu(&mut rig, "s2").lines().count(), 3);
    assert_eq!(menu(&mut rig, "n2"), "n2");
    assert!(
        rig.app.heard.iter().all(|heard| heard.starts_with("Menu")),
        "{:?}",
        rig.app.heard
    );
    // Below the edge it goes on, row by row.
    let start = rig.find("n4");
    rig.hold(start, Button::Left);
    for step in 0..12 {
        rig.point(Point::new(20.0, if step % 2 == 0 { 500.0 } else { 501.0 }));
    }
    rig.let_go(Button::Left);
    assert!(cursor(&rig).0 > 12, "{:?}", cursor(&rig));
}

fn rig_corner() -> Point {
    Point::new(1.0, 1.0)
}

#[test]
fn a_finger_chooses_a_cell_and_scrolls() {
    use iced_core::touch::{self, Finger};
    let mut rig = rig(50);
    let id = Finger(1);
    let touch = |rig: &mut SheetRig, from: Point, to: Point| {
        for event in [
            touch::Event::FingerPressed { id, position: from },
            touch::Event::FingerMoved { id, position: to },
            touch::Event::FingerLifted { id, position: to },
        ] {
            rig.send(Event::Touch(event));
        }
    };
    let at = rig.find("s2");
    touch(&mut rig, at, at);
    assert_eq!(cursor(&rig), (2, "Size"));
    touch(&mut rig, at, at);
    assert!(rig.app.edit.is_some(), "twice edits it");
    rig.named(Named::Escape);
    let below = rig.find("s4");
    touch(&mut rig, below, at);
    letter(&mut rig, "c");
    assert_eq!(
        (rig.copied(), cursor(&rig)),
        (Some("s2"), (2, "Size")),
        "it only scrolls"
    );
}

#[test]
fn two_clicks_edit() {
    let mut rig = rig(5);
    let at = rig.find("s2");
    rig.click(at);
    assert!(rig.app.edit.is_none());
    rig.click(at);
    let (row, of, text, _) = rig.app.edit.clone().unwrap();
    assert_eq!((row, of, &*text), (2, "Size", "s2"));
}

/// A program without a menu for rows gives no message for them.
#[test]
fn cells_need_no_message_for_rows_and_choose_none() {
    fn plain(sheet: &Sheet) -> Element<'_, Said> {
        let columns = COLUMNS.map(|of| Column::new(of, of, Width::fixed(80.0)));
        let words = |row: usize, of: &&'static str| sheet.rows[row][at(of)].clone();
        let keys = Keys::new(sheet.rows.len(), |row| row);
        let cell = move |row, of: &&'static str| text(words(row, of)).into();
        let rows = sheet.choice.rows();
        let table = Table::new("Sheet", keys, rows, columns.into(), |_| String::new(), cell);
        Window::new(table.cells(Cells::new(&sheet.choice, words, Said::Cell))).into()
    }
    let mut rig = Rig::new(sheet(5), plain, update, (300.0, 240.0));
    rig.named(Named::Tab);
    assert_eq!(key(&mut rig, Named::ArrowRight, NONE), (0, "Size"));
    let at = rig.find("k3");
    rig.click(at);
    assert_eq!(cursor(&rig), (3, "Kind"));
    let rows = nodes(&mut rig)
        .into_iter()
        .filter(|node| node.info.role == Role::Row);
    assert!(
        rows.into_iter()
            .all(|row| row.info.state.checked == Some(false))
    );
}

/// The list opens and takes Enter itself, and the choice is a message of the program.
#[test]
fn another_control_can_stand_in_a_cell() {
    use crate::float::Select;
    fn chooses(sheet: &Sheet) -> Element<'_, Said> {
        let columns = COLUMNS.map(|of| Column::new(of, of, Width::fixed(80.0)));
        let words = |row: usize, of: &&'static str| sheet.rows[row][at(of)].clone();
        let keys = Keys::new(sheet.rows.len(), |row| row);
        let cell = move |row, of: &&'static str| text(words(row, of)).into();
        let edit = sheet.edit.as_ref().map(|(row, of, typed, _)| {
            let content = move || {
                let kinds = ["fruit".to_owned(), "herb".to_owned()];
                let typed = kinds.contains(typed).then(|| typed.clone());
                let say = |kind| Said::Typing(CellTyping::Typed(kind));
                Select::new("Kind", kinds, typed, say).into()
            };
            Edit::with(*row, *of, content, Said::Typing)
        });
        let cells = Cells::new(&sheet.choice, words, Said::Cell).edit(edit);
        let rows = sheet.choice.rows();
        let table = Table::new("Sheet", keys, rows, columns.into(), |_| String::new(), cell);
        Window::new(table.cells(cells)).into()
    }
    let mut rig = Rig::new(sheet(5), chooses, update, (300.0, 240.0));
    rig.named(Named::Tab);
    rig.named(Named::F2);
    // Opens it at the first one, goes to the second and takes that.
    for key in [Named::Enter, Named::ArrowDown, Named::Enter] {
        rig.named(key);
        rig.frame();
    }
    let typed = rig.app.edit.as_ref().map(|edit| edit.2.clone());
    assert_eq!(typed.as_deref(), Some("herb"));
    rig.named(Named::Tab);
    assert_eq!(
        (rig.app.rows[0][0].as_str(), cursor(&rig)),
        ("herb", (0, "Size"))
    );
}

#[test]
fn a_field_fits_into_the_lowest_row() {
    for density in Density::ALL {
        let mut rig = rig(5);
        rig.app.density = density;
        rig.named(Named::ArrowDown);
        rig.frame();
        let before = [rig.find("n1"), rig.find("n2")];
        rig.named(Named::F2);
        rig.frame();
        let field = |(text, at): &(String, Rectangle)| (text == "n1").then_some(*at);
        let at = rig.texts().iter().find_map(field).expect("the field");
        let [above, below] = before.map(|at| at.y);
        assert!(at.height <= below - above, "{density:?}: {at:?}");
        assert!(
            (at.center_y() - above).abs() <= 1.0,
            "{density:?}: the text moves"
        );
        assert_eq!(rig.find("n2").y, below, "{density:?}: the rows move");
    }
}

#[test]
fn cells_say_what_they_are() {
    let mut rig = rig(5);
    key(&mut rig, Named::ArrowRight, NONE);
    let nodes = nodes(&mut rig);
    assert!(nodes.iter().any(|node| node.info.role == Role::Grid));
    let cells: Vec<_> = nodes
        .iter()
        .filter(|node| node.info.role == Role::GridCell)
        .collect();
    let told = |node: &&access::Node| {
        let state = &node.info.state;
        (
            node.info.label.clone(),
            state.value.clone().unwrap(),
            node.focused,
        )
    };
    let told: Vec<_> = cells.iter().map(told).collect();
    let is = |label: &str, value: &str, focused| (label.to_owned(), value.to_owned(), focused);
    assert_eq!(
        told,
        [
            is("Name", "n0", false),
            is("Size", "s0", true),
            is("Kind", "k0", false)
        ]
    );
}

#[test]
fn texts_go_through_the_clipboard_as_they_are() {
    let lines = vec![
        vec!["a\tb".to_owned(), "say \"x\"".to_owned(), String::new()],
        vec![
            "two\nlines".to_owned(),
            "5\" nail".to_owned(),
            "z".to_owned(),
        ],
    ];
    assert_eq!(read(&written(lines.clone().into_iter())), lines);
    let of = |text: &str| read(text);
    assert_eq!(of("a\r\nb\r\n"), [["a"], ["b"]]);
    assert_eq!(of("\"open\tb"), [["\"open", "b"]], "no end");
    assert_eq!(of("\"a\"b\tc"), [["\"a\"b", "c"]], "in the middle");
    assert_eq!(of("\"\"\"\""), [["\""]]);
}

/// `cargo test --release -p rcubes table::cells::tests::measure -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn measure() {
    for rows in [100, 100_000, 1_000_000] {
        let mut rig = rig(rows);
        rig.app.choice = CellChoice::one(rows - 1, "Name");
        rig.frame();
        rig.named(Named::ArrowUp);
        rig.picture(&iced_core::Theme::Light, 1.0);
        let start = std::time::Instant::now();
        for _ in 0..100 {
            rig.wheel(Point::new(50.0, 100.0), 1.0);
        }
        let turn = start.elapsed() / 100;
        let start = std::time::Instant::now();
        for _ in 0..100 {
            rig.named(Named::ArrowUp);
        }
        println!(
            "{rows:>9} rows: {turn:?} a turn, {:?} a key",
            start.elapsed() / 100
        );
    }
}

/// A field of the program in the cell in place of the usual one, as a secret needs it.
fn own_field(sheet: &Sheet) -> Element<'_, Said> {
    let edit = sheet.edit.as_ref().map(|(row, of, typed, _)| {
        let field = move || {
            input::field("Cell", typed.as_str())
                .on_input(|text| Said::Typing(CellTyping::Typed(text)))
                .into()
        };
        Edit::with(*row, *of, field, Said::Typing)
    });
    let words = |row: usize, of: &&'static str| sheet.rows[row][at(of)].clone();
    let table = Table::new(
        "Sheet",
        Keys::new(sheet.rows.len(), |row| row),
        sheet.choice.rows(),
        vec![Column::new("Name", "Name", Width::REST)],
        |row| sheet.rows[row][0].clone(),
        move |row, of| text(words(row, of)).into(),
    );
    let cells = Cells::new(&sheet.choice, words, Said::Cell);
    Window::new(table.cells(cells.edit(edit))).into()
}

#[test]
fn escape_leaves_a_field_of_the_program_at_once() {
    let mut rig = Rig::new(sheet(5), own_field, update, (300.0, 240.0));
    rig.named(Named::Tab);
    rig.named(Named::F2);
    rig.write("x");
    assert_eq!(rig.app.edit.as_ref().unwrap().2, "x");
    rig.named(Named::Escape);
    assert!(rig.app.edit.is_none() && rig.app.rows[0][0] == "n0");
    assert!(has_grid(&mut rig), "the keyboard is in the table again");
}

#[test]
fn the_keypad_writes_into_a_cell_and_neither_clears_it_nor_leads_away() {
    for (named, written) in [(Named::Delete, ","), (Named::ArrowDown, "2")] {
        let mut rig = rig(5);
        key(&mut rig, Named::ArrowDown, NONE);
        key(&mut rig, Named::ArrowRight, NONE);
        let before = (rig.app.rows.clone(), cursor(&rig));
        for event in crate::focus::keypad::num_lock(named, written) {
            rig.send(event);
        }
        assert_eq!((rig.app.rows.clone(), cursor(&rig)), before);
        let typed = rig.app.edit.as_ref().map(|edit| edit.2.as_str());
        assert_eq!(typed, Some(written));
    }
}
