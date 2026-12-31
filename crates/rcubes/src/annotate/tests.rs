use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::touch::{self, Finger};
use iced_core::{Event as Input, Point, Rectangle, Size, Theme};
use iced_runtime::Task;
use rcubes_test::{Element, Rig};

use super::crop::allowed;
use super::{Event, Kind, Mark, Notes, Tool, annotate};
use crate::access::{self, Role};
use crate::board::{Grip, View};
use crate::focus::Window;
use crate::image::Handle;
use crate::theme::Rgb;

struct App {
    picture: Handle,
    notes: Notes,
    opened: Vec<u32>,
    asked: Vec<Option<u32>>,
}

fn at(x: f32, y: f32) -> Point {
    Point::new(x, y)
}

fn place(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
    Rectangle::new(at(x, y), Size::new(width, height))
}

fn view(app: &App) -> Element<'_, Event> {
    let picture = annotate("Garden", app.picture.clone(), &app.notes, |event| event);
    Window::new(picture).into()
}

type Tested = Rig<App, Event>;

/// A picture of 400 by 200 dots in the middle of 600 by 400 points: its corner is seen at 100, 100.
fn rig(tool: Tool) -> Tested {
    let picture = Handle::from_rgba(400, 200, [200, 220, 200, 255].repeat(400 * 200));
    let mut notes = Notes::new(400, 200);
    notes.take(tool);
    let app = App {
        picture,
        notes,
        opened: Vec::new(),
        asked: Vec::new(),
    };
    let update = |app: &mut App, event: Event| {
        app.opened.extend(event.opened());
        app.asked.extend(event.asked().map(|(mark, _)| mark));
        app.notes.update(event);
        Task::none()
    };
    let mut rig = Rig::new(app, view, update, (600.0, 400.0));
    rig.frame();
    assert_eq!(
        rig.app.notes.view(),
        View::At {
            middle: at(200.0, 100.0),
            zoom: 1.0
        }
    );
    rig
}

fn drag(rig: &mut Tested, from: (f32, f32), to: (f32, f32)) {
    let (from, to) = (at(from.0, from.1), at(to.0, to.1));
    rig.hold(from, Button::Left);
    rig.point(from + (to - from) * 0.5);
    rig.point(to);
    rig.let_go(Button::Left);
}

fn marks(rig: &Tested) -> Vec<(Kind, Rectangle)> {
    let marks = rig.app.notes.marks();
    marks.map(|(_, mark)| (mark.kind, mark.place())).collect()
}

fn picture(rig: &mut Tested) -> Vec<u8> {
    rig.picture(&Theme::Light, 1.0).1
}

/// The colour at a place of the window.
fn dot(rig: &mut Tested, x: usize, y: usize) -> [u8; 3] {
    let dots = picture(rig);
    let from = (y * 600 + x) * 4;
    [dots[from], dots[from + 1], dots[from + 2]]
}

fn ways(rig: &mut Tested) -> Vec<String> {
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let nodes = nodes
        .into_iter()
        .filter(|node| node.info.role == Role::GridCell);
    nodes
        .map(|node| {
            let value = node.info.state.value.unwrap_or_default();
            format!("{} at {value}", node.info.label)
        })
        .collect()
}

#[test]
fn the_picture_lies_where_the_numbers_say() {
    let mut rig = rig(Tool::Choose);
    assert_eq!(dot(&mut rig, 104, 104), [200, 220, 200]);
    assert_ne!(dot(&mut rig, 96, 150), [200, 220, 200]);
    assert_ne!(dot(&mut rig, 504, 150), [200, 220, 200]);
}

#[test]
fn every_kind_is_drawn_and_told() {
    let mut rig = rig(Tool::Choose);
    for (nth, kind) in Kind::ALL.into_iter().enumerate() {
        let x = 110.0 + 45.0 * nth as f32;
        rig.app.notes.take(Tool::Draw(kind));
        rig.frame();
        drag(&mut rig, (x, 120.0), (x + 35.0, 150.0));
    }
    let found = marks(&rig);
    assert_eq!(found.len(), 8);
    for (nth, (kind, there)) in found.into_iter().enumerate() {
        let x = 10.0 + 45.0 * nth as f32;
        let wanted = match kind {
            // It is as large as it is, around where the pointer went down.
            Kind::Number => place(x - 16.0, 4.0, 32.0, 32.0),
            _ => place(x, 20.0, 35.0, 30.0),
        };
        assert_eq!((kind, there), (Kind::ALL[nth], wanted));
    }
    let told = ways(&mut rig);
    assert_eq!(told[0], "Box at 10, 20, 35 × 30");
    assert_eq!(told[6], "Number: 1 at 264, 4, 32 × 32");
    assert_eq!(rig.restless(), None);
}

#[test]
fn a_click_sets_a_number_and_words_but_no_box() {
    let mut rig = rig(Tool::Draw(Kind::Number));
    for x in [150.0, 250.0, 350.0] {
        rig.click(at(x, 200.0));
    }
    let numbers = |rig: &Tested| {
        let marks = rig.app.notes.marks();
        marks
            .map(|(_, mark)| mark.words.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(numbers(&rig), ["1", "2", "3"]);
    rig.app.notes.take(Tool::Draw(Kind::Box));
    rig.frame();
    rig.click(at(300.0, 250.0));
    assert_eq!(numbers(&rig).len(), 3);
    rig.app.notes.take(Tool::Draw(Kind::Text));
    rig.frame();
    rig.click(at(150.0, 250.0));
    rig.app.notes.write("P");
    rig.app.notes.write("Po");
    rig.app.notes.write("Pond");
    rig.frame();
    assert_eq!(ways(&mut rig)[3], "Text: Pond at 50, 150, 140 × 36");
    // All letters together are one step.
    rig.app.notes.undo();
    assert_eq!(numbers(&rig), ["1", "2", "3", ""]);
    rig.app.notes.undo();
    assert_eq!(numbers(&rig).len(), 3);
    rig.app.notes.redo();
    rig.app.notes.redo();
    assert_eq!(numbers(&rig)[3], "Pond");
    assert!(!rig.app.notes.can_redo());
}

#[test]
fn a_note_stays_at_its_place_when_one_comes_closer() {
    let mut rig = rig(Tool::Draw(Kind::Cover));
    drag(&mut rig, (150.0, 150.0), (200.0, 180.0));
    let before = marks(&rig);
    assert_eq!(dot(&mut rig, 170, 160), [0, 0, 0]);
    rig.app.notes.take(Tool::Choose);
    rig.frame();
    rig.send(Input::Keyboard(keyboard::Event::ModifiersChanged(
        Modifiers::COMMAND,
    )));
    rig.wheel(at(100.0, 100.0), 3.0);
    assert_eq!(marks(&rig), before);
    // 1.25 to the third is 1.953, from the corner of the picture on.
    for (x, y, is_covered) in [
        (203, 203, true),
        (290, 250, true),
        (192, 192, false),
        (300, 262, false),
    ] {
        assert_eq!(dot(&mut rig, x, y) == [0, 0, 0], is_covered, "{x} {y}");
    }
}

#[test]
fn everything_goes_with_the_keys() {
    let mut rig = rig(Tool::Draw(Kind::Arrow));
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert_eq!(
        marks(&rig),
        [(Kind::Arrow, place(140.0, 60.0, 120.0, 80.0))]
    );
    rig.press(Key::Named(Named::ArrowRight), Modifiers::ALT);
    assert_eq!(
        marks(&rig),
        [(Kind::Arrow, place(150.0, 60.0, 120.0, 80.0))]
    );
    rig.press(
        Key::Named(Named::ArrowDown),
        Modifiers::ALT | Modifiers::SHIFT,
    );
    assert_eq!(
        marks(&rig),
        [(Kind::Arrow, place(150.0, 60.0, 120.0, 90.0))]
    );
    // The second one gets the keys at once.
    rig.app.notes.take(Tool::Draw(Kind::Number));
    rig.frame();
    rig.named(Named::Enter);
    rig.press(Key::Named(Named::ArrowUp), Modifiers::ALT);
    assert_eq!(
        marks(&rig)[1],
        (Kind::Number, place(184.0, 74.0, 32.0, 32.0))
    );
    rig.app.notes.take(Tool::Choose);
    rig.frame();
    rig.named(Named::Enter);
    assert_eq!(rig.app.opened, [1]);
    rig.named(Named::Delete);
    assert_eq!(marks(&rig).len(), 1);
    rig.app.notes.undo();
    assert_eq!(marks(&rig).len(), 2);
}

#[test]
fn a_part_is_cut_out() {
    let mut rig = rig(Tool::Crop);
    // It began outside, so it begins at the edge.
    drag(&mut rig, (60.0, 80.0), (300.0, 250.0));
    assert_eq!(rig.app.notes.crop(), Some(place(0.0, 0.0, 200.0, 150.0)));
    // What is cut off is dark.
    assert_eq!(dot(&mut rig, 150, 150), [200, 220, 200]);
    assert!(dot(&mut rig, 450, 150)[0] < 120);
    // It is moved, but not out of the picture.
    drag(&mut rig, (200.0, 200.0), (590.0, 210.0));
    assert_eq!(rig.app.notes.crop(), Some(place(200.0, 10.0, 200.0, 150.0)));
    // Near the edge the board went along, so the picture lies elsewhere now.
    let View::At { middle, .. } = rig.app.notes.view() else {
        panic!("a place");
    };
    assert!(middle.distance(at(211.2, 100.0)) < 0.01, "{middle:?}");
    rig.app.notes.show(rig.app.notes.whole());
    rig.app.notes.set_ratio(Some(1.0));
    rig.frame();
    let crop = rig.app.notes.crop().expect("a part");
    assert_eq!(crop.width, crop.height);
    rig.named(Named::Delete);
    assert_eq!(rig.app.notes.crop(), None);
    drag(&mut rig, (400.0, 250.0), (250.0, 240.0));
    assert_eq!(rig.app.notes.crop(), Some(place(150.0, 0.0, 150.0, 150.0)));
}

#[test]
fn a_part_keeps_its_ratio_and_the_other_side_stays() {
    let picture = Size::new(400.0, 200.0);
    for ratio in [None, Some(1.0), Some(16.0 / 9.0), Some(0.1), Some(50.0)] {
        for grip in [
            Grip::UpperLeft,
            Grip::Top,
            Grip::UpperRight,
            Grip::Right,
            Grip::LowerRight,
            Grip::Bottom,
            Grip::LowerLeft,
            Grip::Left,
        ] {
            for wanted in [
                place(100.0, 50.0, 120.0, 90.0),
                place(-50.0, -70.0, 700.0, 500.0),
                place(399.0, 199.0, 0.0, 0.0),
                place(10.4, 20.6, 33.3, 0.2),
                place(399.8, 199.7, 50.0, 50.0),
                place(-30.0, -30.0, 30.3, 30.2),
                place(500.0, 300.0, 10.0, 10.0),
            ] {
                let there = allowed(wanted, grip, ratio, picture, None);
                let is_whole = |number: f32| number.fract() == 0.0;
                let numbers = [there.x, there.y, there.width, there.height];
                assert!(numbers.into_iter().all(is_whole), "{there:?}");
                assert!(there.width >= 1.0 && there.height >= 1.0, "{there:?}");
                let inside = there.is_within(&Rectangle::with_size(picture));
                assert!(inside, "{grip:?} {ratio:?} {wanted:?} {there:?}");
                if let Some(ratio) = ratio.filter(|_| there.width > 8.0 && there.height > 8.0) {
                    let off = there.width - there.height * ratio;
                    assert!(off.abs() <= ratio.max(1.0), "{ratio} {there:?}");
                }
            }
        }
    }
    let there = allowed(
        place(100.0, 50.0, 120.0, 90.0),
        Grip::UpperLeft,
        Some(2.0),
        picture,
        None,
    );
    assert_eq!(there, place(100.0, 80.0, 120.0, 60.0));
}

#[test]
fn a_change_of_the_look_is_one_step() {
    let mut rig = rig(Tool::Draw(Kind::Line));
    drag(&mut rig, (150.0, 150.0), (250.0, 180.0));
    let notes = &mut rig.app.notes;
    let blue = Rgb([0, 0, 255]);
    notes.set_color(blue);
    notes.set_color(blue);
    notes.set_width(9.0);
    notes.set_width(f32::NAN);
    let look = |notes: &Notes| notes.only().map(|mark| (mark.color, mark.width));
    assert_eq!(look(notes), Some((blue, 1.0)));
    notes.undo();
    notes.undo();
    notes.undo();
    assert_eq!(look(notes), Some((super::RED, 4.0)));
    notes.undo();
    assert_eq!((notes.only(), notes.can_undo()), (None, false));
}

#[test]
fn stored_notes_come_back() {
    let mark = Mark {
        kind: Kind::Pen,
        points: vec![at(1.0, 2.0), at(30.0, 40.0), at(50.0, 10.0)],
        color: super::RED,
        width: 3.0,
        words: String::new(),
    };
    let odd = Mark {
        points: vec![at(f32::NAN, 0.0), at(1e30, f32::INFINITY)],
        ..mark.clone()
    };
    let none = Mark {
        points: Vec::new(),
        kind: Kind::Text,
        ..mark.clone()
    };
    let notes = Notes::new(0, u32::MAX).with([mark.clone(), odd, none]);
    assert_eq!(notes.marks().next(), Some((0, &mark)));
    assert!(!notes.can_undo());
    let mut rig = rig(Tool::Choose);
    rig.app.notes = notes;
    rig.frame();
    let _ = picture(&mut rig);
}

#[test]
fn a_menu_says_which_note_it_is_for() {
    let mut rig = rig(Tool::Draw(Kind::Cover));
    drag(&mut rig, (150.0, 150.0), (200.0, 180.0));
    for x in [170.0, 350.0] {
        rig.hold(at(x, 160.0), Button::Right);
        rig.let_go(Button::Right);
    }
    assert_eq!(rig.app.asked, [Some(0), None]);
}

#[test]
fn a_number_is_seen_in_its_circle() {
    for words in ["1", "8", "25"] {
        let mut rig = rig(Tool::Choose);
        let mark = |words: &str| Mark {
            kind: Kind::Number,
            points: vec![at(100.0, 100.0), at(132.0, 132.0)],
            color: super::RED,
            width: 4.0,
            words: words.to_owned(),
        };
        rig.app.notes = Notes::new(400, 200).with([mark("")]);
        rig.frame();
        let without = picture(&mut rig);
        rig.app.notes = Notes::new(400, 200).with([mark(words)]);
        rig.frame();
        assert!(picture(&mut rig) != without, "{words}");
    }
}

#[test]
fn everything_goes_with_a_finger() {
    let mut rig = rig(Tool::Draw(Kind::Box));
    let go = |rig: &mut Tested, id: u64, ways: &[(f32, f32)], ends: bool| {
        let id = Finger(id);
        for (nth, (x, y)) in ways.iter().enumerate() {
            let position = at(*x, *y);
            rig.send(Input::Touch(if nth == 0 {
                touch::Event::FingerPressed { id, position }
            } else {
                touch::Event::FingerMoved { id, position }
            }));
        }
        if let Some((x, y)) = ways.last().filter(|_| ends) {
            let position = at(*x, *y);
            rig.send(Input::Touch(touch::Event::FingerLifted { id, position }));
        }
        crate::clock::pass(std::time::Duration::from_secs(1));
    };
    go(
        &mut rig,
        1,
        &[(150.0, 150.0), (200.0, 170.0), (250.0, 200.0)],
        true,
    );
    assert_eq!(marks(&rig), [(Kind::Box, place(50.0, 50.0, 100.0, 50.0))]);
    // The second finger comes to enlarge the picture, so the first one draws nothing.
    go(&mut rig, 1, &[(300.0, 150.0), (350.0, 200.0)], false);
    go(&mut rig, 2, &[(450.0, 200.0)], true);
    rig.send(Input::Touch(touch::Event::FingerLifted {
        id: Finger(1),
        position: at(350.0, 200.0),
    }));
    assert_eq!(marks(&rig).len(), 1);
    rig.app.notes.show(rig.app.notes.whole());
    rig.app.notes.take(Tool::Choose);
    rig.frame();
    // It is chosen since it was drawn, so a finger moves it, and takes it at a corner.
    go(
        &mut rig,
        1,
        &[(200.0, 175.0), (220.0, 185.0), (240.0, 197.0)],
        true,
    );
    assert_eq!(marks(&rig), [(Kind::Box, place(90.0, 72.0, 100.0, 50.0))]);
    go(
        &mut rig,
        1,
        &[(290.0, 222.0), (300.0, 240.0), (320.0, 252.0)],
        true,
    );
    assert_eq!(marks(&rig), [(Kind::Box, place(90.0, 72.0, 130.0, 80.0))]);
    rig.app.notes.take(Tool::Crop);
    rig.frame();
    go(
        &mut rig,
        1,
        &[(150.0, 150.0), (200.0, 200.0), (300.0, 250.0)],
        true,
    );
    assert_eq!(rig.app.notes.crop(), Some(place(50.0, 50.0, 150.0, 100.0)));
}

#[test]
fn a_large_photo_is_seen_as_a_whole() {
    let mut rig = rig(Tool::Choose);
    rig.app.notes = Notes::new(8064, 6048);
    rig.frame();
    rig.frame();
    let zoom = rig.app.notes.view().zoom().expect("an answer");
    assert!(8064.0 * zoom <= 600.0 && 6048.0 * zoom <= 400.0, "{zoom}");
}

/// The rulers count in steps, and beyond some millions a number does not grow by one any more.
#[test]
fn a_note_far_away_does_not_stop_the_rulers() {
    let mut rig = rig(Tool::Choose);
    let far = Mark {
        kind: Kind::Box,
        points: vec![at(9e8, 9e8), at(9e8 + 100.0, 9e8 + 100.0)],
        color: super::RED,
        width: 4.0,
        words: String::new(),
    };
    rig.app.notes = Notes::new(400, 200).with([far]);
    rig.app.notes.show(View::At {
        middle: at(9e8, 9e8),
        zoom: 1.0,
    });
    rig.frame();
    let _ = picture(&mut rig);
}

#[test]
fn what_changes_nothing_is_no_step() {
    let mut rig = rig(Tool::Crop);
    rig.app.notes.set_crop(Some(place(0.0, 0.0, 100.0, 50.0)));
    rig.app.notes.set_crop(Some(place(0.0, 0.0, 200.0, 50.0)));
    rig.app.notes.undo();
    rig.frame();
    rig.named(Named::Tab);
    // It lies at the edge already.
    rig.press(Key::Named(Named::ArrowLeft), Modifiers::ALT);
    assert!(rig.app.notes.can_redo());
    rig.app.notes.set_crop(Some(place(f32::NAN, 0.0, 9.0, 9.0)));
    assert_eq!(rig.app.notes.crop(), Some(place(0.0, 0.0, 100.0, 50.0)));

    rig.app.notes = Notes::new(400, 200);
    rig.app.notes.take(Tool::Draw(Kind::Box));
    rig.frame();
    rig.frame();
    drag(&mut rig, (150.0, 150.0), (250.0, 180.0));
    rig.app.notes.take(Tool::Choose);
    rig.frame();
    // It is taken back while somebody still drags it.
    rig.hold(at(200.0, 165.0), Button::Left);
    rig.point(at(230.0, 175.0));
    rig.app.notes.undo();
    rig.let_go(Button::Left);
    assert_eq!(marks(&rig), []);
    assert_eq!(
        (rig.app.notes.can_undo(), rig.app.notes.can_redo()),
        (false, true)
    );
}

#[test]
fn a_part_with_a_ratio_grows_with_every_arrow() {
    let mut rig = rig(Tool::Crop);
    rig.app.notes.set_ratio(Some(2.0));
    rig.app
        .notes
        .set_crop(Some(place(100.0, 50.0, 100.0, 50.0)));
    rig.frame();
    rig.named(Named::Tab);
    let mut wide = Vec::new();
    for arrow in [
        Named::ArrowDown,
        Named::ArrowUp,
        Named::ArrowRight,
        Named::ArrowLeft,
    ] {
        rig.press(Key::Named(arrow), Modifiers::ALT | Modifiers::SHIFT);
        let crop = rig.app.notes.crop().expect("a part");
        assert_eq!(crop.width, crop.height * 2.0);
        wide.push(crop.width);
    }
    assert_eq!(wide, [120.0, 100.0, 110.0, 100.0]);
}

#[test]
fn a_square_way_with_a_ratio_keeps_the_corner_where_it_began() {
    let mut rig = rig(Tool::Crop);
    rig.app.notes.set_ratio(Some(2.0));
    rig.frame();
    let shift = keyboard::Event::ModifiersChanged(Modifiers::SHIFT);
    rig.send(Input::Keyboard(shift));
    drag(&mut rig, (200.0, 250.0), (300.0, 230.0));
    assert_eq!(rig.app.notes.crop(), Some(place(100.0, 100.0, 100.0, 50.0)));
}
