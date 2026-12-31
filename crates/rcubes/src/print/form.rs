//! The settings beside the pages.

use iced_core::{Font, Length, text};
use iced_widget::{column, row};

use super::paper::{Margins, Paper, Setup};
use crate::Element;
use crate::float::Select;
use crate::input::{self, Kind, NumberError, Numbers, Separators};
use crate::theme::space;

/// So wide are the margins at most, in millimetres.
const MOST: f64 = 500.0;
/// More copies nobody wants by mistake.
const COPIES: f64 = 999.0;

/// The words of the settings, in the language of the program.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Words<'a> {
    /// "Paper"
    pub paper: &'a str,
    /// "Orientation"
    pub orientation: &'a str,
    /// "Portrait" and "Landscape"
    pub orientations: [&'a str; 2],
    /// "Top (mm)", "Right (mm)", "Bottom (mm)" and "Left (mm)", because they are in millimetres
    pub margins: [&'a str; 4],
    /// "From page" and "To page"
    pub pages: [&'a str; 2],
    /// "Copies"
    pub copies: &'a str,
    /// "Print"
    pub print: &'a str,
    /// "This is no number."
    pub no_number: &'a str,
    /// "This is not possible here." for a number that is too small or too large.
    pub beyond: &'a str,
}

/// What stands in the settings, also half typed. The program keeps it.
#[derive(Debug, Clone, PartialEq)]
pub struct Form {
    /// The paper that is chosen.
    pub paper: Paper,
    /// Whether it lies on its long side.
    pub landscape: bool,
    /// Above, right, below and left.
    margins: [String; 4],
    /// From and to. Empty is from the first one and to the last one.
    pages: [String; 2],
    copies: String,
    separators: Separators,
}

/// What somebody changed in the settings, for [`Form::update`].
#[derive(Debug, Clone, PartialEq)]
pub struct Changed(pub(super) Change);

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Change {
    Paper(Paper),
    Landscape(bool),
    Margin(usize, String),
    Page(usize, String),
    Copies(String),
}

impl Form {
    /// What a setup says, with the signs of the language.
    pub fn new(setup: &Setup, separators: Separators) -> Self {
        let write = |number: f64| Numbers::new(separators).write(number);
        let Margins {
            top,
            right,
            bottom,
            left,
        } = setup.margins;
        // A tenth of a millimetre is as exact as a printer is.
        let margins = [top, right, bottom, left].map(|wide| write(tenths(wide)));
        let pages = setup.pages.as_ref();
        let pages = pages.map(|pages| [pages.start(), pages.end()].map(ToString::to_string));
        Self {
            paper: setup.paper,
            landscape: setup.landscape,
            margins,
            pages: pages.unwrap_or_default(),
            copies: setup.copies.to_string(),
            separators,
        }
    }

    /// Writes down what somebody changed.
    pub fn update(&mut self, Changed(change): Changed) {
        match change {
            Change::Paper(paper) => self.paper = paper,
            Change::Landscape(landscape) => self.landscape = landscape,
            Change::Margin(nth, text) => self.margins[nth] = text,
            Change::Page(nth, text) => self.pages[nth] = text,
            Change::Copies(text) => self.copies = text,
        }
    }

    fn millimetres(&self) -> Numbers<'static> {
        Numbers::new(self.separators).between(0.0..=MOST)
    }

    fn whole(&self, most: f64) -> Numbers<'static> {
        Numbers::new(self.separators).between(1.0..=most)
    }

    /// A page from a field, or the one that an empty field means.
    fn page(&self, nth: usize, empty: usize, count: usize) -> Result<usize, NumberError> {
        let text = &self.pages[nth];
        if text.trim().is_empty() {
            return Ok(empty);
        }
        #[expect(clippy::cast_precision_loss, reason = "nobody prints so many pages")]
        let most = count.max(1) as f64;
        self.whole(most).read(text).and_then(entire)
    }

    /// What is to be printed of a document with so many pages, or None while something in it is wrong.
    pub fn setup(&self, count: usize) -> Option<Setup> {
        let mut margins = [0.0; 4];
        for (number, text) in margins.iter_mut().zip(&self.margins) {
            #[expect(clippy::cast_possible_truncation, reason = "at most 500")]
            let read = self.millimetres().read(text).ok()? as f32;
            *number = read;
        }
        let [top, right, bottom, left] = margins;
        let margins = Margins {
            top,
            right,
            bottom,
            left,
        };
        let (from, to) = (
            self.page(0, 1, count).ok()?,
            self.page(1, count, count).ok()?,
        );
        let is_all = self.pages.iter().all(|text| text.trim().is_empty());
        let copies = self.whole(COPIES).read(&self.copies).and_then(entire);
        let setup = Setup {
            paper: self.paper,
            landscape: self.landscape,
            margins,
            pages: (!is_all).then_some(from..=to),
            copies: u16::try_from(copies.ok()?).ok()?,
        };
        // Margins that leave no room are a mistake, too.
        (from <= to && setup.content().width > 1.0 && setup.content().height > 1.0).then_some(setup)
    }
}

/// Only a whole number.
fn entire(number: f64) -> Result<usize, NumberError> {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the limits are 1 and the count of pages"
    )]
    let whole = number as usize;
    if number.fract() == 0.0 {
        Ok(whole)
    } else {
        Err(NumberError::Unreadable)
    }
}

fn tenths(number: f32) -> f64 {
    (f64::from(number) * 10.0).round() / 10.0
}

/// The settings for a document with so many pages, one below the other, and the button that prints.
/// The program says how wide they are.
///
/// `print` is disabled while something is wrong. The program gets the [`Setup`] from
/// [`Form::setup`], and it is the one that prints: this library sends nothing to a printer.
pub fn settings<'a, Message, R>(
    form: &'a Form,
    count: usize,
    words: Words<'a>,
    on_change: impl Fn(Changed) -> Message + Clone + 'a,
    print: Message,
) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    let wrong = |read: Result<(), NumberError>| match read {
        Ok(()) | Err(NumberError::Unfinished) => None,
        Err(NumberError::Unreadable) => Some(words.no_number),
        Err(_) => Some(words.beyond),
    };
    let margin = |nth: usize| {
        let on_change = on_change.clone();
        let text = form.margins[nth].as_str();
        let numbers = form.millimetres();
        input::number(words.margins[nth], text, numbers)
            .on_input(move |text| on_change(Changed(Change::Margin(nth, text))))
            .error(wrong(numbers.read(text).map(drop)))
    };
    let from = form.page(0, 1, count);
    let page = |nth: usize| {
        let on_change = on_change.clone();
        let read = form.page(nth, if nth == 0 { 1 } else { count }, count);
        // The last one is not before the first one.
        let read = match (read, from) {
            (Ok(to), Ok(from)) if to < from => Err(NumberError::TooSmall),
            (read, _) => read,
        };
        #[expect(clippy::cast_precision_loss, reason = "nobody prints so many pages")]
        let numbers = form.whole(count.max(1) as f64);
        input::number(words.pages[nth], form.pages[nth].as_str(), numbers)
            .on_input(move |text| on_change(Changed(Change::Page(nth, text))))
            .error(wrong(read.map(drop)))
    };
    let copies = {
        let on_change = on_change.clone();
        let numbers = form.whole(COPIES);
        input::number(words.copies, form.copies.as_str(), numbers)
            .on_input(move |text| on_change(Changed(Change::Copies(text))))
            .error(wrong(numbers.read(&form.copies).and_then(entire).map(drop)))
    };
    let paper = {
        let on_change = on_change.clone();
        let mut papers = Paper::ALL.to_vec();
        // One of the program itself.
        if !papers.contains(&form.paper) {
            papers.push(form.paper);
        }
        Select::new(words.paper, papers, Some(form.paper), move |paper| {
            on_change(Changed(Change::Paper(paper)))
        })
    };
    let [upright, across] = words.orientations;
    let sends = on_change.clone();
    let turned = [(false, upright), (true, across)];
    let orientation = input::segments(words.orientation, turned, Some(form.landscape))
        .on_choose(move |landscape| sends(Changed(Change::Landscape(landscape))));
    let can_print = form.setup(count).is_some();
    let print = input::button(words.print, can_print.then_some(print)).kind(Kind::Main);
    let beside = |one: Element<'a, Message, R>, other: Element<'a, Message, R>| {
        row![one, other].spacing(space::MEDIUM)
    };
    let named = |name: &'a str, part: Element<'a, Message, R>| {
        column![iced_widget::text(name), part].spacing(space::TINY)
    };
    column![
        named(words.paper, paper.into()),
        named(words.orientation, orientation.into()),
        beside(margin(0).into(), margin(2).into()),
        beside(margin(3).into(), margin(1).into()),
        beside(page(0).into(), page(1).into()),
        copies,
        print.width(Length::Fill),
    ]
    .spacing(space::MEDIUM)
    .into()
}
