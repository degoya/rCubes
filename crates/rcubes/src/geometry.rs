//! Where a window stands and how large it is, for the next start of the program.
//!
//! The program saves the [`Geometry`], as text or from its fields. A [`Keeper`] listens to one window and says
//! when there is something new to save: once the window rests, not at every step of the mouse.
//!
//! iced says neither where a screen lies nor how many there are. So a window opens again where it was only
//! as long as its title can be taken hold of there on the main screen, and in the middle of that one otherwise.

use std::fmt;
use std::str::FromStr;
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use iced_core::event::{self, Event as Input};
use iced_core::{Point, Size, window};
use iced_runtime::futures::Subscription;
use iced_runtime::{Task, task, window as system};

/// So long a window has to rest before the system is asked.
const REST: Duration = Duration::from_millis(400);
/// No screen has a place or a size beyond this. Windows puts a minimized window at -32000.
const FAR: f32 = 16_000.0;
/// The height of a title bar, and how much of its length has to be on the screen.
const TITLE: f32 = 32.0;
const HOLD: f32 = 120.0;
/// How far above the lower edge of the screen a title has to begin. A bar of the system may lie there.
const LOW: f32 = 100.0;
/// A window that opens is no smaller, or nobody would find it.
const SMALLEST: Size = Size::new(200.0, 100.0);
/// The frame or a bar of the system moves a window by less than this, another screen by more.
const NEAR: f32 = 100.0;

/// The size of a window, its place, and whether it fills the screen.
///
/// As text it is `1280 800`, `1280 800 120 80` with a place, and `maximized` behind it for one that fills
/// the screen. A text that says no size a window can have is an error, and a place where no screen can be is
/// left out.
///
/// A program that saves it in its own way makes one with [`Geometry::new`] and sets the other fields.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Geometry {
    /// The size inside of its frame. For a maximized one it is the size to go back to.
    pub size: Size,
    /// The corner at the top left, with the frame, if the system says where it is. For a maximized one it is
    /// the place to go back to.
    pub at: Option<Point>,
    /// Whether it fills the screen.
    pub maximized: bool,
}

impl Geometry {
    /// A window of this size in the middle of the screen, for the first start.
    pub const fn new(size: Size) -> Self {
        Self {
            size,
            at: None,
            maximized: false,
        }
    }

    /// Not smaller than this, whatever was saved.
    #[must_use]
    pub fn at_least(mut self, smallest: Size) -> Self {
        // The larger one of two is a number if one of them is.
        self.size.width = self.size.width.max(smallest.width);
        self.size.height = self.size.height.max(smallest.height);
        self
    }

    /// The settings to open the window with. All others are those of iced.
    ///
    /// Call it once for each window, right before the window opens. What cannot be, such as a size that is no
    /// number, counts as not saved. No window is smaller than 200 by 100, so that it can be found.
    pub fn settings(self) -> window::Settings {
        let size = self.opening();
        let position = match self.at.filter(on_a_screen) {
            None => window::Position::Centered,
            Some(at) => {
                let mut wishes = WISHES.lock().unwrap_or_else(PoisonError::into_inner);
                // Wayland never asks for them.
                if wishes.len() == 16 {
                    wishes.remove(0);
                }
                wishes.push(Wish {
                    size,
                    at,
                    stood: None,
                });
                window::Position::SpecificWith(stand)
            }
        };
        window::Settings {
            size,
            position,
            maximized: self.maximized,
            ..window::Settings::default()
        }
    }

    /// The size that the window opens with.
    fn opening(&self) -> Size {
        let is_size = |length: f32| (1.0..=FAR).contains(&length);
        if is_size(self.size.width) && is_size(self.size.height) {
            self.at_least(SMALLEST).size
        } else {
            window::Settings::default().size
        }
    }
}

impl fmt::Display for Geometry {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{:.0} {:.0}", self.size.width, self.size.height)?;
        if let Some(at) = self.at {
            write!(out, " {:.0} {:.0}", at.x, at.y)?;
        }
        if self.maximized {
            out.write_str(" maximized")?;
        }
        Ok(())
    }
}

impl FromStr for Geometry {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        let mut words: Vec<_> = text.split_whitespace().collect();
        let maximized = words.pop_if(|word| *word == "maximized").is_some();
        let numbers = words
            .into_iter()
            .map(|word| word.parse::<i32>().map(|number| number as f32));
        let numbers: Vec<_> = numbers.collect::<Result<_, _>>().map_err(|_| ())?;
        let (width, height, at) = match numbers[..] {
            [width, height] => (width, height, None),
            [width, height, x, y] => (width, height, Some(Point::new(x, y))),
            _ => return Err(()),
        };
        if [width, height]
            .iter()
            .any(|length| !(1.0..=FAR).contains(length))
        {
            return Err(());
        }
        Ok(Self {
            size: Size::new(width, height),
            at: at.filter(on_a_screen),
            maximized,
        })
    }
}

/// Whether a screen can be there at all.
fn on_a_screen(at: &Point) -> bool {
    at.x.abs() < FAR && at.y.abs() < FAR
}

/// A window that is about to open, or has just done so.
struct Wish {
    size: Size,
    /// Where it was, counted from the corner of all screens.
    at: Point,
    /// What iced was told, counted from the corner of a screen, and how large that is.
    stood: Option<(Point, Size)>,
}

/// iced asks a function without a memory of its own, and only that one is told how large the screen is.
static WISHES: Mutex<Vec<Wish>> = Mutex::new(Vec::new());

fn stand(window: Size, screen: Size) -> Point {
    let mut wishes = WISHES.lock().unwrap_or_else(PoisonError::into_inner);
    let mut open = wishes.iter_mut().filter(|wish| wish.stood.is_none());
    let mine = open.find(|wish| wish.size == window);
    let at = placed(mine.as_ref().map(|wish| wish.at), window, screen);
    if let Some(mine) = mine {
        mine.stood = Some((at, screen));
    }
    at
}

/// Where a window has to go that has opened at `at`, if it is not where it was. iced adds the corner of the
/// screen to what [`stand`] says and tells nobody. So the corner shows only now.
fn back(geometry: Geometry, at: Option<Point>) -> Option<Point> {
    let (size, wish) = (geometry.opening(), geometry.at?);
    let mut wishes = WISHES.lock().unwrap_or_else(PoisonError::into_inner);
    let mine = |one: &Wish| one.size == size && one.at == wish && one.stood.is_some();
    let mine = wishes.iter().position(mine)?;
    let (stood, screen) = wishes.remove(mine).stood?;
    let corner = at? - stood;
    if corner.x.abs() < NEAR && corner.y.abs() < NEAR {
        return None;
    }
    let there = wish - corner;
    (placed(Some(there), size, screen) == there).then_some(wish)
}

/// Where a window goes: to its old place if its title can be taken hold of there, else to the middle.
fn placed(wish: Option<Point>, window: Size, screen: Size) -> Point {
    let fits = window.width <= screen.width && window.height <= screen.height;
    let held = |at: &Point| {
        at.y >= 0.0
            && at.y + LOW <= screen.height
            && at.x + window.width >= HOLD
            && at.x + HOLD <= screen.width
    };
    let middle = |room: f32, own: f32| ((room - own) / 2.0).max(0.0);
    wish.filter(|at| fits && held(at)).unwrap_or_else(|| {
        Point::new(
            middle(screen.width, window.width),
            middle(screen.height, window.height + TITLE),
        )
    })
}

/// What a window tells its [`Keeper`].
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    window: window::Id,
    what: What,
}

#[derive(Debug, Clone, PartialEq)]
enum What {
    Opened(Size, Option<Point>),
    /// It has moved, or has another size.
    Stirred,
    /// [`REST`] is over since the stir of this number.
    Rested(u64),
    Seen(Seen),
}

/// A window as the system tells it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Seen {
    size: Size,
    at: Option<Point>,
    maximized: bool,
}

impl Event {
    /// The window it comes from, for a program with a [`Keeper`] for each of several.
    pub fn window(&self) -> window::Id {
        self.window
    }
}

/// What the windows of the program tell, for its `subscription`. All go to [`Keeper::update`].
pub fn events() -> Subscription<Event> {
    iced_runtime::futures::event::listen_with(heard)
}

fn heard(event: Input, _: event::Status, window: window::Id) -> Option<Event> {
    let what = match event {
        Input::Window(window::Event::Opened { size, position }) => What::Opened(size, position),
        Input::Window(window::Event::Moved(_) | window::Event::Resized(_)) => What::Stirred,
        _ => return None,
    };
    Some(Event { window, what })
}

/// What a program does after [`Keeper::update`].
#[derive(Debug)]
#[non_exhaustive]
#[must_use = "the keeper goes on only when the program runs the task"]
pub enum Action {
    /// Nothing.
    None,
    /// Run this, and give what comes of it to the same keeper.
    Run(Task<Event>),
    /// The window rests at another place, or in another size: save it.
    Save(Geometry),
}

/// Follows one window, and knows how to open it the next time.
///
/// It is the first window that it hears of, or the one of [`Keeper::window`]. Others change nothing.
#[derive(Debug, Clone)]
pub struct Keeper {
    geometry: Geometry,
    window: Option<window::Id>,
    stirs: u64,
    /// The rest is being waited for.
    waits: bool,
}

impl Keeper {
    /// Of a window that opens like this.
    pub fn new(geometry: Geometry) -> Self {
        Self {
            geometry,
            window: None,
            stirs: 0,
            waits: false,
        }
    }

    /// Only of this window. A program that opens several windows itself knows each by its id.
    #[must_use]
    pub fn window(mut self, window: window::Id) -> Self {
        self.window = Some(window);
        self
    }

    /// How the window was when it rested last.
    pub fn geometry(&self) -> Geometry {
        self.geometry
    }

    /// Takes in what a window tells.
    pub fn update(&mut self, event: Event) -> Action {
        let Event { window, what } = event;
        if *self.window.get_or_insert(window) != window {
            return Action::None;
        }
        match what {
            What::Opened(..) if self.geometry.maximized => Action::None,
            What::Opened(size, at) => {
                let task = fit(window, size);
                Action::Run(match back(self.geometry, at) {
                    Some(at) => task.chain(system::move_to(window, at)),
                    None => task,
                })
            }
            What::Stirred => {
                self.stirs += 1;
                if std::mem::replace(&mut self.waits, true) {
                    return Action::None;
                }
                Action::Run(rest(window, self.stirs))
            }
            What::Rested(stirs) if stirs != self.stirs => Action::Run(rest(window, self.stirs)),
            What::Rested(_) => {
                self.waits = false;
                Action::Run(look(window))
            }
            What::Seen(seen) => {
                let now = self.kept(seen);
                if std::mem::replace(&mut self.geometry, now) == now {
                    Action::None
                } else {
                    Action::Save(now)
                }
            }
        }
    }

    fn kept(&self, seen: Seen) -> Geometry {
        let before = self.geometry;
        let is_size = |length: f32| (1.0..=FAR).contains(&length);
        if seen.maximized {
            // What it goes back to stays.
            return Geometry {
                maximized: true,
                ..before
            };
        }
        if !is_size(seen.size.width) || !is_size(seen.size.height) {
            return before;
        }
        // Whole numbers, or what comes back from a text would be another one.
        let at = seen.at.filter(on_a_screen);
        let at = at.map(|at| Point::new(at.x.round(), at.y.round()));
        Geometry {
            size: Size::new(seen.size.width.round(), seen.size.height.round()),
            // Wayland says none. The one before may still be good for a session without it.
            at: at.or(before.at),
            maximized: false,
        }
    }
}

/// Says it when [`REST`] is over. The parts of iced that this library knows have no clock without a window, so
/// a thread sleeps, one for all stirs.
fn rest(window: window::Id, stirs: u64) -> Task<Event> {
    task::blocking(move |mut sender| {
        thread::sleep(REST);
        let what = What::Rested(stirs);
        // Nobody is there any more when the program ends.
        let _ = sender.try_send(Event { window, what });
    })
}

/// Makes a window that is larger than its screen as large as that.
fn fit(window: window::Id, size: Size) -> Task<Event> {
    system::monitor_size(window).then(move |screen| {
        let cut = screen
            .map(|screen| Size::new(size.width.min(screen.width), size.height.min(screen.height)));
        match cut.filter(|cut| *cut != size) {
            Some(cut) => system::resize(window, cut),
            None => Task::none(),
        }
    })
}

/// Asks the system how the window stands. One that is minimized or in full screen has no place of its own.
fn look(window: window::Id) -> Task<Event> {
    system::mode(window).then(move |mode| {
        if mode == window::Mode::Fullscreen {
            return Task::none();
        }
        system::is_minimized(window).then(move |minimized| {
            if minimized == Some(true) {
                return Task::none();
            }
            system::is_maximized(window).then(move |maximized| {
                system::position(window).then(move |at| {
                    system::size(window).map(move |size| Event {
                        window,
                        what: What::Seen(Seen {
                            size,
                            at,
                            maximized,
                        }),
                    })
                })
            })
        })
    })
}

#[cfg(test)]
mod tests;
