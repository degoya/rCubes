//! How the words of a control stand in their room, and what is told of them.

use iced_core::keyboard::{self, Modifiers, key::Named};
use iced_core::{Event, Point, Size, Theme};
use iced_runtime::Task;
use iced_widget::{column, container, radio as ring, row};
use rcubes_test::{Element, Rig};

use crate::access;
use crate::focus::{Marked, Window};
use crate::input::{checkbox, field, radio};
use crate::look;

type View = for<'a> fn(&'a Vec<u32>) -> Element<'a, u32>;

/// It keeps what is sent.
fn rig(view: View, size: (f32, f32)) -> Rig<Vec<u32>, u32> {
    let update = |all: &mut Vec<u32>, message| {
        all.push(message);
        Task::none()
    };
    Rig::new(Vec::new(), view, update, size)
}

const WORDS: &str = "Overwrite everything";

fn tick(look: fn(look::Tick) -> look::Tick, width: f32) -> Size {
    type Own = (fn(look::Tick) -> look::Tick, f32);
    let view = |(look, width): &Own| -> Element<'_, ()> {
        let own = look(look::Tick::checkbox(iced_widget::checkbox::primary));
        let tick = checkbox(WORDS, false, Some(())).look(own);
        container(row![tick]).width(*width).into()
    };
    let mut rig = Rig::new((look, width), view, |_, ()| Task::none(), (400.0, 600.0));
    let nodes = rig.result(access::tree()).expect("a tick");
    assert_eq!(nodes[0].info.label, WORDS, "all of them are told");
    nodes[0].bounds.size()
}

#[test]
fn a_program_says_where_the_words_of_a_tick_break() {
    let line = tick(|look| look, 400.0).height;
    // So narrow that no word has room: letter below letter, a word a line, or one line.
    let [letters, words, one] = [
        tick(|look| look, 40.0),
        tick(look::Tick::whole_words, 40.0),
        tick(look::Tick::one_line, 40.0),
    ]
    .map(|size| (size.height / line).round());
    assert!(letters > 4.0, "{letters}");
    assert_eq!((words, one), (2.0, 1.0));
    assert!(tick(look::Tick::one_line, 40.0).width <= 40.0);
}

#[test]
fn what_has_no_room_on_one_line_is_not_painted() {
    let view = |_: &()| -> Element<'_, ()> {
        let own = look::Tick::checkbox(iced_widget::checkbox::primary).one_line();
        let tick = checkbox(WORDS, false, Some(())).look(own);
        container(tick).width(60).into()
    };
    let mut rig = Rig::new((), view, |(), ()| Task::none(), (200.0, 40.0));
    let (size, dots) = rig.picture(&Theme::Light, 1.0);
    let wide = size.width as usize * 4;
    let ground = &dots[wide - 4..wide];
    let mut right = dots.chunks(wide).flat_map(|line| line[62 * 4..].chunks(4));
    assert!(right.all(|dot| dot == ground));
}

#[test]
fn only_the_words_of_a_snug_option_choose() {
    fn view<const SNUG: bool>(_: &Vec<u32>) -> Element<'_, u32> {
        let own = look::Radio::new(ring::default);
        let own = if SNUG { own.snug() } else { own };
        let options = [(1, "One"), (2, "Two")];
        let all = radio("Size", options, Some(1)).on_choose(|size| size);
        container(all.bare().look(own)).width(300).into()
    }
    let views: [(View, &[u32]); 2] = [(view::<false>, &[2, 2]), (view::<true>, &[2])];
    for (view, far) in views {
        let mut rig = rig(view, (300.0, 80.0));
        let group = rig.result(access::tree()).expect("a group")[0].bounds;
        let second = group.y + group.height * 0.75;
        rig.click(Point::new(8.0, second));
        rig.click(Point::new(280.0, second));
        assert_eq!(rig.app, far);
    }
}

#[test]
fn a_password_that_is_shown_is_not_told() {
    fn view(_: &Vec<u32>) -> Element<'_, u32> {
        let example = format!("at least {}", 8);
        let password = field("Password", "hunter2").placeholder(example);
        password.on_input(|_| 0).untold().into()
    }
    let mut rig = rig(view, (300.0, 80.0));
    let nodes = rig.result(access::tree()).expect("a field");
    assert_eq!(nodes[0].info.label, "Password");
    assert!(!format!("{nodes:?}").contains("hunter2"));
}

#[test]
fn shift_can_hold_a_pad() {
    fn view(_: &Vec<u32>) -> Element<'_, u32> {
        let keys = [crate::pads::pad("1", "Intro"), crate::pads::pad("2", "Out")];
        let look = look::Pads::new(|_, _| container::Style::default());
        crate::pads::pads("Places", 2, keys)
            .look(look.spacing(3.0).font(iced_core::Font::MONOSPACE))
            .on_hold(|nth, down| nth as u32 * 10 + u32::from(down))
            .on_other(|_| 99)
            .shift_holds()
            .into()
    }
    let mut rig = rig(view, (203.0, 80.0));
    let nodes = rig.result(access::tree()).expect("pads");
    let keys: Vec<_> = nodes
        .iter()
        .filter(|node| node.info.label != "Places")
        .collect();
    let gap = keys[1].bounds.x - keys[0].bounds.x - keys[0].bounds.width;
    assert_eq!((gap, keys[0].bounds.width), (3.0, 100.0));
    let shift = keyboard::Event::ModifiersChanged(Modifiers::SHIFT);
    rig.send(Event::Keyboard(shift));
    rig.click(Point::new(150.0, 20.0));
    assert_eq!(rig.app, [11, 10]);
}

#[test]
fn options_apart_from_each_other_are_one_stop() {
    #[expect(clippy::ptr_arg, reason = "the stage gives the app as it is")]
    fn view(app: &Vec<u32>) -> Element<'_, u32> {
        let own = look::Radio::new(ring::default);
        let options = [(1, "One"), (2, "Two"), (3, "Three")];
        let all =
            radio(Marked::parse("&Size"), options, app.last().copied()).on_choose(|size| size);
        let mut all = all.look(own).apart().into_iter();
        let mut next = || all.next().expect("three");
        let between = |id: &'static str| field(id, "").on_input(|_| 9).id(id);
        Window::new(column![
            next(),
            between("first"),
            next(),
            between("second"),
            next()
        ])
        .into()
    }
    let mut rig = rig(view, (300.0, 260.0));
    let focused = |rig: &mut Rig<Vec<u32>, u32>| {
        let nodes = rig.result(access::tree()).expect("the page");
        let one = nodes.into_iter().find(|node| node.focused);
        one.map(|node| (node.info.label, node.info.state.value, node.bounds.y as u32))
    };
    rig.named(Named::Tab);
    let (label, value, top) = focused(&mut rig).expect("the first one");
    assert_eq!((&*label, value, top), ("Size", None, 0));
    // The ring goes along with the choice, over the fields between them.
    let mut last = 0;
    for (key, wanted) in [
        (Named::Space, "One"),
        (Named::ArrowDown, "Two"),
        (Named::ArrowDown, "Three"),
    ] {
        rig.named(key);
        let (label, value, top) = focused(&mut rig).expect("the group");
        assert_eq!((&*label, value.as_deref()), ("Size", Some(wanted)));
        assert!(top >= last);
        last = top;
    }
    assert!(last > 100, "{last}");
    assert_eq!(rig.app, [1, 2, 3]);
    // Three stops in all: the two fields and the group.
    let mut seen = Vec::new();
    for _ in 0..3 {
        rig.named(Named::Tab);
        seen.push(focused(&mut rig).expect("a stop").0);
    }
    assert_eq!(seen, ["first", "second", "Size"]);
}
