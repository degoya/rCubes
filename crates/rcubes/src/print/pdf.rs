//! The pages as a PDF, and the viewer of the system for it. It needs the feature `pdf`.
//!
//! A [`Document`] is made of the same pages that [`Shown::draw`](super::Shown::draw) shows.
//! [`Document::print`] draws them, writes them to the temporary folder and opens the file, all of it
//! away from the window. From there people print, with all that their viewer knows about printers.
//!
//! ```no_run
//! use iced_core::Point;
//! use iced_runtime::Task;
//! use rcubes::print::pdf::{self, Document, Error, Saved};
//! use rcubes::print::{Paper, Setup, Style};
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Printed(Result<Saved, Error>),
//! }
//!
//! fn print() -> Task<Message> {
//!     Document::new("Letter", &Setup::new(Paper::A4), 1, |sheet, page| {
//!         page.text("Hello", sheet.content.position(), Style::new(12.0));
//!     })
//!     .print(pdf::open)
//!     .map(Message::Printed)
//! }
//! ```

use std::collections::{BTreeSet, HashMap};
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::hash::{BuildHasher, RandomState};
use std::io::{self, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use iced_core::{Color, Point, Rectangle, Size};
use iced_graphics::text::cosmic_text::{self, LayoutGlyph, LayoutRun, fontdb};
use iced_graphics::text::font_system;
use iced_runtime::{Task, task};
use krilla::SerializeSettings;
use krilla::color::rgb;
use krilla::geom;
use krilla::metadata::Metadata;
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{Fill, FillRule, Stroke};
use krilla::surface::Surface;
use krilla::text::{Font, GlyphId, KrillaGlyph, Tag};

#[cfg(feature = "image")]
mod jpeg;

use super::page::{Line, Mark, Page, Style};
use super::{Setup, Sheet};

type Draw = dyn Fn(&Sheet, &mut Page) + Send + Sync;

/// The pages that are to be printed. They are drawn when the file is made, so it can go to another
/// thread first.
#[derive(Clone)]
pub struct Document {
    title: String,
    language: Option<String>,
    setup: Setup,
    count: usize,
    draw: Arc<Draw>,
}

impl fmt::Debug for Document {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Document")
            .field("title", &self.title)
            .field("language", &self.language)
            .field("setup", &self.setup)
            .field("count", &self.count)
            .finish_non_exhaustive()
    }
}

/// A PDF that is not written yet.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Pdf {
    /// The whole file.
    pub bytes: Vec<u8>,
    /// The letters that no font of this machine has. Mostly an empty box stands in their place, on
    /// the page and in the preview. Coloured emoji count as missing without the feature `image`, where
    /// their font is made of pictures.
    pub missing: Vec<char>,
}

/// A PDF that is written.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Saved {
    /// Where it is.
    pub path: PathBuf,
    /// As in [`Pdf::missing`].
    pub missing: Vec<char>,
}

/// Why there is no PDF, or nobody sees it. The program says it in its own words. What `Display` gives
/// is English, for a log.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Error {
    /// No page was chosen.
    Empty,
    /// A picture cannot be read.
    Picture(String),
    /// The pages cannot be made into a PDF.
    Pdf(String),
    /// The file cannot be written, for example because the disk is full. No part of it is left.
    Write(Arc<io::Error>),
    /// The file is written, but no viewer opens it.
    Open {
        /// Where it is, for whoever wants to open it in another way.
        path: PathBuf,
        /// What the system says.
        error: Arc<io::Error>,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("there is no page to print"),
            Self::Picture(why) => write!(f, "a picture cannot be read: {why}"),
            Self::Pdf(why) => write!(f, "the PDF cannot be made: {why}"),
            Self::Write(why) => write!(f, "the PDF cannot be written: {why}"),
            Self::Open { path, error } => write!(f, "{} cannot be opened: {error}", path.display()),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Write(Arc::new(error))
    }
}

impl Document {
    /// The pages of `count` that the setup asks for, all of them or from one to another. The title is
    /// what a viewer writes above its window.
    ///
    /// Nothing is drawn yet. [`Document::pdf`] and what calls it do that, so with [`Document::print`]
    /// `draw` runs in the thread of the task. It takes along what it needs: a copy, or an [`Arc`].
    ///
    /// The file has each page once. How many copies there are to be is asked by the viewer when
    /// somebody prints from there.
    pub fn new(
        title: impl Into<String>,
        setup: &Setup,
        count: usize,
        draw: impl Fn(&Sheet, &mut Page) + Send + Sync + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            language: None,
            setup: setup.clone(),
            count,
            draw: Arc::new(draw),
        }
    }

    fn pages(&self) -> Vec<Page> {
        let (setup, count) = (&self.setup, self.count);
        let (first, last) = match &setup.pages {
            Some(pages) => (*pages.start(), *pages.end()),
            None => (1, count),
        };
        let pages = (first.max(1)..=last.min(count)).map(|number| {
            let sheet = Sheet {
                page: number,
                count,
                size: setup.page(),
                content: setup.content(),
            };
            let mut page = Page::new(sheet);
            (self.draw)(&sheet, &mut page);
            page
        });
        pages.collect()
    }

    /// Which language it is in, such as `de` or `en-GB`, for whoever has it read aloud.
    #[must_use]
    pub fn language(mut self, language: impl Into<String>) -> Self {
        self.language = Some(language.into());
        self
    }

    /// Draws the pages and makes the whole file, with the letters that are used out of each font. This
    /// takes a moment for many pages.
    ///
    /// # Errors
    /// Without a page, when a picture or the pages cannot be made into a PDF, and when what draws them
    /// panics.
    pub fn pdf(&self) -> Result<Pdf, Error> {
        // A font of the machine may be broken, and what reads it stops then. The program goes on.
        catch_unwind(AssertUnwindSafe(|| self.made(SerializeSettings::default())))
            .unwrap_or_else(|_| Err(Error::Pdf("something in it is broken".to_owned())))
    }

    fn made(&self, settings: SerializeSettings) -> Result<Pdf, Error> {
        let pages = self.pages();
        if pages.is_empty() {
            return Err(Error::Empty);
        }
        let mut writer = Writer::default();
        #[cfg(feature = "image")]
        for page in &pages {
            writer.read(&page.marks)?;
        }
        let mut document = krilla::Document::new_with(settings);
        let mut about = Metadata::new().title(self.title.clone());
        if let Some(language) = &self.language {
            about = about.language(language.clone());
        }
        document.set_metadata(about);
        for page in &pages {
            let Size { width, height } = page.sheet.size;
            let Some(settings) = PageSettings::from_wh(width, height) else {
                return Err(Error::Pdf(format!("a page of {width} by {height}")));
            };
            let mut paper = document.start_page_with(settings);
            let mut surface = paper.surface();
            for layer in [Layer::Areas, Layer::Pictures, Layer::Words] {
                writer.put(&page.marks, layer, &mut surface);
            }
            surface.finish();
            paper.finish();
        }
        let bytes = document
            .finish()
            .map_err(|error| Error::Pdf(format!("{error:?}")))?;
        Ok(Pdf {
            bytes,
            missing: writer.missing.into_iter().collect(),
        })
    }

    /// Writes the file to a place that somebody has chosen. What is there already is replaced, but
    /// only when the new file is whole. A link stays one, and the file it leads to is replaced.
    ///
    /// The new file has the rights of the one before, and its group on Linux and a Mac. On Windows it has
    /// those that the folder gives, so rights that were set for that one file alone are lost. An access
    /// control list is lost everywhere, and what it allowed at most then holds for the group of the file.
    ///
    /// It waits until the file is on the disk, so it belongs into a [`Task`], for example in
    /// `iced_runtime::task::blocking`.
    ///
    /// # Errors
    /// As [`Document::pdf`], and when the file cannot be written.
    pub fn save(&self, path: impl Into<PathBuf>) -> Result<Saved, Error> {
        let path = path.into();
        let pdf = self.pdf()?;
        let goal = if path.is_symlink() {
            fs::canonicalize(&path)?
        } else {
            path.clone()
        };
        if goal.file_name().is_none() {
            return Err(io::Error::from(io::ErrorKind::InvalidInput).into());
        }
        let before = fs::metadata(&goal).ok();
        let beside = goal.with_file_name(format!(".{}.part", unforeseeable()));
        create(&beside, before.is_some(), |file| {
            file.write_all(&pdf.bytes)?;
            #[cfg(unix)]
            if let Some(before) = &before {
                same_rights(file, before)?;
            }
            Ok(())
        })?;
        if let Err(error) = fs::rename(&beside, &goal) {
            let _ = fs::remove_file(&beside);
            return Err(error.into());
        }
        Ok(Saved {
            path,
            missing: pdf.missing,
        })
    }

    /// Writes the file to the temporary folder of the system. Nobody can know its name before, nothing
    /// that is there is overwritten, and on Linux and a Mac only this user can read it.
    ///
    /// Nothing here deletes it, because no program knows when a viewer has done with it. Let yours
    /// delete [`Saved::path`] when it ends. Else the system does it: Linux mostly when it starts, a Mac
    /// after some days, Windows only when somebody tidies up.
    ///
    /// # Errors
    /// As [`Document::save`].
    pub fn save_temporarily(&self) -> Result<Saved, Error> {
        let pdf = self.pdf()?;
        // The title may be a secret, and everybody can read the names in this folder.
        let path = std::env::temp_dir().join(format!("print-{}.pdf", unforeseeable()));
        create(&path, true, |file| file.write_all(&pdf.bytes))?;
        Ok(Saved {
            path,
            missing: pdf.missing,
        })
    }

    /// Writes the file to the temporary folder, as [`Document::save_temporarily`], and gives it to
    /// `open`, mostly [`open()`]. A test hands in something else, so no viewer comes up.
    ///
    /// All of it runs in a thread of its own, from the drawing of the pages on, so the window goes on.
    /// Only what shapes texts is shared: a frame may wait until a line is laid out.
    pub fn print(
        self,
        open: impl FnOnce(&Path) -> io::Result<()> + Send + 'static,
    ) -> Task<Result<Saved, Error>> {
        task::blocking(move |mut sender| {
            let printed = self.save_temporarily().and_then(|saved| {
                open(&saved.path).map_err(|error| Error::Open {
                    path: saved.path.clone(),
                    error: Arc::new(error),
                })?;
                Ok(saved)
            });
            // When the window has gone, nobody waits for it.
            let _ = sender.try_send(printed);
        })
    }
}

/// Opens a file in the program that the system has for it. The name goes there as a value of its own, so
/// it never becomes part of a command. Linux within Windows (WSL) goes through PowerShell, which reads
/// the name from a variable.
///
/// Linux needs `xdg-open` or one of its like. This waits up to a second for each of them to see whether
/// it fails, and always a second on Windows, so it does not belong into the thread of the window. A
/// viewer that breaks later is not noticed.
///
/// # Errors
/// When the system has no program for it, as far as it says so.
pub fn open(path: &Path) -> io::Result<()> {
    if cfg!(windows) {
        ::open::that_detached(path)?;
        // An old viewer is told the name in a talk that goes on after the call, and Windows breaks it off
        // when the thread ends.
        std::thread::sleep(Duration::from_secs(1));
        Ok(())
    } else if cfg!(target_os = "macos") {
        ::open::that_detached(path)
    } else {
        ::open::that_detached_with_timeout(path, Duration::from_secs(1))
    }
}

/// 32 signs that nobody can foresee: the standard library gets its keys from the system.
fn unforeseeable() -> String {
    let keys = RandomState::new();
    format!("{:016x}{:016x}", keys.hash_one(0_u8), keys.hash_one(1_u8))
}

/// Gives a new file, which only this user can read so far, the rights and the group of the one before.
#[cfg(unix)]
fn same_rights(file: &File, before: &fs::Metadata) -> io::Result<()> {
    use std::os::unix::fs::{MetadataExt, PermissionsExt, fchown};
    let (now, mut mode) = (file.metadata()?, before.mode() & 0o777);
    if now.gid() != before.gid() && fchown(file, None, Some(before.gid())).is_err() {
        // What the group before was allowed is not for another one.
        mode &= 0o707;
    }
    // Some file systems know no rights, and refuse to set any.
    if now.mode() & 0o777 == mode {
        return Ok(());
    }
    file.set_permissions(fs::Permissions::from_mode(mode))
}

/// Writes a file that must not be there yet. It follows no link, and what is not whole is taken away.
fn create(
    path: &Path,
    private: bool,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    if private {
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    }
    #[cfg(not(unix))]
    let _ = private;
    let mut file = options.open(path)?;
    // Some file systems only say here that the disk is full.
    let written = write(&mut file).and_then(|()| file.sync_all());
    drop(file);
    if written.is_err() {
        let _ = fs::remove_file(path);
    }
    written
}

/// What lies above what, as on a canvas.
#[derive(Clone, Copy, PartialEq)]
enum Layer {
    Areas,
    Pictures,
    Words,
}

#[derive(Default)]
struct Writer {
    fonts: HashMap<(fontdb::ID, fontdb::Weight), Option<Font>>,
    #[cfg(feature = "image")]
    pictures: HashMap<iced_core::image::Id, krilla::image::Image>,
    missing: BTreeSet<char>,
}

impl Writer {
    /// Reads the pictures, so that nothing can go wrong once a page has begun.
    #[cfg(feature = "image")]
    fn read(&mut self, marks: &[Mark]) -> Result<(), Error> {
        for mark in marks {
            match mark {
                Mark::Clip(_, inner) => self.read(inner)?,
                Mark::Picture(_, handle) if !self.pictures.contains_key(&handle.id()) => {
                    self.pictures.insert(handle.id(), picture(handle)?);
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn put(&mut self, marks: &[Mark], layer: Layer, surface: &mut Surface<'_>) {
        for mark in marks {
            match mark {
                Mark::Clip(place, inner) => {
                    if let Some(path) = shape(*place, 0.0) {
                        surface.push_clip_path(&path, &FillRule::NonZero);
                        self.put(inner, layer, surface);
                        surface.pop();
                    }
                }
                Mark::Words(words, at, style) if layer == Layer::Words => {
                    self.words(words, *at, style, surface);
                }
                Mark::Line(from, to, line) if layer == Layer::Areas => {
                    let mut path = geom::PathBuilder::new();
                    path.move_to(from.x, from.y);
                    path.line_to(to.x, to.y);
                    drawn(path.finish(), *line, surface);
                }
                Mark::Area(place, radius, color) if layer == Layer::Areas => {
                    if let Some(path) = shape(*place, *radius) {
                        surface.set_stroke(None);
                        surface.set_fill(Some(filled(*color)));
                        surface.draw_path(&path);
                    }
                }
                Mark::Outline(place, radius, line) if layer == Layer::Areas => {
                    drawn(shape(*place, *radius), *line, surface);
                }
                #[cfg(feature = "image")]
                Mark::Picture(place, handle) if layer == Layer::Pictures => {
                    let size = geom::Size::from_wh(place.width, place.height);
                    if let (Some(picture), Some(size)) = (self.pictures.get(&handle.id()), size) {
                        surface.push_transform(&geom::Transform::from_translate(place.x, place.y));
                        surface.draw_image(picture.clone(), size);
                        surface.pop();
                    }
                }
                _ => {}
            }
        }
    }

    /// One line, with each letter where the text engine of the preview has put it.
    fn words(&mut self, words: &str, at: Point, style: &Style, surface: &mut Surface<'_>) {
        let laid = style.laid(words);
        let left = at.x - style.before(|| iced_core::text::Paragraph::min_width(&laid));
        surface.set_stroke(None);
        surface.set_fill(Some(filled(style.ink())));
        for run in laid.buffer().layout_runs() {
            let alike = |one: &LayoutGlyph, two: &LayoutGlyph| {
                one.font_id == two.font_id && one.font_weight == two.font_weight && one.y == two.y
            };
            for part in run.glyphs.chunk_by(alike) {
                self.part(&run, part, Point::new(left, at.y + run.line_y), surface);
            }
        }
    }

    /// Letters of one font beside each other.
    fn part(
        &mut self,
        run: &LayoutRun<'_>,
        part: &[LayoutGlyph],
        at: Point,
        surface: &mut Surface<'_>,
    ) {
        let first = &part[0];
        let font = self.font(first.font_id, first.font_weight);
        for glyph in part {
            if glyph.glyph_id == 0 || font.is_none() {
                let letters = run.text.get(glyph.start..glyph.end).unwrap_or_default();
                let seen = |letter: &char| !letter.is_whitespace() && !letter.is_control();
                self.missing.extend(letters.chars().filter(seen));
            }
        }
        let Some(font) = font else {
            return;
        };
        let size = first.font_size;
        let ends = part.iter().skip(1).map(|next| next.x);
        let ends = ends.chain(part.last().map(|last| last.x + last.w));
        let glyphs: Vec<_> = part
            .iter()
            .zip(ends)
            .map(|(glyph, end)| KrillaGlyph {
                glyph_id: GlyphId::new(glyph.glyph_id.into()),
                text_range: glyph.start..glyph.end,
                x_advance: (end - glyph.x) / size,
                x_offset: glyph.x_offset,
                y_offset: glyph.y_offset,
                y_advance: 0.0,
                location: None,
            })
            .collect();
        let start = geom::Point::from_xy(at.x + first.x, at.y + first.y);
        surface.draw_glyphs(start, &glyphs, font, run.text, size, false);
    }

    fn font(&mut self, id: fontdb::ID, weight: fontdb::Weight) -> Option<Font> {
        let load = || {
            // Only for this moment: the window waits for the fonts, too.
            let (font, index) = {
                let mut system = font_system().write().ok()?;
                let index = system.raw().db().face(id)?.index;
                (system.raw().get_font(id, weight)?, index)
            };
            // Some fonts have pictures in place of letters. Without the feature `image` they cannot get
            // into the file, so their letters are named as missing.
            let has = |table: &[u8; 4]| font.as_swash().table(u32::from_be_bytes(*table)).is_some();
            if cfg!(not(feature = "image")) && ![b"glyf", b"CFF ", b"CFF2"].into_iter().any(has) {
                return None;
            }
            // One file may hold all weights.
            let wght = u32::from_be_bytes(*b"wght");
            let axis = font.as_swash().variations().find(|axis| axis.tag() == wght);
            let weight = axis.map(|axis| {
                let weight = f32::from(weight.0).clamp(axis.min_value(), axis.max_value());
                (Tag::new(b"wght"), weight)
            });
            let data: Arc<dyn AsRef<[u8]> + Send + Sync> = Arc::new(Shared(font));
            Font::new_variable(data.into(), index, weight.as_slice())
        };
        self.fonts.entry((id, weight)).or_insert_with(load).clone()
    }
}

/// A picture for the file. It is read as for the preview, so what cannot be shown is told here, too.
#[cfg(feature = "image")]
fn picture(handle: &iced_core::image::Handle) -> Result<krilla::image::Image, Error> {
    use iced_core::image::Handle;
    let seen =
        iced_graphics::image::load(handle).map_err(|error| Error::Picture(error.to_string()))?;
    let (width, height) = (seen.width(), seen.height());
    if width == 0 || height == 0 {
        return Err(Error::Picture("it has no size".to_owned()));
    }
    let file = match handle {
        Handle::Path(_, path) => fs::read(path).ok(),
        Handle::Bytes(_, bytes) => Some(bytes.to_vec()),
        Handle::Rgba { .. } => None,
    };
    if let Some(photo) = file.and_then(jpeg::packed)
        && photo.size() == (width, height)
    {
        return Ok(photo);
    }
    let mut pixels = seen.as_raw().to_vec();
    pixels.truncate(width as usize * height as usize * 4);
    Ok(krilla::image::Image::from_rgba8(pixels, width, height))
}

/// The file of a font as the text engine holds it, without another copy.
struct Shared(Arc<cosmic_text::Font>);

impl AsRef<[u8]> for Shared {
    fn as_ref(&self) -> &[u8] {
        self.0.data()
    }
}

fn ink(color: Color) -> (rgb::Color, NormalizedF32) {
    let [red, green, blue, _] = color.into_rgba8();
    let opacity = NormalizedF32::new(color.a.clamp(0.0, 1.0)).unwrap_or(NormalizedF32::ONE);
    // fixed-colour: it is the one that came in
    (rgb::Color::new(red, green, blue), opacity)
}

fn filled(color: Color) -> Fill {
    let (color, opacity) = ink(color);
    Fill {
        paint: color.into(),
        opacity,
        rule: FillRule::NonZero,
    }
}

fn drawn(path: Option<geom::Path>, line: Line, surface: &mut Surface<'_>) {
    let Some(path) = path else {
        return;
    };
    let (color, opacity) = ink(line.color);
    surface.set_fill(None);
    surface.set_stroke(Some(Stroke {
        paint: color.into(),
        width: line.width,
        opacity,
        ..Stroke::default()
    }));
    surface.draw_path(&path);
}

/// A rectangle, with round corners or without.
fn shape(place: Rectangle, radius: f32) -> Option<geom::Path> {
    let mut path = geom::PathBuilder::new();
    let (left, top) = (place.x, place.y);
    let (right, bottom) = (left + place.width, top + place.height);
    if radius <= 0.0 {
        path.push_rect(geom::Rect::from_ltrb(left, top, right, bottom)?);
        return path.finish();
    }
    // So far the handles of a curve are from its corner, that it comes close to a circle.
    let r = radius;
    let near = r * (1.0 - 0.552_284_8);
    path.move_to(left + r, top);
    path.line_to(right - r, top);
    path.cubic_to(right - near, top, right, top + near, right, top + r);
    path.line_to(right, bottom - r);
    path.cubic_to(
        right,
        bottom - near,
        right - near,
        bottom,
        right - r,
        bottom,
    );
    path.line_to(left + r, bottom);
    path.cubic_to(left + near, bottom, left, bottom - near, left, bottom - r);
    path.line_to(left, top + r);
    path.cubic_to(left, top + near, left + near, top, left + r, top);
    path.close();
    path.finish()
}

#[cfg(test)]
mod tests;
