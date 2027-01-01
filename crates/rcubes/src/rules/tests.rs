use iced_core::keyboard::{Key as Pressed, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::{Event as Input, Point, Theme, touch};
use iced_runtime::Task;
use rcubes_test::{Element, Rig};

use super::state::Did;
use super::{Compare, Event, Field, Group, Key, Kind, Node, Rule, Rules, State, Value, Words};
use crate::access::{self, Node as Told, Role};
use crate::date::tests::Plain;
use crate::date::{Dates, Day};
use crate::focus::Window;
use crate::input::{Numbers, Separators, button};

mod again;

const WIDE: (f32, f32) = (1000.0, 500.0);

struct App {
    fields: Vec<Field>,
    rules: Group,
    state: State,
    deepest: usize,
    /// Whether the last event changed the conditions.
    changed: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Rules(Event),
    Own(Key),
}

fn words() -> Words {
    let own = |words: &str| words.to_owned();
    Words {
        and: own("and"),
        or: own("or"),
        joined: own("Joined by"),
        add: own("Add condition"),
        add_group: own("Add group"),
        remove: own("Remove"),
        group: own("Group"),
        field: own("Field"),
        compare: own("Comparison"),
        value: own("Value"),
        yes_no: [own("yes"), own("no")],
        choose: own("Choose"),
        missing: [
            own("Choose a field."),
            own("Choose a comparison."),
            own("A value is missing."),
        ],
        unreadable: own("This cannot be read."),
        empty: own("Everything fits."),
    }
}

fn fields() -> Vec<Field> {
    let years = Numbers::new(Separators::ENGLISH).between(1900.0..=2100.0);
    let is = || Compare::new("is", "is");
    let kinds = vec![
        ("rock".to_owned(), "Rock".to_owned()),
        ("jazz".to_owned(), "Jazz".to_owned()),
    ];
    let missing = Compare::new("missing", "is missing").without_value();
    let days = Numbers::new(Separators::ENGLISH);
    let lately = Compare::new("lately", "in the last days").takes(Kind::Number(days));
    vec![
        Field::new("artist", "Artist", Kind::Text, [is(), missing]).check(|rule| {
            let is_long = matches!(&rule.value, Value::Text(text) if text.len() > 20);
            is_long.then(|| "Too long.".to_owned())
        }),
        Field::new("year", "Year", Kind::Number(years), [is()]),
        Field::new("added", "Added", Kind::Day, [is(), lately]),
        Field::new("kind", "Genre", Kind::Choice(kinds), [is()]),
        Field::new("live", "Live", Kind::YesNo, [is()]),
        Field::new("cover", "Cover", Kind::Own, [is()]),
    ]
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Rules(event) => app.changed = app.state.update(&mut app.rules, event),
        Message::Own(key) => {
            if let Some(rule) = app.rules.rule_mut(key) {
                rule.value = Value::Own("blue".to_owned());
            }
        }
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let month = || crate::date::month("Day", None, day(1), Plain);
    let rules = Rules::new(
        "Filter",
        words(),
        &app.fields,
        &app.rules,
        &app.state,
        Message::Rules,
    )
    .days(Dates::new("yyyy-MM-dd"), month)
    .own(|rule| button("Pick a cover", Some(Message::Own(rule.key()))).into())
    .deepest(app.deepest);
    Window::new(rules).into()
}

fn day(day: u32) -> Day {
    Day::new(2024, 5, day).expect("a day")
}

fn rig(rules: Group) -> Rig<App, Message> {
    sized(rules, WIDE)
}

fn sized(rules: Group, size: (f32, f32)) -> Rig<App, Message> {
    let app = App {
        fields: fields(),
        rules,
        state: State::default(),
        deepest: 5,
        changed: false,
    };
    Rig::new(app, view, update, size)
}

fn artist(name: &str) -> Node {
    Rule::new("artist", "is", Value::Text(name.to_owned())).into()
}

fn year(year: f64) -> Node {
    Rule::new("year", "is", Value::Number(year)).into()
}

fn nodes(rig: &mut Rig<App, Message>) -> Vec<Told> {
    rig.result(access::tree()).expect("at once")
}

/// The one that has the keyboard.
fn focus(rig: &mut Rig<App, Message>) -> (Role, String) {
    let all = nodes(rig);
    let node = all.iter().find(|node| node.focused);
    let node = node.unwrap_or_else(|| panic!("nothing has the keyboard: {all:#?}"));
    (node.info.role, node.info.label.clone())
}

fn labelled(rig: &mut Rig<App, Message>, label: &str) -> Vec<Told> {
    let mut all = nodes(rig);
    all.retain(|node| node.info.label == label);
    all
}

fn click(rig: &mut Rig<App, Message>, label: &str, nth: usize) {
    let all = labelled(rig, label);
    let Some(node) = all.get(nth) else {
        panic!("{label} {nth}: {all:?}");
    };
    rig.click(node.bounds.center());
}

fn rows(rig: &mut Rig<App, Message>) -> Vec<String> {
    let all = nodes(rig).into_iter();
    let rows = all.filter(|node| node.info.role == Role::Row);
    rows.map(|node| node.info.label).collect()
}

fn alt(rig: &mut Rig<App, Message>, key: Named) {
    rig.press(Pressed::Named(key), Modifiers::ALT);
}

#[test]
fn the_answers_are_put_together_as_the_groups_say() {
    let is = |rules: &Group| rules.holds(|rule| rule.field == "yes");
    let rule = |field: &str| Node::from(Rule::new(field, "is", Value::Nothing));
    let yes = || rule("yes");
    let no = || rule("no");
    assert!(is(&Group::default()), "without conditions all fits");
    assert!(is(&Group::all([yes(), yes()])) && !is(&Group::all([yes(), no()])));
    assert!(is(&Group::any([no(), yes()])) && !is(&Group::any([no(), no()])));
    let either = || Node::from(Group::any([no(), yes()]));
    assert!(is(&Group::all([yes(), either()])) && !is(&Group::all([no(), either()])));
    // An empty group makes "or" neither true nor "and" false.
    let empty = || Node::from(Group::default());
    assert!(!is(&Group::any([empty(), no()])) && is(&Group::all([empty(), yes()])));
    let nested = Group::all([Group::all([Group::default().into()]).into()]);
    assert!(is(&nested));
}

#[test]
fn two_that_say_the_same_are_equal_and_have_other_keys() {
    let (one, two) = (artist("Ada"), artist("Ada"));
    assert_eq!(one, two);
    assert_ne!(one.key(), two.key());
    assert_eq!(Group::all([one]), Group::all([two]));
}

#[test]
fn a_condition_is_added_filled_in_and_taken_away() {
    let mut rig = rig(Group::default());
    rig.find("Everything fits.");
    click(&mut rig, "Add condition", 0);
    assert_eq!(rig.app.rules.nodes.len(), 1);
    assert_eq!(focus(&mut rig), (Role::Select, "Field".to_owned()));
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.write("Ada");
    assert_eq!(rig.app.rules, Group::all([artist("Ada")]));
    assert!(rig.app.changed);
    assert_eq!(rows(&mut rig), ["Artist is Ada"]);

    click(&mut rig, "Remove", 0);
    assert_eq!(rig.app.rules, Group::default());
    assert_eq!(focus(&mut rig).1, "Joined by", "the buttons above");
}

#[test]
fn and_becomes_or_for_each_group_alone() {
    let inner = Group::all([artist("Bo"), artist("Cy")]);
    let mut rig = rig(Group::all([artist("Ada"), inner.into()]));
    assert_eq!(
        rows(&mut rig),
        [
            "Artist is Ada",
            "and Group, and",
            "Artist is Bo",
            "and Artist is Cy"
        ]
    );
    // The first "or" is that of all, the second one that of the group.
    let or = rig.texts().into_iter().find(|(text, _)| text == "or");
    rig.click(or.expect("the word").1.center());
    assert!(rig.app.rules.any);
    let Node::Group(inner) = &rig.app.rules.nodes[1] else {
        panic!("a group");
    };
    assert!(!inner.any);
    assert_eq!(rows(&mut rig)[1], "or Group, and");
}

#[test]
fn a_group_comes_with_a_condition_and_goes_with_all_that_is_in_it() {
    let mut rig = rig(Group::all([artist("Ada")]));
    click(&mut rig, "Add group", 0);
    assert_eq!(rows(&mut rig).len(), 3);
    assert_eq!(focus(&mut rig).1, "Field");
    // Into the group, by its own button.
    click(&mut rig, "Add condition", 1);
    let Node::Group(group) = &rig.app.rules.nodes[1] else {
        panic!("a group");
    };
    assert_eq!(group.nodes.len(), 2);
    let key = group.key();
    _ = update(&mut rig.app, Message::Rules(Event(Did::Remove(key))));
    rig.frame();
    assert_eq!(rig.app.rules, Group::all([artist("Ada")]));
    assert_eq!(rig.app.state.chosen(), Some(rig.app.rules.nodes[0].key()));
    assert_eq!(focus(&mut rig).0, Role::List);
}

#[test]
fn a_value_that_fits_the_other_field_stays() {
    let mut rig = rig(Group::all([artist("Ada")]));
    let key = rig.app.rules.nodes[0].key();
    let turn = |rig: &mut Rig<App, Message>, field: usize, compare: &str| {
        let rule = rig.app.rules.rule(key).expect("a rule");
        let new = rig.app.fields[field].turn(rule, compare);
        _ = update(
            &mut rig.app,
            Message::Rules(Event(Did::Set(Box::new(new), None))),
        );
        rig.app.rules.rule(key).expect("a rule").clone()
    };
    let rule = turn(&mut rig, 0, "is");
    assert_eq!(rule.value, Value::Text("Ada".to_owned()));
    let rule = turn(&mut rig, 0, "missing");
    assert_eq!(
        (rule.compare.as_str(), rule.value),
        ("missing", Value::Nothing)
    );
    let rule = turn(&mut rig, 1, "missing");
    assert_eq!((rule.compare.as_str(), rule.value), ("is", Value::Nothing));
    let rule = turn(&mut rig, 4, "is");
    assert_eq!(rule.value, Value::Yes(true));
}

#[test]
fn a_field_is_chosen_with_the_keyboard() {
    let mut rig = rig(Group::all([artist("Ada")]));
    let row = rig.app.rules.nodes[0].key();
    rig.app.state.chosen = crate::list::Chosen::one(row);
    rig.frame();
    // From the lines into the first control.
    for _ in 0..4 {
        rig.named(Named::Tab);
        if focus(&mut rig).0 == Role::List {
            break;
        }
    }
    assert_eq!(focus(&mut rig).0, Role::List);
    rig.named(Named::Enter);
    assert_eq!(focus(&mut rig).1, "Field");
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.rules.rule(row).expect("a rule").field, "year");
}

#[test]
fn each_kind_of_value_has_its_control() {
    let rule = |field: &str, value| Node::from(Rule::new(field, "is", value));
    let mut rig = rig(Group::all([
        rule("year", Value::Number(1999.0)),
        rule("added", Value::Day(day(7))),
        rule("kind", Value::Choice("jazz".to_owned())),
        rule("live", Value::Yes(false)),
        rule("cover", Value::Nothing),
        Rule::new("artist", "missing", Value::Nothing).into(),
    ]));
    assert_eq!(
        rows(&mut rig),
        [
            "Year is 1999",
            "and Added is 2024-05-07",
            "and Genre is Jazz",
            "and Live is no",
            "and Cover is",
            "and Artist is missing",
        ]
    );
    let values = labelled(&mut rig, "Value");
    assert_eq!(values.len(), 4);
    click(&mut rig, "Pick a cover", 0);
    assert_eq!(rows(&mut rig)[4], "and Cover is blue");
}

#[test]
fn half_a_number_stays_as_it_is_typed() {
    let mut rig = rig(Group::all([year(1999.0)]));
    click(&mut rig, "Value", 0);
    rig.press(Pressed::Character("a".into()), Modifiers::COMMAND);
    rig.write("20");
    let value = |rig: &Rig<App, Message>| rig.app.rules.rules()[0].value.clone();
    assert_eq!(value(&rig), Value::Nothing, "too small, so it is none");
    assert_eq!(rows(&mut rig), ["Year is 20"], "and nothing is said yet");
    rig.write("01");
    assert_eq!(value(&rig), Value::Number(2001.0));
}

#[test]
fn what_is_missing_is_said_after_somebody_has_left_it() {
    let mut rig = rig(Group::all([artist(""), year(1999.0)]));
    let said = |rig: &mut Rig<App, Message>| {
        let texts = rig.texts();
        texts.iter().any(|(text, _)| text == "A value is missing.")
    };
    click(&mut rig, "Value", 0);
    assert!(!said(&mut rig), "not while somebody is there");
    click(&mut rig, "Remove", 0);
    rig.app.rules = Group::all([artist(""), year(1999.0)]);
    rig.app.state = State::default();
    rig.frame();
    click(&mut rig, "Field", 0);
    rig.named(Named::Escape);
    for label in ["Field", "Comparison", "Value"] {
        rig.named(Named::Tab);
        assert_eq!(focus(&mut rig).1, label);
        assert!(!said(&mut rig), "the condition has not been left");
    }
    let far = rows_at(&mut rig, 1);
    let before = far.y;
    click(&mut rig, "Value", 1);
    assert!(said(&mut rig));
    assert!(rows_at(&mut rig, 1).y > before, "it has room of its own");
    let value = labelled(&mut rig, "Value").remove(0).info;
    assert!(value.state.invalid);
    let words = value.description.unwrap_or_default();
    assert!(words.contains("A value is missing."), "{words}");
    assert_eq!(rows(&mut rig)[0], "Artist is. A value is missing.");
    // It goes with the letter that makes it right.
    click(&mut rig, "Value", 0);
    rig.write("A");
    assert!(!said(&mut rig));
}

fn rows_at(rig: &mut Rig<App, Message>, nth: usize) -> Point {
    let all = nodes(rig).into_iter();
    let mut rows = all.filter(|node| node.info.role == Role::Row);
    rows.nth(nth).expect("a row").bounds.position()
}

#[test]
fn a_check_says_all_and_leads_to_the_first() {
    let unknown = Rule::new("label", "is", Value::Text("x".to_owned()));
    let inner = Group::any([artist(""), unknown.into()]);
    let inside = inner.key();
    let mut rig = rig(Group::all([year(1999.0), inner.into()]));
    rig.app.state.closed.insert(inside);
    let App {
        state,
        rules,
        fields,
        ..
    } = &mut rig.app;
    assert!(!state.check(rules, fields));
    rig.frame();
    let said = rows(&mut rig);
    assert_eq!(said.len(), 4, "the group is open: {said:?}");
    assert_eq!(said[2], "Artist is. A value is missing.");
    assert_eq!(said[3], "or label is x. Choose a field.", "its words stay");
    assert_eq!(focus(&mut rig).1, "Field");
    let first = rig.app.rules.rules()[1].key();
    assert_eq!(rig.app.state.chosen(), Some(first));

    let mut good = Group::all([artist("Ada")]);
    assert!(State::default().check(&good, &fields_of(&rig)));
    good.nodes.push(artist("A name that is much too long"));
    let mut state = State::default();
    assert!(
        !state.check(&good, &fields_of(&rig)),
        "the program finds it"
    );
}

fn fields_of(rig: &Rig<App, Message>) -> Vec<Field> {
    rig.app.fields.clone()
}

#[test]
fn the_keyboard_moves_a_line_into_a_group_and_out() {
    let inner = Group::any([artist("Bo")]);
    let mut rig = rig(Group::all([inner.into(), artist("Ada")]));
    let at = rows_at(&mut rig, 2);
    rig.click(Point::new(at.x + 4.0, at.y + 4.0));
    assert_eq!(focus(&mut rig).0, Role::List);
    alt(&mut rig, Named::ArrowRight);
    let inside = Group::any([artist("Bo"), artist("Ada")]);
    assert_eq!(rig.app.rules, Group::all([inside.into()]));
    alt(&mut rig, Named::ArrowUp);
    let inside = Group::any([artist("Ada"), artist("Bo")]);
    assert_eq!(rig.app.rules, Group::all([inside.into()]));
    alt(&mut rig, Named::ArrowLeft);
    let inner = || Node::from(Group::any([artist("Bo")]));
    assert_eq!(rig.app.rules, Group::all([inner(), artist("Ada")]));
    // Never into a condition.
    let only = Group::all([artist("Bo"), artist("Ada")]);
    rig.app.rules = only.clone();
    rig.app.state = State::default();
    rig.frame();
    let at = rows_at(&mut rig, 1);
    rig.click(Point::new(at.x + 4.0, at.y + 4.0));
    alt(&mut rig, Named::ArrowRight);
    assert_eq!(rig.app.rules, only);
    // Delete takes it away, and the keyboard stays in the lines.
    rig.named(Named::Delete);
    assert_eq!(rig.app.rules, Group::all([artist("Bo")]));
    assert_eq!(focus(&mut rig).0, Role::List);
}

#[test]
fn delete_in_a_field_only_takes_a_letter() {
    let mut rig = rig(Group::all([artist("Ada")]));
    click(&mut rig, "Value", 0);
    rig.named(Named::Home);
    rig.named(Named::Delete);
    assert_eq!(rig.app.rules, Group::all([artist("da")]));
    // Nor does it take the line away from a control that has no use for it.
    rig.press(Pressed::Named(Named::Tab), Modifiers::SHIFT);
    rig.press(Pressed::Named(Named::Tab), Modifiers::SHIFT);
    assert_eq!(focus(&mut rig).1, "Field");
    rig.named(Named::Delete);
    assert_eq!(rig.app.rules, Group::all([artist("da")]));
}

#[test]
fn a_line_is_dragged_into_a_group() {
    let inner = Group::any([artist("Bo")]);
    let mut rig = rig(Group::all([artist("Ada"), inner.into()]));
    let from = rows_at(&mut rig, 0);
    rig.hold(Point::new(from.x + 4.0, from.y + 4.0), Button::Left);
    let to = rows_at(&mut rig, 1);
    rig.point(Point::new(to.x + 200.0, to.y + 10.0));
    rig.point(Point::new(to.x + 200.0, to.y + 20.0));
    rig.let_go(Button::Left);
    let Node::Group(inside) = &rig.app.rules.nodes[0] else {
        panic!("{:?}", rig.app.rules);
    };
    assert_eq!(inside.nodes.len(), 2, "{:?}", rig.app.rules);
}

#[test]
fn groups_go_only_so_deep() {
    let mut rig = rig(Group::all([
        Group::any([artist("Bo")]).into(),
        artist("Ada"),
    ]));
    assert_eq!(labelled(&mut rig, "Add group").len(), 2);
    rig.app.deepest = 1;
    rig.frame();
    assert_eq!(labelled(&mut rig, "Add group").len(), 1);
    // A group does not go into another one then.
    rig.app.rules = Group::all([
        Group::any([artist("Bo")]).into(),
        Group::any([artist("Cy")]).into(),
    ]);
    let before = rig.app.rules.clone();
    rig.frame();
    let at = rows_at(&mut rig, 2);
    rig.click(Point::new(at.x + 4.0, at.y + 4.0));
    alt(&mut rig, Named::ArrowRight);
    assert_eq!(rig.app.rules, before);
    rig.app.deepest = 2;
    rig.frame();
    alt(&mut rig, Named::ArrowRight);
    assert_eq!(rig.app.rules.nodes.len(), 1);
}

#[test]
fn a_press_in_a_field_lets_tab_go_on_from_there() {
    let mut rig = rig(Group::all([artist("Ada"), artist("Bo")]));
    click(&mut rig, "Value", 1);
    let second = rig.app.rules.nodes[1].key();
    assert_eq!(rig.app.state.chosen(), Some(second));
    rig.named(Named::Tab);
    assert_eq!(focus(&mut rig).1, "Remove");
    rig.named(Named::Enter);
    assert_eq!(
        rig.app.rules,
        Group::all([artist("Ada")]),
        "that of its line"
    );
}

#[test]
fn a_finger_reaches_the_controls() {
    let mut rig = rig(Group::all([artist("Ada"), artist("Bo")]));
    let position = labelled(&mut rig, "Remove")[1].bounds.center();
    let id = touch::Finger(1);
    rig.send(Input::Touch(touch::Event::FingerPressed { id, position }));
    rig.send(Input::Touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(rig.app.rules, Group::all([artist("Ada")]));
}

/// Groups in groups, with a condition in the last one.
fn deep(levels: usize) -> Group {
    (0..levels).fold(Group::all([artist("Ada"), year(1.0)]), |inside, _| {
        Group::any([inside.into()])
    })
}

#[test]
fn little_room_and_deep_groups_leave_the_controls_usable() {
    for (levels, width) in [(0, 400.0), (6, 400.0), (6, 1000.0), (20, 400.0)] {
        // High enough that the last condition is in sight without scrolling.
        let mut rig = sized(deep(levels), (width, 2400.0));
        for (label, least) in [("Field", 90.0), ("Value", 90.0), ("Remove", 20.0)] {
            let nodes = labelled(&mut rig, label);
            assert!(!nodes.is_empty(), "{label} {levels} {width}");
            for Told { bounds, .. } in nodes {
                assert!(
                    bounds.width >= least,
                    "{label} {levels} {width}: {bounds:?}"
                );
                let right = bounds.x + bounds.width;
                assert!(right <= width + 0.5, "{label} {levels} {width}: {bounds:?}");
            }
        }
        rig.picture(&Theme::Light, 1.0);
    }
}

#[test]
fn with_very_little_room_a_group_has_two_lines() {
    let width = 240.0;
    let mut rig = sized(deep(1), (width, 900.0));
    let joined = labelled(&mut rig, "Joined by")
        .pop()
        .expect("the group")
        .bounds;
    let add = labelled(&mut rig, "Add condition")[1].bounds;
    assert!(
        add.y >= joined.y + joined.height,
        "{add:?} below {joined:?}"
    );
    assert!(add.y + add.height <= rows_at(&mut rig, 1).y, "in its row");
    let nodes = nodes(&mut rig);
    let right = nodes.iter().map(|node| node.bounds.x + node.bounds.width);
    assert!(right.fold(0.0, f32::max) <= width + 0.5);
}

#[test]
fn in_a_narrow_window_the_parts_stand_below_each_other() {
    let place = |width| {
        let mut rig = sized(Group::all([artist("Ada"), artist("Bo")]), (width, 500.0));
        let [field, value] = ["Field", "Value"].map(|label| labelled(&mut rig, label)[0].bounds);
        let next = rows_at(&mut rig, 1).y;
        assert!(value.y + value.height <= next, "a row holds its controls");
        value.y > field.y + field.height
    };
    assert!(!place(1000.0));
    assert!(place(400.0));
}

#[test]
fn nothing_happens_with_what_is_gone() {
    let mut rules = Group::all([artist("Ada")]);
    let before = rules.clone();
    let mut state = State::default();
    let gone = Rule::new("artist", "is", Value::Nothing);
    let key = gone.key();
    for did in [
        Did::Remove(key),
        Did::Set(Box::new(gone.clone()), None),
        Did::Any(Some(key), true),
        Did::Add {
            to: Some(key),
            rule: Box::new(gone),
            grouped: false,
        },
    ] {
        assert!(!state.update(&mut rules, Event(did)));
        assert_eq!(rules, before);
    }
}
