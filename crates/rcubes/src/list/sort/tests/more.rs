//! What a list has only on wish.

use iced_core::{Length, Padding};
use iced_widget::{column, container, space, text_input};

use super::*;

#[derive(Default)]
struct Page {
    rows: Vec<u32>,
    chosen: Chosen<u32>,
    typed: String,
    /// How high what stands below the rows is, if anything.
    foot: Option<f32>,
    /// The list is as high as its content.
    fits: bool,
    edge: bool,
    tells: bool,
    any_key: bool,
    goes_on: bool,
    line: bool,
    guest: Option<Hand>,
    heard: Vec<Event<u32>>,
}

#[derive(Debug, Clone)]
enum Heard {
    List(Event<u32>),
    Typed(String),
}

fn view(page: &Page) -> Element<'_, Heard> {
    let mut drag = look::Drag::default();
    if page.any_key {
        drag = drag.any_key();
    }
    if page.goes_on {
        drag = drag.goes_on();
    }
    if page.line {
        drag = drag.line_alone();
    }
    let look = look::List::new(|_, _| look::RowStyle::default());
    let look = look.row(ROW, 4.0).drag(drag);
    let name = |row: usize| format!("Row {}", page.rows[row]);
    let row = move |row: usize| text(format!("Row {}", page.rows[row])).size(12).into();
    let keys = Keys::from(&page.rows[..]);
    let mut list = List::new("Rows", keys, &page.chosen, name, row)
        .look(look)
        .on_event(Heard::List)
        .width(200)
        .height(if page.fits {
            Length::Shrink
        } else {
            Length::Fill
        })
        .sortable();
    if let Some(height) = page.foot {
        let field = text_input("New", &page.typed).on_input(Heard::Typed);
        list = list.foot(column![field, text("The end"), space()].height(height));
    }
    if page.edge {
        list = list.row_edge(|row| Padding::ZERO.left(if row == 1 { 100.0 } else { 0.0 }));
    }
    if page.tells {
        list = list.tells_let_go();
    }
    if let Some(hand) = &page.guest {
        list = list.takes(Some(hand));
    }
    Window::new(container(list)).into()
}

fn update(page: &mut Page, message: Heard) -> Task<Heard> {
    match message {
        Heard::Typed(words) => page.typed = words,
        Heard::List(event) => {
            let rows = Keys::from(&page.rows[..]);
            page.chosen.follow(&event, Arrows::Choose, &rows);
            drop(rows);
            if let Event::Move { keys, place } = &event {
                place.bring(&mut page.rows, keys, |row| *row);
            }
            page.heard.push(event);
        }
    }
    Task::none()
}

fn rig(count: u32, page: Page) -> Rig<Page, Heard> {
    let rows = (0..count).collect();
    Rig::new(Page { rows, ..page }, view, update, SIZE)
}

fn place(rig: &mut Rig<Page, Heard>, name: &str) -> Option<iced_core::Rectangle> {
    let texts = rig.texts();
    texts
        .iter()
        .find(|(text, _)| text == name)
        .map(|(_, at)| *at)
}

fn drag(rig: &mut Rig<Page, Heard>, way: &[Point]) {
    rig.hold(way[0], Button::Left);
    for to in &way[1..] {
        rig.point(*to);
    }
}

#[test]
fn what_is_below_the_rows_scrolls_with_them_and_keeps_its_state() {
    let foot = |foot| Page {
        foot: Some(foot),
        ..Page::default()
    };
    let mut rig = rig(4, foot(60.0));
    let end = place(&mut rig, "The end").expect("in sight");
    assert!(end.y > 4.0 * ROW && end.x == 4.0, "{end:?}");
    // Its field is one like any other.
    let field = Point::new(50.0, 4.0 * ROW + 10.0);
    rig.click(field);
    rig.write("ab");
    assert_eq!(rig.app.typed, "ab");
    assert!(rig.app.heard.is_empty(), "{:?}", rig.app.heard);
    // Many rows push it out of sight. It has the keyboard all the same.
    rig.app.rows = (0..100).collect();
    rig.write("c");
    assert_eq!(rig.app.typed, "abc");
    let low = Point::new(50.0, 100.0);
    rig.wheel(low, -999.0);
    rig.frame();
    let last = place(&mut rig, "Row 99").expect("in sight");
    let end = place(&mut rig, "The end").expect("in sight");
    assert!(
        last.y < SIZE.1 - 60.0 && last.y > SIZE.1 - 60.0 - ROW,
        "{last:?}"
    );
    assert!(end.y > SIZE.1 - 60.0 && end.y < SIZE.1, "{end:?}");
    // On it a row goes behind the last one.
    drag(
        &mut rig,
        &[last.center(), low, Point::new(50.0, SIZE.1 - 5.0)],
    );
    rig.let_go(Button::Left);
    drag(
        &mut rig,
        &[low, Point::new(50.0, 120.0), Point::new(50.0, SIZE.1 - 5.0)],
    );
    rig.let_go(Button::Left);
    assert_eq!(rig.app.rows.len(), 100);
    assert_ne!(rig.app.rows.last(), Some(&99));
    // Without rows it stands at the top, and a high one can be scrolled.
    rig.app.rows.clear();
    rig.app.foot = Some(500.0);
    rig.frame();
    rig.wheel(low, 999.0);
    rig.frame();
    let end = |rig: &mut Rig<Page, Heard>| place(rig, "The end").map(|at| at.y);
    let before = end(&mut rig).expect("in sight");
    assert!(before < 2.0 * ROW, "{before}");
    rig.wheel(low, -0.2);
    rig.frame();
    assert!(end(&mut rig).is_none_or(|now| now < before));
}

#[test]
fn a_list_as_high_as_its_content_counts_what_is_below() {
    let page = Page {
        foot: Some(50.0),
        fits: true,
        ..Page::default()
    };
    let mut rig = rig(3, page);
    let tree = rig.result(crate::access::tree()).unwrap_or_default();
    let list = tree
        .iter()
        .find(|node| node.info.role == crate::access::Role::List);
    assert_eq!(list.expect("a list").bounds.height, 3.0 * ROW + 50.0);
}

#[test]
fn single_rows_have_their_own_edge() {
    for (edge, all) in [(false, 3), (true, 2)] {
        let page = Page {
            edge,
            ..Page::default()
        };
        let mut rig = rig(3, page);
        for row in 0..3 {
            rig.click(at(row, 0.5));
        }
        assert_eq!(rig.app.heard.len(), all);
    }
}

#[test]
fn a_row_that_goes_nowhere_is_told_on_wish() {
    let beside = Point::new(300.0, 50.0);
    for tells in [false, true] {
        let ends = |act: &dyn Fn(&mut Rig<Page, Heard>)| {
            let page = Page {
                tells,
                ..Page::default()
            };
            let mut rig = rig(6, page);
            act(&mut rig);
            rig.frame();
            let events = rig.app.heard.iter();
            let events = events.filter(|event| !matches!(event, Event::Click { .. }));
            events.cloned().collect::<Vec<_>>()
        };
        let once = vec![Event::LetGo; usize::from(tells)];
        let drop_on = |to: Point| {
            move |rig: &mut Rig<Page, Heard>| {
                drag(rig, &[at(1, 0.5), at(3, 0.5), to]);
                rig.let_go(Button::Left);
            }
        };
        assert_eq!(ends(&drop_on(beside)), once);
        assert_eq!(ends(&drop_on(at(1, 0.6))), once, "where it stood");
        let escape = |rig: &mut Rig<Page, Heard>| {
            drag(rig, &[at(1, 0.5), at(3, 0.5)]);
            rig.named(Named::Escape);
            rig.let_go(Button::Left);
        };
        assert_eq!(ends(&escape), once);
        let gone = |rig: &mut Rig<Page, Heard>| {
            drag(rig, &[at(1, 0.5), at(3, 0.5)]);
            rig.app.rows.retain(|row| *row != 1);
            rig.frame();
            rig.let_go(Button::Left);
        };
        assert_eq!(ends(&gone), once);
        // A row that goes somewhere, and one that was only clicked.
        assert!(matches!(
            ends(&drop_on(at(3, 0.8)))[..],
            [Event::Move { .. }]
        ));
        assert_eq!(ends(&|rig| rig.click(at(1, 0.5))), []);
    }
}

#[test]
fn a_drag_goes_on_with_keys_and_other_windows_only_on_wish() {
    for wish in [false, true] {
        let page = Page {
            any_key: wish,
            goes_on: wish,
            ..Page::default()
        };
        let mut rig = rig(6, page);
        let keys = |keys| Input::Keyboard(iced_core::keyboard::Event::ModifiersChanged(keys));
        rig.send(keys(Modifiers::SHIFT));
        drag(&mut rig, &[at(1, 0.5), at(3, 0.8)]);
        rig.let_go(Button::Left);
        let moved = [0, 2, 3, 1, 4, 5];
        let still = [0, 1, 2, 3, 4, 5];
        assert_eq!(rig.app.rows, if wish { moved } else { still });
        rig.send(keys(Modifiers::empty()));
        rig.app.rows = still.to_vec();
        rig.click(at(0, 0.5));
        drag(&mut rig, &[at(1, 0.5), at(2, 0.5)]);
        rig.send(Input::Window(window::Event::Unfocused));
        rig.send(Input::Window(window::Event::Focused));
        rig.point(at(3, 0.8));
        rig.let_go(Button::Left);
        assert_eq!(rig.app.rows, if wish { moved } else { still });
    }
}

#[test]
fn a_list_without_rows_shows_the_line_on_wish() {
    let blue = |line, count| {
        let page = Page {
            line,
            guest: Some(Hand::new("Song")),
            ..Page::default()
        };
        let mut rig = rig(count, page);
        rig.point(Point::new(100.0, 60.0));
        let (size, dots) = rig.picture(&Theme::Light, 1.0);
        let accent = Theme::Light.palette().primary.into_rgba8();
        let near = |at: usize| (0..3).all(|c| dots[at * 4 + c].abs_diff(accent[c]) < 90);
        // At the left, where no words are.
        let rows = (0..size.height as usize).filter(|y| near(y * size.width as usize + 40));
        rows.collect::<Vec<_>>()
    };
    assert_eq!(blue(false, 0), Vec::<usize>::new());
    let line = blue(true, 0);
    assert!(!line.is_empty() && line.iter().all(|y| *y < 6), "{line:?}");
    assert_eq!(blue(false, 1), blue(true, 1));
}
