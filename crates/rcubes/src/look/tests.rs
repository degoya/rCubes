//! A block with the look of a program is, dot for dot, the control that the program made itself.

use iced_core::Length::Fill;
use iced_core::keyboard::key::Named;
use iced_core::text::{LineHeight, Wrapping};
use iced_core::{Background, Border, Color, Font, Pixels, Theme};
use iced_runtime::Task;
use iced_widget::button::{Status, Style};
use iced_widget::{button, container, row, text};
use rcubes_test::{Element, Rig};

use super::{Button, Focus, Ring};
use crate::access::Role;
use crate::focus::Window;
use crate::icon::Glyph;
use crate::input;

/// Translucent on purpose: the roles of `Colors` have no such colours.
fn faint(theme: &Theme, status: Status) -> Style {
    let palette = theme.palette();
    let strong = match status {
        Status::Active => 0.1,
        Status::Hovered => 0.2,
        Status::Pressed => 0.3,
        Status::Disabled => 0.05,
    };
    Style {
        background: Some(Background::Color(palette.primary.scale_alpha(strong))),
        text_color: palette
            .text
            .scale_alpha(if status == Status::Disabled { 0.5 } else { 1.0 }),
        border: Border::default().rounded(6).width(1).color(palette.primary),
        ..Style::default()
    }
}

const SIZE: f32 = 13.0;
const GLYPH: Glyph = Glyph {
    code: '\u{41}',
    font: Font::DEFAULT,
};

fn look() -> Button {
    Button::new(faint).padding([6, 16]).text(SIZE).icon(18, 6.0)
}

/// As the programs make it: an icon as high as the line of the words.
fn own(icon: bool, on_press: Option<()>) -> Element<'static, ()> {
    let line = LineHeight::default().to_absolute(Pixels(SIZE));
    let glyph = text("A").size(18).line_height(line);
    let words = text("Save all").size(SIZE).wrapping(Wrapping::None);
    let face = row![icon.then_some(glyph), words]
        .spacing(6)
        .align_y(iced_core::Alignment::Center);
    button(face)
        .padding([6, 16])
        .style(faint)
        .on_press_maybe(on_press)
        .into()
}

fn block(icon: bool, on_press: Option<()>) -> Element<'static, ()> {
    let button = input::button("Save all", on_press);
    let button = if icon { button.icon(GLYPH) } else { button };
    button.look(look()).into()
}

/// What is shown: the button of the program or the block, its icon, whether it can be used.
type Shown = (bool, bool, bool);

fn view(&(own_one, icon, enabled): &Shown) -> Element<'_, ()> {
    let on_press = enabled.then_some(());
    let button = if own_one {
        own(icon, on_press)
    } else {
        block(icon, on_press)
    };
    container(button).padding(20).into()
}

#[test]
fn a_button_with_a_look_is_the_button_of_the_program() {
    for theme in [Theme::Light, Theme::Dark] {
        for (icon, enabled) in [(false, true), (true, true), (true, false)] {
            for state in [Status::Active, Status::Hovered, Status::Pressed] {
                let draw = |own| {
                    let mut rig = Rig::new(
                        (own, icon, enabled),
                        view,
                        |_, ()| Task::none(),
                        (200.0, 80.0),
                    );
                    let at = rig.find("Save all");
                    match state {
                        Status::Hovered => rig.point(at),
                        Status::Pressed => rig.hold(at, iced_core::mouse::Button::Left),
                        _ => {}
                    }
                    rig.picture(&theme, 1.5)
                };
                assert!(draw(true) == draw(false), "{icon} {enabled} {state:?}");
            }
        }
    }
}

struct Keys {
    look: Button,
    pressed: usize,
}

fn keys(app: &Keys) -> Element<'_, ()> {
    let button = input::button(crate::focus::Marked::parse("&Play"), Some(()));
    Window::new(container(button.look(app.look.clone())).padding(20)).into()
}

fn rig(look: Button) -> Rig<Keys, ()> {
    let update: fn(&mut Keys, ()) -> Task<()> = |app, ()| {
        app.pressed += 1;
        Task::none()
    };
    Rig::new(Keys { look, pressed: 0 }, keys, update, (200.0, 80.0))
}

#[test]
fn where_the_program_has_the_keyboard_a_button_takes_no_key() {
    let mut rig = rig(look().focus(Focus::Program));
    rig.named(Named::Tab);
    rig.named(Named::Space);
    rig.named(Named::Enter);
    rig.press(
        iced_core::keyboard::Key::Character("p".into()),
        crate::focus::HELD,
    );
    assert_eq!(rig.app.pressed, 0);
    let at = rig.find("Play");
    rig.click(at);
    assert_eq!(rig.app.pressed, 1);
    let told = rig.result(crate::access::tree()).unwrap_or_default();
    assert!(told.iter().any(|node| node.info.role == Role::Button));
}

#[test]
fn the_ring_is_as_the_program_wants_it() {
    let red = Color::from_rgb8(255, 0, 0); // fixed-colour: to find it in the picture
    let ring = Ring {
        gap: 3.0,
        width: 2.0,
        radius: 4.0,
        color: Some(|_| Color::from_rgb8(255, 0, 0)),
    };
    let mut rig = rig(look().focus(Focus::Ring(ring)));
    rig.named(Named::Tab);
    let (size, dots) = rig.picture(&Theme::Light, 1.0);
    // Through the middle, from the left: 20 of padding, less 3 of gap and 2 of ring.
    let row = &dots[size.width as usize * 4 * 34..];
    let red = red.into_rgba8();
    let found: Vec<_> = (0..40).filter(|x| row[x * 4..x * 4 + 4] == red).collect();
    assert_eq!(found, [15, 16]);
}

fn dark_card(_: &Theme) -> container::Style {
    container::Style {
        text_color: Some(Color::WHITE), // fixed-colour: another one than the theme has
        background: Some(Background::Color(Color::from_rgb8(40, 40, 60))),
        border: Border::default().rounded(8).width(1).color(Color::WHITE),
        shadow: iced_core::Shadow {
            color: Color::BLACK.scale_alpha(0.4),
            offset: iced_core::Vector::new(0.0, 4.0),
            blur_radius: 16.0,
        },
        ..container::Style::default()
    }
}

const EXPLAINS: &str = "Writes everything that was changed since the last time into the file";

/// The tooltip of iced as the programs use it, or the block.
fn explained(own_one: &bool) -> Element<'_, ()> {
    let control = own(false, Some(()));
    let explained: Element<'_, ()> = if *own_one {
        let card = container(text(EXPLAINS).size(12))
            .padding(6)
            .max_width(180)
            .style(dark_card);
        iced_widget::tooltip(control, card, iced_widget::tooltip::Position::Bottom)
            .gap(6)
            .padding(0)
            .into()
    } else {
        let look = super::Tooltip::new(dark_card)
            .padding(6)
            .text(12)
            .widest(180.0)
            .gap(6.0)
            .delay(std::time::Duration::ZERO)
            .pointer_only();
        crate::float::Tooltip::new(control, EXPLAINS)
            .look(look)
            .into()
    };
    container(explained).padding([20, 80]).into()
}

#[test]
fn a_tooltip_with_a_look_is_the_tooltip_of_the_program() {
    let draw = |own| {
        let mut rig = Rig::new(own, explained, |_, ()| Task::none(), (320.0, 200.0));
        let (_, before) = rig.picture(&Theme::Light, 1.0);
        let at = rig.find("Save all");
        rig.point(at);
        rig.frame();
        let (_, after) = rig.picture(&Theme::Light, 1.0);
        assert!(before != after, "nothing shows");
        after
    };
    assert_eq!(apart(&draw(true), &draw(false), 320), None);
}

/// The corners of what differs in two pictures, and how much at most.
fn apart(one: &[u8], two: &[u8], width: usize) -> Option<([usize; 4], u8)> {
    let far = |(at, (one, two)): (usize, (&u8, &u8))| {
        let place = (at / 4 % width, at / 4 / width);
        (one != two).then(|| (place, one.abs_diff(*two)))
    };
    let dots = one.iter().zip(two).enumerate().filter_map(far);
    dots.fold(None, |all, ((x, y), by)| {
        let ([left, top, right, bottom], most) = all.unwrap_or(([x, y, x, y], 0));
        let corners = [left.min(x), top.min(y), right.max(x), bottom.max(y)];
        Some((corners, most.max(by)))
    })
}

/// What is on the left in a picture is also what is there with the block.
fn same(view: fn(&bool) -> Element<'_, ()>, act: fn(&mut Rig<bool, ()>)) {
    let update: fn(&mut bool, ()) -> Task<()> = |_, ()| Task::none();
    for theme in [Theme::Light, Theme::Dark] {
        let draw = |own| {
            let mut rig = Rig::new(own, view, update, (320.0, 160.0));
            act(&mut rig);
            rig.picture(&theme, 1.5)
        };
        assert!(draw(true) == draw(false), "{theme:?}");
    }
}

fn ticks(own: &bool) -> Element<'_, ()> {
    use iced_widget::{checkbox, column, toggler};
    let row = |on: bool, may: bool| -> Element<'_, ()> {
        let message = may.then_some(());
        if *own {
            let toggle = may.then_some(|_| ());
            row![
                checkbox(on)
                    .label("Hidden files")
                    .size(14)
                    .spacing(7)
                    .text_size(SIZE)
                    .on_toggle_maybe(toggle),
                toggler(on).size(18).on_toggle_maybe(toggle),
            ]
        } else {
            let tick = super::Tick::checkbox(checkbox::primary)
                .size(14.0)
                .gap(7.0)
                .text(SIZE);
            let track = super::Tick::switch(toggler::default).size(18.0);
            row![
                input::checkbox("Hidden files", on, message).look(tick),
                input::switch("", on, message).look(track),
            ]
        }
        .spacing(20)
        .into()
    };
    column![row(false, true), row(true, true), row(true, false)]
        .spacing(10)
        .padding(10)
        .into()
}

/// Boxes as wide as their row, as a program makes them with iced.
fn wide_ticks(own: &bool) -> Element<'_, ()> {
    use iced_widget::{checkbox, column};
    let words = "All the songs that were heard most in the last year";
    let row = |on: bool, words: &'static str| -> Element<'_, ()> {
        if *own {
            checkbox(on)
                .label(words)
                .size(17)
                .text_size(15)
                .width(Fill)
                .on_toggle(|_| ())
                .into()
        } else {
            let tick = super::Tick::checkbox(checkbox::primary);
            input::checkbox(words, on, Some(()))
                .look(tick.size(17.0).text(15))
                .width(Fill)
                .into()
        }
    };
    column![row(false, "Jazz"), row(true, words)]
        .spacing(10)
        .padding(10)
        .into()
}

#[test]
fn a_wide_checkbox_with_a_look_is_the_checkbox_of_the_program() {
    same(wide_ticks, |_| {});
    // Beside the words, which is on it all the same.
    same(wide_ticks, |rig| {
        rig.point(iced_core::Point::new(300.0, 18.0));
    });
}

#[test]
fn a_checkbox_with_a_look_is_the_checkbox_of_the_program() {
    same(ticks, |_| {});
    same(ticks, |rig| {
        let at = rig.find("Hidden files");
        rig.point(iced_core::Point::new(17.0, at.y));
    });
}

/// A box that is half on, as a program makes it with iced: another sign in the box that is on.
/// The words of a view with their places.
fn told(view: fn(&bool) -> Element<'_, ()>, own: bool) -> Vec<(String, iced_core::Rectangle)> {
    let mut rig = Rig::new(own, view, |_, ()| Task::none(), (320.0, 160.0));
    rig.texts()
}

#[test]
fn a_checkbox_tells_the_place_of_all_of_it_only_on_wish() {
    fn view(own: &bool) -> Element<'_, ()> {
        use iced_widget::{checkbox, column};
        let words = "Hidden files";
        let row: Element<'_, ()> = if *own {
            let tick = checkbox(true).label(words).size(14).spacing(7);
            tick.text_size(SIZE).on_toggle(|_| ()).into()
        } else {
            let tick = super::Tick::checkbox(checkbox::primary).size(14.0);
            let tick = tick.gap(7.0).text(SIZE).tells_all();
            input::checkbox(words, true, Some(())).look(tick).into()
        };
        column![row].padding(10).into()
    }
    let own = told(view, true);
    assert_eq!(own[0].1.x, 10.0);
    assert_eq!(told(view, false), own);
    same(view, |_| {});
    // Else only the words count, which stand beside the box.
    assert_eq!(told(ticks, false)[0].1.x, 31.0);
}

/// A button in a row that has too little room for its icon.
fn narrow(own: &bool) -> Element<'_, ()> {
    use iced_widget::Space;
    let line = LineHeight::default().to_absolute(Pixels(SIZE));
    let button: Element<'_, ()> = if *own {
        let glyph = text("A").size(18).line_height(line).width(18);
        button(glyph.align_x(iced_core::Alignment::Center))
            .padding([6, 8])
            .style(faint)
            .on_press(())
            .into()
    } else {
        let look = look().padding([6, 8]);
        input::icon_button(GLYPH, "Save", Some(()))
            .look(look)
            .into()
    };
    row![Space::new().width(296), button].into()
}

#[test]
fn an_icon_without_enough_room_stays_in_the_middle() {
    same(narrow, |_| {});
}

fn half(own: &bool) -> Element<'_, ()> {
    use iced_widget::{checkbox, column, text::LineHeight};
    let tick = |may: bool| -> Element<'_, ()> {
        if *own {
            let sign = checkbox::Icon {
                font: Font::DEFAULT,
                code_point: '\u{2013}',
                size: None,
                line_height: LineHeight::default(),
                shaping: iced_core::text::Shaping::Basic,
            };
            checkbox(true)
                .label("Hidden files")
                .size(14)
                .spacing(7)
                .text_size(SIZE)
                .icon(sign)
                .on_toggle_maybe(may.then_some(|_| ()))
                .into()
        } else {
            let tick = super::Tick::checkbox(checkbox::primary);
            let tick = tick.size(14.0).gap(7.0).text(SIZE);
            let message = may.then_some(());
            input::checkbox("Hidden files", input::Check::Mixed, message)
                .look(tick)
                .into()
        }
    };
    column![tick(true), tick(false)]
        .spacing(10)
        .padding(10)
        .into()
}

#[test]
fn a_box_that_is_half_on_has_a_dash_and_no_tick() {
    same(half, |_| {});
    same(half, |rig| {
        let at = rig.find("Hidden files");
        rig.point(at);
    });
}

fn fields(own: &bool) -> Element<'_, ()> {
    use iced_widget::{column, text_input};
    let own: Element<'_, ()> = if *own {
        let input = text_input("Example", "Text")
            .padding([5, 8])
            .size(SIZE)
            .on_input(|_| ());
        row![container(text("Name").size(SIZE)).width(80), input]
            .spacing(8)
            .align_y(iced_core::Alignment::Center)
            .into()
    } else {
        let look = super::Field::new(text_input::default)
            .padding([5, 8])
            .text(SIZE)
            .label(SIZE)
            .place(super::Place::Beside(80.into(), 8.0));
        let field = input::field("Name", "Text").placeholder("Example");
        field.on_input(|_| ()).look(look).into()
    };
    column![own].padding(10).into()
}

#[test]
fn a_field_with_a_look_is_the_field_of_the_program() {
    same(fields, |_| {});
    same(fields, |rig| rig.click(iced_core::Point::new(200.0, 24.0)));
}

const VALUES: [&str; 3] = ["Small", "Medium", "Large"];

fn selects(own: &bool) -> Element<'_, ()> {
    use iced_widget::{column, overlay::menu, pick_list};
    let list: Element<'_, ()> = if *own {
        pick_list(VALUES, Some("Medium"), |_| ())
            .placeholder("None")
            .text_size(SIZE)
            .padding([4, 8])
            .width(140)
            .into()
    } else {
        let look = super::Select::new(pick_list::default, menu::default)
            .text(SIZE)
            .padding([4, 8]);
        crate::float::Select::new("Size", VALUES, Some("Medium"), |_| ())
            .placeholder("None")
            .width(140)
            .look(look)
            .into()
    };
    column![list].padding(10).into()
}

#[test]
fn a_select_with_a_look_is_the_pick_list_of_the_program() {
    same(selects, |_| {});
    same(selects, |rig| {
        rig.click(iced_core::Point::new(40.0, 20.0));
        rig.point(iced_core::Point::new(40.0, 50.0));
        rig.frame();
    });
}

/// The colours of the program's own menu.
fn menu_style(theme: &Theme) -> super::MenuStyle {
    let palette = theme.palette();
    super::MenuStyle {
        card: dark_card(theme),
        text: Color::WHITE,
        keys: palette.primary,
        lit: palette.primary.scale_alpha(0.3),
        lit_text: Color::WHITE,
        lit_border: Border::default().rounded(4),
        ..super::MenuStyle::of(theme)
    }
}

/// A menu that a program puts together of rows, in the way of rCommander, or the block.
fn menus(own: &bool) -> Element<'_, ()> {
    use iced_widget::{Space, column, stack};
    let control = Space::new().width(60).height(20);
    if *own {
        let line = |words: &'static str| text(words).size(SIZE).wrapping(Wrapping::None);
        let entry = |words, keys, lit: bool| {
            let line = row![
                container(line(words)).width(Fill),
                line(keys).style(|theme: &Theme| text::Style {
                    color: Some(theme.palette().primary)
                })
            ];
            container(line)
                .height(24)
                .padding([0, 10])
                .align_y(iced_core::Alignment::Center)
                .style(move |theme: &Theme| container::Style {
                    background: lit.then(|| theme.palette().primary.scale_alpha(0.3).into()),
                    border: Border::default().rounded(4),
                    ..container::Style::default()
                })
        };
        let card = container(column![
            entry("Copy", "F5", false),
            entry("Move", "F6", true)
        ])
        .padding(4)
        .width(200)
        .style(dark_card);
        let placed = container(card).padding(iced_core::padding::top(34).left(10));
        let below = container(control).padding(10).width(Fill).height(Fill);
        stack![below, placed].into()
    } else {
        let look = super::Menu::new(menu_style)
            .row(24.0, 10.0)
            .text(SIZE)
            .width(200.0, 200.0)
            .on_press()
            .first_letters();
        let entry = |words, keys| {
            crate::float::Entry::new(words, Some(()))
                .shortcut(keys)
                .into()
        };
        let items = vec![entry("Copy", "F5"), entry("Move", "F6")];
        let menu = crate::float::Menu::new(control, "Edit", Some(items), ()).look(look);
        container(menu).padding(10).into()
    }
}

#[test]
fn a_menu_with_a_look_is_the_menu_of_the_program() {
    same(menus, |rig| {
        rig.point(iced_core::Point::new(60.0, 75.0));
        rig.frame();
    });
}

#[derive(Default)]
struct Open {
    look: Option<super::Menu>,
    sent: Vec<&'static str>,
}

fn open(app: &Open) -> Element<'_, &'static str> {
    use iced_widget::Space;
    let entry = |words| crate::float::Entry::new(words, Some(words)).into();
    let items = vec![entry("Copy"), entry("Move"), entry("Merge")];
    let control = Space::new().width(60).height(20);
    let menu = crate::float::Menu::new(control, "Edit", Some(items), "closed");
    let look = app.look.clone().expect("a look");
    container(menu.look(look)).padding(10).into()
}

fn opened(look: super::Menu) -> Rig<Open, &'static str> {
    let app = Open {
        look: Some(look),
        ..Open::default()
    };
    let send = |app: &mut Open, what| {
        app.sent.push(what);
        Task::none()
    };
    Rig::new(app, open, send, (320.0, 240.0))
}

#[test]
fn a_menu_acts_when_the_button_goes_down_if_the_program_wants_it() {
    use iced_core::mouse::Button;
    let plain = || super::Menu::new(menu_style);
    let mut rig = opened(plain());
    let at = rig.find("Copy");
    rig.hold(at, Button::Left);
    assert!(rig.app.sent.is_empty());
    let mut rig = opened(plain().on_press());
    let at = rig.find("Copy");
    rig.hold(at, Button::Right);
    assert!(rig.app.sent.is_empty());
    rig.hold(at, Button::Left);
    assert_eq!(rig.app.sent, ["closed", "Copy"]);
}

#[test]
fn a_menu_leaves_the_keys_to_the_program_that_has_them() {
    let menu = || super::Menu::new(menu_style);
    let mut rig = opened(menu().focus(Focus::Program));
    rig.write("c");
    rig.named(Named::Enter);
    rig.named(Named::Escape);
    assert!(rig.app.sent.is_empty());
    let mut rig = opened(menu().first_letters());
    rig.write("m");
    assert!(rig.app.sent.is_empty(), "two begin with it");
    rig.write("c");
    assert_eq!(rig.app.sent, ["closed", "Copy"]);
}

#[test]
fn a_menu_without_keys_marks_nothing_for_them() {
    let menu = || super::Menu::new(menu_style).focus(Focus::Program);
    let draw = |look| {
        let mut rig = opened(look);
        rig.picture(&Theme::Dark, 1.0)
    };
    // The first entry is lit and its letter underlined for the keyboard only.
    let quiet =
        |style: fn(&Theme) -> super::MenuStyle| super::Menu::new(style).focus(Focus::Program);
    let unlit = |theme: &Theme| super::MenuStyle {
        lit: Color::TRANSPARENT,
        ..menu_style(theme)
    };
    assert!(draw(menu()) == draw(quiet(unlit)));
    assert!(draw(menu()) != draw(menu().letters()));
}

/// Where the ink begins and ends in the middle line of a button, and how high the button is.
#[test]
fn an_icon_has_its_own_colour_and_height_and_stands_left() {
    fn view(look: &Button) -> Element<'_, ()> {
        let button = input::button("Save", Some(())).icon(GLYPH).width(200);
        container(button.look(look.clone())).padding(10).into()
    }
    let red = Color::from_rgb8(255, 0, 0); // fixed-colour: to find it in the picture
    let of = |look: Button| {
        let mut rig = Rig::new(look, view, |_, ()| Task::none(), (240.0, 80.0));
        let height = rig.result(crate::access::tree()).expect("a tree")[0]
            .bounds
            .height;
        let (size, dots) = rig.picture(&Theme::Light, 1.0);
        let red = red.into_rgba8();
        let place = dots.as_chunks::<4>().0.iter().enumerate();
        let first = place
            .filter(|(_, dot)| **dot == red)
            .map(|(at, _)| at % size.width as usize)
            .min();
        (height, first)
    };
    let look = || look().icon(24, 6.0);
    let line = SIZE * 1.3 + 12.0;
    let (height, none) = of(look());
    assert!((height - line).abs() < 0.01 && none.is_none(), "{height}");
    let tinted = || look().icon_color(move |_, enabled| if enabled { red } else { Color::BLACK });
    let (_, middle) = of(tinted());
    assert!(middle > Some(50), "{middle:?}");
    let (height, left) = of(tinted().left().whole_icon());
    assert!((height - 36.0).abs() < 0.01, "{height}");
    assert!(left >= Some(26) && left < Some(32), "{left:?}");
}
