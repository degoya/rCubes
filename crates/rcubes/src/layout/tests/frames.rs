//! Dialogs that a program draws, and whose keys it has.

use iced_core::{Border, Color, Theme, alignment::Vertical, padding};
use iced_widget::{button as plain, center, column, container, opaque, row};

use super::*;
use crate::icon::{FONT, Glyph, Icon};
use crate::look::{self, Focus};

const PAGE: (f32, f32) = (700.0, 300.0);

struct Frame {
    look: bool,
    fills: bool,
}

fn card(theme: &Theme) -> container::Style {
    let edge = Border::default().rounded(6).width(2);
    container::Style::default()
        .background(theme.palette().background)
        .border(edge.color(theme.palette().danger))
}

fn dim(_: &Theme) -> container::Style {
    Color::BLACK.scale_alpha(0.3).into()
}

fn body(fills: bool) -> Element<'static, Message> {
    let height = if fills { Length::Fill } else { Length::Shrink };
    let list = container("What it is about").height(height);
    column![list, "The last line"].spacing(5).into()
}

/// The same frame, once with `rcubes` and once with nothing but iced.
fn framed(frame: &Frame) -> Element<'_, Message> {
    let title = || iced_widget::text("Trust it?").size(18);
    let over_it: Element<'_, Message> = if frame.look {
        let cross = look::Button::new(plain::text)
            .padding(4)
            .icon(16, 0.0)
            .focus(Focus::Program);
        let look = look::Dialog::new(card)
            .behind(dim)
            .padding(padding::all(16).left(20))
            .spacing(10.0, 0.0)
            .margin(24.0)
            .close(cross)
            .focus(Focus::Program);
        let shown = dialog("Trust it?", body(frame.fills)).head(title());
        let shown = shown.close("Close", Message::Did("close")).width(400.0);
        let shown = shown.look(look).id("card");
        if frame.fills {
            shown.fills()
        } else {
            shown.fixed()
        }
        .into()
    } else {
        let glyph = Glyph::from(Icon::Close);
        let sign = iced_widget::text(glyph.code.to_string());
        let sign = sign.font(glyph.font).size(16).line_height(1.0);
        let cross = plain(sign).padding(4).style(plain::text);
        let cross = cross.on_press(Message::Did("close"));
        let head = row![container(title()).width(Length::Fill), cross];
        let head = head.spacing(8).align_y(Vertical::Center);
        let height = if frame.fills {
            Length::Fill
        } else {
            Length::Shrink
        };
        let inside = column![head, body(frame.fills)].spacing(10).height(height);
        let card = container(inside)
            .padding(padding::all(16).left(20))
            .width(Length::Fill)
            .height(height)
            .max_width(if frame.fills { f32::INFINITY } else { 400.0 })
            .style(card);
        opaque(center(card).padding(24).style(dim))
    };
    over("The page", [over_it])
}

#[test]
fn a_frame_of_a_program_looks_as_before() {
    load_font(FONT);
    for fills in [false, true] {
        let shown = |look| {
            let frame = Frame { look, fills };
            let nothing = |_: &mut Frame, _| Task::none();
            let mut rig = Rig::new(frame, framed, nothing, PAGE);
            rig.picture(&Theme::Light, 1.0)
        };
        assert!(shown(true) == shown(false), "fills: {fills}");
    }
}

/// Tab, Enter, Escape and letters come to the program, and no focus is set.
#[test]
fn the_program_can_have_all_the_keys() {
    fn view(app: &App) -> Element<'_, Message> {
        let name = text_input("", &app.name).id("name").on_input(Message::Name);
        let look = look::Dialog::default().focus(Focus::Program);
        let close = Message::Did("close");
        let shown = dialog("Rename", "Words").close("Close", close).look(look);
        let open = !app.open.is_empty();
        Window::new(over(name, open.then_some(shown))).into()
    }
    load_font(FONT);
    let app = App {
        open: vec![Open::Name],
        ..App::default()
    };
    let mut rig = Rig::new(app, view, update, WINDOW).unused(unused);
    assert_eq!(focused(&mut rig), "", "it takes none");
    let is_there = |node: &Node| node.info.role == access::Role::Dialog;
    assert!(nodes(&mut rig).iter().any(is_there), "but says what it is");
    for key in [Named::Enter, Named::Escape, Named::PageDown] {
        rig.named(key);
    }
    let wanted = [Named::Enter, Named::Escape, Named::PageDown];
    assert_eq!(rig.app.keys, wanted);
    assert!(rig.app.sent.is_empty());
    // A click counts at once.
    let mut close = nodes(&mut rig).into_iter();
    let close = close.rfind(|node| node.info.label == "Close");
    rig.click(close.expect("the cross").bounds.center());
    assert_eq!(rig.app.sent, ["close"]);
}

#[test]
fn its_buttons_and_its_title_have_the_look_of_the_program() {
    fn view(app: &App) -> Element<'_, Message> {
        let look = |color: Color| {
            look::Button::new(move |_, _| plain::Style::default().with_background(color))
        };
        let (red, green, blue) = (
            Color::from_rgb8(255, 0, 0), // fixed-colour: to find it in the picture
            Color::from_rgb8(0, 255, 0), // fixed-colour: to find it in the picture
            Color::from_rgb8(0, 0, 255), // fixed-colour: to find it in the picture
        );
        let of = look::Dialog::default().buttons(look(green), look(red), look(blue));
        Window::new(over(
            "",
            app.open
                .iter()
                .map(|open| shown(app, *open).look(of.clone())),
        ))
        .into()
    }
    let colors = |open| {
        load_font(FONT);
        let app = App {
            open: vec![open],
            ..App::default()
        };
        let mut rig = Rig::new(app, view, update, WINDOW);
        let (_, dots) = rig.picture(&Theme::Light, 1.0);
        let has = |color: [u8; 3]| dots.as_chunks::<4>().0.iter().any(|dot| dot[..3] == color);
        [[255, 0, 0], [0, 255, 0], [0, 0, 255]].map(has)
    };
    assert_eq!(colors(Open::Save), [false, true, true]);
    assert_eq!(colors(Open::Delete), [true, false, true]);
}

/// A long list in a narrow dialog: as high as the window lets it, and no wider than it says.
#[test]
fn a_dialog_can_fill_the_height_alone() {
    type Told = fn(Dialog<'static, Message>) -> Dialog<'static, Message>;
    fn view(told: &Told) -> Element<'_, Message> {
        let content = container("What it is about").height(Length::Fill);
        let shown = told(dialog("Choose a font", content).width(300.0));
        Window::new(over("", Some(shown))).into()
    }
    load_font(FONT);
    let room = |told: Told, (width, height): (f32, f32)| {
        let mut rig = Rig::new(told, view, |_, _| Task::none(), (width, height));
        let nodes = nodes(&mut rig).into_iter();
        let mut dialogs = nodes.filter(|node| node.info.role == access::Role::Dialog);
        let bounds = dialogs.next().expect("a dialog").bounds;
        assert!((bounds.center_x() - width / 2.0).abs() < 1.0);
        // How far it stays from the edges of the window.
        (bounds.width, height - bounds.height, width - bounds.width)
    };
    let (_, above, beside) = room(Dialog::fills, (700.0, 900.0));
    for height in [300.0, 900.0] {
        let (wide, left, _) = room(Dialog::fills_height, (700.0, height));
        assert!((wide - 300.0).abs() < 0.01, "{wide}");
        assert!((left - above).abs() < 0.01, "{left}");
    }
    let (_, left, narrow) = room(Dialog::fills_height, (200.0, 300.0));
    assert!((left - above).abs() < 0.01 && (narrow - beside).abs() < 0.01);
    // The order of the calls says nothing.
    let (wide, ..) = room(|one| one.fills_height().fills(), (700.0, 900.0));
    assert!(wide > 600.0, "{wide}");
}
