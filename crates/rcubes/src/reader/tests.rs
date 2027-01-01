use std::time::Instant;

use accesskit::{
    Action, ActionData, ActionHandler, ActionRequest, ActivationHandler, Affine, Node, NodeId,
};
use accesskit::{
    DeactivationHandler, Live, Role as Is, SortDirection, Toggled, TreeId, TreeUpdate,
};
use iced_core::keyboard::key::Named;
use iced_core::widget::{Id, Operation, operation::Focusable};
use iced_core::{Event, Length, Rectangle, Size, window};
use iced_runtime::Task;
use iced_widget::{Space, column, container, scrollable, stack, text};
use rcubes_test::{Element, Rig};

use super::collect::Collect;
use super::seat::Passes;
use super::system::NOTED;
use super::tree::{Built, ids};
use crate::access::{self, Info, Role, State};
use crate::command::{Command, Shortcuts};
use crate::float::{Entry, Menu, Select};
use crate::focus::{self, Area, Edge, Stop};
use crate::input::{button, checkbox, field, slider, stars};
use crate::layout::over;
use crate::list::{self, Arrows, Chosen, Keys, List};
use crate::notice::{Toast, Toasts};
use crate::person::person;
use crate::theme::Density;

mod wishes;

#[derive(Default)]
struct App {
    name: String,
    wrong: Option<&'static str>,
    asks: bool,
    toasts: Toasts<()>,
    pressed: Vec<&'static str>,
    rows: Vec<String>,
    chosen: Chosen<String>,
    level: f64,
    tick: bool,
    size: Option<&'static str>,
    bare: bool,
    window: Option<window::Id>,
}

#[derive(Debug, Clone)]
enum Message {
    Listen,
    Name(String),
    Press(&'static str),
    Level(f64),
    Tick(bool),
    Row(list::Event<String>),
    Size(&'static str),
    Toast,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Listen => return super::listen(),
        Message::Name(name) => app.name = name,
        Message::Press(what) => app.pressed.push(what),
        Message::Level(level) => app.level = level,
        Message::Tick(tick) => app.tick = tick,
        Message::Row(event) => {
            let keys = Keys::from(&app.rows[..]);
            app.chosen.follow(&event, Arrows::Choose, &keys);
        }
        Message::Size(size) => app.size = Some(size),
        Message::Toast => {}
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let name = field("Name", &app.name)
        .on_input(Message::Name)
        .error(app.wrong);
    let rows = List::new(
        "Letters",
        Keys::from(&app.rows[..]),
        &app.chosen,
        |at| app.rows[at].clone(),
        |at| text(&app.rows[at]).into(),
    )
    .on_event(Message::Row);
    let level = slider("Level", app.level, 0.0..=10.0, format!("{} dB", app.level));
    let page = column![
        button("Save", Some(Message::Press("save"))),
        button("Print", None),
        checkbox("Loud", app.tick, Some(Message::Tick(!app.tick))),
        name,
        level.on_change(Message::Level),
        Select::new("Size", ["Small", "Large"], app.size, Message::Size),
        container(rows).height(100),
        scrollable(column![
            Space::new().height(900),
            Stop::button(text("Deep"), "Deep", Some(Message::Press("deep")))
        ])
        .width(Length::Fill)
        .height(60),
    ];
    let question = app.asks.then(|| {
        let no = button("No", Some(Message::Press("no")));
        Element::from(Area::new(no, "Delete it?"))
    });
    let toast = app
        .toasts
        .view("Close", Density::Normal, |_| Message::Toast);
    let page = container(page).width(Length::Fill).height(Length::Fill);
    let page = focus::Window::new(over(stack![page, toast], question));
    super::Window::new(page, "Notes").into()
}

const SIZE: (f32, f32) = (400.0, 600.0);

fn rig(app: App) -> Rig<App, Message> {
    NOTED.take();
    let mut rig = Rig::new(app, view, update, SIZE);
    rig.carry_out(vec![Message::Listen]);
    rig.frame();
    rig
}

/// A window that a reader has asked.
fn asked(app: App) -> Rig<App, Message> {
    let mut rig = rig(app);
    assert_eq!(passes().request_initial_tree(), None);
    rig.frame();
    rig
}

pub fn passes() -> Passes {
    let seat = NOTED.with_borrow(|noted| noted.seat.clone());
    Passes(seat.expect("the window is known"))
}

fn app() -> App {
    App {
        rows: ["Mia", "Invoice", "Holiday"].map(String::from).to_vec(),
        ..App::default()
    }
}

/// How often something was told so far.
fn times() -> usize {
    NOTED.with_borrow(|noted| noted.trees.len())
}

pub fn tree() -> TreeUpdate {
    NOTED.with_borrow(|noted| noted.trees.last().cloned().expect("a tree"))
}

/// The one with this role and label.
fn find(role: Is, label: &str) -> Option<(NodeId, Node)> {
    let mut nodes = tree().nodes.into_iter();
    nodes.find(|(_, node)| node.role() == role && node.label() == Some(label))
}

fn there(role: Is, label: &str) -> (NodeId, Node) {
    find(role, label).unwrap_or_else(|| panic!("no {role:?} {label}"))
}

fn around(id: NodeId) -> NodeId {
    let nodes = tree().nodes;
    let found = nodes.iter().find(|(_, node)| node.children().contains(&id));
    found.expect("it belongs to something").0
}

fn wish(
    rig: &mut Rig<App, Message>,
    (id, _): (NodeId, Node),
    action: Action,
    data: Option<ActionData>,
) {
    passes().do_action(ActionRequest {
        action,
        target_tree: TreeId::ROOT,
        target_node: id,
        data,
    });
    for _ in 0..4 {
        rig.frame();
    }
}

#[test]
fn nothing_is_told_before_a_reader_asks_and_after_it_went() {
    let mut rig = rig(app());
    rig.named(Named::Tab);
    assert_eq!(times(), 0);
    passes().request_initial_tree();
    rig.frame();
    assert_eq!(times(), 1);
    passes().deactivate_accessibility();
    rig.named(Named::Tab);
    assert_eq!(times(), 1);
    // The next one gets all of it, though nothing has changed.
    passes().request_initial_tree();
    rig.frame();
    assert_eq!(times(), 2);
    // Also when the window has drawn nothing in between.
    passes().deactivate_accessibility();
    passes().request_initial_tree();
    rig.frame();
    assert_eq!(times(), 3);
}

#[test]
fn what_stays_the_same_is_told_once() {
    let mut rig = asked(app());
    rig.frame();
    rig.frame();
    assert_eq!(times(), 1);
}

#[test]
fn every_control_has_its_role_its_name_and_its_state() {
    let mut app = app();
    app.name = "Mia".into();
    app.tick = true;
    let _rig = asked(app);
    let window = there(Is::Window, "Notes");
    let save = there(Is::Button, "Save");
    assert!(save.1.supports_action(Action::Click) && save.1.supports_action(Action::Focus));
    let print = there(Is::Button, "Print").1;
    assert!(print.is_disabled() && !print.supports_action(Action::Click));
    assert_eq!(there(Is::CheckBox, "Loud").1.toggled(), Some(Toggled::True));
    assert_eq!(there(Is::TextInput, "Name").1.value(), Some("Mia"));
    assert_eq!(there(Is::Slider, "Level").1.value(), Some("0 dB"));
    let (row, node) = there(Is::ListBoxOption, "Invoice");
    let (list, all) = there(Is::ListBox, "Letters");
    assert_eq!(
        (node.position_in_set(), all.size_of_set()),
        (Some(1), Some(3))
    );
    assert_eq!((around(row), around(list)), (list, window.0));
    assert_eq!(around(there(Is::Button, "Deep").0), window.0);
}

#[test]
fn a_control_keeps_its_name_while_others_come_and_go() {
    let mut rig = asked(app());
    let before = ["Mia", "Holiday"].map(|row| there(Is::ListBoxOption, row).0);
    let save = there(Is::Button, "Save").0;
    rig.app.rows = ["New", "Mia", "Holiday"].map(String::from).to_vec();
    rig.app.name = "x".into();
    rig.frame();
    let after = ["Mia", "Holiday"].map(|row| there(Is::ListBoxOption, row).0);
    assert_eq!((after, there(Is::Button, "Save").0), (before, save));
}

#[test]
fn two_of_the_same_name_are_two() {
    let mut app = app();
    app.rows = vec!["Mia".into(), "Mia".into()];
    let _rig = asked(app);
    let nodes = tree().nodes;
    let mut ids: Vec<_> = nodes.iter().map(|(id, _)| *id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), nodes.len());
}

#[test]
fn the_focus_is_told_and_can_be_led() {
    let mut rig = asked(app());
    assert_eq!(tree().focus, there(Is::Window, "Notes").0);
    rig.named(Named::Tab);
    assert_eq!(tree().focus, there(Is::Button, "Save").0);
    let name = there(Is::TextInput, "Name");
    wish(&mut rig, name, Action::Focus, None);
    assert_eq!(tree().focus, there(Is::TextInput, "Name").0);
    rig.write("a");
    assert_eq!(rig.app.name, "a");
}

#[test]
fn a_button_is_pressed_and_has_the_focus_then() {
    let mut rig = asked(app());
    let save = there(Is::Button, "Save");
    wish(&mut rig, save.clone(), Action::Click, None);
    assert_eq!(rig.app.pressed, ["save"]);
    assert_eq!(tree().focus, save.0);
    let tick = there(Is::CheckBox, "Loud");
    wish(&mut rig, tick, Action::Click, None);
    assert_eq!(there(Is::CheckBox, "Loud").1.toggled(), Some(Toggled::True));
}

#[test]
fn what_is_disabled_or_gone_does_nothing() {
    let mut rig = asked(app());
    let print = there(Is::Button, "Print");
    wish(&mut rig, print, Action::Click, None);
    let gone = (NodeId(7), Node::new(Is::Button));
    wish(&mut rig, gone, Action::Click, None);
    assert!(rig.app.pressed.is_empty());
}

#[test]
fn a_row_is_chosen_by_a_click() {
    let mut rig = asked(app());
    let row = there(Is::ListBoxOption, "Invoice");
    wish(&mut rig, row, Action::Click, None);
    assert_eq!(rig.app.chosen, Chosen::one("Invoice".into()));
    let (id, node) = there(Is::ListBoxOption, "Invoice");
    assert_eq!((node.is_selected(), tree().focus), (Some(true), id));
}

#[test]
fn a_field_takes_what_the_reader_writes_and_tells_its_letters() {
    let mut app = app();
    app.name = "old words".into();
    let mut rig = asked(app);
    let field = there(Is::TextInput, "Name");
    let words = ActionData::Value("Ada B".into());
    wish(&mut rig, field.clone(), Action::SetValue, Some(words));
    assert_eq!(rig.app.name, "Ada B");
    let (id, node) = there(Is::TextInput, "Name");
    let run = node.children()[0];
    let nodes = tree().nodes;
    let run = &nodes.iter().find(|(id, _)| *id == run).expect("a run").1;
    assert_eq!(
        (run.value(), run.word_starts()),
        (Some("Ada B"), &[0, 4][..])
    );
    assert_eq!(run.character_lengths(), [1; 5]);
    let caret = node
        .text_selection()
        .expect("a caret")
        .focus
        .character_index;
    assert_eq!((id, caret), (field.0, 5));
    rig.named(Named::ArrowLeft);
    let caret = there(Is::TextInput, "Name").1.text_selection().copied();
    assert_eq!(caret.expect("a caret").focus.character_index, 4);
    wish(
        &mut rig,
        field,
        Action::SetValue,
        Some(ActionData::Value("".into())),
    );
    assert_eq!(rig.app.name, "");
}

#[test]
fn a_slider_goes_up_and_down() {
    let mut rig = asked(app());
    let level = there(Is::Slider, "Level");
    wish(&mut rig, level.clone(), Action::Increment, None);
    let up = rig.app.level;
    assert!(up > 0.0);
    wish(&mut rig, level, Action::Decrement, None);
    assert!(rig.app.level < up);
}

#[test]
fn what_lies_out_of_sight_scrolls_into_it() {
    let mut rig = asked(app());
    let deep = there(Is::Button, "Deep");
    let before = deep.1.bounds().expect("a place").y0;
    assert!(before > f64::from(SIZE.1));
    wish(&mut rig, deep, Action::ScrollIntoView, None);
    let after = there(Is::Button, "Deep").1.bounds().expect("a place");
    assert!(after.y1 <= f64::from(SIZE.1), "{after:?}");
}

#[test]
fn a_select_opens_and_an_entry_above_the_window_is_chosen() {
    let mut rig = asked(app());
    let size = there(Is::ComboBox, "Size");
    wish(&mut rig, size, Action::Click, None);
    let large = tree().nodes.into_iter().find(|(_, node)| {
        matches!(node.role(), Is::ListBoxOption | Is::ListItem) && node.label() == Some("Large")
    });
    wish(
        &mut rig,
        large.expect("the list is open"),
        Action::Click,
        None,
    );
    assert_eq!(rig.app.size, Some("Large"));
}

#[test]
fn behind_a_dialog_nothing_is_told_or_pressed() {
    let mut rig = asked(app());
    let save = there(Is::Button, "Save");
    rig.app.asks = true;
    rig.app.toasts.push(Toast::new("Sent."), Instant::now());
    rig.frame();
    rig.frame();
    let (dialog, node) = there(Is::Dialog, "Delete it?");
    assert!(node.is_modal());
    let no = there(Is::Button, "No").0;
    assert_eq!((around(no), tree().focus), (dialog, no));
    assert_eq!(find(Is::Button, "Save"), None);
    assert!(find(Is::Status, "Sent.").is_some(), "notice is still given");
    wish(&mut rig, save, Action::Click, None);
    assert!(rig.app.pressed.is_empty());
    rig.app.asks = false;
    rig.frame();
    assert!(find(Is::Button, "Save").is_some());
}

/// A new name in a list and an open menu bar keep the keys as a dialog does, but tell of none.
#[test]
fn what_keeps_the_keys_without_a_dialog_makes_none_of_its_neighbour() {
    let bounds = Rectangle::with_size(Size::new(100.0, 20.0));
    let mut collect = Collect::new(Size::new(100.0, 100.0));
    let tell = |collect: &mut Collect, role, label: &str| {
        access::report(collect, None, bounds, &Info::new(role, label), false);
    };
    tell(&mut collect, Role::List, "Letters");
    tell(&mut collect, Role::Button, "Save");
    let mut begin = Edge::Begin {
        key: 1,
        unasked: None,
    };
    collect.custom(None, bounds, &mut begin);
    tell(&mut collect, Role::Field, "New name");
    collect.custom(None, bounds, &mut Edge::End);
    tell(&mut collect, Role::Button, "Next");
    let around: Vec<_> = collect.around().collect();
    assert_eq!(around, ["Letters"], "the list goes on");
    let found = collect.finish();
    let found: Vec<_> = found
        .iter()
        .map(|one| (&*one.info.label, one.modal))
        .collect();
    assert_eq!(found, [("New name", false)]);
}

fn tell(collect: &mut Collect, id: Option<&'static str>, role: Role, label: &str) {
    let bounds = Rectangle::with_size(Size::new(100.0, 20.0));
    let id = id.map(Id::new);
    access::report(collect, id.as_ref(), bounds, &Info::new(role, label), false);
}

fn collect() -> Collect {
    Collect::new(Size::new(100.0, 100.0))
}

/// Two parts of a page may lie over each other, as in a stack.
#[test]
fn only_what_is_in_a_group_or_right_behind_it_belongs_to_it() {
    let around = |collect: &Collect| collect.around().map(str::to_owned).collect::<Vec<_>>();
    let mut page = collect();
    page.traverse(&mut |inside| {
        let info = Info::new(Role::Group, "One");
        let bounds = Rectangle::with_size(Size::new(100.0, 20.0));
        access::report(inside, None, bounds, &info, false);
    });
    assert!(around(&page).is_empty(), "it is over");

    let mut page = collect();
    tell(&mut page, None, Role::Group, "One");
    tell(&mut page, None, Role::Button, "Save");
    assert_eq!(around(&page), ["One"]);
    tell(&mut page, None, Role::Status, "Sent.");
    assert!(
        around(&page).is_empty(),
        "a message lies above and is no part"
    );

    let mut page = collect();
    tell(&mut page, None, Role::Group, "One");
    page.above();
    assert!(
        around(&page).is_empty(),
        "what lies above the window is no part"
    );
}

#[test]
fn a_dialog_with_nothing_to_use_has_the_focus_itself() {
    let mut page = collect();
    tell(&mut page, None, Role::Dialog, "Wait");
    let mut begin = Edge::Begin {
        key: 1,
        unasked: None,
    };
    let bounds = Rectangle::with_size(Size::new(100.0, 20.0));
    page.custom(None, bounds, &mut begin);
    tell(&mut page, None, Role::Heading, "Copying");
    page.custom(None, bounds, &mut Edge::End);
    let (built, ids) = Built::new(&page.finish(), "Notes", 1.0, None, &Built::default());
    assert_eq!(built.update().focus, ids[0]);
}

#[test]
fn a_control_with_an_id_stays_the_same_when_its_words_change() {
    let name = |id, label| {
        let mut page = collect();
        tell(&mut page, id, Role::Button, label);
        ids(&page.finish())[0]
    };
    assert_eq!(name(Some("play"), "Play"), name(Some("play"), "Pause"));
    assert_ne!(name(None, "Play"), name(None, "Pause"));
}

/// A window with this content, and a reader that has asked.
fn asked_of(view: fn(&App) -> Element<'_, Message>) -> Rig<App, Message> {
    NOTED.take();
    let mut rig = Rig::new(app(), view, update, SIZE);
    rig.carry_out(vec![Message::Listen]);
    rig.frame();
    passes().request_initial_tree();
    rig.frame();
    rig
}

#[test]
fn stars_a_person_and_a_command_are_read_and_used() {
    fn page(app: &App) -> Element<'_, Message> {
        let save = Command::new("Save", Some(Message::Press("save")));
        let save = save.shortcut("Ctrl+S".parse().ok(), |_| "Ctrl+S".into());
        let page = column![
            stars("Yours", app.level, format!("{} of 5", app.level)).on_change(Message::Level),
            stars("All", 4.3, "4.3 of 5").read_only(),
            person("Ada Berg"),
            save.button(),
            field("Name", &app.name).on_input(Message::Name),
        ];
        // The keys of the commands go round everything else.
        let page = Shortcuts::new(focus::Window::new(page), [&save]);
        super::Window::new(page, "Notes").into()
    }
    let mut rig = asked_of(page);
    let yours = there(Is::Slider, "Yours");
    assert_eq!(yours.1.value(), Some("0 of 5"));
    wish(&mut rig, yours.clone(), Action::Increment, None);
    wish(&mut rig, yours.clone(), Action::Increment, None);
    assert_eq!(there(Is::Slider, "Yours").1.value(), Some("2 of 5"));
    wish(&mut rig, yours, Action::Decrement, None);
    assert_eq!(there(Is::Slider, "Yours").1.value(), Some("1 of 5"));
    assert_eq!(there(Is::Image, "All").1.value(), Some("4.3 of 5"));
    there(Is::Image, "Ada Berg");
    let save = there(Is::Button, "Save");
    assert_eq!(save.1.keyboard_shortcut(), Some("Ctrl+S"));
    wish(&mut rig, save, Action::Click, None);
    assert_eq!(rig.app.pressed, ["save"]);
    let name = there(Is::TextInput, "Name");
    let words = ActionData::Value("Mia".into());
    wish(&mut rig, name, Action::SetValue, Some(words));
    assert_eq!(rig.app.name, "Mia");
    let caret = there(Is::TextInput, "Name").1.text_selection().copied();
    assert_eq!(caret.expect("a caret").focus.character_index, 3);
    assert_eq!(rig.app.pressed, ["save"], "no shortcut was meant");
}

/// The keys stay in the field, and the program leads through the menu below it.
#[test]
fn a_menu_that_the_program_leads_says_where_it_is() {
    fn page(app: &App) -> Element<'_, Message> {
        let name = field("Name", &app.name).on_input(Message::Name);
        let items = ["Mia", "Ada"].map(|name| Entry::new(name, Some(Message::Press("one"))).into());
        let menu = Menu::new(name, "Found", Some(items.into()), Message::Toast);
        let menu = menu.lit([app.name.len()]).foot("Two of many");
        super::Window::new(focus::Window::new(menu), "Notes").into()
    }
    let mut rig = asked_of(page);
    let place = there(Is::TextInput, "Name").1.bounds().expect("a place");
    #[expect(clippy::cast_possible_truncation, reason = "a place in a small window")]
    rig.click(iced_core::Point::new(
        place.x0 as f32 + 20.0,
        place.y1 as f32 - 8.0,
    ));
    rig.frame();
    let entry = |name| there(Is::MenuItem, name).0;
    assert_eq!(tree().focus, entry("Mia"));
    assert_eq!(
        there(Is::Menu, "Found").1.description(),
        Some("Two of many")
    );
    rig.write("x");
    rig.frame();
    assert_eq!(rig.app.name, "x");
    assert_eq!(tree().focus, entry("Ada"));
}

/// Nothing below an open list sees the pointer that presses an entry of it.
#[test]
fn a_press_in_a_list_is_not_seen_below_it() {
    fn page(app: &App) -> Element<'_, Message> {
        let size = Select::new("Size", ["Small", "Large"], app.size, Message::Size);
        let below = Space::new().width(Length::Fill).height(300);
        let below = iced_widget::mouse_area(below).on_move(|_| Message::Press("moved"));
        super::Window::new(focus::Window::new(column![size, below]), "Notes").into()
    }
    let mut rig = asked_of(page);
    let size = there(Is::ComboBox, "Size");
    wish(&mut rig, size, Action::Click, None);
    let entry = tree().nodes.into_iter();
    let mut entry = entry.filter(|(_, node)| node.label() == Some("Large"));
    let entry = entry.next().expect("the list is open");
    wish(&mut rig, entry, Action::Click, None);
    assert_eq!(
        (rig.app.size, &rig.app.pressed[..]),
        (Some("Large"), &[][..])
    );
}

#[test]
fn a_toast_and_an_error_are_announced() {
    let mut rig = asked(app());
    rig.app.toasts.push(Toast::new("Sent."), Instant::now());
    rig.app.wrong = Some("Too long.");
    rig.frame();
    for words in ["Sent.", "Too long."] {
        assert_eq!(there(Is::Status, words).1.live(), Some(Live::Polite));
    }
    let name = there(Is::TextInput, "Name").1;
    assert!(name.invalid().is_some());
}

#[test]
fn the_window_says_when_it_has_the_keyboard_and_how_large_it_is_drawn() {
    let mut rig = asked(app());
    rig.send(Event::Window(window::Event::Focused));
    assert!(NOTED.with_borrow(|noted| noted.focused));
    rig.send(Event::Window(window::Event::Unfocused));
    assert!(!NOTED.with_borrow(|noted| noted.focused));
    rig.send(Event::Window(window::Event::Rescaled(2.0)));
    let window = there(Is::Window, "Notes").1;
    let scale = window.transform().expect("a scale").as_coeffs();
    assert_eq!((scale[0], scale[3]), (2.0, 2.0));
}

/// What a control that says this of itself is for a reader. It can have the focus.
fn told(role: Role, state: State) -> Node {
    let bounds = Rectangle::with_size(Size::new(100.0, 20.0));
    let mut collect = Collect::new(Size::new(100.0, 100.0));
    let mut info = Info::new(role, "It");
    info.state = state;
    collect.focusable(None, bounds, &mut Nowhere);
    access::report(&mut collect, None, bounds, &info, false);
    let found = collect.finish();
    let (built, ids) = Built::new(&found, "Notes", 1.0, None, &Built::default());
    let mut nodes = built.update().nodes.into_iter();
    nodes.find(|(id, _)| *id == ids[0]).expect("it").1
}

struct Nowhere;

impl Focusable for Nowhere {
    fn is_focused(&self) -> bool {
        false
    }
    fn focus(&mut self) {}
    fn unfocus(&mut self) {}
}

fn state(set: impl FnOnce(&mut State)) -> State {
    let mut state = State::default();
    set(&mut state);
    state
}

#[test]
fn each_state_of_a_control_arrives() {
    let mixed = told(Role::Checkbox, state(|state| state.mixed = true));
    assert_eq!(mixed.toggled(), Some(Toggled::Mixed));
    let menu = told(
        Role::MenuItem,
        state(|state| {
            state.keys = Some("Ctrl+S".into());
            state.letters = Some("S".into());
            state.expanded = Some(false);
        }),
    );
    assert_eq!(menu.keyboard_shortcut(), Some("Ctrl+S"));
    assert_eq!(
        (menu.access_key(), menu.is_expanded()),
        (Some("S"), Some(false))
    );
    assert!(menu.supports_action(Action::Expand) && !menu.supports_action(Action::Collapse));
    let open = told(Role::Select, state(|state| state.expanded = Some(true)));
    assert!(open.supports_action(Action::Collapse) && !open.supports_action(Action::Expand));
    for (ascending, way) in [
        (true, SortDirection::Ascending),
        (false, SortDirection::Descending),
    ] {
        let column = told(
            Role::Column,
            state(|state| state.ascending = Some(ascending)),
        );
        assert_eq!(column.sort_direction(), Some(way));
    }
    let tab = told(Role::Tab, state(|state| state.checked = Some(true)));
    assert_eq!((tab.is_selected(), tab.toggled()), (Some(true), None));
    let off = told(Role::Button, state(|state| state.disabled = true));
    assert!(off.is_disabled() && !off.supports_action(Action::Focus));
    assert!(!off.supports_action(Action::ScrollIntoView));
    let plain = told(Role::Field, State::default());
    for action in [
        Action::ScrollIntoView,
        Action::SetValue,
        Action::ReplaceSelectedText,
    ] {
        assert!(plain.supports_action(action), "{action:?}");
    }
    let slider = told(Role::Slider, State::default());
    assert!(slider.supports_action(Action::Increment) && slider.supports_action(Action::Decrement));
}

#[test]
fn what_a_control_is_depends_on_its_state() {
    let tick = || state(|state| state.checked = Some(true));
    let deep = told(Role::Row, state(|state| state.level = Some(3)));
    // It counts from 0 there.
    assert_eq!((deep.role(), deep.level()), (Is::TreeItem, Some(2)));
    let lines = told(Role::Field, state(|state| state.multiline = true));
    assert_eq!(lines.role(), Is::MultilineTextInput);
    for (role, plain, ticked) in [
        (Role::MenuItem, Is::MenuItem, Is::MenuItemCheckBox),
        (Role::ListItem, Is::ListItem, Is::ListBoxOption),
        (Role::Radio, Is::RadioGroup, Is::RadioButton),
    ] {
        assert_eq!(told(role, State::default()).role(), plain);
        assert_eq!(told(role, tick()).role(), ticked);
    }
}

/// The rows of a table are other ones than those of a list.
#[test]
fn a_row_in_a_grid_is_one_of_a_table() {
    let bounds = Rectangle::with_size(Size::new(100.0, 20.0));
    let mut collect = Collect::new(Size::new(100.0, 100.0));
    for role in [Role::Grid, Role::Row, Role::GridCell] {
        access::report(&mut collect, None, bounds, &Info::new(role, "It"), false);
    }
    let found = collect.finish();
    let (built, ids) = Built::new(&found, "Notes", 1.0, None, &Built::default());
    let nodes = built.update().nodes;
    let role = |id| {
        nodes
            .iter()
            .find(|(own, _)| *own == id)
            .map(|(_, node)| node.role())
    };
    assert_eq!(
        ids.into_iter().map(role).collect::<Vec<_>>(),
        [Some(Is::Grid), Some(Is::Row), Some(Is::GridCell)]
    );
}

#[test]
fn a_long_value_comes_in_runs_and_a_very_long_one_without_its_letters() {
    let words = |count| state(|state| state.value = Some("a".repeat(count)));
    assert_eq!(told(Role::Field, words(300)).children().len(), 2);
    let much = told(Role::Field, words(20_001));
    assert_eq!(
        (much.children().len(), much.value().map(str::len)),
        (0, Some(20_001))
    );

    let mut app = app();
    app.name = "a".repeat(300);
    let _rig = asked(app);
    let runs = there(Is::TextInput, "Name").1.children().to_vec();
    let nodes = tree().nodes;
    let run = |at: usize| {
        &nodes
            .iter()
            .find(|(id, _)| *id == runs[at])
            .expect("a run")
            .1
    };
    assert_eq!(run(0).next_on_line(), Some(runs[1]));
    assert_eq!(run(1).previous_on_line(), Some(runs[0]));
}

#[test]
fn a_reader_writes_at_the_caret() {
    let mut app = app();
    app.name = "ac".into();
    let mut rig = asked(app);
    let field = there(Is::TextInput, "Name");
    wish(&mut rig, field.clone(), Action::Focus, None);
    rig.named(Named::Home);
    rig.named(Named::ArrowRight);
    let words = ActionData::Value("b".into());
    wish(&mut rig, field, Action::ReplaceSelectedText, Some(words));
    assert_eq!(rig.app.name, "abc");
}

#[test]
fn a_reader_opens_and_closes() {
    let mut rig = asked(app());
    let size = there(Is::ComboBox, "Size");
    let open = || there(Is::ComboBox, "Size").1.is_expanded();
    wish(&mut rig, size.clone(), Action::Collapse, None);
    assert_eq!(open(), Some(false), "it is closed already");
    wish(&mut rig, size.clone(), Action::Expand, None);
    assert_eq!(open(), Some(true));
    wish(&mut rig, size, Action::Collapse, None);
    assert_eq!(open(), Some(false));
}

/// It is pressed where it is seen, so it is scrolled there first.
#[test]
fn a_row_out_of_sight_is_chosen_too() {
    let mut app = app();
    app.rows = (0..40).map(|at| format!("Row {at}")).collect();
    let mut rig = asked(app);
    let row = || there(Is::ListBoxOption, "Row 5");
    wish(&mut rig, row(), Action::Click, None);
    assert_eq!(rig.app.chosen, Chosen::one("Row 5".into()));
    // It stands in the list, which is as high as 100 dots.
    let (_, list) = there(Is::ListBox, "Letters");
    let (list, row) = (
        list.bounds().expect("a place"),
        row().1.bounds().expect("a place"),
    );
    assert!(
        row.y0 >= list.y0 && row.y1 <= list.y1,
        "{row:?} in {list:?}"
    );
}

#[test]
fn the_program_may_draw_larger_and_says_which_window_it_is() {
    fn large(app: &App) -> Element<'_, Message> {
        let page = focus::Window::new(button("Save", Some(Message::Press("save"))));
        let window = super::Window::new(page, "Notes").scale(1.5);
        match app.window {
            Some(id) => window.id(id).into(),
            None => window.into(),
        }
    }
    NOTED.take();
    let ids = [window::Id::unique(), window::Id::unique()];
    for id in ids {
        let app = App {
            window: Some(id),
            ..app()
        };
        let mut rig = Rig::new(app, large, update, SIZE);
        rig.send(Event::Window(window::Event::Focused));
        rig.carry_out(vec![Message::Listen]);
        rig.frame();
        assert!(
            NOTED.with_borrow_mut(|noted| std::mem::take(&mut noted.focused)),
            "it had the keyboard before anybody listened"
        );
        passes().request_initial_tree();
        rig.frame();
        let window = there(Is::Window, "Notes").1;
        assert_eq!(window.transform(), Some(&Affine::scale(1.5)));
    }
    let windows = NOTED.with_borrow(|noted| noted.windows.clone());
    assert_eq!(windows, ids.map(Some));
}

#[test]
fn a_reader_that_went_wishes_nothing_more_and_none_wishes_without_end() {
    let mut rig = asked(app());
    let save = there(Is::Button, "Save").0;
    let wish = || ActionRequest {
        action: Action::Click,
        target_tree: TreeId::ROOT,
        target_node: save,
        data: None,
    };
    passes().do_action(wish());
    passes().deactivate_accessibility();
    passes().request_initial_tree();
    rig.frame();
    rig.frame();
    assert!(rig.app.pressed.is_empty());
    (0..100).for_each(|_| passes().do_action(wish()));
    let waiting = std::iter::from_fn(|| passes().0.wish());
    assert_eq!(waiting.count(), 64);
}

/// What it costs, with `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --all-features --lib --
/// --ignored --nocapture what_a_picture_costs`. The renderer `()` of other tests is only there with these assertions.
#[test]
#[ignore = "it measures"]
fn what_a_picture_costs() {
    const COUNT: usize = 1000;
    const TIMES: u32 = 200;
    fn table(app: &App) -> Element<'_, Message> {
        let rows = List::new(
            "Letters",
            Keys::from(&app.rows[..]),
            &app.chosen,
            |at| app.rows[at].clone(),
            |at| text(&app.rows[at]).size(8).into(),
        );
        let look = crate::look::List::new(|_, _| crate::look::RowStyle::default());
        let rows = rows.look(look.row(10.0, 0.0)).on_event(Message::Row);
        let page = focus::Window::new(rows);
        if app.bare {
            page.into()
        } else {
            super::Window::new(page, "Notes").into()
        }
    }
    for (what, bare, asks) in [
        ("without", true, false),
        ("idle", false, false),
        ("active, nothing new", false, true),
        ("active, another row chosen", false, true),
    ] {
        let mut app = app();
        app.rows = (0..COUNT).map(|row| format!("Letter {row}")).collect();
        app.bare = bare;
        NOTED.take();
        #[expect(clippy::cast_precision_loss, reason = "it is a thousand")]
        let size = (400.0, 10.0 * COUNT as f32);
        let mut rig = Rig::new(app, table, update, size);
        rig.carry_out(vec![Message::Listen]);
        rig.frame();
        if asks {
            passes().request_initial_tree();
            rig.frame();
            assert!(tree().nodes.len() > COUNT);
        }
        let from = Instant::now();
        for time in 0..TIMES {
            if what.ends_with("chosen") {
                rig.app.chosen = Chosen::one(format!("Letter {time}"));
            }
            rig.frame();
        }
        println!("{what}: {:?} for each picture", from.elapsed() / TIMES);
        NOTED.with_borrow_mut(|noted| noted.trees.clear());
    }
}
