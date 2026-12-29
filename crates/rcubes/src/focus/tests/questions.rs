//! What an `Area` does with the focus.

use super::*;

#[test]
fn a_question_holds_the_focus_and_gives_it_back() {
    let mut rig = rig(App::default());
    alt(&mut rig, "d");
    assert_eq!(focused(&mut rig), "No", "the safe answer");
    let inside = ["Yes", "More", "No", "Yes"];
    assert_eq!(walk(&mut rig, 4, Modifiers::empty()), inside);
    alt(&mut rig, "s");
    assert_eq!((rig.app.saved, focused(&mut rig)), (0, "Yes".into()));
    // In a question the letter alone is enough.
    rig.write("m");
    assert_eq!(
        (rig.app.questions.len(), focused(&mut rig)),
        (2, "No".into())
    );
    rig.named(Named::Enter);
    assert_eq!(focused(&mut rig), "More");
    rig.write("n");
    assert_eq!(rig.app.answers, ["no", "no"]);
    assert_eq!(focused(&mut rig), "Delete");
}

#[test]
fn what_the_program_focuses_stays_and_the_way_back_too() {
    let mut rig = rig(App::default());
    alt(&mut rig, "m");
    assert_eq!(focused(&mut rig), "Yes");
    rig.named(Named::Enter);
    assert_eq!(focused(&mut rig), "Format");
}

#[test]
fn a_question_that_follows_another_gives_back_what_the_first_took() {
    let mut rig = rig(App::default());
    alt(&mut rig, "n");
    rig.app.questions = vec!["One"];
    rig.frame();
    walk(&mut rig, 1, Modifiers::empty());
    assert_eq!(focused(&mut rig), "Yes");
    rig.app.questions = vec!["Two"];
    rig.frame();
    assert_eq!(focused(&mut rig), "No", "it begins anew");
    rig.app.questions.clear();
    rig.frame();
    assert_eq!(focused(&mut rig), "Name");
    // Two that close together.
    rig.app.questions = vec!["One", "Two"];
    rig.frame();
    rig.app.questions.clear();
    rig.frame();
    assert_eq!(focused(&mut rig), "Name");
}

#[test]
fn a_question_that_nobody_expected_ignores_blind_keys() {
    let mut rig = rig(App {
        unasked: true,
        ..App::default()
    });
    let open = |rig: &mut Rig<App, Message>| {
        rig.app.questions = vec!["Overwrite"];
        rig.frame();
    };
    walk(&mut rig, 1, Modifiers::empty());
    open(&mut rig);
    // Far quicker than the pause, and each key begins it again.
    for key in [Named::Enter, Named::Space, Named::ArrowDown, Named::Tab] {
        rig.named(key);
    }
    rig.write("y");
    alt(&mut rig, "y");
    assert_eq!((rig.app.answers.len(), focused(&mut rig)), (0, "No".into()));
    assert_eq!(rig.app.seen, [], "nor does the program hear of them");
    rig.named(Named::Escape);
    assert_eq!(rig.app.seen, [Named::Escape]);
    crate::clock::pass(crate::focus::guard::PAUSE);
    rig.send(Event::Window(window::Event::Focused));
    rig.named(Named::Enter);
    assert_eq!(
        rig.app.answers.len(),
        0,
        "the window got the keyboard just now"
    );
    crate::clock::pass(crate::focus::guard::PAUSE);
    rig.named(Named::Enter);
    assert_eq!(
        (rig.app.answers.as_slice(), rig.app.saved),
        (&["no"][..], 0)
    );
    open(&mut rig);
    rig.click(Point::new(390.0, 390.0));
    rig.write("y");
    walk(&mut rig, 1, Modifiers::empty());
    rig.write("y");
    assert_eq!(
        rig.app.answers,
        ["no", "yes"],
        "a click shows that somebody looks"
    );
}
