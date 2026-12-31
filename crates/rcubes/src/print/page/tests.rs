use iced_core::alignment::Horizontal;
use iced_core::text::{LineHeight, Paragraph as _, Shaping, Text, Wrapping};
use iced_core::{Color, Pixels, Point, Rectangle, Size, Theme};
use iced_graphics::text::Paragraph;
use iced_runtime::Task;
use rcubes_test::{Element, Rig};

use super::super::{Event, Margins, Paper, Preview, Setup, Sheet, Zoom, preview};
use super::{Line, Mark, Page, Style};

const RED: Color = Color::from_rgb(1.0, 0.0, 0.0);
const BLUE: Color = Color::from_rgb(0.0, 0.0, 1.0);
const LONG: &str = "Größe, façade, señal y l’été: 12,50 € for the old pear tree at the pond, which has \
    to be cut this autumn, and everybody is invited to pick what is left on it.";

pub(in crate::print) type Draw = fn(&Sheet, &mut Page);

/// A window with nothing but the preview.
pub(in crate::print) fn window(
    seen: Preview,
    draw: Draw,
    size: (f32, f32),
) -> Rig<(Preview, Draw), Event> {
    fn view((seen, draw): &(Preview, Draw)) -> Element<'_, Event> {
        preview("Page", seen, |event| event).draw(draw).into()
    }
    let update = |app: &mut (Preview, Draw), event| {
        app.0.update(event);
        Task::none()
    };
    let mut rig = Rig::new((seen, draw), view, update, size);
    rig.frame();
    rig.frame();
    rig
}

/// A page of 100 by 100 points, twice as large as on paper, and where a place of it is in the picture.
fn seen(draw: Draw) -> impl Fn(f32, f32) -> [u8; 3] {
    let inch = 25.4 / 72.0;
    let mut setup = Setup::new(Paper::new("Small", 100.0 * inch, 100.0 * inch));
    setup.margins = Margins::all(0.0);
    let mut shown = Preview::new(setup, 1);
    shown.set_zoom(Zoom::At(1.5));
    let mut rig = window(shown, draw, (400.0, 400.0));
    // 96 dots of the screen are an inch, and 72 points.
    let zoom = 1.5 * 96.0 / 72.0;
    let (size, pixels) = rig.picture(&Theme::Light, 1.0);
    move |x, y| {
        let at = |on: f32| (200.0 + (on - 50.0) * zoom).round() as usize;
        let first = (at(y) * size.width as usize + at(x)) * 4;
        [pixels[first], pixels[first + 1], pixels[first + 2]]
    }
}

fn place(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
    Rectangle::new(Point::new(x, y), Size::new(width, height))
}

fn page() -> Page {
    let setup = Setup::new(Paper::A5);
    Page::new(Sheet {
        page: 1,
        count: 1,
        size: setup.page(),
        content: setup.content(),
    })
}

fn lines(page: &Page) -> Vec<(&str, Point)> {
    let words = |mark| match mark {
        &Mark::Words(ref words, at, _) => Some((words.as_str(), at)),
        _ => None,
    };
    page.marks.iter().filter_map(words).collect()
}

#[test]
fn the_preview_shows_what_is_said() {
    let at = seen(|sheet, page| {
        assert_eq!(sheet.size.width.round(), 100.0);
        page.area(place(10.0, 10.0, 30.0, 30.0), 0.0, RED);
        page.area(place(50.0, 10.0, 30.0, 30.0), 15.0, RED);
        page.outline(place(10.0, 50.0, 30.0, 30.0), 0.0, Line::new(4.0, BLUE));
        page.line(
            Point::new(50.0, 60.0),
            Point::new(90.0, 60.0),
            Line::new(8.0, BLUE),
        );
    });
    let (red, blue, white) = ([255, 0, 0], [0, 0, 255], [255, 255, 255]);
    for (x, y, wanted) in [
        (12.0, 12.0, red),
        (38.0, 38.0, red),
        (42.0, 25.0, white),
        // The corner is round.
        (52.0, 12.0, white),
        (65.0, 25.0, red),
        // Half of a thick line is outside.
        (9.0, 60.0, blue),
        (11.0, 60.0, blue),
        (25.0, 65.0, white),
        // The line is as thick as on paper.
        (70.0, 57.0, blue),
        (70.0, 63.0, blue),
        (70.0, 66.0, white),
    ] {
        assert_eq!(at(x, y), wanted, "{x} {y}");
    }
}

/// iced ends the program when it is asked for such a font and has none.
#[test]
fn a_font_that_is_not_there_is_another_one() {
    use iced_core::Font;
    use iced_core::font::{Stretch, Style as Slant};
    const FONTS: [(Slant, Stretch); 4] = [
        (Slant::Italic, Stretch::Normal),
        (Slant::Oblique, Stretch::Normal),
        (Slant::Normal, Stretch::Condensed),
        (Slant::Italic, Stretch::UltraExpanded),
    ];
    let at = seen(|_, page| {
        for (nth, (style, stretch)) in FONTS.into_iter().enumerate() {
            let font = Font {
                style,
                stretch,
                ..Font::with_name("There is no such font")
            };
            let style = Style::new(12.0).font(font);
            assert!(style.width("HHH") > 10.0);
            page.text("HHH", Point::new(10.0, 20.0 * nth as f32), style);
        }
    });
    for nth in 0..4_u8 {
        let top = 20.0 * f32::from(nth);
        let dark = |x: u8| (0..60_u8).any(|y| at(x.into(), top + f32::from(y) / 4.0)[0] < 128);
        assert!((10..40).any(dark), "{nth}");
    }
}

#[test]
fn what_is_cut_keeps_its_place_in_the_order() {
    let at = seen(|_, page| {
        page.area(place(0.0, 0.0, 60.0, 60.0), 0.0, RED);
        page.clip(place(10.0, 10.0, 20.0, 20.0), |page| {
            page.area(place(10.0, 10.0, 20.0, 20.0), 0.0, BLUE);
        });
        page.area(place(20.0, 20.0, 5.0, 5.0), 0.0, RED);
    });
    assert_eq!(at(15.0, 15.0), [0, 0, 255]);
    assert_eq!(at(22.0, 22.0), [255, 0, 0]);
}

#[test]
fn a_text_is_seen_where_it_is_aligned() {
    let dark = |draw: Draw| {
        let at = seen(draw);
        let column = |x: u8| (0..60_u8).any(|y| at(x.into(), 20.0 + f32::from(y) / 4.0)[0] < 128);
        let columns: Vec<_> = (0..100).filter(|x| column(*x)).collect();
        (columns[0], columns[columns.len() - 1])
    };
    fn said(page: &mut Page, align: Horizontal) {
        page.text("HHH", Point::new(50.0, 20.0), Style::new(12.0).align(align));
    }
    fn written_from_the_right(page: &mut Page, align: Horizontal) {
        let words = "\u{5d0}\u{5d1}\u{5d2}";
        page.text(words, Point::new(50.0, 20.0), Style::new(12.0).align(align));
    }

    let draws: [[Draw; 3]; 2] = [
        [
            |_, page| said(page, Horizontal::Left),
            |_, page| said(page, Horizontal::Center),
            |_, page| said(page, Horizontal::Right),
        ],
        [
            |_, page| written_from_the_right(page, Horizontal::Left),
            |_, page| written_from_the_right(page, Horizontal::Center),
            |_, page| written_from_the_right(page, Horizontal::Right),
        ],
    ];
    for draws in draws {
        let [left, centre, right] = draws.map(dark);
        assert!(left.0 >= 50, "{left:?}");
        assert!(centre.0 < 45 && centre.1 > 55, "{centre:?}");
        assert!(right.1 <= 50, "{right:?}");
    }
}

#[test]
fn lines_end_at_the_same_words_at_each_zoom() {
    // A window, so that the letters are not those of the machine.
    let _ = seen(|_, _| {});
    let style = Style::new(11.0);
    let mut page = page();
    let high = page.paragraph(LONG, Point::new(10.0, 20.0), 150.0, style);
    let lines = lines(&page);
    assert!(lines.len() > 3, "{lines:?}");
    assert_eq!(high, style.height() * lines.len() as f32);
    let words: Vec<_> = lines.iter().map(|line| line.0).collect();
    assert_eq!(words.join(" "), LONG);
    for (nth, (line, at)) in lines.iter().enumerate() {
        assert_eq!(*at, Point::new(10.0, 20.0 + style.height() * nth as f32));
        assert!(style.width(line) <= 151.0, "{line}");
        for zoom in [0.3, 0.77, 1.0, 1.9, 4.2] {
            // What the canvas does with a line.
            let shown = Paragraph::with_text(Text {
                content: line,
                bounds: Size::INFINITE,
                size: Pixels(style.size * zoom),
                line_height: LineHeight::Absolute(Pixels(style.high * zoom)),
                font: style.font,
                align_x: style.align.into(),
                align_y: iced_core::alignment::Vertical::Top,
                shaping: Shaping::Advanced,
                wrapping: Wrapping::default(),
            });
            assert_eq!(shown.buffer().layout_runs().count(), 1, "{line}");
            let (one, two) = (shown.min_width() / zoom, style.width(line));
            assert!((one - two).abs() < 0.1, "{line}: {one} {two} at {zoom}");
        }
    }
}

#[test]
fn a_paragraph_is_aligned_in_its_room() {
    let _ = seen(|_, _| {});
    for (align, x) in [
        (Horizontal::Left, 10.0),
        (Horizontal::Center, 60.0),
        (Horizontal::Right, 110.0),
    ] {
        let mut page = page();
        page.paragraph(
            "a b",
            Point::new(10.0, 0.0),
            100.0,
            Style::new(9.0).align(align),
        );
        assert_eq!(lines(&page), [("a b", Point::new(x, 0.0))]);
    }
}

#[test]
fn empty_lines_keep_their_room() {
    let mut page = page();
    let style = Style::new(10.0).line_height(20.0);
    assert_eq!(page.text("one\n\ntwo", Point::ORIGIN, style), 60.0);
    let places: Vec<_> = lines(&page).iter().map(|line| line.1.y).collect();
    assert_eq!(places, [0.0, 40.0]);
}

#[test]
fn a_line_is_shortened_to_its_room() {
    let _ = seen(|_, _| {});
    let style = Style::new(10.0);
    let short = style.fitted(LONG, 60.0);
    assert!(
        short.ends_with('…') && style.width(&short) <= 60.0,
        "{short}"
    );
    assert_eq!(style.fitted("a", 60.0), "a");
}

#[test]
fn numbers_that_are_none_put_nothing_on_the_page() {
    let mut page = page();
    let (nan, far) = (f32::NAN, f32::INFINITY);
    page.text("a", Point::new(nan, 0.0), Style::new(nan).line_height(far));
    page.line(Point::ORIGIN, Point::new(far, 0.0), Line::new(1.0, RED));
    page.line(Point::ORIGIN, Point::new(9.0, 0.0), Line::new(nan, RED));
    page.line(Point::ORIGIN, Point::ORIGIN, Line::new(1.0, RED));
    page.area(place(0.0, 0.0, -1.0, 5.0), 0.0, RED);
    page.area(place(0.0, 0.0, 0.0, 5.0), 0.0, RED);
    page.outline(place(nan, 0.0, 5.0, 5.0), 0.0, Line::new(1.0, RED));
    page.clip(place(0.0, 0.0, 0.0, 0.0), |page| {
        page.area(place(0.0, 0.0, 5.0, 5.0), 0.0, RED);
    });
    page.clip(place(0.0, 0.0, 5.0, 5.0), |_| {});
    assert!(page.marks.is_empty(), "{:?}", page.marks);
    page.area(place(0.0, 0.0, 10.0, 6.0), 99.0, RED);
    page.area(place(0.0, 0.0, 10.0, 6.0), nan, RED);
    let radius = |mark: &Mark| match mark {
        Mark::Area(_, radius, _) => *radius,
        _ => nan,
    };
    let round: Vec<_> = page.marks.iter().map(radius).collect();
    assert_eq!(round, [3.0, 0.0]);
}

/// What each picture of the window costs for a page full of text in sight, without the dots.
#[test]
#[ignore = "for a measure by hand"]
fn how_long_a_page_takes() {
    let _ = window(
        Preview::new(Setup::new(Paper::A4), 1),
        |_, _| {},
        (400.0, 400.0),
    );
    let setup = Setup::new(Paper::A4);
    let sheet = Sheet {
        page: 1,
        count: 1,
        size: setup.page(),
        content: setup.content(),
    };
    let style = Style::new(10.0);
    let Rectangle { width, height, .. } = sheet.content;
    let broken = style.lines(&LONG.repeat(40), width);
    let few = (height / style.height()) as usize;
    let begins = std::time::Instant::now;
    let (rounds, mut breaking, mut placing, mut shaping) = (50, 0.0, 0.0, 0.0);
    for _ in 0..rounds {
        let start = begins();
        style.lines(&broken[..few].join(" "), width);
        breaking += start.elapsed().as_secs_f64();
        let start = begins();
        let mut page = Page::new(sheet);
        page.lines(&broken[..few], sheet.content.position(), style);
        placing += start.elapsed().as_secs_f64();
        let start = begins();
        for (line, _) in lines(&page) {
            style.width(line);
        }
        shaping += start.elapsed().as_secs_f64();
    }
    let [breaking, placing, shaping] =
        [breaking, placing, shaping].map(|all| all * 1000.0 / f64::from(rounds));
    println!(
        "{few} lines: breaking {breaking:.2} ms, placing {placing:.2} ms, shaping {shaping:.2} ms"
    );
}
