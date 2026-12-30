use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::{Event as Input, touch};
use iced_runtime::Task;
use rcubes_test::{Element, Rig};

use super::{Builder, Change, Data, DataTree, Event, Explorer, Id, Part, Value, Words, json};
use crate::access::{self, Role};
use crate::focus::Window;
use crate::table::CellChoice;
use crate::theme::Density;

const GARDEN: &str = r#"{"name": "Garden", "beds": [{"plant": "Beans", "count": 24}, {"plant": "Peas", "count": 1.50}],
  "wet": true, "note": null, "empty": {}}"#;

fn garden() -> Data {
    Data::read(GARDEN).expect("JSON")
}

/// The entry with this path.
fn at(data: &Data, path: &str) -> Id {
    let ids = data.nodes.iter().map(|node| node.id);
    let mut found = ids.filter(|id| data.path(*id).as_deref() == Some(path));
    found.next().unwrap_or_else(|| panic!("no {path}"))
}

fn json(data: &Data) -> String {
    data.json(data.root(), false).expect("the root")
}

/// The sizes, counts and depths are as they would be if it was read anew.
#[track_caller]
fn is_sound(data: &Data) {
    let anew = Data::read(&json(data)).expect("JSON");
    assert_eq!(data, &anew);
    let shape = |data: &Data| -> Vec<_> {
        let nodes = data.nodes.iter();
        nodes
            .map(|node| (node.depth, node.count, node.size))
            .collect()
    };
    assert_eq!(shape(data), shape(&anew));
    let ids: std::collections::BTreeSet<_> = data.nodes.iter().map(|node| node.id).collect();
    assert_eq!(ids.len(), data.nodes.len());
}

#[test]
fn numbers_order_and_double_names_stay_as_they_were_written() {
    for text in [
        r#"{"b":1.0,"a":-0,"b":1e400,"c":123456789012345678901234567890,"d":0.10E+5}"#,
        r#"[[],{},[[]],"",null,true,false]"#,
        r#""a \" \\ / ü \n 😀""#,
        "7",
    ] {
        assert_eq!(json(&Data::read(text).expect(text)), text);
    }
    let escaped = Data::read(r#"["\u0041\ud83d\ude00\/\b"]"#).expect("JSON");
    let id = at(&escaped, "$[0]");
    assert_eq!(
        escaped.value(id),
        Some(&Value::Text("A😀/\u{8}".to_owned()))
    );
}

#[test]
fn what_is_no_json_says_where() {
    for (text, line, column) in [
        ("", 1, 1),
        ("[1,]", 1, 4),
        ("[1 2]", 1, 4),
        ("{\"a\"\n 1}", 2, 2),
        ("{a: 1}", 1, 2),
        ("[01]", 1, 2),
        ("[1.]", 1, 2),
        ("[.5]", 1, 2),
        ("[+1]", 1, 2),
        ("\"ä\\q\"", 1, 3),
        ("\"\\", 1, 3),
        ("\"\\ud800\"", 1, 2),
        ("\"\\u+123\"", 1, 2),
        ("[1] 2", 1, 5),
        ("[\"a\tb\"]", 1, 4),
        ("[1", 1, 3),
        ("{\"a\":}", 1, 6),
        ("tru", 1, 1),
    ] {
        let wrong = Data::read(text).expect_err(text);
        assert_eq!((wrong.line, wrong.column), (line, column), "{text}");
    }
}

/// Neither reading nor writing, copying, searching, showing, changing nor letting go of it goes into itself.
#[test]
fn very_deep_data_overflow_nothing() {
    let deep = 200_000;
    let text = "[".repeat(deep) + "1" + &"]".repeat(deep);
    let mut data = Data::read(&text).expect("JSON");
    assert_eq!(json(&data), text);
    assert!(data.json(data.root(), true).expect("lines").len() < 100_000_000);
    let last = data.nodes.last().expect("a node").id;
    assert_eq!(data.path(last).map(|path| path.len()), Some(1 + 3 * deep));
    let mut explorer = Explorer::new(&data);
    explorer.search("1");
    explorer.next(&data, false);
    assert_eq!(
        (explorer.cursor(), explorer.rows(&data).len()),
        (Some(last), deep + 1)
    );
    let mut rig = Rig::new(app(data.clone(), explorer), view, update, (400.0, 240.0));
    assert!(
        rig.texts().iter().any(|(text, _)| text == "1"),
        "it is in sight"
    );
    let last = at_end(&data);
    data.apply(Change::Remove(last));
    assert_eq!(data.len(), deep);
}

fn at_end(data: &Data) -> Id {
    data.nodes[data.nodes.len() - 1].id
}

#[test]
fn a_path_leads_to_each_entry() {
    let data = Data::read(r#"{"a":[1,{"b c":{"é":2,"":3}}]}"#).expect("JSON");
    let paths = data.nodes.iter().filter_map(|node| data.path(node.id));
    let paths: Vec<_> = paths.collect();
    assert_eq!(
        paths,
        [
            "$",
            "$.a",
            "$.a[0]",
            "$.a[1]",
            "$.a[1][\"b c\"]",
            "$.a[1][\"b c\"].é",
            "$.a[1][\"b c\"][\"\"]"
        ]
    );
}

#[test]
fn a_builder_makes_the_same_as_the_text() {
    let mut made = Builder::default();
    made.object()
        .name("name")
        .value(Value::Text("Garden".into()));
    made.name("beds").list();
    for (plant, count) in [("Beans", "24"), ("Peas", "1.50")] {
        made.object();
        made.name("plant").value(Value::Text(plant.into()));
        made.name("count").value(Value::Number(count.into())).end();
    }
    made.end().name("wet").value(Value::Bool(true));
    made.name("note").value(Value::Null);
    made.name("empty").value(Value::Object);
    let made = made.finish();
    assert_eq!(made, garden());
    is_sound(&made);
}

#[test]
fn changes_leave_the_rest_as_it_is() {
    let mut data = garden();
    let beds = at(&data, "$.beds");
    let peas = at(&data, "$.beds[1]");
    data.apply(Change::Name(beds, "rows".to_owned()));
    data.apply(Change::Name(peas, "no name in a list".to_owned()));
    let more = Data::read(r#"{"plant":"Leeks","days":[1,2]}"#).expect("JSON");
    let leeks = data.add(beds, Some("lost"), more).expect("a list");
    assert_eq!(data.path(leeks).as_deref(), Some("$.rows[2]"));
    is_sound(&data);
    data.apply(Change::Put(peas, Value::List.into()));
    assert_eq!(data.path(peas).as_deref(), Some("$.rows[1]"));
    data.add(peas, None, Value::Null);
    data.add(data.root(), Some("last"), Value::Bool(false));
    is_sound(&data);
    data.apply(Change::Remove(at(&data, "$.rows[0]")));
    data.apply(Change::Remove(peas));
    data.apply(Change::Remove(peas));
    data.apply(Change::Remove(data.root()));
    is_sound(&data);
    assert_eq!(data.add(at(&data, "$.wet"), None, Value::Null), None);
    let left = r#"{"name":"Garden","rows":[{"plant":"Leeks","days":[1,2]}],"wet":true,"note":null,"empty":{},"last":false}"#;
    assert_eq!(json(&data), left);
}

struct App {
    data: Data,
    explorer: Explorer,
    can_change: bool,
    density: Density,
    words: Words,
}

fn app(data: Data, explorer: Explorer) -> App {
    let words = [
        "Answer",
        "All",
        "Name",
        "Value",
        "{} entries",
        "1 entry",
        "New text",
        "Taken",
        "Unfit",
        "Sign",
    ];
    let [
        label,
        root,
        name,
        value,
        entries,
        entry,
        typed,
        taken,
        unfit,
        sign,
    ] = words.map(str::to_owned);
    App {
        data,
        explorer,
        can_change: true,
        density: Density::Normal,
        words: Words {
            label,
            root,
            name,
            value,
            entries,
            entry,
            typed,
            taken,
            unfit,
            sign,
        },
    }
}

fn update(app: &mut App, event: Event) -> Task<Event> {
    for change in app.explorer.follow(event, &app.data) {
        app.data.apply(change);
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Event> {
    let tree = DataTree::new(&app.data, &app.explorer, &app.words, |event| event);
    let tree = tree.density(app.density);
    Window::new(if app.can_change {
        tree.editable()
    } else {
        tree
    })
    .into()
}

type Shown = Rig<App, Event>;

fn rig(data: Data) -> Shown {
    let explorer = Explorer::new(&data);
    let mut rig = Rig::new(app(data, explorer), view, update, (500.0, 400.0));
    // Past the border of the first column.
    let is_grid = |rig: &mut Shown| {
        let nodes = rig.result(access::tree()).expect("the nodes");
        nodes
            .iter()
            .any(|node| node.info.role == Role::GridCell && node.focused)
    };
    for _ in 0..4 {
        rig.named(Named::Tab);
        if is_grid(&mut rig) {
            return rig;
        }
    }
    panic!("the rows are not reached");
}

fn go(rig: &mut Shown, path: &str, part: Part) {
    let id = at(&rig.app.data, path);
    rig.app.explorer.go_to(&rig.app.data, id);
    rig.app.explorer.choice = CellChoice::one(id, part);
    rig.frame();
}

fn cursor(rig: &Shown) -> (String, Part) {
    let (id, part) = rig.app.explorer.choice.cursor().expect("a cursor");
    (rig.app.data.path(*id).expect("it is there"), *part)
}

fn value(rig: &Shown, path: &str) -> Value {
    let data = &rig.app.data;
    data.value(at(data, path)).cloned().expect("a value")
}

/// Marks all in the field and types this in its place.
fn types(rig: &mut Shown, text: &str) {
    rig.named(Named::F2);
    rig.frame();
    rig.write(text);
    rig.frame();
}

fn command(rig: &mut Shown, letter: &str) {
    rig.press(Key::Character(letter.into()), Modifiers::COMMAND);
}

#[test]
fn closed_it_says_what_is_in_it() {
    let mut rig = rig(garden());
    let texts: Vec<_> = rig.texts().into_iter().map(|(text, _)| text).collect();
    for text in [
        "All",
        "{ } 5 entries",
        "beds",
        "[ ] 2 entries",
        "\"Garden\"",
        "true",
        "null",
    ] {
        assert!(texts.iter().any(|one| one == text), "{text} in {texts:?}");
    }
    assert!(!texts.iter().any(|one| one == "plant"));
    go(&mut rig, "$.beds", Part::Name);
    rig.named(Named::ArrowRight);
    let row = rig.find("[ ] 2 entries").y;
    assert!(rig.find("0").y > row && rig.find("1").y > row);
}

#[test]
fn a_value_is_changed_where_it_stands() {
    let mut rig = rig(garden());
    go(&mut rig, "$.name", Part::Value);
    types(&mut rig, r"a\nb");
    rig.named(Named::Enter);
    assert_eq!(value(&rig, "$.name"), Value::Text("a\nb".to_owned()));
    assert_eq!(cursor(&rig), ("$.beds".to_owned(), Part::Value));
    go(&mut rig, "$.beds[1].count", Part::Value);
    types(&mut rig, "1.20");
    rig.named(Named::Enter);
    assert_eq!(
        value(&rig, "$.beds[1].count"),
        Value::Number("1.20".to_owned())
    );
    go(&mut rig, "$.beds[1].count", Part::Value);
    types(&mut rig, "01");
    assert!(rig.texts().iter().any(|(text, _)| text == "Unfit"));
    rig.named(Named::Enter);
    assert!(
        rig.app.explorer.typed.is_some(),
        "nothing that was typed is lost"
    );
    rig.named(Named::Escape);
    assert_eq!(
        value(&rig, "$.beds[1].count"),
        Value::Number("1.20".to_owned())
    );
    go(&mut rig, "$.wet", Part::Value);
    rig.named(Named::Enter);
    assert_eq!(value(&rig, "$.wet"), Value::Bool(false));
    rig.write(" ");
    assert_eq!(value(&rig, "$.wet"), Value::Bool(true));
    go(&mut rig, "$.note", Part::Value);
    rig.write("5");
    rig.frame();
    rig.named(Named::Enter);
    assert_eq!(value(&rig, "$.note"), Value::Number("5".to_owned()));
    is_sound(&rig.app.data);
}

#[test]
fn a_name_is_changed_and_none_is_there_twice() {
    let mut rig = rig(garden());
    go(&mut rig, "$.wet", Part::Name);
    types(&mut rig, "note");
    assert!(rig.texts().iter().any(|(text, _)| text == "Taken"));
    rig.named(Named::Enter);
    assert!(rig.app.explorer.typed.is_some());
    rig.named(Named::Backspace);
    rig.frame();
    rig.named(Named::Enter);
    assert_eq!(value(&rig, "$.not"), Value::Bool(true));
    // The places of a list and the outermost have no name to change. They open.
    go(&mut rig, "$.beds[0]", Part::Name);
    rig.named(Named::F2);
    assert!(rig.app.explorer.typed.is_none());
    assert!(rig.app.explorer.is_open(at(&rig.app.data, "$.beds[0]")));
}

#[test]
fn a_part_is_copied_and_pasted_whole() {
    let mut rig = rig(garden());
    go(&mut rig, "$.beds[0]", Part::Value);
    command(&mut rig, "c");
    assert_eq!(rig.copied(), Some(r#"{"plant":"Beans","count":24}"#));
    go(&mut rig, "$.note", Part::Value);
    command(&mut rig, "v");
    assert_eq!(value(&rig, "$.note.plant"), Value::Text("Beans".to_owned()));
    // On several lines it is still one part, and does not run over the next rows.
    rig.copy("[\n  1,\n  2\n]");
    go(&mut rig, "$.wet", Part::Value);
    command(&mut rig, "v");
    let wet = rig.app.data.json(at(&rig.app.data, "$.wet"), false);
    assert_eq!(wet.as_deref(), Some("[1,2]"));
    assert_eq!(value(&rig, "$.empty"), Value::Object);
    // In a text it is a text.
    go(&mut rig, "$.name", Part::Value);
    command(&mut rig, "v");
    assert_eq!(
        value(&rig, "$.name"),
        Value::Text("[\n  1,\n  2\n]".to_owned())
    );
    rig.copy("no JSON");
    go(&mut rig, "$.wet", Part::Value);
    let before = rig.app.data.clone();
    command(&mut rig, "v");
    assert_eq!(rig.app.data, before);
    is_sound(&rig.app.data);
}

#[test]
fn entries_go_with_all_that_is_in_them() {
    let mut rig = rig(garden());
    go(&mut rig, "$.beds[0].plant", Part::Name);
    go(&mut rig, "$.beds", Part::Name);
    rig.named(Named::Delete);
    assert_eq!(cursor(&rig), ("$.wet".to_owned(), Part::Name));
    is_sound(&rig.app.data);
    go(&mut rig, "$.empty", Part::Name);
    rig.named(Named::Delete);
    assert_eq!(cursor(&rig).0, "$.note", "what is above, at the end");
    go(&mut rig, "$", Part::Name);
    command(&mut rig, "a");
    rig.named(Named::Delete);
    assert_eq!(
        (json(&rig.app.data).as_str(), cursor(&rig).0.as_str()),
        ("{}", "$")
    );
}

#[test]
fn without_editable_it_only_shows_and_copies() {
    let mut rig = rig(garden());
    rig.app.can_change = false;
    for path in ["$.name", "$.wet", "$.beds"] {
        for part in [Part::Name, Part::Value] {
            go(&mut rig, path, part);
            command(&mut rig, "x");
            rig.copy("7");
            command(&mut rig, "v");
            rig.write("x");
            rig.named(Named::Delete);
            assert!(rig.app.explorer.typed.is_none());
        }
    }
    assert_eq!(rig.app.data, garden());
    rig.named(Named::Enter);
    assert!(rig.app.explorer.is_open(at(&rig.app.data, "$.beds")));
}

#[test]
fn a_search_goes_round_and_opens_what_is_closed() {
    let mut rig = rig(garden());
    rig.app.explorer.search("plant");
    let app = &mut rig.app;
    assert_eq!(app.explorer.hits(&app.data).len(), 2);
    let mut seen = Vec::new();
    for back in [false, false, false, true] {
        app.explorer.next(&app.data, back);
        let id = app.explorer.cursor().and_then(|id| app.data.path(id));
        seen.extend(id);
    }
    let [one, two] = ["$.beds[0].plant", "$.beds[1].plant"];
    assert_eq!(seen, [one, two, one, two]);
    rig.frame();
    let _ = rig.find("\"Peas\"");
    // After a change it is searched anew.
    let peas = at(&rig.app.data, two);
    rig.app.data.apply(Change::Remove(peas));
    assert_eq!(rig.app.explorer.hits(&rig.app.data).len(), 1);
    rig.app.explorer.search("nothing of this");
    let before = rig.app.explorer.cursor();
    rig.app.explorer.next(&rig.app.data, false);
    assert_eq!(rig.app.explorer.cursor(), before);
}

#[test]
fn the_pointer_and_a_finger_open_and_choose() {
    for density in Density::ALL {
        let mut rig = rig(garden());
        rig.app.density = density;
        rig.frame();
        let mut at_name = rig.find("beds");
        rig.click(at_name);
        assert_eq!(cursor(&rig), ("$.beds".to_owned(), Part::Name));
        let texts = rig.texts();
        let (_, beds) = texts.iter().find(|(text, _)| text == "beds").expect("beds");
        at_name.x = beds.x - 12.0;
        let id = touch::Finger(1);
        for event in [
            touch::Event::FingerPressed {
                id,
                position: at_name,
            },
            touch::Event::FingerLifted {
                id,
                position: at_name,
            },
        ] {
            rig.send(Input::Touch(event));
        }
        assert!(rig.app.explorer.is_open(at(&rig.app.data, "$.beds")));
    }
}

#[test]
fn a_reader_hears_the_place_and_the_value() {
    let mut rig = rig(garden());
    go(&mut rig, "$.beds", Part::Value);
    let nodes = rig.result(access::tree()).expect("the nodes");
    let row = nodes
        .iter()
        .find(|node| node.info.role == Role::Row && node.info.label == "beds");
    let state = &row.expect("a row").info.state;
    assert_eq!((state.level, state.expanded), (Some(2), Some(false)));
    let cells = nodes.iter().filter(|node| node.info.role == Role::GridCell);
    let told: Vec<_> = cells.map(|cell| cell.info.state.value.clone()).collect();
    assert_eq!(
        told,
        [Some("beds".to_owned()), Some("[ ] 2 entries".to_owned())]
    );
}

#[test]
fn a_very_long_text_is_not_edited_in_its_row() {
    let long = "x".repeat(Explorer::LONGEST + 1);
    let mut rig = rig(Data::read(&format!("[\"{long}\", 1]")).expect("JSON"));
    go(&mut rig, "$[0]", Part::Value);
    let shown = rig.texts().into_iter().map(|(text, _)| text.len()).max();
    assert!(shown < Some(1100));
    rig.named(Named::Enter);
    assert!(rig.app.explorer.typed.is_none());
    let (row, column, typed) = (at(&rig.app.data, "$[0]"), Part::Value, None);
    let edit = crate::table::CellEvent::Edit { row, column, typed };
    let event = Event(super::explorer::Did::Cell(edit, true));
    assert_eq!(event.long_text(&rig.app.data), Some(row));
    command(&mut rig, "c");
    assert_eq!(rig.copied(), Some(long.as_str()), "it is copied whole");
}

#[test]
fn a_text_on_one_line_comes_back_as_it_was() {
    for text in ["a\"b", "C:\\x\n\t\r", "\u{7f}\u{2028}😀", ""] {
        assert_eq!(
            json::from_a_line(&json::on_a_line(text)).as_deref(),
            Some(text)
        );
    }
}

/// `cargo test --release -p rcubes data::tests::measure -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn measure() {
    use std::time::Instant;
    let entry = |at: usize| format!(r#"{{"id":{at},"name":"Plant {at}","wet":true}}"#);
    let entries: Vec<_> = (0..100_000).map(entry).collect();
    let texts = [
        (
            "100 000 numbers",
            format!("{:?}", (0..100_000).collect::<Vec<_>>()),
        ),
        ("100 000 objects", format!("[{}]", entries.join(","))),
        (
            "a text of 20 MB",
            format!("[\"{}\"]", "word ".repeat(4_000_000)),
        ),
    ];
    for (name, text) in texts {
        let start = Instant::now();
        let data = Data::read(&text).expect("JSON");
        println!("{name}: read {:?}", start.elapsed());
        let mut rig = rig(data);
        let start = Instant::now();
        rig.app.explorer.search("99999");
        let count = rig.app.explorer.hits(&rig.app.data).len();
        println!("  {count} found {:?}", start.elapsed());
        let last = at_end(&rig.app.data);
        rig.app.explorer.go_to(&rig.app.data, last);
        rig.frame();
        for (what, key) in [("up", Named::ArrowUp), ("page", Named::PageUp)] {
            let start = Instant::now();
            for _ in 0..20 {
                rig.named(key);
                rig.frame();
            }
            println!("  {what} {:?}", start.elapsed() / 20);
        }
        let start = Instant::now();
        let (first, change) = (at(&rig.app.data, "$[0]"), Value::Null);
        rig.app.data.apply(Change::Put(first, change.into()));
        rig.frame();
        println!("  a change {:?}", start.elapsed());
        rig.app.explorer.turn_all(&rig.app.data, true);
        let start = Instant::now();
        rig.frame();
        println!("  all open {:?}", start.elapsed());
    }
}
