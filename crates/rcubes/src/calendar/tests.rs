//! Tests of the calendar, with a program that does what it is asked for.

mod arrange;
mod drags;
mod geometry;
mod keys;
mod led;
mod lines;
mod plan;

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::{Point, Rectangle};
use iced_runtime::Task;
use iced_widget::{button, column, text};
use rcubes_test::{Element, Rig};

use super::{Chosen, Entry, Event, Held, Moment, Slot, View, Words};
use crate::access::{self, Node, Role};
use crate::date::{Day, Weekday};
use crate::focus::{Stop, Window};
use crate::time::Time;

/// A day of March 2027. The 24th is a Wednesday, and today.
fn day(of: u32) -> Day {
    Day::new(2027, 3, of).expect("a day")
}

fn moment(day: Day, hour: u32, minute: u32) -> Moment {
    let time = Time::new(hour, minute).expect("a time");
    Moment { day, time }
}

fn at(of: u32, hour: u32, minute: u32) -> Moment {
    moment(day(of), hour, minute)
}

fn entry(key: u32, title: &str, from: Moment, to: Moment) -> Entry<u32> {
    Entry::new(key, title, from, to)
}

/// Texts that say what they were made of.
struct Plain;

impl Words for Plain {
    fn day(&self, day: Day) -> String {
        format!("{}-{}-{}", day.year(), day.month(), day.day())
    }

    fn date(&self, day: Day) -> String {
        format!("{}/{}", day.day(), day.month())
    }

    fn first_of_month(&self, day: Day) -> String {
        format!("first of {}", day.month())
    }

    fn weekday(&self, weekday: Weekday) -> String {
        format!("{weekday:?}")[..3].to_owned()
    }

    fn time(&self, time: Time) -> String {
        format!("{}:{:02}", time.hour(), time.minute())
    }

    fn all_day(&self) -> String {
        "all day".to_owned()
    }

    fn more(&self, count: usize) -> String {
        format!("{count} more")
    }

    fn untitled(&self) -> String {
        "untitled".to_owned()
    }

    fn today(&self) -> String {
        "today".to_owned()
    }

    fn nothing(&self) -> String {
        "nothing".to_owned()
    }

    fn held(&self, held: Held) -> String {
        match held {
            Held::Busy => String::new(),
            held => format!("{held:?}").to_lowercase(),
        }
    }

    fn asked(&self) -> String {
        "not answered".to_owned()
    }

    fn cancelled(&self) -> String {
        "cancelled".to_owned()
    }
}

struct App {
    view: View,
    day: Day,
    chosen: Chosen<u32>,
    entries: Vec<Entry<u32>>,
    said: Vec<Event<u32>>,
}

impl App {
    /// Wednesday: one from 10 to 12, one from 13 to 14, and a locked one. Friday is a whole day.
    fn new(view: View) -> Self {
        let mut locked = entry(3, "Fixed", at(25, 9, 0), at(25, 10, 0));
        locked.locked = true;
        Self {
            view,
            day: day(24),
            chosen: Chosen::Nothing,
            entries: vec![
                entry(1, "Plan", at(24, 10, 0), at(24, 12, 0)),
                entry(2, "Call", at(24, 13, 0), at(24, 14, 0)),
                locked,
                Entry::days(4, "Fair", day(26), day(26)),
            ],
            said: Vec::new(),
        }
    }
}

type Test = Rig<App, Option<Event<u32>>>;

fn view(app: &App) -> Element<'_, Option<Event<u32>>> {
    let days = super::calendar(
        "Days",
        app.view,
        app.day,
        at(24, 11, 20),
        &app.entries,
        Plain,
    )
    .chosen(app.chosen.clone())
    .on_event(Some);
    let after = Stop::button(button(text("After")).on_press(None), "After", Some(None));
    Window::new(column![days, after]).into()
}

fn update(app: &mut App, event: Option<Event<u32>>) -> Task<Option<Event<u32>>> {
    let Some(event) = event else {
        return Task::none();
    };
    match &event {
        Event::Choose(chosen) => app.chosen = chosen.clone(),
        Event::Show { view, day } => (app.view, app.day) = (*view, *day),
        Event::Move {
            key,
            from,
            to,
            copy: false,
            ..
        } => {
            for entry in app.entries.iter_mut().filter(|entry| entry.key == *key) {
                (entry.from, entry.to) = (*from, *to);
            }
        }
        Event::Rename { key, title } => {
            for entry in app.entries.iter_mut().filter(|entry| entry.key == *key) {
                entry.title.clone_from(title);
            }
        }
        _ => {}
    }
    app.said.push(event);
    Task::none()
}

fn rig(app: App) -> Test {
    let mut rig = Rig::new(app, view, update, (786.0, 640.0));
    rig.now = crate::clock::now();
    rig
}

/// What the program heard since the last time.
fn said(rig: &mut Test) -> Vec<Event<u32>> {
    std::mem::take(&mut rig.app.said)
}

fn nodes(rig: &mut Test) -> Vec<Node> {
    rig.result(access::tree()).expect("the controls")
}

/// Where an event is that is read like this.
fn place(rig: &mut Test, words: &str) -> Rectangle {
    let nodes = nodes(rig);
    let mut found = nodes.iter().filter(|node| node.info.role == Role::ListItem);
    let found = found.find(|node| node.info.label.contains(words));
    found.unwrap_or_else(|| panic!("no {words}")).bounds
}

fn focused(rig: &mut Test) -> String {
    let nodes = nodes(rig);
    let found = nodes.iter().find(|node| node.focused);
    found.map_or_else(String::new, |node| node.info.label.clone())
}

/// The place of an hour in the column of a weekday, from Monday on.
fn hour(rig: &mut Test, column: usize, hour: f32) -> Point {
    // The plan begins at 10 and is always there.
    let plan = place(rig, "Plan");
    let high = plan.height / 2.0;
    let left = plan.x + (column as f32 - 2.0) * 98.0;
    Point::new(left + 40.0, plan.y + (hour - 10.0) * high)
}
