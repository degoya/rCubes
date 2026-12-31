//! Pictures in the text: put in, shown, resized, named, taken out, undone, copied, and out as HTML
//! and in again.

use iced_core::{Color, Point, Rectangle, Size, image::Handle};

use crate::rich::{
    Action, Image, Rich,
    doc::{Picture, html_in, picture::fitted},
    edit::{Change, Move, Pos},
    view::Look,
};

/// A picture, another one with every call.
fn shot(width: u32, height: u32) -> Image {
    use std::sync::atomic::{AtomicU32, Ordering};
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let id = format!("{}@image.test", COUNT.fetch_add(1, Ordering::Relaxed));
    Image::new(id, (width, height), Handle::from_rgba(1, 1, vec![0; 4]))
}

fn look(width: f32) -> Look {
    Look {
        size: Size::new(width, 300.0),
        font: crate::rich::arbitrary::font(),
        link: Color::BLACK,
        surface: Color::WHITE,
        zoom: 1.0,
    }
}

/// `html` as a text that has the pictures `images`.
fn read(html: &str, images: impl IntoIterator<Item = Image>) -> (Rich, bool) {
    let images: Vec<Image> = images.into_iter().collect();
    let known = |id: &str| images.iter().find(|one| one.id() == id).map(Image::size);
    let (doc, cut) = html_in::with_pictures(html, &known);
    (Rich::new(doc).images(images), cut)
}

fn texts(rich: &Rich) -> Vec<String> {
    let blocks = rich.document().blocks().iter();
    let texts = blocks.map(|block| block.in_words(&Picture::words).text().to_owned());
    texts.collect()
}

/// Where the first picture of the block `at` is drawn.
fn drawn(rich: &Rich, at: usize) -> Rectangle {
    let view = rich.view();
    let picture = view.rows()[at].pictures().next();
    picture.expect("a picture").1
}

#[test]
fn a_picture_goes_between_the_words_and_one_undo_takes_it_out() {
    let mut rich = Rich::from_text("vorher nachher").0;
    rich.act(Action::Select(Pos::new(0, 7), Pos::new(0, 7)));
    assert!(rich.act(Action::Picture(shot(1_280, 320))));
    assert_eq!(texts(&rich), ["vorher [image]nachher"]);
    let picture = rich.editor().picture_here().expect("the caret is at it");
    assert_eq!((picture.width, picture.height), (640, 160), "fits the page");
    assert_eq!(rich.shown().len(), 1);
    // What is typed next stands behind the picture.
    rich.act(Action::Insert("x".into()));
    assert_eq!(texts(&rich), ["vorher [image]xnachher"]);
    rich.act(Action::Undo);
    rich.act(Action::Undo);
    assert_eq!(texts(&rich), ["vorher nachher"]);
    assert!(rich.shown().is_empty(), "nothing to save");
    rich.act(Action::Redo);
    assert_eq!(rich.shown().len(), 1, "and back with its bytes");
}

#[test]
fn size_and_alternative_text_change_in_one_step() {
    let mut rich = Rich::default();
    rich.act(Action::Picture(shot(300, 200)));
    let id = rich.shown()[0].id().to_owned();
    rich.act(Action::SetPicture {
        alt: "Unser\nLogo".into(),
        size: fitted((300, 200), Some(150), None),
    });
    assert_eq!(
        rich.document().to_html(),
        format!(
            "<div><img src=\"cid:{id}\" alt=\"Unser Logo\" width=\"150\" height=\"100\"></div>"
        )
    );
    assert_eq!(rich.document().to_text(), "[Unser Logo]");
    // A format over everything leaves the picture the one it is.
    rich.act(Action::SelectAll);
    rich.act(Action::Change(Change::Clear));
    assert_eq!(rich.shown().len(), 1);
    rich.act(Action::Undo);
    assert!(
        rich.document().to_html().contains("height=\"200\"")
            || rich.document().to_html().contains("height=\"100\"")
    );
}

#[test]
fn the_ratio_is_kept_and_no_side_is_without_end() {
    assert_eq!(fitted((300, 200), Some(150), None), (150, 100));
    assert_eq!(fitted((300, 200), None, Some(50)), (75, 50));
    assert_eq!(fitted((300, 200), None, None), (300, 200));
    assert_eq!(fitted((10_000, 5_000), None, None), (4_096, 2_048));
    assert_eq!(fitted((1, 10_000), Some(900), None), (2, 4_096));
    let wild = Picture::new("x".into(), "image", (0, u16::MAX));
    assert_eq!((wild.width, wild.height, wild.alt.as_str()), (2, 4_096, ""));
}

#[test]
fn backspace_and_delete_take_a_picture_like_a_letter() {
    let start = || {
        let mut rich = Rich::from_text("ab").0;
        rich.act(Action::Select(Pos::new(0, 1), Pos::new(0, 1)));
        rich.act(Action::Picture(shot(30, 20)));
        assert_eq!(texts(&rich), ["a[image]b"]);
        rich
    };
    let mut rich = start();
    rich.act(Action::Delete(Move::Left));
    assert_eq!(texts(&rich), ["ab"]);
    let mut rich = start();
    rich.act(Action::Select(Pos::new(0, 1), Pos::new(0, 1)));
    rich.act(Action::Delete(Move::Right));
    assert_eq!(texts(&rich), ["ab"]);
    // Lines are joined around it, and Enter parts them.
    let mut rich = start();
    rich.act(Action::Enter);
    assert_eq!(texts(&rich), ["a[image]", "b"]);
    rich.act(Action::Delete(Move::Left));
    assert_eq!(texts(&rich), ["a[image]b"]);
    rich.act(Action::Undo);
    rich.act(Action::Undo);
    assert_eq!(texts(&rich), ["a[image]b"]);
}

#[test]
fn a_click_chooses_a_picture() {
    let mut rich = Rich::from_text("a").0;
    rich.act(Action::Select(Pos::new(0, 1), Pos::new(0, 1)));
    rich.act(Action::Picture(shot(120, 80)));
    rich.lay_out(look(400.0));
    let place = drawn(&rich, 0);
    assert_eq!((place.width, place.height), (120.0, 80.0));
    rich.act(Action::Point {
        at: Point::new(place.x + 20.0, place.y + 20.0),
        extend: false,
    });
    let chosen = rich.editor().selection();
    assert_eq!(
        (chosen.anchor, chosen.caret),
        (Pos::new(0, 1), Pos::new(0, 4))
    );
    assert!(rich.editor().picture_here().is_some());
    rich.act(Action::Delete(Move::Left));
    assert!(rich.shown().is_empty());
    rich.act(Action::Undo);
    // A narrower page shows it smaller, in its ratio.
    rich.lay_out(look(60.0));
    let place = drawn(&rich, 0);
    assert!((place.width / place.height - 1.5).abs() < 0.01 && place.width <= 60.0);
}

#[test]
fn a_saved_text_shows_its_pictures_and_nothing_else() {
    let logo = Image::new("logo@image", (30, 20), Handle::from_rgba(1, 1, vec![0; 4]));
    let html = "<p>Hallo<img src='cid:logo@image' alt='Logo' width='60'>Bob</p>\
        <img src='cid:gone@x' alt='fehlt'><img src='https://evil.test/p.png' alt='fern'>";
    let (rich, _) = read(html, [logo]);
    // The paragraph keeps its room to what follows.
    let shown = ["Hallo[Logo]Bob", "", "[fehlt][fern]"];
    assert_eq!(texts(&rich), shown);
    let written = rich.document().to_html();
    assert!(written.contains("width=\"60\" height=\"40\""), "{written}");
    assert!(!written.contains("evil") && !written.contains("gone"));
    assert!(!rich.editor().is_changed());
    // Without its bytes it is its words.
    assert_eq!(texts(&read(&written, []).0)[0], "Hallo[Logo]Bob");
}

#[test]
fn a_copied_picture_is_pasted_in_another_text() {
    let mut first = Rich::default();
    first.act(Action::Insert("eigenes Bild zum Kopieren".into()));
    first.act(Action::Picture(shot(30, 20)));
    first.act(Action::SelectAll);
    let text = first.copy(false).expect("chosen");
    let mut second = Rich::default();
    second.act(Action::Paste(text));
    assert_eq!(second.shown().len(), 1);
    assert_eq!(second.shown(), first.shown());
}

/// What Outlook and Word write for the usual signature: the logo in one cell, the address in the
/// other.
fn word_signature(id: &str) -> String {
    format!(
        "<table class=MsoNormalTable border=0 cellspacing=0 cellpadding=0 \
         style='border-collapse:collapse'><tr>\
         <td width=160 valign=top style='width:120.0pt;padding:0cm 5.4pt 0cm 5.4pt'>\
         <p class=MsoNormal><img width=140 height=70 src=\"cid:{id}\" alt=\"Logo\"><o:p></o:p></p></td>\
         <td width=300 valign=top style='width:225.0pt;padding:0cm 5.4pt 0cm 5.4pt'>\
         <p class=MsoNormal><b>Ada Lovelace</b><o:p></o:p></p>\
         <p class=MsoNormal>Beispielweg 1</p></td></tr></table>"
    )
}

/// the logo stays beside the address, in the document, on the screen and in what is
/// written.
#[test]
fn a_word_signature_keeps_its_logo_beside_the_address() {
    let logo = shot(280, 140);
    let (rich, cut) = read(&word_signature(logo.id()), [logo.clone()]);
    assert!(!cut);
    let texts = texts(&rich);
    assert_eq!(texts[..2], ["[Logo]", "Ada Lovelace\nBeispielweg 1"]);
    let html = rich.document().to_html();
    let (picture, address) = (html.find("<img"), html.find("Ada Lovelace"));
    let next_cell = html.find("</td><td");
    assert!(
        picture < next_cell && next_cell < address && picture.is_some(),
        "{html}"
    );
    assert!(html.contains("width=\"140\" height=\"70\""), "{html}");
    // Read again it is the same, so a saved text does not drift.
    let (again, _) = read(&html, [logo]);
    assert_eq!(again.document().to_html(), html);
    rich.lay_out(look(600.0));
    let place = drawn(&rich, 0);
    assert_eq!((place.width, place.height), (140.0, 70.0));
    let address = rich.view().caret(Pos::new(1, 0));
    assert!(address.x > place.x + place.width, "{address:?}");
    assert!(address.y < place.y + place.height, "{address:?}");
}

#[test]
fn a_picture_is_put_into_a_cell_as_wide_as_the_cell() {
    let table = "<table border='1'><tr><td>a</td><td>b</td></tr></table><div>nach</div>";
    let (mut rich, _) = read(table, []);
    rich.act(Action::Select(Pos::new(1, 1), Pos::new(1, 1)));
    rich.act(Action::Picture(shot(1_280, 640)));
    assert_eq!(rich.document().to_text(), "a | b[image]\nnach");
    let picture = rich.editor().picture_here().expect("the caret is at it");
    assert_eq!((picture.width, picture.height), (308, 154));
    // Copied and pasted into the other cell, the picture comes along.
    rich.act(Action::SelectAll);
    let copied = rich.copy(false).expect("chosen");
    rich.act(Action::Select(Pos::new(0, 1), Pos::new(0, 1)));
    rich.act(Action::Paste(copied));
    let first = &rich.document().blocks()[0];
    assert!(first.cell().is_some() && first.has_picture());
    for _ in 0..2 {
        rich.act(Action::Undo);
    }
    assert_eq!(rich.document().to_text(), "a | b\nnach");
}

/// A browser makes room for a picture in a column too narrow for it.
#[test]
fn a_column_is_as_wide_as_its_picture() {
    let logo = shot(200, 100);
    let html = format!(
        "<table><tr><td width=20><img src=\"cid:{}\"></td><td>Ada Lovelace</td></tr></table>",
        logo.id()
    );
    let (rich, _) = read(&html, [logo]);
    let blocks = rich.document().blocks();
    let widths: Vec<u16> = blocks
        .iter()
        .filter_map(|block| block.cell().map(|cell| cell.width))
        .collect();
    assert_eq!(widths, [212, 12 * 8 + 12]);
}

#[test]
fn a_picture_between_words_keeps_its_link_and_its_format() {
    let logo = shot(30, 20);
    let html = format!(
        "<div>vor <a href=\"https://example.org/\"><img src=\"cid:{}\" alt=\"\"></a> nach</div>",
        logo.id()
    );
    let (mut rich, _) = read(&html, [logo]);
    assert_eq!(texts(&rich), ["vor [image] nach"]);
    rich.act(Action::Select(Pos::new(0, 4), Pos::new(0, 7)));
    rich.act(Action::SetPicture {
        alt: "Logo".into(),
        size: (60, 40),
    });
    let html = rich.document().to_html();
    assert!(
        html.contains("vor <a href=\"https://example.org/\"><img")
            && html.contains("alt=\"Logo\" width=\"60\" height=\"40\"></a> nach"),
        "{html}"
    );
}
