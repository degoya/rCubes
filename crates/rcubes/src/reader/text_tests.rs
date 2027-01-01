//! What a reader hears of a text with formats, and of what came later than the bridge.

use std::time::Instant;

use accesskit::{
    Action, ActionData, ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, Live,
    Node, NodeId, Role as Is, TextPosition, TreeId, VerticalOffset,
};
use iced_core::keyboard::key::Named;
use iced_core::mouse::Button;
use iced_runtime::Task;
use iced_widget::{column, container};
use rcubes_test::{Element, Rig};

use super::tests::{passes, tree};
use super::{listen, system::NOTED};
use crate::float::{Entry, Menu, Select, Typed};
use crate::focus;
use crate::form::Form;
use crate::input::{EditMenu, EditWords, checkbox, field};
use crate::look;
use crate::notice::{Amount, Pane, Progress, Toast, Toasts};
use crate::rich::doc::html_in::with_pictures;
use crate::rich::edit::{Change, Pos, Switch};
use crate::rich::{self, Event, Link, Rich, editor};
use crate::theme::Density;

struct App {
    rich: Rich,
    form: Form<Key, ()>,
    name: String,
    failed: bool,
    /// What the program says of a link.
    about: &'static str,
    toasts: Toasts<()>,
    typed: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Agreed,
    Kind,
    Text,
}

#[derive(Debug, Clone)]
enum Message {
    Listen,
    Text(Event),
    Name(String),
    Typed(Typed),
    Else,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Listen => return listen(),
        Message::Text(Event::Act(action)) => _ = app.rich.act(action),
        Message::Name(name) => app.name = name,
        Message::Typed(typed) => typed.change(&mut app.typed),
        Message::Text(_) | Message::Else => {}
    }
    Task::none()
}

fn text(app: &App) -> Element<'_, Message> {
    let about = |_: &Link| vec![(app.about.to_owned(), false)];
    let mut text = editor("Letter", &app.rich).on_event(Message::Text);
    if !app.about.is_empty() {
        text = text.hint(about);
    }
    super::Window::new(focus::Window::new(text.height(200)), "Notes").into()
}

fn rest(app: &App) -> Element<'_, Message> {
    fn part<'a>(
        app: &App,
        key: Key,
        content: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let part = app.form.part(&key, content, Message::Else);
        part.says_error().into()
    }

    let menu = EditMenu::new(EditWords {
        name: "Edit".into(),
        undo: "Undo".into(),
        redo: "Redo".into(),
        cut: "Cut".into(),
        copy: "Copy".into(),
        paste: "Paste".into(),
        delete: "Delete".into(),
        select_all: "Select all".into(),
    });
    let agreed = checkbox("Agreed", false, Some(Message::Else));
    let kind = Select::new("Kind", ["One", "Two"], None::<&str>, |_| Message::Else);
    let letter = editor("Letter", &app.rich).on_event(Message::Text);
    let pane: Element<'_, Message> = if app.failed {
        Pane::failed("Not loaded.").reason("No network.").into()
    } else {
        Pane::empty("Nothing here.").into()
    };
    let page = column![
        field("Name", &app.name).on_input(Message::Name),
        part(app, Key::Agreed, agreed),
        part(app, Key::Kind, kind),
        part(app, Key::Text, letter.height(100)),
        container(pane).height(150),
        Progress::new("Copying", Amount::Unknown).still(true),
    ];
    super::Window::new(focus::Window::new(page).field_menu(&menu), "Notes").into()
}

type Tested = Rig<App, Message>;

fn asked(html: &str, view: fn(&App) -> Element<'_, Message>) -> Tested {
    let app = App {
        rich: Rich::new(with_pictures(html, &|_| Some((60, 40))).0),
        form: Form::new(()),
        name: "Ada".into(),
        failed: false,
        about: "",
        toasts: Toasts::default(),
        typed: String::new(),
    };
    NOTED.take();
    let mut rig = Rig::new(app, view, update, (400.0, 700.0));
    // The lines are known after the first picture.
    rig.picture(&iced_core::Theme::Light, 1.0);
    rig.carry_out(vec![Message::Listen]);
    rig.frame();
    passes().request_initial_tree();
    rig.frame();
    rig
}

fn wish_for(rig: &mut Tested, id: NodeId, action: Action) {
    passes().do_action(ActionRequest {
        action,
        target_tree: TreeId::ROOT,
        target_node: id,
        data: None,
    });
    for _ in 0..4 {
        rig.frame();
    }
}

fn all(role: Is) -> Vec<(NodeId, Node)> {
    let nodes = tree().nodes.into_iter();
    nodes.filter(|(_, node)| node.role() == role).collect()
}

fn one(role: Is) -> (NodeId, Node) {
    let mut found = all(role);
    assert_eq!(found.len(), 1, "one {role:?}");
    found.remove(0)
}

fn labelled(role: Is, label: &str) -> (NodeId, Node) {
    let mut found = all(role).into_iter();
    let found = found.find(|(_, node)| node.label() == Some(label));
    found.unwrap_or_else(|| panic!("no {role:?} {label}"))
}

/// The run with these letters.
fn letters(words: &str) -> (NodeId, Node) {
    let mut found = all(Is::TextRun).into_iter();
    let found = found.find(|(_, node)| node.value() == Some(words));
    found.unwrap_or_else(|| panic!("no letters {words:?}"))
}

fn node(id: NodeId) -> Node {
    let mut nodes = tree().nodes.into_iter();
    nodes.find(|(own, _)| *own == id).expect("a node").1
}

/// All letters below one, in their order.
fn spelt(id: NodeId) -> String {
    let node = node(id);
    if node.role() == Is::TextRun {
        return node.value().unwrap_or_default().to_owned();
    }
    node.children().iter().map(|id| spelt(*id)).collect()
}

#[test]
fn words_say_how_they_look() {
    let _rig = asked(
        "<div>so <b>bold</b> <i>slanted</i> <u>under</u> <s>through</s> <sup>up</sup> <sub>down</sub></div>",
        text,
    );
    let plain = letters("so ").1;
    assert_eq!(plain.font_weight(), None);
    assert!(!plain.is_italic() && plain.underline().is_none());
    assert!(plain.strikethrough().is_none() && plain.vertical_offset().is_none());
    assert_eq!(letters("bold").1.font_weight(), Some(700.0));
    assert!(letters("slanted").1.is_italic());
    assert!(letters("under").1.underline().is_some());
    assert!(letters("through").1.strikethrough().is_some());
    let raised = |words| letters(words).1.vertical_offset();
    assert_eq!(raised("up"), Some(VerticalOffset::Superscript));
    // It is the last part, and no paragraph follows.
    assert_eq!(raised("down"), Some(VerticalOffset::Subscript));
}

#[test]
fn a_heading_an_item_a_link_a_picture_and_a_line_say_what_they_are() {
    let _rig = asked(
        "<h2>Plan</h2><ol><li>one<ul><li>deep</li></ul></li></ol><hr>\
         <div><a href=\"https://example.org/a\">there</a><img src=\"cid:a\" alt=\"A boat\"></div>",
        text,
    );
    // It counts from 0 there.
    assert_eq!(labelled(Is::Heading, "Plan").1.level(), Some(1));
    let (item, deep) = (
        labelled(Is::ListItem, "one").1,
        labelled(Is::ListItem, "deep").1,
    );
    assert_eq!((item.level(), deep.level()), (Some(0), Some(1)));
    let mark = node(item.children()[0]);
    assert_eq!((mark.role(), mark.label()), (Is::ListMarker, Some("1.")));
    one(Is::Splitter);
    let (link, told) = labelled(Is::Link, "there");
    assert_eq!(told.url(), Some("https://example.org/a"));
    assert_eq!(spelt(link), "there");
    labelled(Is::Image, "A boat");
}

#[test]
fn quotes_hold_their_paragraphs() {
    let _rig = asked(
        "<div>me</div><blockquote><div>you</div><div>too</div><blockquote><div>she</div></blockquote></blockquote>\
         <div>end</div>",
        text,
    );
    let quotes = all(Is::Blockquote);
    assert_eq!(quotes.len(), 2);
    let holds = |quote: usize, words| {
        let (id, _) = labelled(Is::Paragraph, words);
        quotes[quote].1.children().contains(&id)
    };
    assert!(holds(0, "you") && holds(0, "too") && !holds(0, "me") && !holds(0, "end"));
    assert!(holds(1, "she") && quotes[0].1.children().contains(&quotes[1].0));
}

#[test]
fn a_table_says_its_rows_and_columns() {
    let _rig = asked(
        "<table><tr><td>a</td><td>b</td></tr><tr><td>c</td><td>d</td></tr></table>",
        text,
    );
    let (_, table) = one(Is::Table);
    assert_eq!(
        (table.row_count(), table.column_count()),
        (Some(2), Some(2))
    );
    let row = node(table.children()[1]);
    assert_eq!((row.role(), row.row_index()), (Is::Row, Some(1)));
    assert_eq!(row.row_index_text(), Some("2"));
    let cell = node(row.children()[0]);
    assert_eq!((cell.role(), cell.label()), (Is::Cell, Some("c")));
    assert_eq!((cell.row_index(), cell.column_index()), (Some(1), Some(0)));
    assert_eq!(cell.row_index_text(), Some("2"));
    assert_eq!(cell.column_index_text(), Some("1"));
}

#[test]
fn a_text_is_told_once_and_is_no_button() {
    let mut rig = asked(
        "<div>so <b>bold</b></div><div><br></div><div>end</div>",
        text,
    );
    let (id, field) = one(Is::MultilineTextInput);
    assert_eq!(field.value(), None);
    assert!(!field.supports_action(Action::SetValue));
    assert_eq!(spelt(id), "so bold\n\nend");
    let (id, paragraph) = labelled(Is::Paragraph, "so bold");
    assert!(!paragraph.supports_action(Action::Click) && !paragraph.supports_action(Action::Focus));
    let before = rig.app.rich.editor().selection();
    wish_for(&mut rig, id, Action::Click);
    assert_eq!(rig.app.rich.editor().selection(), before);
    // Parts of one line go on, and a paragraph ends its line.
    let (so, first) = letters("so ");
    let (bold, second) = letters("bold\n");
    assert_eq!(
        (first.next_on_line(), second.previous_on_line()),
        (Some(bold), Some(so))
    );
    assert_eq!(second.next_on_line(), None);
}

#[test]
fn the_caret_in_a_text_is_told() {
    let mut rig = asked("<div>so <b>b\u{f6}ld</b></div><div>end</div>", text);
    let (id, field) = one(Is::MultilineTextInput);
    assert!(field.text_selection().is_none(), "the keys are elsewhere");
    rig.named(Named::Tab);
    assert_eq!(tree().focus, id, "the field, and not a paragraph of it");
    let select = rich::Action::Select(Pos::new(0, 1), Pos::new(0, 6));
    rig.app.rich.act(select);
    rig.frame();
    let selection = *one(Is::MultilineTextInput)
        .1
        .text_selection()
        .expect("a caret");
    let place = |at: TextPosition| (at.node, at.character_index);
    // Six bytes are five letters, two of them in the second run.
    assert_eq!(place(selection.anchor), (letters("so ").0, 1));
    assert_eq!(place(selection.focus), (letters("b\u{f6}ld\n").0, 2));
}

/// A long text is not gone through again while it stays, and another one that is as long is not taken for it.
#[test]
fn a_text_that_stays_is_told_once_and_another_one_anew() {
    let mut rig = asked("<div>one</div>", text);
    let times = || NOTED.with_borrow(|noted| noted.trees.len());
    let before = times();
    rig.frame();
    rig.frame();
    assert_eq!(times(), before);
    rig.app.rich = Rich::new(with_pictures("<div>two</div>", &|_| None).0);
    rig.frame();
    labelled(Is::Paragraph, "two");
    assert_eq!(spelt(one(Is::MultilineTextInput).0), "two");
    // A program goes to and fro between two that were both seen, and only the words tell them apart.
    let mut other = Rich::new(with_pictures("<div>six</div>", &|_| None).0);
    for words in ["six", "two", "six", "two"] {
        std::mem::swap(&mut rig.app.rich, &mut other);
        rig.picture(&iced_core::Theme::Light, 1.0);
        rig.frame();
        assert_eq!(spelt(one(Is::MultilineTextInput).0), words);
    }
}

/// Neither the caret nor the lines are other ones than before.
#[test]
fn another_look_of_the_same_words_is_told() {
    let mut rig = asked("<div>word</div>", text);
    let select = rich::Action::Select(Pos::new(0, 0), Pos::new(0, 4));
    rig.app.rich.act(select);
    rig.frame();
    assert_eq!(letters("word").1.font_weight(), None);
    rig.app
        .rich
        .act(rich::Action::Change(Change::Switch(Switch::Bold)));
    rig.frame();
    assert_eq!(letters("word").1.font_weight(), Some(700.0));
}

/// Its letters may go to the caret, but not over all that is there with its formats.
#[test]
fn a_reader_does_not_replace_all_of_a_text() {
    let mut rig = asked("<div>so <b>bold</b></div>", text);
    let (id, _) = one(Is::MultilineTextInput);
    passes().do_action(ActionRequest {
        action: Action::SetValue,
        target_tree: TreeId::ROOT,
        target_node: id,
        data: Some(ActionData::Value("plain".into())),
    });
    rig.frame();
    rig.frame();
    assert_eq!(spelt(one(Is::MultilineTextInput).0), "so bold");
}

/// The text itself stays as it is while the page around it scrolls.
#[test]
fn a_text_that_scrolls_with_its_page_is_told_at_its_new_place() {
    fn page(app: &App) -> Element<'_, Message> {
        let letter = editor("Letter", &app.rich).on_event(Message::Text);
        let page = column![letter.height(200), iced_widget::Space::new().height(2000)];
        let page = iced_widget::scrollable(page);
        super::Window::new(focus::Window::new(page), "Notes").into()
    }
    let mut rig = asked("<div>words</div>", page);
    let top = || {
        let (_, words) = labelled(Is::Paragraph, "words");
        words.bounds().expect("a place").y0
    };
    let before = top();
    rig.wheel(iced_core::Point::new(200.0, 500.0), -100.0);
    rig.frame();
    assert!(top() < before, "{} and before {before}", top());
}

#[test]
fn a_paragraph_keeps_its_name_while_somebody_writes_in_it() {
    let mut rig = asked("<div>one</div><div>two</div>", text);
    let before = labelled(Is::Paragraph, "one").0;
    rig.named(Named::Tab);
    rig.write("x");
    rig.frame();
    assert_eq!(labelled(Is::Paragraph, "xone").0, before);
}

#[test]
fn a_paragraph_out_of_sight_scrolls_into_it() {
    let html: String = (0..60).map(|at| format!("<div>line {at}</div>")).collect();
    let mut rig = asked(&html, text);
    let (id, last) = labelled(Is::Paragraph, "line 59");
    assert!(last.bounds().expect("a place").y0 > 200.0);
    assert!(last.supports_action(Action::ScrollIntoView));
    wish_for(&mut rig, id, Action::ScrollIntoView);
    let bounds = labelled(Is::Paragraph, "line 59").1.bounds();
    assert!(bounds.expect("a place").y1 <= 200.0, "{bounds:?}");
}

#[test]
fn a_form_says_what_is_wrong_with_each_control() {
    let mut rig = asked("<div>words</div>", rest);
    let rules = |why| [(Key::Agreed, why), (Key::Kind, why), (Key::Text, why)];
    for key in [Key::Agreed, Key::Kind, Key::Text] {
        rig.app.form.left(&key, rules(Some("Not yet.")));
    }
    rig.frame();
    for role in [Is::CheckBox, Is::ComboBox, Is::MultilineTextInput] {
        let (_, node) = one(role);
        assert!(node.invalid().is_some(), "{role:?}");
        assert_eq!(node.description(), Some("Not yet."), "{role:?}");
    }
    let said = all(Is::Status);
    let said = said
        .iter()
        .filter(|(_, node)| node.label() == Some("Not yet."));
    assert_eq!(said.count(), 3);
    assert_eq!(labelled(Is::Paragraph, "words").1.description(), None);
}

#[test]
fn a_pane_says_why_and_a_bar_at_rest_is_still_one() {
    let mut rig = asked("", rest);
    let empty = labelled(Is::Status, "Nothing here.").0;
    rig.app.failed = true;
    rig.frame();
    // The reason is said with it: a reader is given only the label when words come.
    let (failed, node) = labelled(Is::Status, "Not loaded.\nNo network.");
    assert_eq!((failed, node.live()), (empty, Some(Live::Polite)));
    assert_eq!(node.description(), None);
    labelled(Is::ProgressIndicator, "Copying");
}

#[test]
fn the_menu_of_a_field_is_read_and_used() {
    let mut rig = asked("", rest);
    let place = labelled(Is::TextInput, "Name").1.bounds().expect("a place");
    #[expect(clippy::cast_possible_truncation, reason = "a place in a small window")]
    let place = iced_core::Point::new(place.x0 as f32 + 20.0, place.y1 as f32 - 8.0);
    rig.hold(place, Button::Right);
    rig.let_go(Button::Right);
    rig.frame();
    let (menu, _) = labelled(Is::Menu, "Edit");
    let (all, node) = labelled(Is::MenuItem, "Select all");
    assert!(self::node(menu).children().contains(&all));
    assert!(node.supports_action(Action::Click));
    assert!(labelled(Is::MenuItem, "Undo").1.is_disabled());
    wish_for(&mut rig, all, Action::Click);
    assert!(self::all(Is::Menu).is_empty(), "it is closed");
    rig.write("Mia");
    assert_eq!(rig.app.name, "Mia");
}

/// The menu lies over what may lie over the page itself.
#[cfg(all(feature = "knob", feature = "ribbon"))]
#[test]
fn the_menu_of_a_field_in_another_block_is_read_and_used() {
    use crate::chips::{Chip, Chips};
    use crate::float::Combo;
    use crate::icon::Icon;
    use crate::input::{Numbers, Separators, edit_menu::english, knob};
    use crate::ribbon::{Command, Loose, State, Typing};

    fn page<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
        let window = focus::Window::new(content).field_menu(&english());
        super::Window::new(window, "Notes").into()
    }
    fn combo(_: &App) -> Element<'_, Message> {
        const FONTS: [&str; 2] = ["Arial", "Serif"];
        page(Combo::new("Font", FONTS.as_slice(), None::<&str>, |_| {
            Message::Else
        }))
    }
    fn chips(app: &App) -> Element<'_, Message> {
        page(Chips::new(
            "Labels",
            vec![Chip::new("Home")],
            &app.name,
            |_| Message::Else,
        ))
    }
    fn number(_: &App) -> Element<'_, Message> {
        let numbers = Numbers::new(Separators::ENGLISH);
        let depth = knob("Depth", 70.0, 0.0..=100.0, "70").on_change(|_| Message::Else);
        page(depth.typed("Depth in percent", numbers))
    }
    fn ribbon(app: &App) -> Element<'_, Message> {
        let find = Command::new("find", "Find", Icon::Search, None)
            .field(120.0, "")
            .typing(Typing::new(app.name.clone(), Message::Name));
        page(Loose::new(find, &State::new(()), |_| Message::Else))
    }

    for view in [combo, chips, number, ribbon] {
        let mut rig = asked("", view);
        let fields = tree().nodes.into_iter();
        let mut fields =
            fields.filter(|(_, node)| matches!(node.role(), Is::TextInput | Is::ComboBox));
        let (_, field) = fields.next().expect("a field");
        let what = field.label().unwrap_or_default();
        let place = field.bounds().expect("a place");
        #[expect(clippy::cast_possible_truncation, reason = "a place in a small window")]
        let place = iced_core::Point::new(
            f64::midpoint(place.x0, place.x1) as f32,
            f64::midpoint(place.y0, place.y1) as f32,
        );
        // Of an empty field the menu can do nothing.
        rig.click(place);
        rig.write("A");
        rig.hold(place, Button::Right);
        rig.let_go(Button::Right);
        rig.frame();
        let (menu, _) = one(Is::Menu);
        assert_eq!(
            node(menu).children().len(),
            all(Is::MenuItem).len(),
            "{what}"
        );
        assert!(all(Is::MenuItem).len() >= 7, "{what}");
        rig.named(Named::ArrowDown);
        rig.frame();
        assert_eq!(node(tree().focus).role(), Is::MenuItem, "{what}");
        let (entry, _) = labelled(Is::MenuItem, "Select all");
        wish_for(&mut rig, entry, Action::Click);
        assert!(all(Is::Menu).is_empty(), "{what}");
    }
}

#[test]
fn a_link_tells_what_the_program_says_of_it() {
    let mut rig = asked("<div><a href=\"https://example.org\">there</a></div>", text);
    assert_eq!(labelled(Is::Link, "there").1.description(), None);
    // Nothing in the text changes, only what is said of it.
    for about in ["Elsewhere", "Not safe"] {
        rig.app.about = about;
        rig.frame();
        assert_eq!(labelled(Is::Link, "there").1.description(), Some(about));
    }
}

#[test]
fn a_toast_with_a_look_of_its_own_is_announced_too_and_the_next_one_takes_its_place() {
    use iced_widget::{stack, text};
    fn view(app: &App) -> Element<'_, Message> {
        let toasts = app.toasts.look(look::Toasts::default().widest(200.0));
        let toast = toasts.view("Close", Density::Normal, |_| Message::Else);
        super::Window::new(focus::Window::new(stack![text("Page"), toast]), "Notes").into()
    }
    let mut rig = asked("", view);
    for words in ["Moved.", "Deleted."] {
        rig.app.toasts.replace(Toast::new(words), Instant::now());
        rig.frame();
        let (_, said) = one(Is::Status);
        assert_eq!(
            (said.label(), said.live()),
            (Some(words), Some(Live::Polite))
        );
    }
    labelled(Is::Button, "Close");
}

#[test]
fn a_menu_that_searches_tells_what_was_typed_and_where_the_keyboard_is() {
    fn view(app: &App) -> Element<'_, Message> {
        let names = ["Open", "Print", "Paste"].into_iter();
        let fits = names.filter(|name| name.to_lowercase().contains(&app.typed));
        let items = fits.map(|name| Entry::new(name, Some(Message::Else)).into());
        let items = Some(items.collect());
        let menu = Menu::new(iced_widget::text("Here"), "Commands", items, Message::Else)
            .on_type(app.typed.clone(), Message::Typed);
        super::Window::new(focus::Window::new(menu), "Notes").into()
    }
    let mut rig = asked("", view);
    rig.write("p");
    rig.write("a");
    rig.frame();
    assert_eq!(labelled(Is::Menu, "Commands").1.value(), Some("pa"));
    assert_eq!(all(Is::MenuItem).len(), 1);
    assert_eq!(tree().focus, labelled(Is::MenuItem, "Paste").0);
}

/// What a text of 10,000 words costs. See `what_a_picture_costs`.
#[test]
#[ignore = "it measures"]
fn what_a_long_text_costs() {
    const TIMES: u32 = 50;
    let words = "some words <b>of a</b> long text ".repeat(7);
    let html: String = (0..204).map(|_| format!("<div>{words}</div>")).collect();
    for (what, asks, writes) in [
        ("without a reader", false, false),
        ("nothing new", true, false),
        ("somebody writes", true, true),
    ] {
        let mut rig = asked(&html, text);
        if !asks {
            passes().deactivate_accessibility();
        }
        rig.named(Named::Tab);
        let from = Instant::now();
        for _ in 0..TIMES {
            if writes {
                rig.app.rich.act(rich::Action::Insert("x".into()));
            }
            rig.frame();
        }
        println!("{what}: {:?} for each picture", from.elapsed() / TIMES);
    }
}
