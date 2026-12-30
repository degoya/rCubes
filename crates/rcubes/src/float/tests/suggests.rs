//! What is offered while somebody types. Nothing is ever taken by accident.

use iced_widget::column;

use super::*;
use crate::chips::{self, Chip, Chips};
use crate::float::{Suggest, Suggestions};
use crate::input::field;

#[derive(Debug, Clone)]
enum Message {
    Typed(String),
    Done,
    Chose(String),
    Forgot(String),
    Chip(chips::Event),
    Other,
}

struct App {
    all: Vec<String>,
    text: String,
    /// The answer of a server: the text it belongs to, what it found, and whether it is the only one.
    answer: Option<(String, Vec<String>, bool)>,
    /// The field has chips.
    chips: Option<Vec<String>>,
    /// What Enter made of the text.
    done: Vec<String>,
    chose: Vec<String>,
    sent: usize,
}

fn view(app: &App) -> Element<'_, Message> {
    let suggestions = match &app.answer {
        Some((typed, found, sole)) => {
            let more = (found.len() > 2).then_some("More on the server");
            Suggestions::to(typed, found).sole(*sole).more(more)
        }
        None => Suggestions::of(&app.all),
    };
    let suggest = if let Some(chips) = &app.chips {
        let chips: Vec<_> = chips.iter().map(Chip::new).collect();
        Suggest::chips(
            Chips::new("Font", chips, &app.text, Message::Chip).cross("Remove"),
            suggestions,
        )
    } else {
        let field = field("Font", &app.text)
            .on_input(Message::Typed)
            .on_submit(Message::Done)
            .help("Any name will do");
        let suggest = Suggest::new(field, suggestions).on_remove(Message::Forgot);
        if app.answer.is_some() {
            suggest.on_choose(Message::Chose)
        } else {
            suggest
        }
    };
    let page = column![
        plain("First", Message::Other),
        suggest,
        plain("Last", Message::Other),
    ];
    Window::new(page.spacing(10).padding(10)).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    app.sent += 1;
    match message {
        Message::Typed(text) => app.text = text,
        Message::Done => app.done.push(std::mem::take(&mut app.text)),
        Message::Chose(text) => {
            app.chose.push(text);
            app.text.clear();
        }
        Message::Forgot(text) => {
            app.all.retain(|one| *one != text);
            if let Some((_, found, _)) = &mut app.answer {
                found.retain(|one| *one != text);
            }
        }
        Message::Chip(event) => event.apply(app.chips.as_mut().expect("chips"), &mut app.text),
        Message::Other => {}
    }
    Task::none()
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn with(app: App) -> Rig<App, Message> {
    load_icons();
    let mut rig = Rig::new(app, view, update, (400.0, 400.0));
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert_eq!(keys(&mut rig), "Font");
    rig
}

fn app() -> App {
    App {
        all: names(&["Arial", "Fira Mono", "Fira Sans", "Noto Sans"]),
        text: String::new(),
        answer: None,
        chips: None,
        done: Vec::new(),
        chose: Vec::new(),
        sent: 0,
    }
}

fn rig() -> Rig<App, Message> {
    with(app())
}

/// The program looks somewhere else, so there is no answer yet.
fn asking() -> Rig<App, Message> {
    let mut app = app();
    app.answer = Some(("none".into(), Vec::new(), false));
    with(app)
}

fn answer(rig: &mut Rig<App, Message>, typed: &str, found: &[&str], sole: bool) {
    rig.app.answer = Some((typed.to_owned(), names(found), sole));
    rig.frame();
}

/// What has the keyboard. It is never at two places.
fn keys(rig: &mut Rig<App, Message>) -> String {
    let mut nodes = nodes(rig);
    nodes.retain(|node| node.focused);
    assert!(nodes.len() <= 1, "at one place only: {nodes:?}");
    nodes.pop().map(|node| node.info.label).unwrap_or_default()
}

fn rows(rig: &mut Rig<App, Message>) -> Vec<String> {
    let rows = of_role(rig, Role::ListItem);
    let told = node(rig, "Font").info.state.expanded;
    // The heading of the list is no row, and the chips are none of it.
    let rows: Vec<_> = rows.into_iter().map(|node| node.info.label).collect();
    if rig.app.chips.is_none() {
        assert_eq!(told, Some(!rows.is_empty()));
    }
    rows
}

#[test]
fn a_text_of_ones_own_counts_and_nothing_is_put_in_its_place() {
    let mut rig = rig();
    assert!(rows(&mut rig).is_empty());
    rig.write("fira");
    assert_eq!(rows(&mut rig), ["Fira Mono", "Fira Sans"]);
    assert_eq!(
        (keys(&mut rig), rig.app.text.clone()),
        ("Font".into(), "fira".into())
    );
    rig.named(Named::Enter);
    assert_eq!(
        (rig.app.done.join("+"), rows(&mut rig).len()),
        ("fira".into(), 0)
    );
    // Also where only one fits: it may be the beginning of something else.
    rig.write("Ari");
    assert_eq!(rows(&mut rig), ["Arial"]);
    rig.named(Named::Enter);
    assert_eq!(rig.app.done, ["fira", "Ari"]);
}

#[test]
fn the_arrows_choose_and_enter_takes_that_one() {
    let mut rig = rig();
    rig.write("sans");
    for (key, to) in [
        (Named::ArrowDown, "Fira Sans"),
        (Named::ArrowDown, "Noto Sans"),
        (Named::ArrowDown, "Fira Sans"),
        (Named::ArrowUp, "Noto Sans"),
    ] {
        rig.named(key);
        assert_eq!(keys(&mut rig), to);
        assert_eq!(rig.app.text, "sans", "until it is taken");
    }
    rig.named(Named::Enter);
    assert_eq!(
        (rig.app.text.as_str(), rig.app.done.len()),
        ("Noto Sans", 0)
    );
    assert_eq!(keys(&mut rig), "Font");
    assert!(
        rows(&mut rig).is_empty(),
        "it does not come again by itself"
    );
    rig.write("!");
    assert_eq!(rig.app.text, "Noto Sans!", "the caret is behind it");
    // Typing leads the keyboard back into the text.
    rig.app.text = "f".into();
    rig.frame();
    rig.write("i");
    rig.named(Named::ArrowDown);
    rig.write("r");
    assert_eq!(keys(&mut rig), "Font");
    rig.named(Named::Enter);
    assert_eq!(rig.app.done, ["fir"]);
}

#[test]
fn escape_tab_and_a_click_elsewhere_close_and_take_nothing() {
    let mut rig = rig();
    rig.write("fi");
    rig.named(Named::ArrowDown);
    rig.named(Named::Escape);
    assert!(rows(&mut rig).is_empty());
    assert_eq!(
        (keys(&mut rig), rig.app.text.clone()),
        ("Font".into(), "fi".into())
    );
    rig.write("r");
    assert_eq!(rows(&mut rig).len(), 2, "typing opens it again");
    rig.named(Named::ArrowDown);
    rig.named(Named::Tab);
    assert!(rows(&mut rig).is_empty());
    assert_eq!(
        (keys(&mut rig), rig.app.text.clone()),
        ("Last".into(), "fir".into())
    );
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    rig.write("a");
    rig.click(Point::new(390.0, 390.0));
    assert!(rows(&mut rig).is_empty());
    assert_eq!((rig.app.text.as_str(), rig.app.done.len()), ("fira", 0));
}

#[test]
fn the_arrows_and_f4_open_all_there_are() {
    for key in [Named::ArrowDown, Named::ArrowUp, Named::F4] {
        let mut rig = rig();
        rig.named(key);
        assert_eq!(rows(&mut rig).len(), 4, "{key:?}");
        assert_eq!(keys(&mut rig), "Font", "none is chosen by that");
        rig.named(Named::Enter);
        assert_eq!(rig.app.done, [""], "the text itself counts");
    }
    // On the one that is there already.
    let mut app = app();
    app.text = "Fira Sans".into();
    let mut rig = with(app);
    rig.named(Named::ArrowDown);
    assert_eq!(
        (rows(&mut rig).len(), keys(&mut rig).as_str()),
        (4, "Fira Sans")
    );
}

#[test]
fn the_pointer_takes_a_row_and_the_keyboard_stays() {
    let mut rig = rig();
    rig.write("sans");
    let row = node(&mut rig, "Noto Sans").bounds;
    assert!(row.height >= 24.0);
    // Where the pointer only rests, Enter takes nothing.
    rig.point(row.center());
    assert_eq!(keys(&mut rig), "Font");
    rig.named(Named::Enter);
    assert_eq!(
        (rig.app.done.join("+"), rig.app.text.as_str()),
        ("sans".into(), "")
    );
    rig.write("sans");
    let row = node(&mut rig, "Noto Sans").bounds;
    rig.click(row.center());
    assert_eq!(
        (rig.app.text.clone(), keys(&mut rig)),
        ("Noto Sans".into(), "Font".into())
    );
    // The arrow opens all and closes them.
    let place = node(&mut rig, "Font").bounds;
    let arrow = Point::new(place.x + place.width - 12.0, place.center_y());
    rig.click(arrow);
    assert_eq!(rows(&mut rig).len(), 4);
    rig.click(arrow);
    assert!(rows(&mut rig).is_empty());
}

#[test]
fn a_finger_takes_a_row() {
    let mut rig = rig();
    rig.write("sans");
    let row = node(&mut rig, "Noto Sans").bounds.center();
    touch(&mut rig, row);
    lift(&mut rig, row);
    assert_eq!(
        (rig.app.text.clone(), keys(&mut rig)),
        ("Noto Sans".into(), "Font".into())
    );
}

#[test]
fn an_answer_to_an_older_text_offers_nobody() {
    let mut rig = asking();
    rig.write("ad");
    answer(&mut rig, "a", &["Ada", "Alma"], true);
    assert!(rows(&mut rig).is_empty());
    rig.named(Named::Enter);
    assert_eq!(
        (rig.app.done.join("+"), rig.app.chose.len()),
        ("ad".into(), 0)
    );
}

#[test]
fn a_late_answer_opens_and_leaves_the_text_alone() {
    let mut rig = asking();
    rig.write("ad");
    assert!(rows(&mut rig).is_empty());
    answer(&mut rig, "ad", &["Ada", "Adam"], false);
    assert_eq!(rows(&mut rig), ["Ada", "Adam"]);
    assert_eq!(
        (keys(&mut rig), rig.app.text.clone()),
        ("Font".into(), "ad".into())
    );
    // It comes to somebody who has gone on or has closed the list.
    rig.named(Named::Escape);
    answer(&mut rig, "ad", &["Ada", "Adam", "Adele"], false);
    assert!(rows(&mut rig).is_empty());
    rig.write("a");
    rig.named(Named::Tab);
    answer(&mut rig, "ada", &["Ada", "Adalie"], false);
    assert!(rows(&mut rig).is_empty());
}

/// Typed on before the next answer is there: the rows of the older text stay in sight, but no key takes
/// one of them.
#[test]
fn a_row_of_an_older_text_is_not_taken() {
    for walks in [false, true] {
        let mut rig = asking();
        rig.write("ad");
        answer(&mut rig, "ad", &["Ada"], true);
        assert_eq!(keys(&mut rig), "Ada", "the only one is what is meant");
        if walks {
            rig.named(Named::ArrowDown);
        }
        rig.write("e");
        assert_eq!((rows(&mut rig).len(), keys(&mut rig).as_str()), (1, "Font"));
        if walks {
            rig.named(Named::ArrowDown);
        }
        rig.named(Named::Enter);
        assert_eq!(
            (rig.app.done.join("+"), rig.app.chose.len()),
            ("ade".into(), 0)
        );
    }
}

/// All keys of a fast hand come with one frame, when the list still belongs to the first letter.
#[test]
fn enter_right_behind_a_letter_means_the_text() {
    let mut rig = asking();
    rig.write("ad");
    answer(&mut rig, "ad", &["Ada"], true);
    let down = |key: Key, text: Option<&str>| {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: Physical::Unidentified(NativeCode::Unidentified),
            location: Location::Standard,
            modifiers: Modifiers::empty(),
            text: text.map(Into::into),
            repeat: false,
        })
    };
    rig.together(&[
        down(Key::Character("e".into()), Some("e")),
        down(Key::Named(Named::ArrowDown), None),
        down(Key::Named(Named::Enter), None),
    ]);
    assert_eq!(
        (rig.app.done.join("+"), rig.app.chose.len()),
        ("ade".into(), 0)
    );
}

#[test]
fn the_only_one_is_taken_with_enter_and_a_name_that_is_there_twice_is_not() {
    let mut rig = asking();
    rig.write("ad");
    answer(&mut rig, "ad", &["Ada"], true);
    rig.named(Named::Enter);
    assert_eq!(rig.app.chose, ["Ada"]);
    // Two of this name: the program does not say that the first one is meant.
    rig.write("ad");
    answer(&mut rig, "ad", &["Ada", "Ada"], false);
    rig.named(Named::Enter);
    assert_eq!(
        (rig.app.chose.len(), rig.app.done.join("+")),
        (1, "ad".into())
    );
    // What is typed is all of it.
    rig.write("Ada");
    answer(&mut rig, "Ada", &["Ada", "Adalie"], true);
    assert_eq!(keys(&mut rig), "Font");
    rig.named(Named::Enter);
    assert_eq!(rig.app.done, ["ad", "Ada"]);
}

#[test]
fn delete_forgets_only_what_the_arrows_went_to() {
    let mut rig = asking();
    rig.write("ad");
    answer(&mut rig, "ad", &["Ada", "Adam"], true);
    rig.named(Named::Delete);
    assert_eq!(rows(&mut rig).len(), 2, "it was only offered");
    rig.named(Named::ArrowDown);
    assert_eq!(keys(&mut rig), "Adam");
    rig.named(Named::Delete);
    assert_eq!(rows(&mut rig), ["Ada"]);
    assert_eq!(rig.app.text, "ad");
}

#[test]
fn there_is_a_line_for_what_does_not_show() {
    let mut rig = asking();
    rig.write("a");
    answer(&mut rig, "a", &["Ada", "Adam", "Alma"], false);
    assert_eq!(rows(&mut rig).len(), 3);
    let texts = rig.texts();
    assert!(texts.iter().any(|(text, _)| text == "More on the server"));
    // The arrows pass it over.
    rig.named(Named::ArrowUp);
    assert_eq!(keys(&mut rig), "Alma");
}

#[test]
fn a_suggestion_becomes_a_chip() {
    let mut app = app();
    app.chips = Some(names(&["Zilla"]));
    let mut rig = with(app);
    rig.write("noto");
    // The list is as wide as the field and stands below it.
    let list = of_role(&mut rig, Role::List).pop().expect("a list").bounds;
    assert!(list.width > 370.0, "{list:?}");
    rig.named(Named::ArrowDown);
    assert_eq!(keys(&mut rig), "Noto Sans");
    rig.named(Named::Enter);
    assert_eq!(rig.app.chips, Some(names(&["Zilla", "Noto Sans"])));
    assert_eq!(
        (rig.app.text.clone(), keys(&mut rig)),
        ("".into(), "Font".into())
    );
    // A text of one's own is one, too.
    rig.write("fira");
    rig.named(Named::Enter);
    assert_eq!(rig.app.chips.as_ref().map(Vec::len), Some(3));
    // On the chips there is nothing to suggest.
    rig.write("a");
    rig.named(Named::Home);
    rig.named(Named::ArrowLeft);
    assert_eq!(keys(&mut rig), "fira");
    let lists = of_role(&mut rig, Role::List);
    assert_eq!(lists.len(), 1, "only that of the chips");
}

#[test]
fn a_disabled_field_offers_nothing() {
    let view = |(): &()| -> Element<'_, String> {
        let all: Vec<String> = vec!["One".into()];
        let field = field("Font", "");
        Window::new(Suggest::new(field, Suggestions::of(all))).into()
    };
    let mut rig = Rig::new((), view, |(), _| Task::none(), (300.0, 200.0));
    rig.click(Point::new(290.0, 40.0));
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    assert!(of_role(&mut rig, Role::ListItem).is_empty());
}

#[test]
#[ignore = "a measurement"]
fn a_hundred_thousand_suggestions_are_found_at_once() {
    let mut app = app();
    app.all = (0..100_000)
        .map(|at| format!("Entry number {at} of many"))
        .collect();
    let mut rig = with(app);
    for text in ["9", "99", "many"] {
        let time = std::time::Instant::now();
        rig.write(&text[text.len() - 1..]);
        println!("a letter, five events: {:?}", time.elapsed());
    }
    rig.app.text.clear();
    rig.frame();
    let time = std::time::Instant::now();
    rig.named(Named::ArrowDown);
    println!("all opened: {:?}", time.elapsed());
}
