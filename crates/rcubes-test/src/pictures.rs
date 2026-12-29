//! Compares pictures with those of before, dot by dot.
//!
//! Exact pictures need the same letters and the same renderer everywhere: [`crate::Rig`] draws
//! without a graphics card and without the fonts of the machine.

use std::fmt::Write as _;
use std::fs;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

use iced_core::widget::operation::Scrollable;
use iced_core::widget::{Id, Operation};
use iced_core::{Rectangle, Size, Vector};

use crate::Rig;

/// With the value `renew` [`compare`] writes the pictures into the repository.
pub const VARIABLE: &str = "RCUBES_PICTURES";

/// A picture with the name of its file, without `.png`.
pub struct Picture {
    /// Small letters, digits and `-`.
    pub name: String,
    /// Width and height in dots.
    pub size: Size<u32>,
    /// Red, green, blue and opacity of each dot.
    pub dots: Vec<u8>,
}

/// Compares all pictures of a test with the PNG files in `folder` and says what is wrong.
///
/// A missing file is wrong, and so is one that no picture belongs to. On a difference the new
/// picture (`….new.png`) and one that shows the changed dots in red (`….diff.png`) are written
/// beside the build output, never into `folder`. `RCUBES_PICTURES=renew` writes `folder` anew; then
/// look at what git shows.
pub fn compare(folder: &Path, pictures: &[Picture]) -> Vec<String> {
    let renew = std::env::var_os(VARIABLE).is_some_and(|value| value == "renew");
    compare_with(folder, &output(), pictures, renew)
}

/// `pictures` in cargo's folder for builds, which cargo marks with a file.
fn output() -> PathBuf {
    let test = std::env::current_exe().unwrap_or_default();
    let marked = |folder: &&Path| folder.join("CACHEDIR.TAG").exists();
    let build = test.ancestors().find(marked).map(Path::to_path_buf);
    build.unwrap_or_else(std::env::temp_dir).join("pictures")
}

fn compare_with(folder: &Path, out: &Path, pictures: &[Picture], renew: bool) -> Vec<String> {
    let mut wrong = Vec::new();
    for picture in pictures {
        if let Err(what) = compare_one(folder, out, picture, renew) {
            wrong.push(format!("{}: {what}", picture.name));
        }
    }
    let files = fs::read_dir(folder).into_iter().flatten().flatten();
    for file in files.map(|file| file.path()) {
        let known = |name| pictures.iter().any(|picture| picture.name == name);
        let is_png = file.extension().is_some_and(|end| end == "png");
        if is_png
            && !file
                .file_stem()
                .and_then(|name| name.to_str())
                .is_some_and(known)
        {
            wrong.push(format!("{}: no test draws this any more", file.display()));
        }
    }
    wrong.sort();
    wrong
}

fn compare_one(folder: &Path, out: &Path, picture: &Picture, renew: bool) -> Result<(), String> {
    let Picture { name, size, dots } = picture;
    let file = folder.join(format!("{name}.png"));
    let [new, diff] = ["new", "diff"].map(|kind| out.join(format!("{name}.{kind}.png")));
    // What an earlier run left behind would only confuse.
    for old in [&new, &diff] {
        let _ = fs::remove_file(old);
    }
    let before = match read(&file) {
        Ok(before) => Some(before),
        Err(_) if renew || !file.exists() => None,
        Err(what) => return Err(what),
    };
    if before
        .as_ref()
        .is_some_and(|before| before == &(*size, dots.clone()))
    {
        return Ok(());
    }
    if renew {
        return write(&file, *size, dots);
    }
    write(&new, *size, dots)?;
    let mut what = match before {
        None => format!("{} is missing", file.display()),
        Some((old, _)) if old != *size => format!(
            "is {} x {} dots now, not {} x {}",
            size.width, size.height, old.width, old.height
        ),
        Some((_, before)) => {
            let (changed, shown) = difference(&before, dots);
            write(&diff, *size, &shown)?;
            format!("{changed} dots are different, see {}", diff.display())
        }
    };
    let _ = write!(
        what,
        ". Look at {}. If it is right, run the test with {VARIABLE}=renew",
        new.display()
    );
    Err(what)
}

/// How many dots changed, and the old picture in pale grey with these dots in red.
fn difference(before: &[u8], now: &[u8]) -> (usize, Vec<u8>) {
    let mut changed = 0;
    let dots = before.as_chunks::<4>().0.iter().zip(now.as_chunks::<4>().0);
    let shown = dots.flat_map(|(before, now)| {
        if before != now {
            changed += 1;
            return [255, 0, 0, 255];
        }
        let sum: u16 = before[..3].iter().map(|part| u16::from(*part)).sum();
        let grey = u8::try_from(192 + sum / 12).unwrap_or(u8::MAX);
        [grey, grey, grey, 255]
    });
    let shown = shown.collect();
    (changed, shown)
}

fn read(file: &Path) -> Result<(Size<u32>, Vec<u8>), String> {
    let wrong =
        |error: &dyn std::fmt::Display| format!("{} cannot be read: {error}", file.display());
    let bytes = fs::read(file).map_err(|error| wrong(&error))?;
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .map_err(|error| wrong(&error))?;
    let info = reader.info();
    let size = Size::new(info.width, info.height);
    if (info.color_type, info.bit_depth) != (png::ColorType::Rgb, png::BitDepth::Eight) {
        return Err(wrong(&"not a picture of this tool"));
    }
    let room = reader
        .output_buffer_size()
        .ok_or_else(|| wrong(&"too large"))?;
    let mut dots = vec![0; room];
    reader
        .next_frame(&mut dots)
        .map_err(|error| wrong(&error))?;
    let dots = dots
        .as_chunks::<3>()
        .0
        .iter()
        .flat_map(|dot| [dot[0], dot[1], dot[2], 255]);
    Ok((size, dots.collect()))
}

/// Without the opacity, because a window has none.
fn write(file: &Path, size: Size<u32>, dots: &[u8]) -> Result<(), String> {
    let wrong =
        |error: &dyn std::fmt::Display| format!("{} cannot be written: {error}", file.display());
    let dots: Vec<u8> = dots
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|dot| [dot[0], dot[1], dot[2]])
        .collect();
    fs::create_dir_all(file.parent().unwrap_or(Path::new("."))).map_err(|error| wrong(&error))?;
    let target = fs::File::create(file).map_err(|error| wrong(&error))?;
    let mut encoder = png::Encoder::new(BufWriter::new(target), size.width, size.height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::High);
    // A fifth smaller for windows, which are mostly plain areas.
    encoder.set_filter(png::Filter::NoFilter);
    let mut writer = encoder.write_header().map_err(|error| wrong(&error))?;
    writer
        .write_image_data(&dots)
        .map_err(|error| wrong(&error))?;
    writer.finish().map_err(|error| wrong(&error))
}

impl<App, Message: Send + 'static> Rig<App, Message> {
    /// Makes the window so high that nothing in it has to be scrolled down, for a picture of all.
    /// Says whether that worked: it gives up at a height of 4000. What stands in nothing that
    /// scrolls is not looked at, [`Rig::misfits`] finds it.
    #[must_use]
    pub fn unroll(&mut self) -> bool {
        // More than once, because a scrollbar takes room and may wrap a text.
        for _ in 0..4 {
            let mut hidden = Hidden::default();
            self.operate(&mut hidden);
            if hidden.most <= 0.0 {
                return true;
            }
            let size = self.size();
            self.resize((size.width, (size.height + hidden.most).min(4000.0)));
        }
        false
    }
}

/// How much the scrollable hides that hides most. One inside of another scrolls by itself, as a long
/// list on a page, and stays as high as it is.
#[derive(Default)]
struct Hidden {
    most: f32,
    next: bool,
    inside: bool,
}

impl Operation for Hidden {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        let inside = self.inside;
        self.inside |= std::mem::take(&mut self.next);
        visit(self);
        self.inside = inside;
    }

    fn scrollable(
        &mut self,
        _: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        _: Vector,
        _: &mut dyn Scrollable,
    ) {
        self.next = true;
        if !self.inside {
            self.most = self.most.max((content.height - bounds.height).ceil());
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Element;
    use iced_runtime::Task;
    use iced_widget::{column, scrollable, space, text};

    use super::*;

    /// A folder of its own for each test, empty.
    fn folder(name: &str) -> PathBuf {
        let folder = output().join("self-test").join(name);
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    fn picture(name: &str, grey: u8) -> Picture {
        let mut dots = [grey, grey, grey, 255].repeat(6);
        dots[..4].copy_from_slice(&[10, 20, 30, 255]);
        Picture {
            name: name.to_owned(),
            size: Size::new(3, 2),
            dots,
        }
    }

    #[test]
    fn a_missing_picture_is_wrong_until_it_is_renewed() {
        let (kept, out) = (folder("missing/kept"), folder("missing/out"));
        let one = [picture("one", 200)];
        let wrong = compare_with(&kept, &out, &one, false);
        assert!(wrong[0].contains("one.png is missing"), "{wrong:?}");
        assert!(out.join("one.new.png").exists());
        // Only on order it comes into the repository.
        assert!(!kept.exists());

        assert_eq!(compare_with(&kept, &out, &one, true), [""; 0]);
        assert_eq!(compare_with(&kept, &out, &one, false), [""; 0]);
        assert!(!out.join("one.new.png").exists());
    }

    #[test]
    fn one_other_dot_is_found_and_shown() {
        let (kept, out) = (folder("other/kept"), folder("other/out"));
        compare_with(&kept, &out, &[picture("one", 200)], true);
        let mut other = picture("one", 200);
        other.dots[4] = 201;
        let wrong = compare_with(&kept, &out, &[other], false);
        assert!(wrong[0].contains("1 dots are different"), "{wrong:?}");
        let (_, shown) = read(&out.join("one.diff.png")).expect("written");
        let red = |dot: &&[u8; 4]| **dot == [255, 0, 0, 255];
        assert_eq!(
            shown.as_chunks::<4>().0.iter().position(|dot| red(&dot)),
            Some(1)
        );
        assert_eq!(shown.as_chunks::<4>().0.iter().filter(red).count(), 1);
    }

    #[test]
    fn another_size_a_broken_file_and_a_forgotten_one_are_wrong() {
        let (kept, out) = (folder("more/kept"), folder("more/out"));
        let old = ["size", "forgotten"].map(|name| picture(name, 9));
        compare_with(&kept, &out, &old, true);
        fs::write(kept.join("broken.png"), "no picture").expect("written");
        let mut turned = picture("size", 9);
        turned.size = Size::new(2, 3);
        let wrong = compare_with(&kept, &out, &[turned, picture("broken", 9)], false);
        assert_eq!(wrong.len(), 3, "{wrong:?}");
        assert!(
            wrong
                .iter()
                .any(|line| line.contains("2 x 3 dots now, not 3 x 2"))
        );
        assert!(
            wrong
                .iter()
                .any(|line| line.contains("broken.png cannot be read"))
        );
        assert!(
            wrong
                .iter()
                .any(|line| line.contains("forgotten.png: no test"))
        );
    }

    #[test]
    fn what_scrolls_inside_of_a_page_stays_as_high_as_it_is() {
        fn view(_: &()) -> Element<'_, ()> {
            let long = scrollable(column![space().height(9_000)]).height(50);
            scrollable(column![space().height(100), long]).into()
        }
        let mut rig = Rig::new((), view, |(), ()| Task::none(), (100.0, 40.0));
        assert!(rig.unroll());
        assert_eq!(rig.size().height, 150.0);
    }

    #[test]
    fn unrolled_the_last_line_is_in_sight() {
        let view = |(): &()| {
            let page = column![text("First"), space().height(700), text("Last")];
            scrollable(page).into()
        };
        let mut rig = Rig::new((), view, |(), ()| Task::none(), (200.0, 100.0));
        assert_eq!(rig.texts().len(), 1);
        assert!(rig.unroll());
        assert_eq!(rig.texts().len(), 2);
    }
}
