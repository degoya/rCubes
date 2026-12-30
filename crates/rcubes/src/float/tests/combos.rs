use std::hint::black_box;
use std::time::Instant;

use iced_widget::column;

use super::*;
use crate::float::Combo;
use crate::look;

pub(super) struct App {
    options: Vec<String>,
    chosen: Option<String>,
    sent: usize,
    enabled: bool,
    look: Option<look::Combo>,
    /// It says nothing when nothing is found.
    pub(super) silent: bool,
}

fn view(app: &App) -> Element<'_, String> {
    let mut combo = Combo::new("Font", &app.options, app.chosen.clone(), |font| font)
        .placeholder("Search")
        .width(200)
        .enabled(app.enabled);
    if !app.silent {
        combo = combo.empty("Nothing found");
    }
    if let Some(look) = &app.look {
        combo = combo.look(look.clone());
    }
    let page = column![
        space().height(100),
        plain("First", "First".to_owned()),
        combo,
        plain("Last", "Last".to_owned()),
    ];
    Window::new(page.spacing(10).padding(10)).into()
}

fn fonts() -> Vec<String> {
    ["Arial", "Fira Mono", "Fira Sans", "Noto Sans", "Zilla Slab"]
        .map(str::to_owned)
        .to_vec()
}

fn with(options: Vec<String>, chosen: Option<&str>) -> Rig<App, String> {
    load_icons();
    let app = App {
        options,
        chosen: chosen.map(str::to_owned),
        sent: 0,
        enabled: true,
        look: None,
        silent: false,
    };
    let update = |app: &mut App, font: String| {
        app.chosen = Some(font);
        app.sent += 1;
        Task::none()
    };
    Rig::new(app, view, update, (400.0, 500.0))
}

/// The keyboard is on it.
fn rig(chosen: Option<&str>) -> Rig<App, String> {
    let mut rig = with(fonts(), chosen);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Font");
    rig
}

fn entries(rig: &mut Rig<App, String>) -> Vec<String> {
    let entries = of_role(rig, Role::ListItem);
    entries.into_iter().map(|node| node.info.label).collect()
}

fn cursor(rig: &mut Rig<App, String>) -> Option<String> {
    let mut entries = of_role(rig, Role::ListItem);
    entries.retain(|node| node.focused);
    entries.pop().map(|node| node.info.label)
}

fn is_open(rig: &mut Rig<App, String>) -> bool {
    let told = node(rig, "Font").info.state.expanded;
    let open = !of_role(rig, Role::List).is_empty();
    assert_eq!(told, Some(open));
    open
}

#[test]
fn typing_finds_the_arrows_choose_and_enter_takes() {
    let mut rig = rig(Some("Arial"));
    assert!(!is_open(&mut rig), "Tab alone opens nothing");
    rig.write("SANS");
    assert_eq!(entries(&mut rig), ["Fira Sans", "Noto Sans"]);
    rig.named(Named::ArrowDown);
    assert_eq!(cursor(&mut rig).as_deref(), Some("Noto Sans"));
    rig.named(Named::ArrowDown);
    assert_eq!(
        cursor(&mut rig).as_deref(),
        Some("Fira Sans"),
        "round the end"
    );
    rig.named(Named::Enter);
    assert_eq!(
        (rig.app.chosen.as_deref(), rig.app.sent),
        (Some("Fira Sans"), 1)
    );
    assert!(!is_open(&mut rig));
    assert_eq!(
        node(&mut rig, "Font").info.state.value.as_deref(),
        Some("Fira Sans")
    );
    rig.write("a");
    assert_eq!(entries(&mut rig).len(), 5, "the old words are gone");
}

#[test]
fn escape_leaves_everything_as_it_was() {
    let mut rig = rig(Some("Arial"));
    rig.write("fi");
    rig.named(Named::Escape);
    assert!(!is_open(&mut rig));
    assert_eq!((focused(&mut rig).as_str(), rig.app.sent), ("Font", 0));
    assert_eq!(
        node(&mut rig, "Font").info.state.value.as_deref(),
        Some("Arial")
    );
}

#[test]
fn it_begins_on_the_chosen_one_and_tab_goes_on() {
    let mut rig = rig(Some("Noto Sans"));
    rig.named(Named::ArrowDown);
    assert_eq!(cursor(&mut rig).as_deref(), Some("Noto Sans"));
    assert_eq!(entries(&mut rig).len(), 5);
    rig.named(Named::Tab);
    assert!(!is_open(&mut rig));
    assert_eq!((focused(&mut rig).as_str(), rig.app.sent), ("Last", 0));
}

#[test]
fn when_nothing_is_found_it_says_so() {
    let mut rig = rig(None);
    rig.write("xyz");
    assert!(entries(&mut rig).is_empty());
    assert!(rig.texts().iter().any(|(text, _)| text == "Nothing found"));
    rig.named(Named::Enter);
    rig.named(Named::ArrowDown);
    rig.named(Named::PageDown);
    assert_eq!(rig.app.sent, 0);
    for _ in 0..3 {
        rig.named(Named::Backspace);
    }
    assert_eq!(entries(&mut rig).len(), 5);
}

#[test]
fn a_click_opens_it_one_in_the_field_leaves_it_open_and_the_arrow_closes_it() {
    let mut rig = with(fonts(), None);
    let bounds = node(&mut rig, "Font").bounds;
    rig.click(bounds.center());
    assert!(is_open(&mut rig));
    rig.click(bounds.center());
    assert!(is_open(&mut rig));
    let arrow = Point::new(bounds.x + bounds.width - 12.0, bounds.center_y());
    rig.click(arrow);
    assert!(!is_open(&mut rig));
    rig.click(arrow);
    assert!(is_open(&mut rig));
    let entry = node(&mut rig, "Fira Mono").bounds.center();
    rig.click(entry);
    assert_eq!(rig.app.chosen.as_deref(), Some("Fira Mono"));
    rig.click(bounds.center());
    rig.click(Point::new(390.0, 490.0));
    assert!(!is_open(&mut rig));
    assert_eq!(rig.app.sent, 1);
}

#[test]
fn a_finger_opens_it_scrolls_and_chooses() {
    let mut rig = with((0..90).map(|at| format!("Row {at}")).collect(), None);
    let field = node(&mut rig, "Font").bounds.center();
    touch(&mut rig, field);
    lift(&mut rig, field);
    assert!(is_open(&mut rig));
    let (from, to) = (Point::new(100.0, 400.0), Point::new(100.0, 250.0));
    touch(&mut rig, from);
    slide(&mut rig, to);
    lift(&mut rig, to);
    assert!(is_open(&mut rig) && rig.app.sent == 0);
    assert!(!entries(&mut rig).contains(&"Row 0".to_owned()));
    touch(&mut rig, to);
    lift(&mut rig, to);
    assert_eq!(rig.app.sent, 1);
}

#[test]
fn the_pages_go_as_far_as_there_is_room() {
    let mut rig = with((0..90).map(|at| format!("Row {at}")).collect(), None);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::F4);
    rig.named(Named::PageDown);
    let first = cursor(&mut rig).expect("one in sight");
    assert!(first != "Row 0" && first != "Row 89", "{first}");
    let told = node(&mut rig, &first).info.state.position;
    assert_eq!(told.map(|(_, all)| all), Some(90));
    for _ in 0..20 {
        rig.named(Named::PageDown);
    }
    assert_eq!(cursor(&mut rig).as_deref(), Some("Row 89"));
    rig.named(Named::PageUp);
    assert_ne!(cursor(&mut rig).as_deref(), Some("Row 89"));
}

#[test]
fn a_disabled_one_and_one_without_options_do_nothing() {
    let mut rig = with(fonts(), None);
    rig.app.enabled = false;
    let bounds = node(&mut rig, "Font").bounds;
    rig.click(bounds.center());
    assert!(!is_open(&mut rig));
    rig.app.enabled = true;
    rig.app.options.clear();
    rig.click(bounds.center());
    assert!(!is_open(&mut rig) && node(&mut rig, "Font").info.state.disabled);
}

#[test]
fn other_options_come_into_the_open_list() {
    let mut rig = rig(None);
    rig.write("fira");
    rig.app.options.push("Fira Code".to_owned());
    rig.frame();
    assert_eq!(entries(&mut rig), ["Fira Mono", "Fira Sans", "Fira Code"]);
    rig.named(Named::ArrowUp);
    rig.named(Named::Enter);
    assert_eq!(rig.app.chosen.as_deref(), Some("Fira Code"));
}

/// As the combo box of iced: open with the focus, Tab goes on in the list, a choice leaves it.
#[test]
fn an_eager_one_behaves_as_that_of_iced() {
    let mut rig = with(fonts(), Some("Arial"));
    let field = look::Field::new(iced_widget::text_input::default);
    let list = look::Menu::new(look::MenuStyle::of);
    rig.app.look = Some(look::Combo::new(field, list).eager());
    let bounds = node(&mut rig, "Font").bounds;
    rig.click(bounds.center());
    assert!(is_open(&mut rig));
    rig.named(Named::Tab);
    assert_eq!(cursor(&mut rig).as_deref(), Some("Fira Mono"));
    rig.named(Named::Enter);
    assert_eq!(rig.app.chosen.as_deref(), Some("Fira Mono"));
    assert!(!is_open(&mut rig));
    assert_eq!(focused(&mut rig), "", "the focus is gone");
}

#[test]
fn it_draws_nothing_at_rest() {
    let mut rig = rig(Some("Arial"));
    rig.write("a");
    // Only the caret blinks.
    let RedrawRequest::At(next) = wait(&mut rig, 100) else {
        panic!("a caret blinks");
    };
    assert!(next > rig.now + Duration::from_millis(100));
}

/// `cargo test --release -- --ignored`
#[test]
#[ignore = "a measurement"]
fn a_hundred_thousand() {
    let mut rig = with((0..100_000).map(|at| format!("Row {at}")).collect(), None);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    for (what, count) in [("rows", 4_u32), ("wheel", 20), ("views", 4)] {
        let began = Instant::now();
        for _ in 0..count {
            if what == "rows" {
                rig.write("9");
            } else if what == "views" {
                rig.frame();
            } else {
                rig.wheel(Point::new(100.0, 300.0), -1.0);
            }
        }
        println!("{what}: {:?}", black_box(began.elapsed() / count));
    }
}

/// Laid out once more it must not look disabled until the next frame.
#[test]
fn it_never_looks_disabled() {
    use std::cell::RefCell;
    thread_local!(static SEEN: RefCell<Vec<bool>> = const { RefCell::new(Vec::new()) });
    let mut rig = with(fonts(), None);
    let field = look::Field::new(|theme, status| {
        let disabled = status == iced_widget::text_input::Status::Disabled;
        SEEN.with_borrow_mut(|seen| seen.push(disabled));
        iced_widget::text_input::default(theme, status)
    });
    let list = look::Menu::new(look::MenuStyle::of);
    rig.app.look = Some(look::Combo::new(field, list));
    let _ = rig.picture(&Theme::Light, 1.0);
    let _ = rig.picture(&Theme::Light, 1.0);
    let seen = SEEN.take();
    assert!(!seen.is_empty() && !seen.contains(&true), "{seen:?}");
}

/// A bar that can be dragged, as that of a `scrollable`.
#[test]
fn the_bar_can_be_dragged_and_keeps_the_choice() {
    let mut rig = with((0..90).map(|at| format!("Row {at}")).collect(), None);
    let field = look::Field::new(iced_widget::text_input::default);
    let list = look::Menu::new(look::MenuStyle::of);
    let look = look::Combo::new(field, list).height(200.0);
    rig.app.look = Some(look.scrollable(iced_widget::scrollable::default));
    let bounds = node(&mut rig, "Font").bounds;
    rig.click(bounds.center());
    rig.named(Named::ArrowDown);
    let list = of_role(&mut rig, Role::List)[0].bounds;
    assert_eq!(list.height, 200.0);
    let bar = |y| Point::new(list.x + list.width - 5.0, list.y + y);
    rig.hold(bar(3.0), mouse::Button::Left);
    rig.point(bar(400.0));
    assert!(entries(&mut rig).contains(&"Row 89".to_owned()));
    rig.point(Point::new(5.0, list.y - 300.0));
    assert!(entries(&mut rig).contains(&"Row 0".to_owned()));
    assert_eq!(cursor(&mut rig).as_deref(), Some("Row 1"));
    rig.send(Event::Mouse(mouse::Event::ButtonReleased(
        mouse::Button::Left,
    )));
    assert!(is_open(&mut rig) && rig.app.sent == 0);
    // A press beside the thumb brings it there.
    rig.click(bar(190.0));
    assert!(entries(&mut rig).contains(&"Row 85".to_owned()));
    assert_eq!(rig.app.sent, 0);
}

#[test]
fn the_choice_stays_on_its_option_when_others_come() {
    let mut rig = rig(None);
    rig.write("fira");
    rig.app.options.insert(0, "Fira Code".to_owned());
    rig.frame();
    rig.named(Named::Enter);
    assert_eq!(rig.app.chosen.as_deref(), Some("Fira Mono"));
    rig.write("late");
    assert!(entries(&mut rig).is_empty());
    rig.app.options.push("Later".to_owned());
    rig.frame();
    rig.named(Named::Enter);
    assert_eq!(rig.app.chosen.as_deref(), Some("Later"));
}

#[test]
fn a_held_bar_rests_and_belongs_to_one_finger() {
    let mut rig = with((0..90).map(|at| format!("Row {at}")).collect(), None);
    let field = look::Field::new(iced_widget::text_input::default);
    let list = look::Menu::new(look::MenuStyle::of);
    let look = look::Combo::new(field, list).height(200.0);
    rig.app.look = Some(look.scrollable(iced_widget::scrollable::default));
    let bounds = node(&mut rig, "Font").bounds;
    rig.click(bounds.center());
    let list = of_role(&mut rig, Role::List)[0].bounds;
    let bar = Point::new(list.x + list.width - 5.0, list.y + 3.0);
    touch(&mut rig, bar);
    slide(&mut rig, bar + iced_core::Vector::new(0.0, 60.0));
    let before = entries(&mut rig);
    assert!(!before.contains(&"Row 0".to_owned()));
    let _ = rig.frame();
    assert!(
        rig.frame() != RedrawRequest::NextFrame,
        "it rests while it is held"
    );
    let id = touch::Finger(2);
    let position = Point::new(list.x + 20.0, list.y + 150.0);
    for event in [
        touch::Event::FingerPressed { id, position },
        touch::Event::FingerMoved { id, position },
        touch::Event::FingerLifted { id, position },
    ] {
        rig.send(Event::Touch(event));
    }
    assert_eq!(entries(&mut rig), before);
    assert_eq!(rig.app.sent, 0);
    slide(&mut rig, bar);
    assert!(entries(&mut rig).contains(&"Row 0".to_owned()));
}

fn pressed(key: Named, repeat: bool) -> Event {
    Event::Keyboard(iced_core::keyboard::Event::KeyPressed {
        key: Key::Named(key),
        modified_key: Key::Named(key),
        physical_key: iced_core::keyboard::key::Physical::Unidentified(
            iced_core::keyboard::key::NativeCode::Unidentified,
        ),
        location: iced_core::keyboard::Location::Standard,
        modifiers: Modifiers::empty(),
        text: None,
        repeat,
    })
}

#[test]
fn enter_that_is_held_only_opens_it() {
    let mut rig = rig(None);
    rig.send(pressed(Named::Enter, false));
    assert!(is_open(&mut rig));
    rig.send(pressed(Named::Enter, true));
    assert!(is_open(&mut rig) && rig.app.sent == 0);
}

#[test]
fn without_words_for_nothing_the_keys_stay_with_it() {
    fn silent(app: &App) -> Element<'_, String> {
        let combo = Combo::new("Font", &app.options, app.chosen.clone(), |font| font);
        Window::new(column![combo]).into()
    }
    let app = App {
        options: fonts(),
        chosen: None,
        sent: 0,
        enabled: true,
        look: None,
        silent: false,
    };
    let mut rig = Rig::new(
        app,
        silent,
        |app, font| {
            app.chosen = Some(font);
            Task::none()
        },
        (300.0, 300.0),
    );
    // A shortcut of the program.
    rig = rig.unused(|event| (*event == pressed(Named::Enter, false)).then(|| "heard".to_owned()));
    rig.named(Named::Tab);
    rig.write("xyz");
    assert!(of_role(&mut rig, Role::List).is_empty());
    rig.send(pressed(Named::Enter, false));
    assert_eq!(rig.app.chosen, None);
    rig.named(Named::Escape);
    assert_eq!(focused(&mut rig), "Font");
    assert_eq!(node(&mut rig, "Font").info.state.expanded, Some(false));
}

pub(super) fn opened() -> Rig<App, String> {
    let mut rig = rig(Some("Arial"));
    rig.named(Named::F4);
    assert!(is_open(&mut rig));
    rig
}

/// All keys of a fast hand come with one frame, when the list still belongs to the first letter.
#[test]
fn enter_right_behind_a_letter_takes_no_value_of_an_older_text() {
    let mut rig = rig(None);
    rig.write("a");
    assert_eq!(cursor(&mut rig).as_deref(), Some("Arial"));
    let letter = |letter: &str| {
        let Event::Keyboard(iced_core::keyboard::Event::KeyPressed {
            physical_key,
            location,
            modifiers,
            repeat,
            ..
        }) = pressed(Named::Enter, false)
        else {
            unreachable!("a key goes down");
        };
        Event::Keyboard(iced_core::keyboard::Event::KeyPressed {
            key: Key::Character(letter.into()),
            modified_key: Key::Character(letter.into()),
            text: Some(letter.into()),
            physical_key,
            location,
            modifiers,
            repeat,
        })
    };
    // "an" is only in the two that end with "Sans".
    rig.together(&[letter("n"), pressed(Named::Enter, false)]);
    assert_eq!(rig.app.chosen, None);
    // The list has caught up, and the next one takes what is seen.
    rig.named(Named::Enter);
    assert_eq!(rig.app.chosen.as_deref(), Some("Fira Sans"));
}

/// As in the combo box of iced, which a program had before.
#[test]
fn one_that_keeps_goes_on_where_it_was_left() {
    let field = look::Field::new(iced_widget::text_input::default);
    let list = look::Menu::new(look::MenuStyle::of);
    let look = look::Combo::new(field, list).eager();
    let open = |look| {
        let mut rig = with(fonts(), Some("Zilla Slab"));
        rig.app.look = Some(look);
        rig.frame();
        let at = node(&mut rig, "Font").bounds.center();
        rig.click(at);
        (rig, at)
    };
    for leave in [Named::Escape, Named::F35] {
        let (mut rig, at) = open(look.clone().keeps());
        assert_eq!(cursor(&mut rig).as_deref(), Some("Arial"));
        rig.write("n");
        rig.named(Named::ArrowDown);
        rig.named(Named::ArrowDown);
        assert_eq!(cursor(&mut rig).as_deref(), Some("Noto Sans"));
        if leave == Named::Escape {
            rig.named(leave);
        } else {
            rig.click(Point::new(390.0, 490.0));
        }
        assert!(!is_open(&mut rig) && rig.app.sent == 0);
        rig.click(at);
        assert_eq!(entries(&mut rig).len(), 3, "still those with an n");
        rig.named(Named::Enter);
        assert_eq!(rig.app.chosen.as_deref(), Some("Noto Sans"));
        // The choice emptied the field.
        rig.click(at);
        assert_eq!(entries(&mut rig).len(), 5);
    }
    // Without it the list begins anew.
    let (mut rig, at) = open(look);
    rig.write("fira");
    rig.named(Named::Escape);
    rig.click(at);
    assert_eq!(entries(&mut rig).len(), 5);
}

#[test]
fn blanks_and_signs_count_only_without_loose() {
    let mut rig = rig(None);
    let field = look::Field::new(iced_widget::text_input::default);
    let look = look::Combo::new(field, look::Menu::new(look::MenuStyle::of));
    rig.app.look = Some(look.clone());
    rig.write("firasans");
    assert_eq!(entries(&mut rig), [""; 0]);
    rig.named(Named::Escape);
    rig.app.look = Some(look.loose());
    rig.frame();
    rig.write("firasans");
    assert_eq!(entries(&mut rig), ["Fira Sans"]);
}
