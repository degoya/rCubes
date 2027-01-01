//! What a screen reader hears of a text with formats.

use std::any::Any;

use iced_core::keyboard::key::Named;
use iced_core::keyboard::{Key, Modifiers};
use iced_core::widget::Id;
use iced_core::widget::operation::{Operation, Outcome};
use iced_core::{Length, Rectangle, Theme};
use iced_runtime::Task;
use iced_widget::{column, scrollable, space};
use rcubes_test::{Element, Rig};

use super::doc::html_in::with_pictures;
use super::edit::Pos;
use super::{Action, Event, Link, Rich, editor};
use crate::access::{self, Looks, Node, Role};
use crate::focus::Window;
use crate::form::{Form, Submit};

struct App {
    rich: Rich,
    fixed: bool,
    /// It stands below so much room in a page that is scrolled.
    below: f32,
    zoom: u16,
    followed: Option<Link>,
}

type Tested = Rig<App, Event>;

fn view(app: &App) -> Element<'_, Event> {
    let text = editor("Letter", &app.rich)
        .on_event(|event| event)
        .read_only(app.fixed)
        .zoom(app.zoom)
        .hint(|link| {
            let warns = link.target.contains("other");
            let warning = format!("{} leads to {}", link.text, link.target);
            warns.then_some((warning, true)).into_iter().collect()
        })
        .height(200);
    if app.below > 0.0 {
        let room = space().height(app.below);
        return scrollable(column![room, text]).height(Length::Fill).into();
    }
    Window::new(text).into()
}

fn rig_with(html: &str, change: impl FnOnce(&mut App)) -> Tested {
    let mut app = App {
        rich: Rich::new(with_pictures(html, &|_| Some((60, 40))).0),
        fixed: false,
        below: 0.0,
        zoom: 100,
        followed: None,
    };
    change(&mut app);
    let update = |app: &mut App, event| {
        match event {
            Event::Act(action) => _ = app.rich.act(action),
            Event::Follow(link) => app.followed = Some(link),
            _ => {}
        }
        Task::none()
    };
    let mut rig = Rig::new(app, view, update, (400.0, 250.0));
    // The lines are known after the first picture.
    rig.picture(&Theme::Light, 1.0);
    rig
}

fn all(rig: &mut Tested) -> Vec<Node> {
    rig.result(access::tree()).expect("at once")
}

/// What is told of the text, without the field around it.
fn told(html: &str) -> Vec<Node> {
    let mut nodes = all(&mut rig_with(html, |_| {}));
    assert_eq!(nodes.remove(0).info.role, Role::Field, "the field is first");
    nodes
}

/// Role and label of each.
fn said(nodes: &[Node]) -> Vec<(Role, &str)> {
    let said = nodes.iter().map(|node| (node.info.role, &*node.info.label));
    said.collect()
}

fn one(nodes: &[Node], role: Role) -> &Node {
    let mut found = nodes.iter().filter(|node| node.info.role == role);
    let node = found.next().unwrap_or_else(|| panic!("no {role:?}"));
    assert!(found.next().is_none(), "more than one {role:?}");
    node
}

/// How the words `label` look.
fn look(nodes: &[Node], label: &str) -> Looks {
    let mut parts = nodes.iter().filter(|node| node.info.role == Role::Text);
    let part = parts.find(|node| node.info.label == label);
    part.unwrap_or_else(|| panic!("{label} is not told"))
        .info
        .state
        .looks
}

/// The field tells only the beginning of a long text. A paragraph may end just there.
#[test]
fn a_text_that_ends_at_the_limit_of_what_is_told_goes_on() {
    for letters in 998..=1001 {
        let html = format!("<p>{}</p><p>More</p>", "a".repeat(letters));
        let nodes = all(&mut rig_with(&html, |_| {}));
        let value = nodes[0].info.state.value.as_deref().unwrap_or_default();
        let told = letters.min(1000);
        assert!(value.starts_with(&"a".repeat(told)) && value.ends_with('…'));
        assert!(!value.contains("More"), "{letters}");
    }
}

#[test]
fn a_heading_says_its_level() {
    let nodes = told("<h2>Plan</h2><div>Text</div>");
    let heading = one(&nodes, Role::Heading);
    assert_eq!(heading.info.label, "Plan");
    assert_eq!(heading.info.state.level, Some(2));
    // The room below a heading is an empty line of the text.
    let wanted = [
        (Role::Heading, "Plan"),
        (Role::Text, "Plan"),
        (Role::Paragraph, ""),
        (Role::Paragraph, "Text"),
        (Role::Text, "Text"),
    ];
    assert_eq!(said(&nodes), wanted);
}

#[test]
fn an_item_says_its_number_and_how_deep_it_is() {
    let nodes = told("<ol><li>one</li><li>two<ul><li>inner</li></ul></li></ol>");
    let items = nodes.iter().filter(|node| node.info.role == Role::ListItem);
    let items: Vec<_> = items
        .map(|node| {
            let state = &node.info.state;
            (&*node.info.label, state.level, state.value.as_deref())
        })
        .collect();
    assert_eq!(
        items,
        [
            ("one", Some(1), Some("1.")),
            ("two", Some(1), Some("2.")),
            ("inner", Some(2), Some("\u{25e6}")),
        ]
    );
}

#[test]
fn a_quote_says_how_deep_it_is() {
    let nodes = told(
        "<div>mine</div><blockquote><div>theirs</div>\
         <blockquote><div>older</div></blockquote></blockquote>",
    );
    let words = ["mine", "theirs", "older"].map(|words| {
        let mut paragraphs = nodes.iter().filter(|one| one.info.role == Role::Paragraph);
        let paragraph = paragraphs.find(|one| one.info.label == words);
        paragraph.expect("told").info.state.quoted
    });
    assert_eq!(words, [0, 1, 2]);
}

#[test]
fn a_table_is_told_row_by_row_and_a_covered_cell_not_at_all() {
    let nodes = told(
        "<table border='1'><tr><td colspan='2'>top</td></tr>\
         <tr><td>left</td><td>right</td></tr></table>",
    );
    let grid = one(&nodes, Role::Grid).bounds;
    let place = |node: &Node| {
        (
            node.info.role,
            node.info.label.clone(),
            node.info.state.position,
        )
    };
    let cells = nodes
        .iter()
        .filter(|node| matches!(node.info.role, Role::Row | Role::GridCell));
    let cells: Vec<_> = cells.map(place).collect();
    let wanted = [
        (Role::Row, "", (1, 2)),
        (Role::GridCell, "top", (1, 2)),
        (Role::Row, "", (2, 2)),
        (Role::GridCell, "left", (1, 2)),
        (Role::GridCell, "right", (2, 2)),
    ];
    assert_eq!(
        cells,
        wanted.map(|(role, label, at)| (role, label.to_owned(), Some(at)))
    );
    let bounds = |label: &str| {
        let mut cells = nodes.iter().filter(|one| one.info.role == Role::GridCell);
        cells
            .find(|one| one.info.label == label)
            .expect("told")
            .bounds
    };
    let (top, left, right) = (bounds("top"), bounds("left"), bounds("right"));
    assert!((top.width - left.width - right.width).abs() < 1.0);
    assert!(right.x > left.x && left.y > top.y);
    for cell in [top, left, right] {
        assert!(cell.is_within(&grid.expand(0.5)), "{cell:?} in {grid:?}");
    }
}

#[test]
fn a_link_says_its_address() {
    let nodes = told("<div>See <a href='https://example.org/plan'>the plan</a> today</div>");
    let link = one(&nodes, Role::Link);
    assert_eq!(link.info.label, "the plan");
    assert_eq!(
        link.info.state.value.as_deref(),
        Some("https://example.org/plan")
    );
    assert_eq!(
        said(&nodes),
        [
            (Role::Paragraph, "See the plan today"),
            (Role::Text, "See "),
            (Role::Link, "the plan"),
            (Role::Text, " today"),
        ]
    );
}

#[test]
fn a_link_says_what_stands_beside_it() {
    let nodes = told(
        "<div><a href='https://other.test/'>go<b>od</b></a> <a href='https://example.test/'>x</a></div>",
    );
    let links = nodes.iter().filter(|node| node.info.role == Role::Link);
    let links: Vec<_> = links
        .map(|node| (&*node.info.label, node.info.description.as_deref()))
        .collect();
    // Each part has the words of the whole link.
    let warning = Some("good leads to https://other.test/");
    assert_eq!(links, [("go", warning), ("od", warning), ("x", None)]);
}

#[test]
fn a_picture_says_its_words_and_where_it_leads() {
    let nodes = told(
        "<div>before <a href='https://example.org/'><img src='cid:a@image' alt='A garden'></a> \
         after</div>",
    );
    let picture = one(&nodes, Role::Image);
    assert_eq!(picture.info.label, "A garden");
    assert_eq!(
        picture.info.state.value.as_deref(),
        Some("https://example.org/")
    );
    assert!((picture.bounds.width - 60.0).abs() < 0.5, "{picture:?}");
    // Without words it is a picture all the same.
    let nodes = told("<div><img src='cid:a@image'></div>");
    assert_eq!(one(&nodes, Role::Image).info.label, "");
}

#[test]
fn bold_words_say_so() {
    let nodes = told("<div>a <b>word</b> b</div>");
    assert!(look(&nodes, "word").bold);
    assert_eq!(look(&nodes, "a "), Looks::default());
}

#[test]
fn italic_words_say_so() {
    assert!(look(&told("<div>a <i>word</i></div>"), "word").italic);
}

#[test]
fn underlined_words_say_so() {
    assert!(look(&told("<div>a <u>word</u></div>"), "word").underline);
}

#[test]
fn struck_words_say_so() {
    assert!(look(&told("<div>a <s>word</s></div>"), "word").strike);
}

#[test]
fn letters_above_and_below_the_line_say_so() {
    let nodes = told("<div>x<sup>2</sup> H<sub>3</sub></div>");
    assert!(look(&nodes, "2").superscript);
    assert!(look(&nodes, "3").subscript);
}

#[test]
fn a_colour_alone_is_no_part_of_its_own() {
    let nodes = told("<div>one <span style='color:#aa0000'>two</span> three</div>");
    let wanted = [
        (Role::Paragraph, "one two three"),
        (Role::Text, "one two three"),
    ];
    assert_eq!(said(&nodes), wanted);
}

#[test]
fn a_line_and_an_empty_paragraph_are_there() {
    let nodes = told("<div>up</div><hr><div><br></div><div>down</div>");
    let wanted = [
        (Role::Paragraph, "up"),
        (Role::Text, "up"),
        (Role::Separator, ""),
        (Role::Paragraph, ""),
        (Role::Paragraph, "down"),
        (Role::Text, "down"),
    ];
    assert_eq!(said(&nodes), wanted);
}

/// Every line of the screen is told, and nothing of the text is lost or told twice.
#[test]
fn the_parts_of_a_paragraph_are_its_lines() {
    let words = "Gr\u{fc}ne <b>B\u{e4}ume</b> im Garten ".repeat(20);
    let nodes = told(&format!("<div>{words}</div>"));
    let paragraph = one(&nodes, Role::Paragraph);
    let parts: Vec<&Node> = nodes
        .iter()
        .filter(|one| one.info.role == Role::Text)
        .collect();
    let text: String = parts.iter().map(|part| &*part.info.label).collect();
    assert_eq!(text, paragraph.info.label);
    let mut tops: Vec<f32> = parts.iter().map(|part| part.bounds.y).collect();
    assert!(tops.is_sorted());
    tops.dedup();
    assert!(tops.len() > 3, "{tops:?}");
    for part in parts {
        assert!(
            part.bounds.is_within(&paragraph.bounds.expand(1.0)),
            "{part:?}"
        );
    }
}

/// Where the letters of `label` are, by the caret before and behind them.
fn drawn(rig: &Tested, from: usize, to: usize) -> Rectangle {
    let view = rig.app.rich.view();
    let (start, end) = (view.caret(Pos::new(0, from)), view.caret(Pos::new(0, to)));
    Rectangle {
        width: end.x - start.x,
        ..start
    }
}

#[test]
fn a_part_stands_where_it_is_drawn_at_every_zoom() {
    for zoom in [100, 200] {
        let mut rig = rig_with("<div>one <b>two</b> three</div>", |app| app.zoom = zoom);
        let nodes = all(&mut rig);
        let part = nodes.iter().find(|one| one.info.label == "two");
        let part = part.expect("told").bounds;
        let (drawn, zoom) = (drawn(&rig, 4, 7), f32::from(zoom) / 100.0);
        assert!((part.width - drawn.width * zoom).abs() < 1.0, "{part:?}");
        let pad = part.x - drawn.x * zoom;
        assert!((0.0..20.0).contains(&pad), "{part:?} {drawn:?}");
    }
}

#[test]
fn a_scrolled_text_and_a_scrolled_page_move_the_places() {
    let html = "<div>line</div>".repeat(40);
    let mut rig = rig_with(&html, |_| {});
    let first = |rig: &mut Tested| all(rig)[1].bounds.y;
    let before = first(&mut rig);
    rig.app.rich.act(Action::Scroll(50.0));
    rig.frame();
    assert!((before - first(&mut rig) - 50.0).abs() < 0.5);
    let mut rig = rig_with(&html, |app| app.below = 300.0);
    let nodes = all(&mut rig);
    let (field, first) = (nodes[0].bounds, nodes[1].bounds);
    assert!(first.is_within(&field), "{first:?} in {field:?}");
}

#[test]
fn the_paragraph_with_the_caret_has_the_keys_also_when_nobody_may_write() {
    for fixed in [false, true] {
        let mut rig = rig_with("<div>one</div><div>two</div>", |app| app.fixed = fixed);
        let focused = |rig: &mut Tested| -> Vec<(Role, String)> {
            let nodes = all(rig).into_iter().filter(|node| node.focused);
            nodes
                .map(|node| (node.info.role, node.info.label))
                .collect()
        };
        assert_eq!(focused(&mut rig), []);
        rig.named(Named::Tab);
        rig.named(Named::ArrowDown);
        let wanted = [(Role::Field, "Letter"), (Role::Paragraph, "two")];
        assert_eq!(
            focused(&mut rig),
            wanted.map(|(role, label)| (role, label.to_owned()))
        );
    }
}

/// Before the first picture the lines are not known, but the words are.
#[test]
fn the_words_are_told_before_the_first_picture() {
    let app = App {
        rich: Rich::new(with_pictures("<h1>Plan</h1>", &|_| None).0),
        fixed: false,
        below: 0.0,
        zoom: 100,
        followed: None,
    };
    let mut rig: Tested = Rig::new(app, view, |_, _| Task::none(), (400.0, 250.0));
    let nodes = all(&mut rig);
    assert_eq!(one(&nodes, Role::Heading).info.label, "Plan");
    assert_eq!(one(&nodes, Role::Text).info.label, "Plan");
}

/// A long text is worked out for whoever asks for it, and not each time that a key looks for the
/// focus.
#[test]
fn nobody_else_hears_the_text() {
    #[derive(Default)]
    struct Count(usize);

    impl Operation<usize> for Count {
        fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation<usize>)) {
            visit(self);
        }

        fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
            self.0 += usize::from(state.is::<Node>());
        }

        fn finish(&self) -> Outcome<usize> {
            Outcome::Some(self.0)
        }
    }

    let mut rig = rig_with("<div>Plan</div><div>Text</div>", |_| {});
    assert_eq!(rig.result(Count::default()), Some(1), "the field alone");
    assert_eq!(all(&mut rig).len(), 5);
}

/// The arrows lead into a link and Alt+Enter opens it, also when nobody may write.
#[test]
fn a_link_is_reached_with_the_keyboard() {
    for fixed in [false, true] {
        let html = "<div>See <a href='https://example.org/plan'>the plan</a></div>";
        let mut rig = rig_with(html, |app| app.fixed = fixed);
        rig.named(Named::Tab);
        for _ in 0..6 {
            rig.named(Named::ArrowRight);
        }
        // Option and Enter on a Mac.
        rig.press(Key::Named(Named::Enter), Modifiers::ALT);
        let link = rig.app.followed.clone().expect("opened");
        assert_eq!(
            (&*link.text, &*link.target),
            ("the plan", "https://example.org/plan")
        );
    }
}

type InForm = (Rich, Form<(), ()>);

fn in_form((rich, form): &InForm) -> Element<'_, Option<Event>> {
    let text = editor("Letter", rich).on_event(Some).height(200);
    Window::new(form.part(&(), text, None).says_error()).into()
}

#[test]
fn an_error_of_a_form_is_told_with_the_text_and_not_with_its_first_line() {
    let rich = Rich::new(with_pictures("<p>one</p><p>two</p>", &|_| None).0);
    let mut form = Form::new(());
    assert_eq!(form.submit([((), Some("too short"))]), Submit::Wrong(()));
    let mut rig = Rig::new((rich, form), in_form, |_, _| Task::none(), (400.0, 250.0));
    // The lines are known after the first picture.
    rig.picture(&Theme::Light, 1.0);
    let nodes = rig.result(access::tree()).expect("at once");
    assert!(nodes.iter().any(|node| node.info.role == Role::Paragraph));
    let wrong: Vec<_> = nodes
        .iter()
        .filter(|node| node.info.state.invalid)
        .map(|node| (node.info.role, node.info.description.as_deref()))
        .collect();
    assert_eq!(wrong, [(Role::Field, Some("too short"))]);
}

/// A text of 10 000 words, told whole, and what any other operation costs:
/// `cargo test --release -p rcubes --all-features --lib rich::told_tests::measure -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn measure() {
    use std::time::Instant;
    for each in [80, 400, 2_500] {
        let words = "<b>gr\u{fc}n</b> garden and garden and ".repeat(each / 5);
        let html = format!("<p>{words}</p>").repeat(10_000 / each);
        let mut rig = rig_with(&html, |_| {});
        let mut middle = |run: &mut dyn FnMut(&mut Tested) -> usize| {
            let mut count = 0;
            let mut times: Vec<_> = (0..50)
                .map(|_| {
                    let started = Instant::now();
                    count = run(&mut rig);
                    started.elapsed()
                })
                .collect();
            times.sort();
            (times[25], times[47], count)
        };
        let told = middle(&mut |rig| all(rig).len());
        let other = middle(&mut |rig| {
            use iced_core::widget::operation::focusable::count;
            rig.result(count()).map_or(0, |count| count.total)
        });
        println!("paragraphs of {each} words: told {told:?}, another operation {other:?}");
    }
}
