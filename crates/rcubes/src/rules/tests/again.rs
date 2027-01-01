//! What was found when somebody else read it.

use super::*;

fn many(n: usize) -> Group {
    Group::all((0..n).map(|at| artist(&format!("A{at}"))))
}
fn says(rig: &mut Rig<App, Message>, words: &str) -> bool {
    rig.texts().iter().any(|(text, _)| text == words)
}
fn focused(rig: &mut Rig<App, Message>) -> String {
    let all = nodes(rig);
    let one = all.iter().find(|n| n.focused);
    format!("{:?}", one.map(|n| (n.info.role, n.info.label.clone())))
}
fn check(rig: &mut Rig<App, Message>) -> bool {
    let App {
        state,
        rules,
        fields,
        ..
    } = &mut rig.app;
    let all = state.check(rules, fields);
    rig.frame();
    all
}

#[test]
fn check_leads_to_a_chosen_line_out_of_sight() {
    let mut g = many(40);
    g.nodes[0] = artist("");
    let mut rig = rig(g);
    assert!(!check(&mut rig));
    assert_eq!(focus(&mut rig).1, "Field");
    rig.wheel(Point::new(300.0, 300.0), -60.0);
    assert!(!check(&mut rig));
    rig.frame();
    let f = focused(&mut rig);
    let r = rows(&mut rig);
    assert!(
        r[0].starts_with("Artist is."),
        "focus {f} rows {:?}",
        &r[..3]
    );
}

#[test]
fn check_leads_far_and_add_leads_far() {
    let mut g = many(60);
    g.nodes[50] = artist("");
    let mut rig = rig(g);
    assert!(!check(&mut rig));
    assert_eq!(focus(&mut rig).1, "Field");
    rig.wheel(Point::new(300.0, 300.0), 90.0);
    click(&mut rig, "Add condition", 0);
    assert_eq!(focus(&mut rig).1, "Field");
}

#[test]
fn undo_after_an_unreadable_text() {
    let mut rig = rig(Group::all([year(1999.0), artist("Ada")]));
    let before = rig.app.rules.clone();
    click(&mut rig, "Value", 0);
    rig.press(Pressed::Character("a".into()), Modifiers::COMMAND);
    rig.write("20");
    click(&mut rig, "Value", 1);
    assert_eq!(rows(&mut rig)[0], "Year is 20. This cannot be read.");
    rig.app.rules = before;
    rig.frame();
    assert_eq!(rows(&mut rig)[0], "Year is 1999");
}

#[test]
fn a_saved_number_out_of_range() {
    let mut rig = rig(Group::all([year(1800.0)]));
    assert!(!check(&mut rig));
    assert_eq!(rows(&mut rig)[0], "Year is 1800. This cannot be read.");
}

#[test]
fn own_keeps_what_another_field_had() {
    let fields = fields();
    let rule = Rule::new("artist", "is", Value::Text("Ada".to_owned()));
    let new = fields[5].turn(&rule, "is");
    assert!(!new.is_complete(&fields), "{new:?}");
}

#[test]
fn a_value_beside_a_comparison_without_one() {
    let rule = Rule::new("artist", "missing", Value::Text("Ada".to_owned()));
    let mut rig = rig(Group::all([rule.into()]));
    assert_eq!(rows(&mut rig), ["Artist is missing"]);
}

#[test]
fn remove_in_a_line_half_in_sight() {
    let mut bad = Vec::new();
    for height in [480.0, 485.0, 490.0, 495.0, 500.0, 505.0, 510.0, 515.0] {
        let mut rig = sized(many(40), (1000.0, height));
        let all = nodes(&mut rig);
        let list = all
            .iter()
            .find(|n| n.info.role == Role::List)
            .unwrap()
            .bounds;
        let end = list.y + list.height;
        let all = labelled(&mut rig, "Remove");
        let hit = all
            .iter()
            .find(|n| n.bounds.y + 6.0 < end && n.bounds.y + n.bounds.height > end);
        let Some(hit) = hit else { continue };
        rig.click(Point::new(hit.bounds.center().x, hit.bounds.y + 4.0));
        bad.push((height, end - hit.bounds.y, rig.app.rules.nodes.len()));
    }
    assert!(
        !bad.is_empty() && bad.iter().all(|one| one.2 == 39),
        "{bad:?}"
    );
}

#[test]
fn another_state_takes_the_keyboard() {
    let mut rig = rig(Group::all([artist("Ada"), artist("Bo"), artist("Cy")]));
    let other = rig.app.state.clone();
    click(&mut rig, "Remove", 2);
    let one = std::mem::replace(&mut rig.app.state, other);
    rig.frame();
    click(&mut rig, "Value", 0);
    assert_eq!(focus(&mut rig).1, "Value");
    rig.app.state = one;
    rig.app.state.chosen = crate::list::Chosen::one(rig.app.rules.nodes[0].key());
    rig.frame();
    assert_eq!(focus(&mut rig).1, "Value");
}

#[test]
fn groups_deeper_than_allowed_can_be_sorted() {
    let inner = Group::any([Group::any([artist("Bo")]).into()]);
    let mut rig = rig(Group::all([artist("Ada"), inner.into()]));
    rig.app.deepest = 1;
    rig.app.state.chosen = crate::list::Chosen::one(rig.app.rules.nodes[1].key());
    rig.app.state.goes = (1, Some(crate::rules::state::Goal::Lines));
    rig.frame();
    assert_eq!(focus(&mut rig).0, Role::List);
    alt(&mut rig, Named::ArrowUp);
    assert!(
        matches!(rig.app.rules.nodes[0], Node::Group(_)),
        "not moved"
    );
}

#[test]
fn scrolled_out_of_sight_it_is_left() {
    let mut g = many(60);
    g.nodes[0] = artist("");
    let mut rig = rig(g);
    click(&mut rig, "Value", 0);
    rig.wheel(Point::new(300.0, 300.0), -60.0);
    let values = labelled(&mut rig, "Value");
    let mut seen = values.iter().map(|one| one.bounds.center());
    let other = seen.find(|at| (250.0..350.0).contains(&at.y));
    rig.click(other.expect("one in sight"));
    rig.wheel(Point::new(300.0, 300.0), 90.0);
    assert!(says(&mut rig, "A value is missing."), "{:?}", rig.app.state);
}
