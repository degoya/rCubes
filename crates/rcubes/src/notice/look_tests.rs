//! Toasts and the bar with the look of a program are, dot for dot, what the program made itself.

use std::time::{Duration, Instant};

use iced_core::keyboard::{Key, key::Named};
use iced_core::text::{LineHeight, Wrapping};
use iced_core::{
    Alignment, Border, Color, Font, Length, Padding, Pixels, Shadow, Theme, Vector, mouse,
};
use iced_runtime::Task;
use iced_widget::{button, container, row, stack, text};
use rcubes_test::{Element, Rig};

use super::{Bar, Event, Kind, Notice, STANDS, Toast, Toasts};
use crate::access::{self, Node, Role};
use crate::focus::{HELD, Marked, Window};
use crate::icon::{Glyph, Icon, icon};
use crate::look::{self, Focus};
use crate::theme::Density;

const SIZE: f32 = 13.0;
const GAP: f32 = 12.0;
const WIDEST: f32 = 720.0;
const CROSS: Glyph = Glyph {
    code: '\u{2715}',
    font: Font::DEFAULT,
};
const SHORT: &str = "Moved to the bin";

fn long() -> String {
    "Many letters were moved to another folder. ".repeat(8)
}

/// Flat, with a ground under the pointer.
fn flat(color: fn(&Theme) -> Color) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| button::Style {
        background: (status != button::Status::Active)
            .then(|| theme.palette().primary.scale_alpha(0.2).into()),
        text_color: color(theme),
        ..button::Style::default()
    }
}

fn accent(theme: &Theme) -> Color {
    theme.palette().primary
}

fn plain(theme: &Theme) -> Color {
    theme.palette().text
}

fn card(theme: &Theme) -> container::Style {
    let palette = theme.palette();
    container::Style {
        background: Some(palette.background.into()),
        border: Border::default().rounded(8).width(1).color(palette.text),
        shadow: Shadow {
            color: palette.text.scale_alpha(0.25),
            offset: Vector::new(0.0, 4.0),
            blur_radius: 16.0,
        },
        text_color: Some(palette.text),
        ..container::Style::default()
    }
}

fn toasts_look() -> look::Toasts {
    let button = |color| {
        look::Button::new(flat(color))
            .padding([4, 10])
            .text(SIZE)
            .icon(SIZE, 0.0)
    };
    look::Toasts::new(card)
        .padding([6.0, GAP])
        .spacing(GAP)
        .text(SIZE)
        .widest(WIDEST)
        .narrow(0.0)
        .margin(Padding::from([0.0, GAP]).bottom(40))
        .button(button(accent))
        .close(CROSS, button(plain))
}

struct App {
    own: bool,
    /// How wide the words get.
    words: Option<f32>,
    look: look::Toasts,
    toasts: Toasts<&'static str>,
    now: Instant,
    done: Vec<&'static str>,
}

fn update(app: &mut App, event: Event) -> Task<Event> {
    app.done.extend(app.toasts.update(event, app.now));
    Task::none()
}

/// As a program makes it out of the parts of iced.
fn own(words: &str, widest: f32) -> Element<'static, Event> {
    let press = |words: &'static str, color| {
        let event = Event {
            toast: 0,
            does: super::toast::Does::Close,
        };
        button(text(words).size(SIZE))
            .padding([4, 10])
            .style(flat(color))
            .on_press(event)
    };
    let words = text(words.to_owned())
        .size(SIZE)
        .wrapping(Wrapping::WordOrGlyph);
    let inside = row![
        container(words).max_width(widest),
        press("Undo", accent),
        press("\u{2715}", plain),
    ];
    let shown = container(inside.spacing(GAP).align_y(Alignment::Center))
        .padding([6.0, GAP])
        .max_width(WIDEST)
        .clip(true)
        .style(card);
    container(shown)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::End)
        .padding(Padding::ZERO.bottom(40))
        .into()
}

fn view(app: &App) -> Element<'_, Event> {
    if app.own {
        let words = app.toasts.shown().unwrap_or_default();
        return own(words, app.words.unwrap_or(f32::INFINITY));
    }
    let look = app.look.clone();
    let look = match app.words {
        Some(width) => look.words(width),
        None => look,
    };
    let toast = app
        .toasts
        .look(look)
        .view("Close", Density::Normal, |event| event);
    let page = iced_widget::space()
        .width(Length::Fill)
        .height(Length::Fill);
    Window::new(stack![page, toast]).into()
}

fn undo(words: impl Into<String>, action: &'static str) -> Toast<&'static str> {
    Toast::new(words).action(Marked::parse("&Undo"), action)
}

fn rig(words: &str, width: f32, change: impl FnOnce(&mut App)) -> Rig<App, Event> {
    let now = Instant::now();
    let mut app = App {
        own: false,
        words: None,
        look: toasts_look(),
        toasts: Toasts::default(),
        now,
        done: Vec::new(),
    };
    app.toasts.push(undo(words, "one"), now);
    change(&mut app);
    let mut rig = Rig::new(app, view, update, (width, 200.0));
    rig.now = now;
    rig.frame();
    rig
}

fn nodes<App, Message: Send + 'static>(rig: &mut Rig<App, Message>) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

fn node<App, Message: Send + 'static>(rig: &mut Rig<App, Message>, role: Role) -> Node {
    let mut all = nodes(rig).into_iter();
    all.find(|node| node.info.role == role).expect("is there")
}

#[test]
fn a_toast_with_a_look_is_the_message_of_the_program() {
    // What is left of 720 and of a window of 480 beside the buttons, as the program works it out.
    for (width, room) in [(1000.0, 582.0), (480.0, 318.0)] {
        for words in [SHORT.to_owned(), long()] {
            for theme in [Theme::Light, Theme::Dark] {
                for over in [None, Some("Undo")] {
                    let draw = |own| {
                        let mut rig = rig(&words, width, |app| {
                            (app.own, app.words) = (own, Some(room));
                        });
                        if let Some(over) = over {
                            let at = rig.find(over);
                            rig.point(at);
                        }
                        rig.picture(&theme, 1.5)
                    };
                    assert!(draw(true) == draw(false), "{width} {over:?} {words}");
                }
            }
        }
    }
}

#[test]
fn a_toast_is_as_wide_as_its_words_and_its_buttons_have_their_room_first() {
    let mut short = rig(SHORT, 1000.0, |_| {});
    let short_one = node(&mut short, Role::Status).bounds;
    assert!(short_one.width < 300.0, "{short_one:?}");
    assert!((short_one.center_x() - 500.0).abs() < 1.0);
    let button = node(&mut short, Role::Button).bounds;
    for (width, wide) in [(1000.0, 720.0), (480.0, 456.0)] {
        let mut long = rig(&long(), width, |_| {});
        let toast = node(&mut long, Role::Status).bounds;
        assert_eq!(toast.width, wide);
        assert_eq!(toast.y + toast.height, 160.0);
        for node in nodes(&mut long) {
            if node.info.role == Role::Button {
                assert!(node.bounds.x + node.bounds.width <= toast.x + toast.width);
            }
        }
        let same = node(&mut long, Role::Button).bounds;
        assert!((same.width - button.width).abs() < 0.01, "{same:?}");
    }
    let mut full = rig(SHORT, 1000.0, |app| app.look = toasts_look().fills());
    assert_eq!(node(&mut full, Role::Status).bounds.width, 720.0);
}

#[test]
fn in_a_narrow_toast_the_button_stands_below_the_words() {
    for (narrow, below) in [(0.0, false), (400.0, true)] {
        let mut rig = rig(&long(), 300.0, |app| {
            app.look = toasts_look().narrow(narrow)
        });
        let all = nodes(&mut rig);
        let place = |label: &str| {
            let mut all = all.iter();
            let node = all.find(|node| node.info.label == label);
            node.expect("a button").bounds
        };
        let (undo, close) = (place("Undo"), place("Close"));
        assert_eq!(undo.y > close.y + close.height, below, "{narrow}");
    }
}

#[test]
fn a_program_with_a_keyboard_of_its_own_keeps_it_from_a_toast() {
    let usual: fn() -> look::Toasts = look::Toasts::default;
    for look in [toasts_look, usual] {
        for (focus, reached) in [(Focus::default(), true), (Focus::Program, false)] {
            let mut rig = rig(SHORT, 1000.0, |app| app.look = look().focus(focus));
            for _ in 0..2 {
                rig.named(Named::Tab);
                let focused = nodes(&mut rig).iter().any(|node| node.focused);
                assert_eq!(focused, reached);
            }
            rig.press(Key::Character("u".into()), HELD);
            assert_eq!(rig.app.done.len(), usize::from(reached));
            if !reached {
                assert_eq!(node(&mut rig, Role::Button).info.label, "Undo");
                let at = rig.find("Undo");
                rig.click(at);
                assert_eq!(rig.app.done, ["one"]);
            }
        }
    }
}

#[test]
fn a_toast_takes_the_place_of_the_one_that_shows() {
    let mut rig = rig("one", 1000.0, |_| {});
    let wait = |rig: &mut Rig<App, Event>, seconds| {
        rig.now += Duration::from_secs(seconds);
        rig.app.now = rig.now;
        rig.frame();
    };
    rig.app.toasts.push(undo("waits", "waits"), rig.app.now);
    wait(&mut rig, 5);
    rig.named(Named::Tab);
    assert!(nodes(&mut rig).iter().any(|node| node.focused));
    rig.app.toasts.replace(undo("two", "two"), rig.app.now);
    rig.frame();
    assert_eq!(rig.app.toasts.shown(), Some("two"));
    let focused = nodes(&mut rig).iter().any(|node| node.focused);
    assert!(!focused, "Enter would undo something else");
    wait(&mut rig, STANDS.as_secs() - 1);
    assert_eq!(rig.app.toasts.shown(), Some("two"), "it has all its time");
    let at = rig.find("Undo");
    rig.click(at);
    assert_eq!(rig.app.done, ["two"]);
    assert_eq!(rig.app.toasts.shown(), Some("waits"));
}

#[test]
fn a_press_that_began_on_the_old_toast_does_not_press_the_new_one() {
    let mut rig = rig("one", 1000.0, |_| {});
    let undo_at = rig.find("Undo");
    rig.hold(undo_at, mouse::Button::Left);
    rig.app.toasts.replace(undo("two", "two"), rig.app.now);
    rig.frame();
    rig.let_go(mouse::Button::Left);
    assert!(rig.app.done.is_empty());
    assert_eq!(rig.app.toasts.shown(), Some("two"));
    rig.click(undo_at);
    assert_eq!(rig.app.done, ["two"]);
}

#[test]
fn what_was_meant_for_the_old_toast_does_not_meet_the_new_one() {
    let (mut toasts, now) = (Toasts::default(), Instant::now());
    toasts.replace(undo("one", "one"), now);
    let act = |toast| Event {
        toast,
        does: super::toast::Does::Act,
    };
    toasts.replace(undo("two", "two"), now);
    assert_eq!(toasts.update(act(0), now), None);
    assert_eq!(toasts.shown(), Some("two"));
    assert_eq!(toasts.update(act(1), now), Some("two"));
    assert_eq!(toasts.shown(), None);
}

const SMALL: f32 = 12.0;
const HIGH: f32 = 24.0;

#[derive(Clone)]
struct Line {
    own: bool,
    kind: Kind,
    words: String,
    more: bool,
    look: look::MessageBar,
}

fn line_color(theme: &Theme, kind: Kind) -> Color {
    let palette = theme.palette();
    if kind == Kind::Danger {
        palette.danger
    } else {
        palette.primary
    }
}

fn line_ground(theme: &Theme, kind: Kind) -> container::Style {
    container::Style {
        background: Some(theme.palette().background.into()),
        border: Border::default()
            .rounded(4)
            .width(1)
            .color(line_color(theme, kind)),
        ..container::Style::default()
    }
}

fn framed(theme: &Theme, status: button::Status) -> button::Style {
    button::Style {
        border: Border::default().rounded(4).width(1).color(plain(theme)),
        ..flat(plain)(theme, status)
    }
}

fn line_look() -> look::MessageBar {
    let line = LineHeight::default().to_absolute(Pixels(SMALL));
    let small = [(HIGH - line.0) / 2.0, 8.0];
    let link = look::Button::new(flat(accent)).padding(small).text(SMALL);
    let action = look::Button::new(framed).padding(small).text(SMALL);
    let cross = look::Button::new(flat(plain)).padding(4).icon(16, 0.0);
    look::MessageBar::new(line_ground, line_color)
        .padding([4, 12])
        .spacing(8.0, 4.0)
        .words(900.0)
        .narrow(0.0)
        .text(SIZE)
        .icon(16)
        .button(action)
        .more(link)
        .signs(None)
        .close(Icon::Close, cross)
}

/// As a program makes its line out of the parts of iced.
fn own_line(line: &Line) -> Element<'_, ()> {
    let kind = line.kind;
    let words = text(&line.words).size(SIZE).wrapping(Wrapping::WordOrGlyph);
    let small = |words| {
        let words = text(words).size(SMALL).wrapping(Wrapping::None);
        button(container(words).center_y(Length::Fill))
            .height(HIGH)
            .padding([0, 8])
            .on_press(())
    };
    let more = line.more.then(|| small("and 1 more").style(flat(accent)));
    let cross = container(icon::<Theme, _>(Icon::Close, 16)).center(Length::Fill);
    let cross = button(cross).width(HIGH).height(HIGH).padding(0);
    let end = iced_widget::Row::new()
        .push(more)
        .push(small("Show").style(framed))
        .push(cross.style(flat(plain)).on_press(()))
        .spacing(4)
        .align_y(Alignment::Center);
    let sign = icon(Icon::Folder, 16)
        .style(move |theme: &Theme| text::Style {
            color: Some(line_color(theme, kind)),
        })
        .width(16)
        .height(16)
        .align_x(Alignment::Center);
    let inside = row![
        sign,
        container(container(words).max_width(900)).width(Length::Fill),
        end,
    ];
    container(inside.spacing(8).align_y(Alignment::Center))
        .padding([4, 12])
        .width(Length::Fill)
        .style(move |theme| line_ground(theme, kind))
        .into()
}

fn line_view(line: &Line) -> Element<'_, ()> {
    if line.own {
        return own_line(line);
    }
    let first = Notice::new(line.kind, "Folder", &*line.words)
        .icon(Icon::Folder)
        .action(Marked::parse("&Show"), ());
    let second = line
        .more
        .then(|| Notice::new(Kind::Info, "Information", "Another one"));
    let bar = Bar::new([first].into_iter().chain(second))
        .more(|count| format!("and {count} more"), false, ())
        .close("Put away", ());
    Window::new(bar.look(line.look.clone())).into()
}

fn line_rig(line: Line, width: f32) -> Rig<Line, ()> {
    let mut rig = Rig::new(line, line_view, |_, ()| Task::none(), (width, 160.0));
    rig.frame();
    rig
}

fn line() -> Line {
    Line {
        own: false,
        kind: Kind::Danger,
        words: SHORT.to_owned(),
        more: true,
        look: line_look(),
    }
}

#[test]
fn a_bar_with_a_look_is_the_line_of_the_program() {
    for width in [1300.0, 480.0] {
        for words in [SHORT.to_owned(), long()] {
            for (kind, more) in [(Kind::Danger, true), (Kind::Info, false)] {
                for (theme, over) in [(Theme::Light, None), (Theme::Dark, Some("Show"))] {
                    let draw = |own| {
                        let shown = Line {
                            own,
                            kind,
                            more,
                            words: words.clone(),
                            ..line()
                        };
                        let mut rig = line_rig(shown, width);
                        if let Some(over) = over {
                            let at = rig.find(over);
                            rig.point(at);
                        }
                        rig.picture(&theme, 1.5)
                    };
                    assert!(draw(true) == draw(false), "{width} {kind:?} {words}");
                }
            }
        }
    }
}

#[test]
fn a_program_with_a_keyboard_of_its_own_keeps_it_from_the_bar() {
    let usual: fn() -> look::MessageBar = look::MessageBar::default;
    for look in [line_look, usual] {
        for (focus, reached) in [(Focus::default(), true), (Focus::Program, false)] {
            let look = look().focus(focus);
            let mut rig = line_rig(Line { look, ..line() }, 1000.0);
            for _ in 0..3 {
                rig.named(Named::Tab);
                let focused = nodes(&mut rig).iter().any(|node| node.focused);
                assert_eq!(focused, reached);
            }
            let buttons = nodes(&mut rig).into_iter();
            let buttons = buttons.filter(|node| node.info.role == Role::Button);
            assert_eq!(buttons.count(), 3, "it still says what it is");
        }
    }
}

#[test]
fn the_cross_of_the_bar_has_a_hint_when_the_look_gives_one() {
    let tip = look::Tooltip::default().delay(Duration::ZERO);
    for (look, told) in [(line_look(), false), (line_look().tip(tip), true)] {
        let mut rig = line_rig(Line { look, ..line() }, 1000.0);
        let mut all = nodes(&mut rig).into_iter();
        let cross = all.find(|node| node.info.label == "Put away");
        rig.point(cross.expect("the cross").bounds.center());
        rig.frame();
        rig.frame();
        let shows = rig.texts().iter().any(|(text, _)| text == "Put away");
        assert_eq!(shows, told);
    }
}
