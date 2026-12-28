//! Each fault once on purpose, and beside it what looks alike and is right.

use iced_core::layout::{Limits, Node};
use iced_core::text::{Renderer as _, Wrapping};
use iced_core::widget::{Operation, Tree};
use iced_core::{Color, Length, Vector, Widget, mouse, renderer};
use iced_runtime::Task;
use iced_widget::scrollable::{Direction, Scrollbar};
use iced_widget::{
    Renderer, button, column, container, opaque, pick_list, row, scrollable, space, stack, text,
    text_input,
};

use super::*;
use crate::Element;

type View = fn(&()) -> Element<'_, ()>;

fn rig(view: View, size: (f32, f32)) -> Rig<(), ()> {
    Rig::new((), view, |(), ()| Task::none(), size)
}

fn faults(view: View) -> Vec<String> {
    rig(view, (200.0, 120.0)).misfits(&Theme::Light)
}

#[track_caller]
fn only(view: View, wanted: &str) {
    let found = faults(view);
    assert!(
        found.len() == 1 && found[0].contains(wanted),
        "wanted {wanted:?}, found {found:?}"
    );
}

#[track_caller]
fn none(view: View) {
    assert_eq!(faults(view), [""; 0]);
}

fn ground(color: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::background(color)
}

#[test]
fn what_has_room_is_right() {
    none(|()| {
        column![
            text("A text over several lines, because the window is narrow"),
            button("Save").on_press(()),
            text_input("Name", ""),
        ]
        .into()
    });
}

#[test]
fn a_word_wider_than_its_room() {
    only(
        |()| container(text("Donaudampfschiff")).width(60).into(),
        "has only 60",
    );
    let broken: View = |()| {
        let word = text("Donaudampfschiff").wrapping(Wrapping::WordOrGlyph);
        container(word).width(60).into()
    };
    only(broken, "breaks inside a word");
    // A hyphen is a good place, and Chinese has no spaces.
    none(|()| {
        let words = column![text("Reise-Unterlagen"), text("日本語日本語日本語")];
        container(words).width(90).into()
    });
}

#[test]
fn a_size_that_no_table_knows_is_no_matter() {
    only(
        |()| {
            let word = text("Donaudampf").size(17.3).line_height(1.0);
            container(word).width(60).into()
        },
        "has only 60",
    );
}

#[test]
fn a_line_that_does_not_wrap_and_one_that_is_clipped() {
    only(
        |()| {
            let line = text("one two three four five six").wrapping(Wrapping::None);
            container(line).width(90).clip(true).into()
        },
        "has only 90",
    );
}

#[test]
fn lines_without_room() {
    only(
        |()| {
            container(text("one two three four"))
                .width(60)
                .height(24)
                .into()
        },
        "of its 3 lines",
    );
    only(
        |()| column![space().height(120), text("below")].into(),
        "\"below\"",
    );
}

#[test]
fn a_choice_too_long_for_its_list() {
    only(
        |()| {
            let long = "A long name for a choice";
            pick_list([long], Some(long), |_| ()).width(90).into()
        },
        "shows only 1 of its",
    );
}

#[test]
fn half_a_line_behind_an_edge() {
    let cut: View = |()| {
        let moved = iced_widget::float(text("half")).translate(|_, _| Vector::new(0.0, -14.0));
        column![moved].into()
    };
    only(cut, "is cut off");
}

#[test]
fn one_text_on_another() {
    only(
        |()| stack![text("below it, and longer"), text("above it")].into(),
        "lies on another text, \"above it\"",
    );
    // A clear ground does not help.
    only(
        |()| {
            let glass =
                container(text("above it")).style(ground(Color::from_rgba(1., 1., 1., 0.5)));
            stack![text("below it, and longer"), glass].into()
        },
        "lies on another text",
    );
    // A menu or a dialog covers on purpose.
    none(|()| {
        let card = container(text("above it"))
            .style(ground(Color::WHITE))
            .padding(8);
        stack![
            container(text("below it, and longer")).height(60),
            opaque(card)
        ]
        .into()
    });
}

#[test]
fn what_can_be_scrolled_into_sight_is_right() {
    let long: View = |()| {
        let lines = (0..30).map(|line| text(format!("Line {line}")).into());
        scrollable(column(lines)).width(Length::Fill).into()
    };
    none(long);
    let wide: View = |()| {
        let words = (0..9).map(|word| text(format!("Word{word}")).into());
        scrollable(row(words).spacing(8))
            .direction(Direction::Horizontal(Scrollbar::default()))
            .into()
    };
    none(wide);
}

#[test]
fn a_fault_far_down_is_found_and_the_start_is_back() {
    let view: View = |()| {
        let narrow = container(text("Donaudampfschiff")).width(60);
        scrollable(column![text("Start"), space().height(900), narrow]).into()
    };
    let mut rig = rig(view, (200.0, 120.0));
    let found = rig.misfits(&Theme::Light);
    assert!(
        found.len() == 1 && found[0].contains("has only 60"),
        "{found:?}"
    );
    assert!(rig.texts().iter().any(|(text, _)| text == "Start"));
}

#[test]
fn fields() {
    // A long value scrolls by itself.
    none(|()| {
        text_input("Name", "a value that is much longer than its field is wide")
            .width(90)
            .into()
    });
    only(
        |()| text_input("Name", "").width(30).into(),
        "too narrow to write in",
    );
}

#[test]
fn a_larger_scale_leaves_less_room() {
    let view: View = |()| button(text("Donaudampfschifffahrt")).into();
    let mut rig = rig(view, (300.0, 100.0));
    assert_eq!(rig.misfits(&Theme::Light), [""; 0]);
    let found = rig.misfits_in(&Theme::Light, &[(300.0, 100.0)]);
    assert!(
        found.len() == 1 && found[0].starts_with("300 x 100 at 200 %"),
        "{found:?}"
    );
    assert_eq!(rig.size(), Size::new(300.0, 100.0));
}

/// Draws two letters and tells the widgets' tools its whole words, like a text that shortens itself.
struct Short;

impl Widget<(), Theme, Renderer> for Short {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(30.0), Length::Fixed(20.0))
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, _: &Limits) -> Node {
        // Whatever room there is, so that it can stick out of the window.
        Node::new(Size::new(30.0, 20.0))
    }

    fn operate(
        &mut self,
        _: &mut Tree,
        layout: iced_core::Layout<'_>,
        _: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.text(None, layout.bounds(), "Donaudampfschifffahrt");
    }

    fn draw(
        &self,
        _: &Tree,
        renderer: &mut Renderer,
        _: &Theme,
        style: &renderer::Style,
        layout: iced_core::Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let words = iced_core::Text {
            content: "D…".to_owned(),
            bounds: bounds.size(),
            size: 16.0.into(),
            line_height: iced_core::text::LineHeight::default(),
            font: renderer.default_font(),
            align_x: iced_core::text::Alignment::Default,
            align_y: iced_core::alignment::Vertical::Top,
            shaping: iced_core::text::Shaping::Advanced,
            wrapping: Wrapping::None,
        };
        renderer.fill_text(words, bounds.position(), style.text_color, *viewport);
    }
}

/// What counts is what is drawn, so nobody has to say which texts are shortened on purpose. The
/// edge of the window and other texts still count.
#[test]
fn a_text_that_shortens_itself_has_room() {
    none(|()| iced_core::Element::new(Short));
    only(
        |()| row![space().width(175), iced_core::Element::new(Short)].into(),
        "\"Donaudampfschifffahrt\" sticks out",
    );
    only(
        |()| stack![iced_core::Element::new(Short), text("on")].into(),
        "lies on another text",
    );
}
