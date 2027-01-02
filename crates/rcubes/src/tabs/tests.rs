use iced_core::keyboard::{self, Location, key};
use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::window::RedrawRequest;
use iced_core::{Event, Length, Point, Theme, Vector, touch, window};
use iced_runtime::Task;
use iced_widget::{column, container};
use rcubes_test::{Element, Rig};

use super::{Tab, Tabs, turn};
use crate::access::{self, Node, Role};
use crate::focus::{Stop, Window};
use crate::icon::Icon;
use crate::look::{self, Focus, TabStyle, TabsStyle};
use crate::text::Cut;

struct App {
    tabs: Vec<&'static str>,
    chosen: &'static str,
    width: f32,
    more: bool,
    own_list: bool,
    moves: bool,
    cross: bool,
    look: Option<look::Tabs>,
    log: Vec<String>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            tabs: vec!["Alpha", "Beta", "Gamma", "Delta"],
            chosen: "Beta",
            width: 600.0,
            more: false,
            own_list: false,
            moves: true,
            cross: true,
            look: None,
            log: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code, reason = "the log shows them")]
enum Message {
    Select(&'static str),
    Close(&'static str),
    Move(&'static str, usize),
    Menu(&'static str),
    More,
    Other,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    app.log.push(format!("{message:?}").replace('"', ""));
    match message {
        Message::Select(tab) => app.chosen = tab,
        Message::Close(tab) => {
            let at = app.tabs.iter().position(|one| *one == tab).expect("a tab");
            app.tabs.remove(at);
            if app.chosen == tab {
                app.chosen = app.tabs.get(at).or(app.tabs.last()).copied().unwrap_or("");
            }
        }
        Message::Move(tab, to) => {
            app.tabs.retain(|one| *one != tab);
            app.tabs.insert(to, tab);
        }
        Message::Menu(_) | Message::More | Message::Other => {}
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let tabs = app.tabs.iter().map(|title| match *title {
        "Fixed" => Tab::new(*title, *title).icon(Icon::Lock).fixed(),
        "Hinted" => Tab::new(*title, *title).hint("Says more"),
        title if title.len() > 30 => Tab::new(title, title).whole("/the/whole/path"),
        title => Tab::new(title, title),
    });
    let mut tabs =
        Tabs::new("Pages", tabs.collect(), app.chosen, Message::Select).on_menu(Message::Menu);
    tabs = if app.cross {
        tabs.on_close("Close", Message::Close)
    } else {
        tabs.on_close_without_cross(Message::Close)
    };
    if app.moves {
        tabs = tabs.on_move(Message::Move);
    }
    if app.own_list {
        tabs = tabs.on_more("All tabs", Message::More);
    } else if app.more {
        tabs = tabs.more("All tabs");
    }
    if let Some(look) = &app.look {
        tabs = tabs.look(look.clone());
    }
    // no-keyboard: the stop goes round it
    let below = iced_widget::button("Below").on_press(Message::Other);
    let below = Stop::button(below, "Below", Some(Message::Other));
    let all = column![container(tabs).width(app.width), below].spacing(100);
    Window::new(container(all).padding(20).width(Length::Fill)).into()
}

type Tested = Rig<App, Message>;

fn rig(app: App) -> Tested {
    rcubes_test::load_font(crate::icon::FONT);
    Rig::new(app, view, update, (800.0, 400.0))
}

fn nodes(rig: &mut Tested, role: Role) -> Vec<Node> {
    let mut nodes = rig.result(access::tree()).unwrap_or_default();
    nodes.retain(|node| node.info.role == role);
    nodes
}

/// The titles that show, the chosen one in brackets.
fn shown(rig: &mut Tested) -> String {
    let tabs = nodes(rig, Role::Tab);
    let titles = tabs.iter().map(|node| {
        let title = &node.info.label;
        if node.info.state.checked == Some(true) {
            format!("[{title}]")
        } else {
            title.clone()
        }
    });
    titles.collect::<Vec<_>>().join(" ")
}

fn tab(rig: &mut Tested, title: &str) -> Node {
    let tabs = nodes(rig, Role::Tab);
    let found = tabs.iter().find(|node| node.info.label == title);
    found
        .unwrap_or_else(|| panic!("no {title}: {tabs:?}"))
        .clone()
}

/// On the title of a tab.
fn on(rig: &mut Tested, title: &str) -> Point {
    let place = tab(rig, title).bounds;
    Point::new(place.x + 14.0, place.y + 12.0)
}

fn cross(rig: &mut Tested, title: &str) -> Point {
    let place = tab(rig, title).bounds;
    Point::new(place.x + place.width - 14.0, place.y + 13.0)
}

fn log(rig: &mut Tested) -> Vec<String> {
    std::mem::take(&mut rig.app.log)
}

#[test]
fn a_click_chooses_a_tab_when_the_button_comes_up() {
    let mut rig = rig(App::default());
    assert_eq!(shown(&mut rig), "Alpha [Beta] Gamma Delta");
    let at = on(&mut rig, "Gamma");
    rig.hold(at, Button::Left);
    assert!(log(&mut rig).is_empty());
    rig.let_go(Button::Left);
    assert_eq!(log(&mut rig), ["Select(Gamma)"]);
    // Let go elsewhere it is no click.
    let at = on(&mut rig, "Alpha");
    rig.hold(at, Button::Left);
    rig.point(at + Vector::new(0.0, 100.0));
    rig.let_go(Button::Left);
    assert!(log(&mut rig).is_empty());
}

#[test]
fn a_look_may_choose_when_the_button_goes_down() {
    let app = App {
        moves: false,
        look: Some(look::Tabs::usual(crate::theme::Density::Normal).on_press()),
        ..App::default()
    };
    let mut rig = rig(app);
    let at = on(&mut rig, "Gamma");
    rig.hold(at, Button::Left);
    assert_eq!(log(&mut rig), ["Select(Gamma)"]);
    rig.let_go(Button::Left);
    assert!(log(&mut rig).is_empty());
}

#[test]
fn a_tab_is_closed_with_its_cross_the_middle_button_and_delete() {
    let app = App {
        tabs: vec!["Fixed", "One", "Two", "Three", "Four"],
        chosen: "Two",
        ..App::default()
    };
    let mut rig = rig(app);
    let at = cross(&mut rig, "One");
    rig.click(at);
    assert_eq!(log(&mut rig), ["Close(One)"]);
    let at = on(&mut rig, "Three");
    rig.hold(at, Button::Middle);
    rig.let_go(Button::Middle);
    assert_eq!(log(&mut rig), ["Close(Three)"]);
    // Tab goes on from where the click was, so it takes one more.
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::Delete);
    assert_eq!(log(&mut rig), ["Close(Two)"]);
    assert_eq!(shown(&mut rig), "Fixed [Four]");
    assert!(tab(&mut rig, "Four").focused, "the keyboard stays there");
    // One that stays has no cross, and nothing else closes it.
    let at = cross(&mut rig, "Fixed");
    rig.hold(at, Button::Middle);
    rig.let_go(Button::Middle);
    assert!(log(&mut rig).is_empty());
    rig.click(at);
    assert_eq!(log(&mut rig), ["Select(Fixed)"]);
    rig.named(Named::Tab);
    rig.named(Named::Delete);
    assert!(log(&mut rig).is_empty());
}

#[test]
fn a_press_on_the_cross_that_goes_away_closes_nothing() {
    let mut rig = rig(App::default());
    let (from, to) = (cross(&mut rig, "Alpha"), on(&mut rig, "Gamma"));
    rig.hold(from, Button::Left);
    rig.point(to);
    rig.let_go(Button::Left);
    assert!(log(&mut rig).is_empty());
}

#[test]
fn the_arrows_choose_and_do_not_go_round() {
    let mut rig = rig(App::default());
    rig.named(Named::ArrowRight);
    assert!(log(&mut rig).is_empty(), "no focus");
    rig.named(Named::Tab);
    assert!(tab(&mut rig, "Beta").focused);
    for (key, chosen) in [
        (Named::ArrowRight, "Gamma"),
        (Named::ArrowDown, "Delta"),
        (Named::ArrowRight, "Delta"),
        (Named::ArrowLeft, "Gamma"),
        (Named::Home, "Alpha"),
        (Named::ArrowUp, "Alpha"),
        (Named::End, "Delta"),
    ] {
        rig.named(key);
        assert_eq!(rig.app.chosen, chosen, "{key:?}");
    }
    assert_eq!(log(&mut rig).len(), 5, "what is chosen is not told again");
    assert_eq!(tab(&mut rig, "Delta").info.state.position, Some((4, 4)));
    rig.named(Named::Tab);
    assert!(nodes(&mut rig, Role::Tab).iter().all(|node| !node.focused));
}

#[test]
fn a_dragged_tab_goes_where_the_mark_stands() {
    let mut rig = rig(App::default());
    let (from, to) = (on(&mut rig, "Alpha"), tab(&mut rig, "Gamma").bounds);
    rig.hold(from, Button::Left);
    rig.point(from + Vector::new(3.0, 3.0));
    let still = rig.picture(&Theme::Light, 1.0).1;
    // The left half of a tab is before it, the right half behind it.
    rig.point(Point::new(to.center_x() - 2.0, to.center_y()));
    assert_ne!(rig.picture(&Theme::Light, 1.0).1, still);
    rig.let_go(Button::Left);
    assert_eq!(log(&mut rig), ["Move(Alpha, 1)"]);
    assert_eq!(shown(&mut rig), "[Beta] Alpha Gamma Delta");
    let from = on(&mut rig, "Alpha");
    let to = tab(&mut rig, "Delta").bounds;
    rig.hold(from, Button::Left);
    rig.point(Point::new(to.center_x() + 2.0, to.center_y()));
    rig.let_go(Button::Left);
    assert_eq!(log(&mut rig), ["Move(Alpha, 3)"]);
}

#[test]
fn a_click_that_wobbles_stays_a_click() {
    let mut rig = rig(App::default());
    let from = on(&mut rig, "Alpha");
    rig.hold(from, Button::Left);
    rig.point(from + Vector::new(3.0, 2.0));
    rig.let_go(Button::Left);
    assert_eq!(log(&mut rig), ["Select(Alpha)"]);
}

#[test]
fn escape_or_letting_go_beside_the_row_moves_nothing() {
    let mut rig = rig(App::default());
    let (from, to) = (on(&mut rig, "Alpha"), on(&mut rig, "Delta"));
    rig.hold(from, Button::Left);
    rig.point(to);
    rig.named(Named::Escape);
    rig.let_go(Button::Left);
    rig.hold(from, Button::Left);
    rig.point(to + Vector::new(0.0, 100.0));
    rig.let_go(Button::Left);
    // Beside itself it stays where it is.
    rig.hold(from, Button::Left);
    rig.point(from + Vector::new(20.0, 0.0));
    rig.let_go(Button::Left);
    assert!(log(&mut rig).is_empty());
}

#[test]
fn a_finger_drags_a_tab_and_may_leave_the_row_a_little() {
    let mut rig = rig(App::default());
    let (from, to) = (on(&mut rig, "Alpha"), tab(&mut rig, "Delta").bounds);
    let id = touch::Finger(1);
    let position = from;
    rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
    let position = Point::new(to.center_x() + 5.0, to.y + to.height + 15.0);
    rig.send(Event::Touch(touch::Event::FingerMoved { id, position }));
    rig.send(Event::Touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(log(&mut rig), ["Move(Alpha, 3)"]);
}

#[test]
fn the_keys_move_the_chosen_tab() {
    let mut rig = rig(App::default());
    rig.named(Named::Tab);
    for (key, order) in [
        (Named::ArrowRight, "Alpha Gamma [Beta] Delta"),
        (Named::End, "Alpha Gamma Delta [Beta]"),
        (Named::ArrowRight, "Alpha Gamma Delta [Beta]"),
        (Named::ArrowLeft, "Alpha Gamma [Beta] Delta"),
        (Named::Home, "[Beta] Alpha Gamma Delta"),
        (Named::ArrowLeft, "[Beta] Alpha Gamma Delta"),
    ] {
        rig.press(Key::Named(key), Modifiers::COMMAND);
        assert_eq!(shown(&mut rig), order, "{key:?}");
    }
    assert!(tab(&mut rig, "Beta").focused);
}

#[test]
fn a_right_click_and_the_menu_key_ask_for_the_menu() {
    let mut rig = rig(App::default());
    rig.named(Named::Tab);
    rig.named(Named::ContextMenu);
    rig.press(Key::Named(Named::F10), Modifiers::SHIFT);
    let at = on(&mut rig, "Gamma");
    rig.hold(at, Button::Right);
    rig.let_go(Button::Right);
    assert_eq!(log(&mut rig), ["Menu(Beta)", "Menu(Beta)", "Menu(Gamma)"]);
}

#[test]
fn what_has_no_room_is_in_the_list_behind_the_tabs() {
    let app = App {
        more: true,
        width: 220.0,
        chosen: "Alpha",
        ..App::default()
    };
    let mut rig = rig(app);
    assert_eq!(shown(&mut rig), "[Alpha] Beta");
    let more = nodes(&mut rig, Role::Button)[0].clone();
    assert_eq!(more.info.label, "All tabs");
    assert_eq!(more.info.state.expanded, Some(false));
    let last = tab(&mut rig, "Beta").bounds;
    assert!(more.bounds.x >= last.x + last.width);
    assert!(more.bounds.x + more.bounds.width <= 20.0 + 220.0 + 0.5);
    rig.click(more.bounds.center());
    let entries = nodes(&mut rig, Role::ListItem);
    let words: Vec<_> = entries.iter().map(|node| &*node.info.label).collect();
    assert_eq!(words, ["Alpha", "Beta", "Gamma", "Delta"]);
    assert_eq!(entries[0].info.state.checked, Some(true));
    rig.click(entries[3].bounds.center());
    assert_eq!(log(&mut rig), ["Select(Delta)"]);
    assert!(nodes(&mut rig, Role::ListItem).is_empty());
    assert_eq!(shown(&mut rig), "Gamma [Delta]");
    // With room again all show.
    rig.app.width = 700.0;
    assert_eq!(shown(&mut rig), "Alpha Beta Gamma [Delta]");
    assert_eq!(nodes(&mut rig, Role::Button).len(), 1, "only the one below");
}

#[test]
fn the_keyboard_opens_the_list_too() {
    let app = App {
        more: true,
        width: 220.0,
        chosen: "Alpha",
        ..App::default()
    };
    let mut rig = rig(app);
    rig.named(Named::Tab);
    for (key, modifiers) in [
        (Named::Enter, Modifiers::empty()),
        (Named::ArrowDown, Modifiers::ALT),
        (Named::F4, Modifiers::empty()),
    ] {
        rig.press(Key::Named(key), modifiers);
        assert_eq!(nodes(&mut rig, Role::ListItem).len(), 4, "{key:?}");
        rig.named(Named::Escape);
        assert!(nodes(&mut rig, Role::ListItem).is_empty());
    }
    rig.named(Named::Enter);
    rig.named(Named::End);
    rig.named(Named::Enter);
    assert_eq!(log(&mut rig), ["Select(Delta)"]);
    assert!(tab(&mut rig, "Delta").focused);
    rig.app.width = 700.0;
    rig.named(Named::Enter);
    assert!(nodes(&mut rig, Role::ListItem).is_empty(), "nothing hides");
}

#[test]
fn a_program_may_show_the_list_itself() {
    let app = App {
        own_list: true,
        width: 200.0,
        ..App::default()
    };
    let mut rig = rig(app);
    let more = nodes(&mut rig, Role::Button)[0].bounds.center();
    rig.click(more);
    assert_eq!(log(&mut rig), ["More"]);
    assert!(nodes(&mut rig, Role::ListItem).is_empty());
}

#[test]
fn without_a_list_the_tabs_go_on_in_a_second_line() {
    let app = App {
        width: 220.0,
        ..App::default()
    };
    let mut rig = rig(app);
    assert_eq!(shown(&mut rig), "Alpha [Beta] Gamma Delta");
    let places = nodes(&mut rig, Role::Tab).into_iter();
    let places: Vec<_> = places.map(|node| node.bounds).collect();
    assert_eq!(places[0].y, places[1].y);
    assert_eq!(places[2].x, places[0].x);
    assert!(places[2].y >= places[0].y + places[0].height);
    for place in &places {
        assert!(place.x + place.width <= 20.0 + 220.0 + 0.5);
    }
    // A tab goes from one line into the other.
    let (from, to) = (on(&mut rig, "Alpha"), places[3]);
    rig.hold(from, Button::Left);
    rig.point(Point::new(to.center_x() - 5.0, to.center_y()));
    rig.let_go(Button::Left);
    assert_eq!(shown(&mut rig), "[Beta] Gamma Alpha Delta");
}

#[test]
fn the_chosen_tab_shows_shortened_when_it_alone_has_no_room() {
    let long = "The report of the third quarter for the whole department";
    let app = App {
        tabs: vec!["Alpha", long, "Beta"],
        chosen: long,
        more: true,
        width: 160.0,
        ..App::default()
    };
    let mut rig = rig(app);
    assert_eq!(shown(&mut rig), format!("[{long}]"));
    let more = nodes(&mut rig, Role::Button)[0].bounds;
    let place = tab(&mut rig, long).bounds;
    assert!(place.width > 80.0);
    assert!(more.x >= place.x + place.width);
    assert!(more.x + more.width <= 20.0 + 160.0 + 0.5, "{more:?}");
}

#[test]
fn a_hint_says_more_and_what_a_short_title_stands_for() {
    let long = "The report of the third quarter for the whole department";
    let app = App {
        tabs: vec!["Hinted", long],
        chosen: long,
        width: 700.0,
        cross: false,
        ..App::default()
    };
    let mut rig = rig(app);
    let hint = |rig: &mut Tested, title: &str| {
        let at = on(rig, title);
        rig.point(at);
        rig.frame();
        rig.now += std::time::Duration::from_secs(1);
        rig.frame();
        let all = nodes(rig, Role::Tooltip);
        all.first().map(|node| node.info.label.clone())
    };
    assert_eq!(hint(&mut rig, "Hinted").as_deref(), Some("Says more"));
    let told = hint(&mut rig, long);
    assert_eq!(told.as_deref(), Some("/the/whole/path"));
}

#[test]
fn a_program_with_its_own_keys_and_a_look_of_its_own() {
    let look = look::Tabs::new(
        |theme, status| TabStyle {
            text: theme.palette().text,
            mark: status.chosen.then_some(theme.palette().primary),
            ..TabStyle::default()
        },
        |theme| TabsStyle {
            line: theme.palette().text,
            place: theme.palette().primary,
        },
    )
    .padding([5, 7])
    .text(14)
    .widest(100.0, Cut::Middle)
    .line(0.0)
    .focus(Focus::Program);
    let app = App {
        look: Some(look),
        ..App::default()
    };
    let mut rig = rig(app);
    rig.named(Named::Tab);
    assert!(nodes(&mut rig, Role::Tab).iter().all(|node| !node.focused));
    rig.named(Named::ArrowRight);
    assert!(log(&mut rig).is_empty());
    let place = tab(&mut rig, "Alpha").bounds;
    assert_eq!(place.height, 14.0 * 1.3 + 10.0 + 2.0);
}

#[test]
fn no_tabs_at_all_are_no_stop() {
    let app = App {
        tabs: Vec::new(),
        chosen: "",
        more: true,
        ..App::default()
    };
    let mut rig = rig(app);
    rig.named(Named::Tab);
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let focused = nodes.iter().find(|node| node.focused);
    assert_eq!(focused.map(|node| &*node.info.label), Some("Below"));
}

#[test]
fn a_resting_row_draws_nothing() {
    let mut rig = rig(App::default());
    assert_eq!(rig.frame(), RedrawRequest::Wait);
}

#[test]
fn the_tabs_turn_round() {
    let tabs = [1, 2, 3];
    assert_eq!(turn(&tabs, &1, false), 2);
    assert_eq!(turn(&tabs, &3, false), 1, "round to the first");
    assert_eq!(turn(&tabs, &1, true), 3, "back round to the last");
    assert_eq!(turn(&tabs, &2, true), 1);
    assert_eq!(turn(&tabs, &9, false), 1, "none of them: the first");
    assert_eq!(turn::<u8>(&[], &4, false), 4, "no tabs: as it was");
}

#[test]
fn a_tab_follows_its_own_finger_when_two_move_in_one_frame() {
    let mut rig = rig(App::default());
    let (from, to) = (on(&mut rig, "Alpha"), tab(&mut rig, "Gamma").bounds);
    let (one, two) = (touch::Finger(1), touch::Finger(2));
    let (id, position) = (one, from);
    rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
    let there = Point::new(to.center_x() + 5.0, from.y);
    let away = Point::new(400.0, 300.0);
    rig.together(&[
        Event::Touch(touch::Event::FingerMoved {
            id: one,
            position: there,
        }),
        Event::Touch(touch::Event::FingerMoved {
            id: two,
            position: away,
        }),
    ]);
    rig.together(&[
        Event::Touch(touch::Event::FingerLifted {
            id: one,
            position: there,
        }),
        Event::Touch(touch::Event::FingerMoved {
            id: two,
            position: away,
        }),
    ]);
    assert_eq!(log(&mut rig), ["Move(Alpha, 2)"]);
}

#[test]
fn a_window_that_loses_the_keyboard_drops_a_drag() {
    let mut rig = rig(App::default());
    let (from, to) = (on(&mut rig, "Alpha"), on(&mut rig, "Delta"));
    rig.hold(from, Button::Left);
    rig.point(to);
    rig.send(Event::Window(window::Event::Unfocused));
    rig.let_go(Button::Left);
    assert!(log(&mut rig).is_empty());
}

#[test]
fn delete_that_is_held_goes_nowhere_else() {
    let mut rig = rig(App::default()).unused(|event| {
        let key = matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }));
        key.then_some(Message::Other)
    });
    rig.named(Named::Tab);
    rig.app.log.clear();
    rig.named(Named::Delete);
    rig.send(Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Named(Named::Delete),
        modified_key: Key::Named(Named::Delete),
        physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
        location: Location::Standard,
        modifiers: Modifiers::empty(),
        text: None,
        repeat: true,
    }));
    assert_eq!(log(&mut rig), ["Close(Beta)"]);
}

#[test]
fn a_steady_tab_tells_its_title_once() {
    let look = look::Tabs::usual(crate::theme::Density::Normal);
    let app = App {
        look: Some(look.chosen_font(iced_core::Font::MONOSPACE).steady()),
        ..App::default()
    };
    let mut rig = rig(app);
    let texts = rig.texts();
    let titles = texts.iter().filter(|(text, _)| text == "Alpha");
    assert_eq!(titles.count(), 1, "{texts:?}");
}

/// A title that is set in two fonts is two texts, one above the other.
#[cfg(feature = "ribbon")]
#[test]
fn a_steady_title_stays_in_a_row_that_ends_at_its_edge() {
    fn view(look: &look::Tabs) -> Element<'_, ()> {
        let tabs = vec![Tab::new(0, "The report of the third quarter")];
        let tabs = Tabs::new("Pages", tabs, 0, |_| ())
            .look(look.clone())
            .ends();
        container(container(tabs).width(100)).padding(20).into()
    }
    let usual = || look::Tabs::usual(crate::theme::Density::Normal);
    let steady = || usual().chosen_font(iced_core::Font::MONOSPACE).steady();
    for look in [usual(), steady()] {
        let mut rig = Rig::new(look, view, |_, ()| Task::none(), (400.0, 80.0));
        let (size, dots) = rig.picture(&Theme::Light, 1.0);
        let dots = dots.as_chunks::<4>().0;
        let beside = |at: &usize| at % size.width as usize > 121;
        let painted = (0..dots.len()).filter(beside);
        assert_eq!(painted.filter(|at| dots[*at] != dots[0]).count(), 0);
    }
}

/// Signs that stand closer or wider beside each other are measured as they are painted.
#[cfg(feature = "ribbon")]
#[test]
fn a_steady_title_of_a_fixed_width_is_not_cut_where_it_has_room() {
    fn view(app: &(look::Tabs, f32)) -> Element<'_, ()> {
        let tab = Tab::new(0, "f)f)f)f)").whole("Cut off");
        let tabs = vec![tab.cut_to(app.1, 10.0)];
        Window::new(Tabs::new("Pages", tabs, 0, |_| ()).look(app.0.clone())).into()
    }
    let look = look::Tabs::usual(crate::theme::Density::Normal);
    let font = iced_core::Font::with_name("Fira Sans");
    let mut look = look.font(font).chosen_font(font).steady();
    look.shaping = iced_core::text::Shaping::Basic;
    for (width, is_cut) in [(50.0, true), (300.0, false)] {
        let app = (look.clone(), width);
        let mut rig = Rig::new(app, view, |_, ()| Task::none(), (400.0, 80.0));
        rig.point(Point::new(width / 2.0, 15.0));
        rig.frame();
        rig.now += std::time::Duration::from_secs(1);
        rig.frame();
        let all = rig.result(access::tree()).unwrap_or_default();
        let hint = all.iter().any(|node| node.info.role == Role::Tooltip);
        assert_eq!(hint, is_cut, "{width}");
    }
}

#[test]
fn escape_drops_a_drag_in_a_dialog_and_leaves_it_open() {
    fn view(app: &App) -> Element<'_, Message> {
        let tabs = app.tabs.iter().map(|title| Tab::new(*title, *title));
        let tabs = Tabs::new("Letters", tabs.collect(), app.chosen, Message::Select);
        let tabs = tabs.on_move(Message::Move);
        let open = crate::layout::dialog("Order", tabs).close("Close", Message::Other);
        Window::new(crate::layout::over("A page", [open])).into()
    }
    rcubes_test::load_font(crate::icon::FONT);
    let mut rig = Rig::new(App::default(), view, update, (800.0, 400.0));
    crate::clock::pass(crate::focus::PAUSE);
    let (from, to) = (on(&mut rig, "Alpha"), on(&mut rig, "Delta"));
    rig.hold(from, Button::Left);
    rig.point(to);
    rig.named(Named::Escape);
    rig.let_go(Button::Left);
    assert!(log(&mut rig).is_empty());
    rig.named(Named::Escape);
    assert_eq!(log(&mut rig), ["Other"]);
}

#[test]
#[ignore = "a measurement"]
fn measure() {
    fn view(app: &(usize, usize)) -> Element<'_, usize> {
        let tabs = (0..app.0).map(|at| Tab::new(at, format!("Folder {at}")));
        let tabs = Tabs::new("Folders", tabs.collect(), app.1, |at| at).on_close("Close", |at| at);
        Window::new(tabs.on_move(|at, _| at).more("All").width(Length::Fill)).into()
    }
    let update = |app: &mut (usize, usize), at| {
        app.1 = at;
        Task::none()
    };
    for count in [10, 100, 1000] {
        let mut rig = Rig::new((count, 0), view, update, (600.0, 100.0));
        rig.picture(&Theme::Light, 1.0);
        rig.named(Named::Tab);
        let start = std::time::Instant::now();
        for _ in 0..50 {
            rig.named(Named::ArrowRight);
        }
        let key = start.elapsed() / 50;
        let start = std::time::Instant::now();
        for at in 0..50_u16 {
            rig.point(Point::new(f32::from(at) * 4.0, 12.0));
        }
        println!(
            "{count:>5} tabs: {key:?} for a key, {:?} for a move of the pointer",
            start.elapsed() / 50
        );
    }
}

#[test]
fn the_comma_of_the_keypad_closes_no_tab() {
    let mut rig = rig(App::default());
    rig.named(Named::Tab);
    for event in crate::focus::keypad::num_lock(Named::Delete, ",") {
        rig.send(event);
    }
    for event in crate::focus::keypad::num_lock(Named::ArrowRight, "6") {
        rig.send(event);
    }
    assert!(log(&mut rig).is_empty());
    rig.named(Named::Delete);
    assert_eq!(log(&mut rig).len(), 1);
}

#[test]
fn the_areas_of_a_window_are_tabs_with_a_list_where_it_is_narrow() {
    let mut rig = rig(App {
        look: Some(look::Tabs::areas()),
        more: true,
        cross: false,
        moves: false,
        tabs: vec!["Look", "Keys", "Fixed"],
        chosen: "Look",
        ..App::default()
    });
    let place = tab(&mut rig, "Look").bounds;
    assert!(place.height >= 44.0, "{place:?}");
    let keys = on(&mut rig, "Keys");
    rig.click(keys);
    assert_eq!(rig.app.chosen, "Keys");
    rig.app.width = 130.0;
    rig.frame();
    assert!(shown(&mut rig).contains("[Keys]"), "the chosen one stays");
    assert!(nodes(&mut rig, Role::Tab).len() < 3);
}
