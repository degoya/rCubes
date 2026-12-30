use iced_core::keyboard::key::Named;
use iced_core::{Event, Theme, touch};
use iced_runtime::Task;
use rcubes_test::{Element, Rig};

use super::{Sign, state, status_bar};
use crate::access::{Node, Role};
use crate::focus::Window;
use crate::icon::{self, Icon};
use crate::input::{Kind as Of, button, icon_button};
use crate::notice::Kind;
use crate::theme::Density;

const LONG: &str = "Connected to the archive of the department, 1204 files, 17 of them are new";

struct App {
    sign: Sign,
    filter: bool,
    middle: bool,
    said: Vec<&'static str>,
}

type Tested = Rig<App, &'static str>;

fn quiet(words: &'static str) -> Element<'static, &'static str> {
    let one = button(words, Some(words)).kind(Of::Quiet);
    one.density(Density::Compact).into()
}

fn view(app: &App) -> Element<'_, &'static str> {
    let bar = status_bar("Status", app.sign.clone());
    let bar = if app.filter {
        bar.before(quiet("Filtered"))
    } else {
        bar
    };
    let bar = if app.middle {
        bar.middle(quiet("1920 x 1080"))
            .middle(quiet("30 a second"))
    } else {
        bar
    };
    let sign = |sign, name| icon_button(sign, name, Some(name)).density(Density::Compact);
    let zoom = iced_widget::row![
        sign(Icon::Collapse, "Smaller"),
        "100 %",
        sign(Icon::Add, "Larger")
    ];
    let bar = bar
        .beside("Preview")
        .part(quiet("3 tasks"))
        .part(zoom.spacing(4).align_y(iced_core::Alignment::Center));
    let page = iced_widget::Space::new().height(iced_core::Length::Fill);
    Window::new(iced_widget::column![page, quiet("Page"), bar]).into()
}

fn rig(sign: impl Into<Sign>, size: (f32, f32)) -> Tested {
    rcubes_test::load_font(icon::FONT);
    let app = App {
        sign: sign.into(),
        filter: true,
        middle: false,
        said: Vec::new(),
    };
    let update = |app: &mut App, words| {
        app.said.push(words);
        Task::none()
    };
    Rig::new(app, view, update, size)
}

fn nodes(rig: &mut Tested) -> Vec<Node> {
    rig.result(crate::access::tree()).expect("at once")
}

#[track_caller]
fn node(rig: &mut Tested, label: &str) -> Node {
    let found = nodes(rig).into_iter().find(|node| node.info.label == label);
    found.unwrap_or_else(|| panic!("no {label}"))
}

fn focused(rig: &mut Tested) -> Option<String> {
    let found = nodes(rig).into_iter().find(|node| node.focused);
    found.map(|node| node.info.label)
}

/// At every width: nothing leaves the window, nothing lies on another, and what can be pressed is whole.
#[test]
fn the_words_give_way_and_the_parts_stay_whole() {
    let whole = {
        let mut rig = rig(LONG, (2000.0, 200.0));
        ["Filtered", "3 tasks", "Smaller", "Larger"]
            .map(|label| node(&mut rig, label).bounds.size())
    };
    let mut lines = Vec::new();
    for width in (130..=1200).step_by(4) {
        let width = width as f32;
        let mut rig = rig(state(Kind::Success, LONG), (width, 240.0));
        let parts = ["Filtered", LONG, "3 tasks", "Smaller", "Larger"];
        let parts = parts.map(|label| node(&mut rig, label).bounds);
        for (nth, one) in parts.iter().enumerate() {
            let (right, end) = (one.x + one.width, one.y + one.height);
            assert!(right <= width + 0.5 && end <= 240.5, "{width}: {one:?}");
            for other in &parts[nth + 1..] {
                let both = one.intersection(other).filter(|both| both.width > 0.5);
                assert!(both.is_none(), "{width}: {one:?} and {other:?}");
            }
        }
        let sizes = [0, 2, 3, 4].map(|at: usize| parts[at].size());
        assert_eq!(sizes, whole, "{width}");
        let one_line = parts[1].center_y() - parts[2].center_y();
        lines.push(one_line.abs() < 2.0);
        assert!(
            parts[1].width >= width.min(120.0) - 24.0,
            "{width}: the words"
        );
    }
    assert!(!lines[0] && *lines.last().expect("some"));
    assert!(lines.is_sorted(), "a wider one is never higher");
}

/// The parts in the middle stay there, whatever the words say, then move, then go below. At every width all
/// of them are whole and none lies on another.
#[test]
fn the_middle_gives_way_after_the_words() {
    for words in ["Ready", LONG] {
        let mut stands = Vec::new();
        let mut before = 0.0;
        for width in 130..=1400 {
            let width = width as f32;
            let mut rig = rig(state(Kind::Success, words), (width, 300.0));
            rig.app.middle = true;
            rig.frame();
            let labels = [
                "Filtered",
                words,
                "1920 x 1080",
                "30 a second",
                "3 tasks",
                "Smaller",
                "Larger",
            ];
            let parts = labels.map(|label| node(&mut rig, label).bounds);
            for (nth, one) in parts.iter().enumerate() {
                let (right, end) = (one.x + one.width, one.y + one.height);
                assert!(right <= width + 0.5 && end <= 300.5, "{width}: {one:?}");
                for other in &parts[nth + 1..] {
                    let both = one.intersection(other).filter(|both| both.width > 0.5);
                    assert!(both.is_none(), "{width}: {one:?} and {other:?}");
                }
            }
            let is_line = (parts[1].center_y() - parts[4].center_y()).abs() < 2.0;
            let off = (parts[2].x + parts[3].x + parts[3].width) / 2.0 - width / 2.0;
            stands.push(if !is_line {
                0
            } else if off.abs() > 0.6 {
                1
            } else {
                2
            });
            if is_line && words == LONG {
                // Cut after a letter.
                let is_enough = parts[1].width >= 120.0 - 12.0;
                assert!(is_enough, "{width}: the words are {}", parts[1].width);
                assert!(parts[1].width >= before - 0.6, "{width}");
                before = parts[1].width;
            }
        }
        assert!(stands.is_sorted(), "{words}: {stands:?}");
        assert_eq!((stands[0], stands.last()), (0, Some(&2)), "{words}");
        assert!(stands.contains(&1), "{words}");
    }
}

#[test]
fn whoever_cannot_see_it_hears_all_of_it() {
    let mut rig = rig(state(Kind::Danger, LONG), (500.0, 200.0));
    assert_eq!(node(&mut rig, LONG).info.role, Role::Status);
    assert_eq!(node(&mut rig, "Status").info.role, Role::Group);
    let at = node(&mut rig, LONG).bounds.center();
    rig.point(at);
    rig.frame();
    rig.now += std::time::Duration::from_millis(500);
    rig.frame();
    let nodes = nodes(&mut rig);
    let hint = nodes.iter().find(|node| node.info.role == Role::Tooltip);
    let hint = hint.expect("the words are shortened");
    assert_eq!(hint.info.label, LONG);
    assert!(hint.bounds.y < at.y, "above, where there is room");
}

#[test]
fn one_stop_for_tab_and_all_parts_work() {
    let mut rig = rig("Ready", (700.0, 200.0));
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig).as_deref(), Some("Page"));
    rig.named(Named::Tab);
    let mut way: Vec<_> = focused(&mut rig).into_iter().collect();
    for key in [
        Named::ArrowRight,
        Named::ArrowRight,
        Named::ArrowRight,
        Named::ArrowRight,
        Named::End,
        Named::ArrowLeft,
        Named::Home,
    ] {
        rig.named(key);
        way.extend(focused(&mut rig));
    }
    let wanted = [
        "Filtered", "3 tasks", "Smaller", "Larger", "Filtered", "Larger", "Smaller", "Filtered",
    ];
    assert_eq!(way, wanted);
    rig.named(Named::Enter);
    // The part before the words goes, and the others keep their state.
    rig.named(Named::End);
    rig.app.filter = false;
    rig.frame();
    assert_eq!(focused(&mut rig).as_deref(), Some("Larger"));
    rig.named(Named::Space);
    let (id, position) = (touch::Finger(1), node(&mut rig, "3 tasks").bounds.center());
    rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
    rig.send(Event::Touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(rig.app.said, ["Filtered", "Larger", "3 tasks"]);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig).as_deref(), Some("Page"), "round");
}

#[test]
fn all_can_be_read_at_every_scale() {
    for sign in [
        state(Kind::Success, "All is saved"),
        state(Kind::Danger, "Not connected").dot(),
        Sign::from("Ready"),
    ] {
        let mut rig = rig(sign, (700.0, 200.0));
        for theme in [Theme::Light, Theme::Dark] {
            let found = rig.misfits_in(&theme, &[(700.0, 200.0), (320.0, 320.0)]);
            assert!(found.is_empty(), "{found:?}");
        }
    }
}
