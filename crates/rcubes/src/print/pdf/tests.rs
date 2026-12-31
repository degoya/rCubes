use std::sync::mpsc;
use std::thread;

use iced_core::alignment::Horizontal;
use iced_runtime::futures::futures::StreamExt;
use iced_runtime::futures::futures::executor::block_on;
use rcubes_test::{Element, Rig};

use super::super::page::tests::window;
use super::super::{Margins, Paper, Preview, Zoom};
use super::*;

const LETTERS: &str =
    "Größe äöüß ÄÖÜ, façade où l’œuvre çà, ¿señal? ¡niño! áéíóú, quick brown fox: 12,50 €";

/// The letters of a test must not be those of the machine. A window sees to that.
fn bundled() {
    let view = |(): &()| -> Element<'_, ()> { iced_widget::text("").into() };
    let _ = Rig::new((), view, |(), ()| Task::none(), (100.0, 100.0));
}

fn document(count: usize, draw: impl Fn(&Sheet, &mut Page) + Send + Sync + 'static) -> Document {
    bundled();
    Document::new("Letter", &Setup::new(Paper::A4), count, draw)
}

fn hello(sheet: &Sheet, page: &mut Page) {
    let words = format!("Page {} of {}", sheet.page, sheet.count);
    page.text(&words, sheet.content.position(), Style::new(12.0));
}

/// The file without packing, so that a test can read it.
fn plain(document: &Document) -> String {
    let settings = SerializeSettings {
        compress_content_streams: false,
        ascii_compatible: true,
        ..SerializeSettings::default()
    };
    let pdf = document.made(settings).expect("a file");
    String::from_utf8_lossy(&pdf.bytes).into_owned()
}

/// How a letter stands in the list that makes text of the glyphs again.
fn told(file: &str, letter: char) -> bool {
    let mut parts = [0; 2];
    let parts = letter.encode_utf16(&mut parts).iter();
    let code: String = parts.map(|part| format!("{part:04X}")).collect();
    file.to_uppercase().contains(&format!("> <{code}>"))
}

/// A folder of its own that goes with the test.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("rcubes-test-{}", unforeseeable()));
        fs::create_dir(&path).expect("a folder");
        Self(path)
    }

    fn names(&self) -> Vec<String> {
        let files = fs::read_dir(&self.0).expect("the folder");
        let name = |file: io::Result<fs::DirEntry>| file.expect("a file").file_name();
        let mut names: Vec<_> = files
            .map(|file| name(file).to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn letters_stay_letters() {
    let document = document(1, |sheet, page| {
        page.text(LETTERS, sheet.content.position(), Style::new(9.0));
    })
    .language("de");
    let file = plain(&document);
    let lost: Vec<_> = LETTERS
        .chars()
        .filter(|letter| *letter != ' ' && !told(&file, *letter))
        .collect();
    assert!(lost.is_empty(), "{lost:?}");
    assert!(!told(&file, 'Q'), "only what is used");
    assert!(file.contains("(de)"), "the language");
    let pdf = document.pdf().expect("a file");
    assert!(pdf.bytes.starts_with(b"%PDF-"));
    assert!(pdf.missing.is_empty(), "{:?}", pdf.missing);
    // Fira Sans is much larger than that.
    assert!(pdf.bytes.len() < 40_000, "{} bytes", pdf.bytes.len());
}

/// The file takes the font from the letters as they were set, not from the one that was asked for.
#[test]
fn italic_words_are_in_the_file_in_an_oblique_font_where_none_is_italic() {
    let style = Style::new(12.0).font(crate::text::only_oblique());
    let laid = style.laid("Slanted");
    let runs = laid.buffer().layout_runs();
    let used: Vec<_> = runs
        .flat_map(|run| run.glyphs.iter().map(|glyph| glyph.font_id))
        .collect();
    // The fonts are free again before a check fails, or it would break the tests beside this one.
    let slants: Vec<_> = {
        let mut system = font_system().write().expect("the fonts");
        let fonts = system.raw().db();
        let slant = |id| fonts.face(id).map(|face| face.style);
        used.into_iter().map(slant).collect()
    };
    assert_eq!(slants, [Some(fontdb::Style::Oblique); 7]);
    let document = document(1, move |sheet, page| {
        page.text("Slanted", sheet.content.position(), style);
    });
    let made = document.made(SerializeSettings::default());
    assert!(made.expect("a file").missing.is_empty());
    let file = plain(&document);
    assert!("Slanted".chars().all(|letter| told(&file, letter)));
}

#[test]
fn a_letter_that_no_font_has_is_named_and_breaks_nothing() {
    let document = document(1, |sheet, page| {
        let place = sheet.content.position();
        page.text("a\u{10fffd}b \u{10fffd}\tc", place, Style::new(9.0));
    });
    let pdf = document.pdf().expect("a file");
    assert_eq!(pdf.missing, ['\u{10fffd}']);
}

#[test]
fn what_is_written_from_the_right_has_a_place_on_the_page() {
    bundled();
    for align in [Horizontal::Left, Horizontal::Center, Horizontal::Right] {
        let file = plain(&document(1, move |_, page| {
            let style = Style::new(12.0).align(align);
            page.text("\u{5d0}\u{5d1}\u{5d2} 12", Point::new(200.0, 80.0), style);
        }));
        assert!(file.contains("Tm"), "{file}");
        assert!(
            !file.contains(" inf ") && !file.contains(")NaN"),
            "{align:?}"
        );
    }
}

#[test]
fn the_file_has_the_pages_that_are_wanted_in_their_size() {
    bundled();
    let mut setup = Setup::new(Paper::A4);
    setup.landscape = true;
    // Which pages are drawn, and how many the file has.
    let made = |setup: &Setup| {
        let (sender, seen) = mpsc::channel();
        let document = Document::new("Letter", setup, 5, move |sheet, page| {
            let _ = sender.send((sheet.page, sheet.count));
            hello(sheet, page);
        });
        let count = plain(&document).matches("/MediaBox").count();
        (seen.try_iter().collect::<Vec<_>>(), count)
    };
    let all = vec![(1, 5), (2, 5), (3, 5), (4, 5), (5, 5)];
    assert_eq!(made(&setup), (all.clone(), 5));
    setup.pages = Some(2..=3);
    assert_eq!(made(&setup), (vec![(2, 5), (3, 5)], 2));
    // More than there are, and none at all.
    setup.pages = Some(0..=9);
    assert_eq!(made(&setup), (all, 5));
    setup.pages = Some(7..=9);
    let none = Document::new("Letter", &setup, 5, hello);
    assert!(matches!(none.pdf(), Err(Error::Empty)));
}

#[test]
fn a_page_lies_as_it_is_wanted() {
    bundled();
    for (paper, landscape, wanted) in [
        (Paper::A4, false, (595.28, 841.89)),
        (Paper::A5, true, (595.28, 419.53)),
        (Paper::LETTER, false, (612.0, 792.0)),
        (Paper::LEGAL, false, (612.0, 1008.0)),
        (Paper::new("Card", 50.0, 90.0), false, (141.73, 255.12)),
    ] {
        let mut setup = Setup::new(paper);
        setup.landscape = landscape;
        let file = plain(&Document::new("Letter", &setup, 1, hello));
        let area = file.split("/MediaBox").nth(1).expect("a size");
        let area = area.trim_start_matches([' ', '[']).split(']').next();
        let numbers: Vec<f32> = area
            .expect("its end")
            .split_whitespace()
            .map(|number| number.parse().expect("a number"))
            .collect();
        assert_eq!(numbers[..2], [0.0, 0.0]);
        assert!((numbers[2] - wanted.0).abs() < 0.01, "{paper} {numbers:?}");
        assert!((numbers[3] - wanted.1).abs() < 0.01, "{paper} {numbers:?}");
    }
}

#[test]
fn every_shape_gets_into_the_file() {
    let shapes: [fn(&mut Page); 6] = [
        |page| {
            page.line(
                Point::ORIGIN,
                Point::new(9.0, 9.0),
                Line::new(1.0, Color::BLACK),
            )
        },
        |page| page.area(place(), 0.0, Color::BLACK),
        |page| page.area(place(), 5.0, Color::from_rgba(1.0, 0.0, 0.0, 0.5)),
        |page| page.outline(place(), 0.0, Line::new(1.0, Color::BLACK)),
        |page| page.outline(place(), 5.0, Line::new(1.0, Color::BLACK)),
        |page| page.clip(place(), |page| page.area(place(), 0.0, Color::BLACK)),
    ];
    let mut files = vec![plain(&document(1, |_, _| {}))];
    for shape in shapes {
        files.push(plain(&document(1, move |_, page| shape(page))));
    }
    let all = files.len();
    files.sort();
    files.dedup();
    assert_eq!(files.len(), all);
}

fn place() -> Rectangle {
    Rectangle::new(Point::new(20.0, 20.0), Size::new(40.0, 30.0))
}

#[cfg(feature = "image")]
#[test]
fn a_picture_is_in_the_file_and_a_broken_one_is_told() {
    use iced_core::image::Handle;
    let with = |handle: &Handle| {
        let handle = handle.clone();
        document(2, move |_, page| page.picture(&handle, place()))
    };
    let good = Handle::from_rgba(2, 1, vec![255, 0, 0, 255, 0, 0, 255, 128]);
    let file = plain(&with(&good));
    // The colours and what shines through, once for both pages.
    let file = file.replace("/Subtype /", "/Subtype/");
    assert_eq!(file.matches("/Subtype/Image").count(), 2);
    for broken in [
        Handle::from_bytes(vec![1, 2, 3]),
        Handle::from_rgba(9, 9, vec![0]),
        Handle::from_rgba(0, 0, Vec::new()),
        Handle::from_path("/there/is/no/such/picture.png"),
    ] {
        let result = with(&broken).pdf();
        assert!(matches!(result, Err(Error::Picture(_))), "{result:?}");
    }
}

#[test]
fn a_file_is_only_replaced_by_a_whole_one() {
    let folder = Folder::new();
    let path = folder.0.join("letter.pdf");
    fs::write(&path, "before").expect("a file");
    let none = Document::new("Letter", &Setup::new(Paper::A4), 0, hello);
    assert!(matches!(none.save(&path), Err(Error::Empty)));
    assert_eq!(fs::read(&path).expect("the file"), b"before");
    let saved = document(1, hello).save(&path).expect("a file");
    assert_eq!(saved.path, path);
    assert!(fs::read(&path).expect("the file").starts_with(b"%PDF-"));
    assert_eq!(folder.names(), ["letter.pdf"]);
}

#[cfg(unix)]
#[test]
fn a_file_keeps_its_rights() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let folder = Folder::new();
    let path = folder.0.join("letter.pdf");
    fs::write(&path, "before").expect("a file");
    for mode in [0o600, 0o640, 0o664] {
        let rights = fs::Permissions::from_mode(mode);
        fs::set_permissions(&path, rights).expect("the file");
        let before = fs::metadata(&path).expect("the file");
        document(1, hello).save(&path).expect("a file");
        let after = fs::metadata(&path).expect("the file");
        assert_eq!(after.mode() & 0o777, mode);
        assert_ne!(after.ino(), before.ino(), "it is a new one");
        assert_eq!(after.gid(), before.gid());
    }
}

#[cfg(unix)]
#[test]
fn a_link_stays_one_and_its_file_is_replaced() {
    let folder = Folder::new();
    let [real, link, lost] = ["real.pdf", "link.pdf", "lost.pdf"].map(|name| folder.0.join(name));
    fs::write(&real, "before").expect("a file");
    std::os::unix::fs::symlink("real.pdf", &link).expect("a link");
    let saved = document(1, hello).save(&link).expect("a file");
    assert_eq!(saved.path, link);
    assert!(link.is_symlink());
    assert!(fs::read(&real).expect("the file").starts_with(b"%PDF-"));
    // One that leads nowhere is told, and stays.
    std::os::unix::fs::symlink("nowhere.pdf", &lost).expect("a link");
    let result = document(1, hello).save(&lost);
    assert!(matches!(result, Err(Error::Write(_))), "{result:?}");
    assert!(lost.is_symlink());
    assert_eq!(folder.names(), ["link.pdf", "lost.pdf", "real.pdf"]);
}

#[test]
fn a_file_that_cannot_be_written_is_told_and_leaves_nothing() {
    let folder = Folder::new();
    let document = document(1, hello);
    let is_write = |result| matches!(result, Err(Error::Write(_)));
    assert!(is_write(document.save(folder.0.join("no/such/folder.pdf"))));
    assert!(is_write(document.save("")));
    // A folder has this name.
    fs::create_dir(folder.0.join("taken.pdf")).expect("a folder");
    fs::write(folder.0.join("taken.pdf/in it"), "").expect("a file");
    assert!(is_write(document.save(folder.0.join("taken.pdf"))));
    assert_eq!(folder.names(), ["taken.pdf"]);
    // The disk is full after a few bytes.
    let full = create(&folder.0.join("full.pdf"), true, |file| {
        file.write_all(b"%PDF-")?;
        Err(io::ErrorKind::StorageFull.into())
    });
    assert_eq!(full.expect_err("full").kind(), io::ErrorKind::StorageFull);
    assert_eq!(folder.names(), ["taken.pdf"]);
}

#[test]
fn nothing_that_is_there_is_overwritten_or_followed() {
    let folder = Folder::new();
    let there = folder.0.join("there");
    fs::write(&there, "mine").expect("a file");
    let put = |path: &Path| create(path, true, |file| file.write_all(b"new"));
    let kind = |result: io::Result<()>| result.expect_err("it is there").kind();
    assert_eq!(kind(put(&there)), io::ErrorKind::AlreadyExists);
    #[cfg(unix)]
    for goal in [there.clone(), folder.0.join("nowhere")] {
        let link = folder.0.join("link");
        std::os::unix::fs::symlink(&goal, &link).expect("a link");
        assert_eq!(kind(put(&link)), io::ErrorKind::AlreadyExists);
        fs::remove_file(&link).expect("the link");
    }
    assert_eq!(fs::read(&there).expect("the file"), b"mine");
    assert_eq!(folder.names(), ["there"]);
}

#[test]
fn a_temporary_file_has_a_name_that_nobody_foresees() {
    let document = Document {
        title: "Secret: my illness".to_owned(),
        ..document(1, hello)
    };
    let [one, two] = [(); 2].map(|()| document.save_temporarily().expect("a file").path);
    assert_ne!(one, two);
    for path in [one, two] {
        assert_eq!(path.parent(), Some(std::env::temp_dir().as_path()));
        let name = path.file_name().expect("a name").to_string_lossy();
        let signs = name
            .strip_prefix("print-")
            .and_then(|name| name.strip_suffix(".pdf"));
        let signs = signs.expect("nothing about the document");
        assert!(signs.len() == 32 && signs.bytes().all(|sign| sign.is_ascii_hexdigit()));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&path).expect("the file").permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        fs::remove_file(path).expect("the file");
    }
}

/// What comes out of the task.
fn printed(
    document: Document,
    open: impl FnOnce(&Path) -> io::Result<()> + Send + 'static,
) -> Result<Saved, Error> {
    let mut stream = task::into_stream(document.print(open)).expect("something to do");
    loop {
        let action = block_on(stream.next()).expect("a result");
        if let iced_runtime::Action::Output(result) = action {
            return result;
        }
    }
}

#[test]
fn printing_opens_the_whole_file_away_from_the_window() {
    let (sender, receiver) = mpsc::channel();
    let saved = printed(document(3, hello), move |path| {
        let bytes = fs::read(path)?;
        let _ = sender.send((path.to_owned(), bytes, thread::current().id()));
        Ok(())
    });
    let saved = saved.expect("printed");
    let (path, bytes, thread) = receiver.recv().expect("opened");
    assert_eq!(path, saved.path);
    assert!(bytes.starts_with(b"%PDF-") && bytes.trim_ascii_end().ends_with(b"%%EOF"));
    assert_ne!(thread, thread::current().id());
    fs::remove_file(path).expect("the file");
}

/// Many pages take a while, and the window must not wait for them.
#[test]
fn the_pages_are_drawn_away_from_the_window() {
    let (sender, receiver) = mpsc::channel();
    let document = document(3, move |sheet, page| {
        let _ = sender.send(thread::current().id());
        hello(sheet, page);
    });
    let saved = printed(document, |_| Ok(())).expect("printed");
    fs::remove_file(saved.path).expect("the file");
    let threads: Vec<_> = receiver.try_iter().collect();
    assert_eq!(threads.len(), 3);
    assert!(!threads.contains(&thread::current().id()));
}

#[test]
fn without_a_viewer_the_file_is_still_there() {
    let result = printed(document(1, hello), |_| Err(io::ErrorKind::NotFound.into()));
    let Err(Error::Open { path, error }) = result else {
        panic!("{result:?}");
    };
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
    fs::remove_file(path).expect("the file");
}

#[test]
fn nothing_is_opened_when_there_is_nothing() {
    let none = Document::new("Letter", &Setup::new(Paper::A4), 0, hello);
    let result = printed(none, |_| panic!("nothing to open"));
    assert!(matches!(result, Err(Error::Empty)));
}

#[test]
#[ignore = "by hand: it asks the system, so give it a PATH with nothing that opens a file"]
fn what_the_system_says() {
    let result = printed(document(1, hello), open);
    match &result {
        Ok(saved) => println!("opened: {}", saved.path.display()),
        Err(error) => println!("{error}"),
    }
    if let Ok(Saved { path, .. }) | Err(Error::Open { path, .. }) = result {
        fs::remove_file(path).expect("the file");
    }
}

/// The fonts of the machine, and one with all weights in one file that `RCUBES_FONT` names. It has to
/// run alone, because a window for tests takes the fonts of the machine away.
#[test]
#[ignore = "for a look by hand, in the folder that RCUBES_LOOK names"]
fn fonts_to_look_at() {
    use iced_core::Font;
    use iced_core::font::{Style as Slant, Weight};
    let folder = PathBuf::from(std::env::var_os("RCUBES_LOOK").expect("a folder"));
    if let Some(font) = std::env::var_os("RCUBES_FONT") {
        let bytes = fs::read(font).expect("a font");
        font_system()
            .write()
            .expect("the fonts")
            .load_font(bytes.into());
    }
    let document = Document::new("Fonts", &Setup::new(Paper::A5), 1, |sheet, page| {
        let mut at = sheet.content.position();
        let mut say = |words: &str, font: Font| {
            page.text(words, at, Style::new(14.0).font(font));
            at.y += 24.0;
        };
        let bold = |name, weight| Font {
            weight,
            ..Font::with_name(name)
        };
        say(LETTERS, Font::DEFAULT);
        say("Bold 12,50 €", bold("Liberation Sans", Weight::Bold));
        let slanted = Font {
            style: Slant::Italic,
            ..Font::with_name("Liberation Serif")
        };
        say("Italic 12,50 €", slanted);
        say("Emoji \u{1f600} \u{1f1e9}\u{1f1ea} end", Font::DEFAULT);
        say(
            "\u{645}\u{631}\u{62d}\u{628}\u{627} and \u{5e9}\u{5dc}\u{5d5}\u{5dd}",
            Font::DEFAULT,
        );
        say(
            "\u{4e2d}\u{6587} and \u{65e5}\u{672c}\u{8a9e}",
            Font::DEFAULT,
        );
        say("Thin letters", bold("Inter Variable", Weight::Thin));
        say("Normal letters", bold("Inter Variable", Weight::Normal));
        say("Black letters", bold("Inter Variable", Weight::Black));
    });
    let saved = document.save(folder.join("fonts.pdf")).expect("a file");
    println!("missing: {:?}", saved.missing);
}

/// Writes the files for a look by hand, and the preview of the same page beside them.
#[test]
#[ignore = "for a comparison by hand, in the folder that RCUBES_LOOK names"]
fn a_page_to_look_at() {
    let folder = PathBuf::from(std::env::var_os("RCUBES_LOOK").expect("a folder"));
    fn full(sheet: &Sheet, page: &mut Page) {
        let at = |x: f32, y: f32| sheet.content.position() + iced_core::Vector::new(x, y);
        let red = Color::from_rgb8(200, 30, 30);
        page.area(
            Rectangle::new(at(0.0, 0.0), Size::new(300.0, 40.0)),
            8.0,
            red,
        );
        page.text(
            "Größer",
            at(10.0, 8.0),
            Style::new(20.0).color(Color::WHITE),
        );
        let mut y = 60.0;
        for size in [8.0, 11.0, 14.0] {
            y += page.paragraph(LETTERS, at(0.0, y), 220.0, Style::new(size)) + 6.0;
        }
        page.text("a\u{10fffd}b AVAVA fi ffi", at(0.0, y), Style::new(12.0));
        for (nth, align) in [Horizontal::Left, Horizontal::Center, Horizontal::Right]
            .into_iter()
            .enumerate()
        {
            let below = y + 20.0 + 15.0 * nth as f32;
            page.text("aligned", at(150.0, below), Style::new(12.0).align(align));
        }
        page.line(
            at(150.0, y + 20.0),
            at(150.0, y + 65.0),
            Line::new(0.5, red),
        );
        let frame = Rectangle::new(at(0.0, y + 80.0), Size::new(120.0, 60.0));
        page.outline(frame, 12.0, Line::new(3.0, Color::BLACK));
        #[cfg(feature = "image")]
        {
            // As many dots as the canvas has for it, because the software renderer of iced puts a picture
            // on the next whole dot of its own.
            let dot = |at: u32| {
                [
                    (at % 160) as u8,
                    (at / 160) as u8,
                    if at % 40 < 20 { 0 } else { 255 },
                    255,
                ]
            };
            let dots: Vec<u8> = (0..160 * 160).flat_map(dot).collect();
            let picture = iced_core::image::Handle::from_rgba(160, 160, dots);
            let place = Rectangle::new(at(150.0, y + 80.0), Size::new(60.0, 60.0));
            page.picture(picture, place);
        }
    }
    bundled();
    let mut setup = Setup::new(Paper::A5);
    setup.margins = Margins::all(15.0);
    let document = Document::new("Größer", &setup, 1, full).language("de");
    document.save(folder.join("page.pdf")).expect("a file");
    let mut seen = Preview::new(setup, 1);
    seen.set_zoom(Zoom::At(2.0));
    let mut rig = window(seen, full, (1300.0, 1800.0));
    let (size, dots) = rig.picture(&iced_core::Theme::Light, 1.0);
    fs::write(
        folder.join(format!("page-{}x{}.rgba", size.width, size.height)),
        dots,
    )
    .expect("a picture");
}

#[test]
fn a_page_that_breaks_the_program_is_told() {
    let result = printed(document(1, |_, _| panic!("on purpose")), |_| Ok(()));
    assert!(matches!(result, Err(Error::Pdf(_))), "{result:?}");
}
