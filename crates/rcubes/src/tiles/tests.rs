use iced_core::keyboard::key::Named;
use iced_core::{Point, Rectangle};
use iced_runtime::Task;
use iced_widget::text;
use rcubes_test::{Element, Rig};

use super::Tiles;
use crate::focus::Window;
use crate::list::{Arrows, Chosen, Event, Group, Keys, Sight};
use crate::look;

struct App {
    count: usize,
    chosen: Chosen<usize>,
    heard: Vec<Event<usize>>,
    sights: Vec<Sight>,
}

#[derive(Debug, Clone)]
enum Message {
    Tiles(Event<usize>),
    Sight(Sight),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Tiles(event) => {
            let keys = Keys::new(app.count, |at| at);
            app.chosen.follow(&event, Arrows::Choose, &keys);
            app.heard.push(event);
        }
        Message::Sight(sight) => app.sights.push(sight),
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let tile = |at: usize, width: f32| text(format!("Tile {at}")).size(12).width(width).into();
    let bar = look::Bar {
        width: 8.0,
        left: 1.0,
        right: 1.0,
        ..look::Bar::default()
    };
    let look = look::List::new(|_, _| look::RowStyle::default()).row(20.0, 0.0);
    let look = look.bar(bar, |_, _| look::thumb(iced_core::Color::BLACK, 0.0));
    let keys = Keys::new(app.count, |at| at);
    let name = |at: usize| format!("Tile {at}");
    let tiles = Tiles::new("Pictures", keys, &app.chosen, name, tile)
        .on_event(Message::Tiles)
        .on_sight(Message::Sight)
        .shape(look::Tiles::new(90.0, 20.0).gap(10.0).lead(12.0))
        .look(look);
    Window::new(tiles).into()
}

/// Four in a line, each 90 wide and 110 high with a gap of 10, below a room of 12. The bar has 10.
fn rig(count: usize) -> Rig<App, Message> {
    let app = App {
        count,
        chosen: Chosen::default(),
        heard: Vec::new(),
        sights: Vec::new(),
    };
    Rig::new(app, view, update, (400.0, 300.0))
}

fn place(rig: &mut Rig<App, Message>, at: usize) -> Rectangle {
    let wanted = format!("Tile {at}");
    let mut texts = rig.texts().into_iter();
    texts.find(|(words, _)| *words == wanted).expect("a tile").1
}

fn goes(rig: &mut Rig<App, Message>, key: Named) -> usize {
    rig.named(key);
    *rig.app.chosen.cursor().expect("a cursor")
}

#[test]
fn as_many_stand_beside_each_other_as_there_is_room_for() {
    let none = look::Tiles::new(0.0, 0.0);
    assert_eq!(none.fit(300.0).0, 300, "not without end");
    assert_eq!(none.fit(f32::INFINITY).0, 1);
    let shape = look::Tiles::new(148.0, 46.0).gap(14.0);
    assert_eq!(shape.fit(976.0), (6, 151.0));
    assert_eq!(shape.fit(309.0), (1, 309.0), "two need 310");
    assert_eq!(shape.fit(310.0), (2, 148.0));
    assert_eq!(shape.fit(40.0), (1, 40.0));
    let fixed = shape.fixed();
    assert_eq!(fixed.fit(309.0), (1, 148.0));
    assert_eq!(fixed.fit(470.0), (2, 148.0));
    assert_eq!(fixed.fit(472.0), (3, 148.0));
    assert_eq!(fixed.fit(40.0), (1, 148.0));
    let mut rig = rig(10);
    assert_eq!(place(&mut rig, 5).x, 100.0);
    assert!(place(&mut rig, 5).y > 132.0);
}

/// Down from above a shorter last line leads to its last tile.
#[test]
fn the_arrows_lead_in_all_directions() {
    let mut rig = rig(10);
    rig.named(Named::Tab);
    assert_eq!(goes(&mut rig, Named::ArrowRight), 0);
    assert_eq!(goes(&mut rig, Named::ArrowLeft), 0);
    assert_eq!(goes(&mut rig, Named::ArrowRight), 1);
    assert_eq!(goes(&mut rig, Named::ArrowDown), 5);
    assert_eq!(goes(&mut rig, Named::ArrowRight), 6);
    assert_eq!(goes(&mut rig, Named::ArrowRight), 7);
    assert_eq!(goes(&mut rig, Named::ArrowDown), 9, "the last line has two");
    assert_eq!(goes(&mut rig, Named::ArrowDown), 9);
    assert_eq!(goes(&mut rig, Named::ArrowRight), 9);
    assert_eq!(goes(&mut rig, Named::ArrowUp), 5);
    assert_eq!(goes(&mut rig, Named::Home), 0);
    assert_eq!(goes(&mut rig, Named::ArrowUp), 0);
    assert_eq!(
        goes(&mut rig, Named::PageDown),
        4,
        "the last one all in sight"
    );
    assert_eq!(goes(&mut rig, Named::PageUp), 0);
    assert_eq!(goes(&mut rig, Named::End), 9);
    // From the last but one line, on the right.
    rig.app.chosen = Chosen::one(7);
    rig.frame();
    assert_eq!(goes(&mut rig, Named::PageDown), 9);
}

#[test]
fn a_click_between_two_tiles_chooses_none() {
    let mut rig = rig(10);
    for beside in [
        Point::new(95.0, 50.0),
        Point::new(50.0, 126.0),
        Point::new(50.0, 6.0),
        Point::new(250.0, 270.0),
    ] {
        rig.click(beside);
    }
    assert!(rig.app.heard.is_empty(), "{:?}", rig.app.heard);
    rig.click(Point::new(150.0, 200.0));
    assert_eq!(rig.app.chosen, Chosen::one(5));
}

#[test]
fn only_the_lines_in_sight_are_built_and_the_program_hears_which() {
    let mut rig = rig(100_000);
    rig.frame();
    // Three lines in sight and one more.
    let columns = 4;
    assert_eq!(
        rig.app.sights,
        [Sight {
            rows: 0..16,
            columns
        }]
    );
    rig.frame();
    assert_eq!(rig.app.sights.len(), 1, "nothing new");
    rig.wheel(Point::new(50.0, 50.0), -100.0);
    rig.frame();
    let sight = rig.app.sights.last().expect("told");
    assert!(
        sight.rows.start > 100 && sight.rows.len() <= 24,
        "{sight:?}"
    );
    rig.named(Named::Tab);
    rig.named(Named::End);
    rig.frame();
    let last = rig.app.sights.last().expect("told");
    assert_eq!(last.rows.end, 100_000);
    assert!(place(&mut rig, 99_999).y < 300.0);
}

/// The first line comes back with the room above it, and a new width keeps the place.
#[test]
fn the_cursor_is_in_sight_and_a_new_width_keeps_the_place() {
    let mut rig = rig(100);
    let first = place(&mut rig, 0).y;
    rig.named(Named::Tab);
    rig.app.chosen = Chosen::one(4);
    rig.frame();
    // The third line ends at the lower edge. Its gap, 10, is given up for the room above.
    rig.named(Named::ArrowDown);
    let moved = place(&mut rig, 8).y - first;
    assert!((moved - (2.0 * 120.0 - 62.0)).abs() < 0.1, "{moved}");
    rig.named(Named::End);
    rig.named(Named::Home);
    let moved = place(&mut rig, 0).y - first;
    assert!(moved.abs() < 0.1, "{moved}");
    rig.wheel(Point::new(50.0, 50.0), -20.0);
    rig.frame();
    let first = |rig: &mut Rig<App, Message>| rig.texts()[0].0.clone();
    assert_eq!(first(&mut rig), "Tile 40");
    // Three beside each other.
    rig.resize((300.0, 300.0));
    rig.frame();
    assert_eq!(first(&mut rig), "Tile 39");
}

/// Its look may lay the bar over the edge of the tiles, and it is held there all the same.
#[test]
fn a_bar_without_room_of_its_own_can_be_dragged() {
    let app = App {
        count: 1_000,
        chosen: Chosen::default(),
        heard: Vec::new(),
        sights: Vec::new(),
    };
    fn view(app: &App) -> Element<'_, Message> {
        let look = look::List::new(|_, _| look::RowStyle::default()).row(20.0, 0.0);
        let look = look.scrollable(-10.0, iced_widget::scrollable::default);
        let tile = |at: usize, _: f32| text(format!("Tile {at}")).into();
        let keys = Keys::new(app.count, |at| at);
        let tiles = Tiles::new("Pictures", keys, &app.chosen, |_| String::new(), tile);
        tiles.on_event(Message::Tiles).look(look).into()
    }
    let mut rig = Rig::new(app, view, update, (400.0, 300.0));
    rig.click(Point::new(395.0, 150.0));
    let (first, _) = rig.texts()[0].clone();
    assert!(first != "Tile 0", "{first}");
    assert!(rig.app.heard.is_empty());
}

/// Each width has its own height of a line.
#[test]
fn the_tile_at_the_top_stays_while_the_window_is_drawn_smaller_and_larger() {
    let mut rig = rig(1_000);
    rig.resize((1_010.0, 300.0));
    rig.wheel(Point::new(50.0, 50.0), -21.0);
    rig.frame();
    let before = rig.texts();
    for step in (1_u8..10).chain((0..9).rev()) {
        rig.resize((1_010.0 - 90.0 * f32::from(step), 300.0));
        rig.frame();
    }
    assert_eq!(rig.texts(), before);
}

/// Of a tile that is half scrolled over, half stays in sight when it gets lower.
#[test]
fn a_new_width_does_not_scroll_past_the_tile_at_the_top() {
    let mut rig = rig(1_000);
    rig.resize((199.0, 300.0));
    rig.wheel(Point::new(50.0, 50.0), -21.0);
    rig.frame();
    let before = place(&mut rig, 10).y;
    assert!((-30.0..30.0).contains(&before), "{before}");
    // Two beside each other, about half as high.
    rig.resize((200.0, 300.0));
    rig.frame();
    let after = place(&mut rig, 10).y;
    assert!((-30.0..30.0).contains(&after), "{after}");
}

/// Other tiles at the same places are others all the same.
#[test]
fn the_program_hears_when_others_stand_there() {
    fn view(app: &App) -> Element<'_, Message> {
        let first = app.heard.len();
        let tile = |at: usize, _: f32| text(format!("Tile {at}")).into();
        let keys = Keys::new(app.count, move |at| at + first);
        let name = |at: usize| format!("Tile {at}");
        let tiles = Tiles::new("Pictures", keys, &app.chosen, name, tile);
        tiles.on_sight(Message::Sight).into()
    }
    let app = App {
        count: 100,
        chosen: Chosen::default(),
        heard: Vec::new(),
        sights: Vec::new(),
    };
    let mut rig = Rig::new(app, view, update, (400.0, 300.0));
    rig.frame();
    assert_eq!(rig.app.sights.len(), 1);
    rig.app.heard.push(Event::Open(0));
    rig.frame();
    rig.frame();
    assert_eq!(rig.app.sights.len(), 2);
    assert_eq!(rig.app.sights[0], rig.app.sights[1]);
}

/// Prints how long a turn of the wheel takes, with the view and the layout, and a picture.
/// `cargo test --release -p rcubes tests::measure -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn measure() {
    for count in [100, 100_000, 1_000_000] {
        let mut rig = rig(count);
        rig.picture(&iced_core::Theme::Light, 1.0);
        let start = std::time::Instant::now();
        for _ in 0..200 {
            rig.wheel(Point::new(50.0, 50.0), -1.0);
        }
        let turn = start.elapsed() / 200;
        let start = std::time::Instant::now();
        for _ in 0..20 {
            rig.picture(&iced_core::Theme::Light, 1.0);
        }
        let picture = start.elapsed() / 20;
        println!("{count:>9} tiles: {turn:?} a turn, {picture:?} a picture");
    }
}

/// As in a list, the line below is no part of it.
#[test]
fn the_line_below_a_tile_is_not_pressed() {
    fn view(app: &App) -> Element<'_, Message> {
        let tile = |at: usize, _: f32| text(format!("Tile {at}")).into();
        let keys = Keys::new(app.count, |at| at);
        let line = look::Line {
            above: 10.0,
            ..look::Line::default()
        };
        let look = look::List::new(|_, _| look::RowStyle::default()).row(20.0, 0.0);
        let look = look.line(line, |_| iced_core::Color::BLACK);
        let look = look.scrollable(0.0, iced_widget::scrollable::default);
        let name = |at: usize| format!("Tile {at}");
        let tiles = Tiles::new("Pictures", keys, &app.chosen, name, tile);
        let shape = look::Tiles::new(90.0, 20.0);
        tiles
            .on_event(Message::Tiles)
            .look(look)
            .shape(shape)
            .into()
    }
    let app = App {
        count: 2,
        chosen: Chosen::default(),
        heard: Vec::new(),
        sights: Vec::new(),
    };
    // One tile, 100 wide and 120 high.
    let mut rig = Rig::new(app, view, update, (100.0, 300.0));
    rig.click(Point::new(50.0, 105.0));
    assert!(rig.app.heard.is_empty(), "{:?}", rig.app.heard);
    rig.click(Point::new(50.0, 95.0));
    assert_eq!(rig.app.chosen, Chosen::one(0));
}

#[test]
fn the_last_tile_is_whole_without_the_gap_below_it() {
    fn view(app: &App) -> Element<'_, Message> {
        let tile = |at: usize, width: f32| text(format!("Tile {at}")).size(12).width(width).into();
        let look = look::List::new(|_, _| look::RowStyle::default()).row(20.0, 0.0);
        let keys = Keys::new(app.count, |at| at);
        let name = |at: usize| format!("Tile {at}");
        let tiles = Tiles::new("Pictures", keys, &app.chosen, name, tile)
            .on_event(Message::Tiles)
            .shape(look::Tiles::new(90.0, 20.0).gap(10.0).lead(12.0))
            .look(look.around(0.0, -10.0));
        Window::new(tiles).into()
    }
    let mut rig = Rig::new(rig(40).app, view, update, (400.0, 300.0));
    rig.click(Point::new(50.0, 50.0));
    rig.named(Named::End);
    rig.frame();
    let tree = rig.result(crate::access::tree()).expect("a tree");
    let is_last = |node: &&crate::access::Node| node.info.label == "Tile 39";
    let last = tree.iter().find(is_last).expect("in sight").bounds;
    assert_eq!(last.y + last.height, 300.0);
}

/// Tiles that scroll as in a scrollable, and what the program heard of that.
mod dots {
    use iced_core::Vector;
    use iced_core::widget::{Id, Operation, operation::Scrollable};
    use iced_widget::{Column, scrollable, space};

    use super::{Chosen, Element, Keys, Point, Rectangle, Rig, Task, Tiles, look, text};
    use crate::list::Scrolled;

    struct Page {
        count: usize,
        chosen: Chosen<usize>,
        /// Made by iced alone.
        own: bool,
        start: Option<f32>,
        by_dots: bool,
        hidden: bool,
        heard: Vec<Scrolled>,
    }

    /// Lines of 120, as many as there are numbers.
    fn view(page: &Page) -> Element<'_, Scrolled> {
        if page.hidden {
            return text("Another page").into();
        }
        let tile = |at: usize| text(format!("Tile {at}")).size(12);
        if page.own {
            let rows = (0..page.count).map(|at| space_after(tile(at)));
            let rows = Column::with_children(rows);
            return scrollable(rows).id("page").width(400).height(300).into();
        }
        let look = look::List::new(|_, _| look::RowStyle::default()).row(20.0, 0.0);
        let keys = Keys::new(page.count, |at| at);
        let shape = look::Tiles::new(300.0, -270.0).gap(10.0);
        let bar = look::Bar {
            left: -10.0,
            width: 10.0,
            right: 0.0,
            ..look::Bar::default()
        };
        let look = look.bar(bar, |_, _| look::thumb(iced_core::Color::BLACK, 0.0));
        let name = |at: usize| format!("Tile {at}");
        let mut tiles = Tiles::new("Page", keys, &page.chosen, name, move |at, _| {
            space_after(tile(at))
        })
        .on_scroll(|to| to)
        .id("page")
        .shape(shape)
        .look(look);
        if let Some(start) = page.start {
            tiles = tiles.starts_at(start);
        }
        if page.by_dots {
            tiles = tiles.like_scrollable();
        }
        tiles.into()
    }

    fn space_after<'a>(tile: iced_widget::Text<'a>) -> Element<'a, Scrolled> {
        iced_widget::column![tile, space()].height(140).into()
    }

    fn page(own: bool, by_dots: bool, start: Option<f32>) -> Rig<Page, Scrolled> {
        let page = Page {
            count: 50,
            chosen: Chosen::default(),
            own,
            start,
            by_dots,
            hidden: false,
            heard: Vec::new(),
        };
        let update: fn(&mut Page, Scrolled) -> Task<Scrolled> = |page, to| {
            page.heard.push(to);
            Task::none()
        };
        Rig::new(page, view, update, (400.0, 300.0))
    }

    /// How far it is moved, as an operation hears it, and where that sees the texts.
    #[derive(Default)]
    struct Told(Option<Vector>, Vec<(String, f32)>);

    impl Operation for Told {
        fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
            visit(self);
        }

        fn scrollable(
            &mut self,
            id: Option<&Id>,
            _: Rectangle,
            _: Rectangle,
            moved: Vector,
            _: &mut dyn Scrollable,
        ) {
            if id == Some(&Id::new("page")) {
                self.0 = Some(moved);
            }
        }

        fn text(&mut self, _: Option<&Id>, bounds: Rectangle, text: &str) {
            self.1.push((text.to_owned(), bounds.y));
        }
    }

    fn told(rig: &mut Rig<Page, Scrolled>) -> (f32, f32) {
        let mut told = Told::default();
        rig.operate(&mut told);
        let tile = told.1.iter().find(|(text, _)| text == "Tile 4");
        let moved = told.0.expect("a page").y;
        (moved, tile.map_or(f32::NAN, |(_, y)| *y))
    }

    #[test]
    fn a_program_hears_where_they_are_and_begins_there_again() {
        let mut rig = page(false, false, None);
        rig.wheel(Point::new(50.0, 50.0), -3.0);
        let last = *rig.app.heard.last().expect("a place");
        assert!(last.offset > 0.0);
        assert_eq!((last.height, last.total), (300.0, 50.0 * line(&mut rig)));
        rig.app.hidden = true;
        rig.frame();
        rig.app.hidden = false;
        rig.app.start = Some(last.offset);
        // The cursor is somewhere else, which moves nothing.
        rig.app.chosen = Chosen::one(40);
        rig.frame();
        assert_eq!(rig.app.heard.last(), Some(&last));
        // From then on it follows as ever.
        rig.app.chosen = Chosen::one(0);
        rig.frame();
        assert_eq!(rig.app.heard.last().map(|to| to.offset), Some(0.0));
        rig.app.start = Some(f32::NAN);
        rig.app.hidden = true;
        rig.frame();
        rig.app.hidden = false;
        rig.frame();
        assert_eq!(rig.app.heard.last().map(|to| to.offset), Some(0.0));
    }

    fn line(rig: &mut Rig<Page, Scrolled>) -> f32 {
        let texts = rig.texts();
        let of = |name: &str| {
            texts
                .iter()
                .find(|(text, _)| text == name)
                .map(|(_, at)| at.y)
        };
        let next = |at: usize| of(&format!("Tile {at}"));
        let two = (0..50).find_map(|at| next(at).zip(next(at + 1)));
        two.map_or(0.0, |(one, two)| two - one)
    }

    #[test]
    fn like_a_scrollable_they_keep_the_place_in_dots() {
        for by_dots in [false, true] {
            let mut rig = page(false, by_dots, Some(500.0));
            let offset = |rig: &mut Rig<Page, Scrolled>| {
                rig.frame();
                rig.app.heard.last().map(|to| to.offset)
            };
            assert_eq!(offset(&mut rig), Some(500.0));
            // A search leaves two, and then it is over.
            rig.app.count = 2;
            assert_eq!(offset(&mut rig), Some(0.0));
            rig.app.count = 50;
            let back = if by_dots { 500.0 } else { 0.0 };
            assert_eq!(offset(&mut rig), Some(back));
        }
        // The hand counts more than what was there.
        let mut rig = page(false, true, Some(500.0));
        rig.app.count = 3;
        rig.frame();
        rig.wheel(Point::new(50.0, 50.0), 9.0);
        rig.app.count = 50;
        rig.frame();
        assert_eq!(rig.app.heard.last().map(|to| to.offset), Some(0.0));
    }

    #[test]
    fn like_a_scrollable_an_operation_hears_how_far_they_are_moved() {
        let mut iced = page(true, false, None);
        let mut rig = page(false, true, None);
        let line = line(&mut rig);
        rig.wheel(Point::new(50.0, 50.0), -5.0);
        let offset = rig.app.heard.last().expect("a place").offset;
        assert_eq!(told(&mut rig), (offset, 4.0 * line));
        iced.wheel(Point::new(50.0, 50.0), -5.0);
        let (moved, y) = told(&mut iced);
        assert!(moved > 0.0);
        assert_eq!(y, 4.0 * 140.0, "as iced does it");
        // Else they are told where they are seen.
        rig.app.by_dots = false;
        assert_eq!(told(&mut rig), (0.0, 4.0 * line - offset));
    }
}

fn grouped(app: &App) -> Element<'_, Message> {
    let tile = |at: usize, _| text(format!("Tile {at}")).size(12).into();
    let look = look::List::new(|_, _| look::RowStyle::default()).row(20.0, 0.0);
    let group = |start, len| Group { start, len };
    // The second one is folded.
    let groups = vec![group(0, 5), group(5, 0), group(5, app.count - 5)];
    let keys = Keys::new(app.count, |at| at);
    let tiles = Tiles::new(
        "Pictures",
        keys,
        &app.chosen,
        |at| format!("Tile {at}"),
        tile,
    )
    .groups(groups, |at| text(format!("Group {at}")).size(12).into())
    .on_event(Message::Tiles)
    .on_sight(Message::Sight)
    .shape(look::Tiles::new(90.0, 20.0).gap(10.0))
    .look(look.heading(30.0));
    Window::new(tiles).into()
}

#[test]
fn without_a_group_it_says_that_there_is_nothing_and_folded_ones_keep_their_headings() {
    fn view(app: &App) -> Element<'_, Message> {
        let tile = |at: usize, _| text(format!("Tile {at}")).size(12).into();
        let keys = Keys::new(0, |at| at);
        let groups = vec![Group { start: 0, len: 0 }; app.count];
        let tiles = Tiles::new("Pictures", keys, &app.chosen, |_| String::new(), tile)
            .groups(groups, |at| text(format!("Group {at}")).size(12).into())
            .empty(|| text("No pictures").size(12).into());
        Window::new(tiles).into()
    }
    for (groups, wanted) in [(0, vec!["No pictures"]), (2, vec!["Group 0", "Group 1"])] {
        let app = App {
            count: groups,
            chosen: Chosen::default(),
            heard: Vec::new(),
            sights: Vec::new(),
        };
        let mut rig = Rig::new(app, view, update, (402.0, 420.0));
        let texts = rig.texts();
        let words: Vec<_> = texts.iter().map(|(words, _)| &**words).collect();
        assert_eq!(words, wanted);
    }
}

#[test]
fn each_group_begins_a_line_below_its_heading() {
    let app = App {
        count: 100_000,
        chosen: Chosen::one(3),
        heard: Vec::new(),
        sights: Vec::new(),
    };
    // The bar has 12 and four stand in a line, each line 120 high with its gap.
    let mut rig = Rig::new(app, grouped, update, (402.0, 420.0));
    let top = |rig: &mut Rig<App, Message>, wanted: &str| {
        let texts = rig.texts();
        let found = texts.iter().find(|(words, _)| words == wanted);
        found.unwrap_or_else(|| panic!("{wanted} in {texts:?}")).1
    };
    let (fifth, sixth) = (place(&mut rig, 4), place(&mut rig, 5));
    assert_eq!((fifth.x, sixth.x), (0.0, 0.0));
    // Two headings lie between them.
    assert!(
        (sixth.y - fifth.y - 180.0).abs() < 1.0,
        "{fifth:?} {sixth:?}"
    );
    assert!(top(&mut rig, "Group 2").y > top(&mut rig, "Group 1").y);
    rig.named(Named::Tab);
    assert_eq!(goes(&mut rig, Named::ArrowDown), 4, "the shorter last line");
    assert_eq!(goes(&mut rig, Named::ArrowDown), 5, "into the next group");
    assert_eq!(goes(&mut rig, Named::ArrowRight), 6);
    assert_eq!(goes(&mut rig, Named::ArrowUp), 4);
    assert_eq!(goes(&mut rig, Named::ArrowRight), 5);
    rig.app.chosen = Chosen::one(4);
    rig.frame();
    let at = place(&mut rig, 6).center();
    rig.click(at);
    assert_eq!(rig.app.chosen, Chosen::one(6));
    let heading = top(&mut rig, "Group 0").center();
    rig.click(heading);
    assert_eq!(rig.app.heard.last(), Some(&Event::Fold(0)));
    rig.named(Named::End);
    rig.frame();
    let sight = rig.app.sights.last().expect("told");
    assert!(
        sight.rows.end == 100_000 && sight.rows.len() <= 32,
        "{sight:?}"
    );
}
