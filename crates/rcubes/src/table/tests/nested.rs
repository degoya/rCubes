//! A table whose rows stand in each other.

use std::collections::BTreeSet;

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::{Event as Input, Point, touch};
use iced_runtime::Task;
use iced_widget::text;
use rcubes_test::{Element, Rig};

use super::super::{CellChoice, CellEvent, CellTyping, Cells, Column, Edit, Table, Width};
use crate::access::{self, Role};
use crate::focus::Window;
use crate::list::{Arrows, Chosen, Event, Keys, Rename};
use crate::theme::Density;
use crate::tree::{Level, open_rows};

/// Names and how deep they are.
const ALL: [(&str, usize); 6] = [
    ("house", 0),
    ("roof", 1),
    ("beam", 2),
    ("wall", 1),
    ("garden", 0),
    ("shed", 1),
];

struct App {
    open: BTreeSet<usize>,
    chosen: Chosen<usize>,
    /// The cells are chosen, and not the rows.
    cells: Option<CellChoice<usize, Of>>,
    edit: Option<(usize, Of, String)>,
    is_wrong: bool,
    renamed: Option<usize>,
    columns: Vec<Of>,
    density: Density,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Of {
    Name,
    Size,
}

#[derive(Debug, Clone)]
enum Said {
    Row(Event<usize>),
    Cell(CellEvent<usize, Of>),
    Typing(CellTyping<usize, Of>),
    Nothing,
}

fn has_more(row: usize) -> bool {
    ALL.get(row + 1).is_some_and(|next| next.1 > ALL[row].1)
}

impl App {
    fn shown(&self) -> Vec<usize> {
        open_rows(ALL.len(), |row| ALL[row].1, |row| self.open.contains(&row))
    }
}

fn update(app: &mut App, said: Said) -> Task<Said> {
    match said {
        Said::Row(event) => {
            let shown = app.shown();
            app.chosen
                .follow(&event, Arrows::Choose, &Keys::from(&shown[..]));
            if let Event::Turn { key, open } = event {
                let _ = if open {
                    app.open.insert(key)
                } else {
                    app.open.remove(&key)
                };
            }
        }
        Said::Cell(event) => {
            app.cells.as_mut().expect("cells").follow(&event);
            if let CellEvent::Edit { row, column, .. } = event {
                app.edit = Some((row, column, ALL[row].0.to_owned()));
            }
        }
        Said::Typing(CellTyping::Drop) => app.edit = None,
        Said::Typing(_) | Said::Nothing => {}
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Said> {
    let shown = app.shown();
    let row = |shown: &Vec<usize>| {
        let shown = shown.clone();
        move |row: usize| shown[row]
    };
    let columns = app.columns.iter().map(|of| match of {
        Of::Name => Column::new(Of::Name, "Name", Width::fixed(140.0)),
        Of::Size => Column::new(Of::Size, "Size", Width::fixed(80.0)),
    });
    let words = |row: usize, of: &Of| match of {
        Of::Name => ALL[row].0.to_owned(),
        Of::Size => format!("size {row}"),
    };
    let (at, named, level) = (row(&shown), row(&shown), row(&shown));
    let chosen = app.cells.as_ref().map_or(&app.chosen, CellChoice::rows);
    let table = Table::new(
        "Parts",
        Keys::new(shown.len(), row(&shown)),
        chosen,
        columns.collect(),
        move |row| ALL[named(row)].0.to_owned(),
        move |row, of| text(words(at(row), of)).into(),
    )
    .on_event(Said::Row)
    .density(app.density)
    .tree(move |row| {
        let row = level(row);
        Level {
            depth: ALL[row].1,
            open: has_more(row).then(|| app.open.contains(&row)),
        }
    });
    let naming = |row: usize| Rename::new(row, "New name", ALL[row].0, |_| Said::Nothing);
    let table = table.rename(Of::Name, app.renamed.map(naming));
    let Some(choice) = &app.cells else {
        return Window::new(table).into();
    };
    let at = row(&shown);
    let edit = app.edit.as_ref().map(|(row, of, typed)| {
        let error = app.is_wrong.then_some("Not this one");
        Edit::new(*row, *of, "New text", typed, Said::Typing).error(error)
    });
    let cells = Cells::new(choice, move |row, of| words(at(row), of), Said::Cell);
    Window::new(table.cells(cells.edit(edit))).into()
}

type Parts = Rig<App, Said>;

fn rig(cells: bool) -> Parts {
    let app = App {
        open: BTreeSet::new(),
        chosen: Chosen::one(0),
        cells: cells.then(|| CellChoice::one(0, Of::Name)),
        edit: None,
        is_wrong: false,
        renamed: None,
        columns: vec![Of::Name, Of::Size],
        density: Density::Normal,
    };
    let mut rig = Rig::new(app, view, update, (300.0, 240.0));
    rig.named(Named::Tab);
    rig
}

fn cell(rig: &Parts) -> (usize, Of) {
    let cells = rig.app.cells.as_ref().expect("cells");
    cells
        .cursor()
        .map(|(row, of)| (*row, *of))
        .expect("a cursor")
}

/// Left of the name, where the arrow of its row is.
fn arrow(rig: &mut Parts, name: &str) -> Point {
    let texts = rig.texts();
    let (_, at) = texts.iter().find(|(text, _)| text == name).expect("a row");
    Point::new(at.x - 12.0, at.center_y())
}

#[test]
fn whole_rows_open_and_close_as_in_a_tree() {
    let mut rig = rig(false);
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.shown(), [0, 1, 3, 4]);
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.chosen.cursor(), Some(&1));
    rig.named(Named::ArrowLeft);
    rig.named(Named::ArrowLeft);
    assert_eq!(
        (rig.app.shown(), rig.app.chosen.cursor()),
        (vec![0, 4], Some(&0))
    );
}

#[test]
fn only_the_first_column_opens_and_closes() {
    let mut rig = rig(true);
    rig.named(Named::ArrowRight);
    assert_eq!(
        (rig.app.shown(), cell(&rig)),
        (vec![0, 1, 3, 4], (0, Of::Name))
    );
    rig.named(Named::ArrowRight);
    assert_eq!(cell(&rig), (0, Of::Size));
    rig.named(Named::ArrowRight);
    rig.named(Named::ArrowDown);
    assert_eq!((rig.app.shown().len(), cell(&rig)), (4, (1, Of::Size)));
    rig.named(Named::ArrowLeft);
    rig.named(Named::ArrowLeft);
    assert_eq!(
        cell(&rig),
        (0, Of::Name),
        "out of the row that is in another"
    );
    rig.press(Key::Named(Named::ArrowRight), Modifiers::SHIFT);
    assert_eq!((rig.app.shown().len(), cell(&rig)), (4, (0, Of::Size)));
    rig.named(Named::ArrowLeft);
    rig.named(Named::ArrowLeft);
    assert_eq!(rig.app.shown(), [0, 4]);
    rig.named(Named::ArrowLeft);
    assert_eq!(cell(&rig), (0, Of::Name));
}

#[test]
fn the_arrow_is_pressed_with_the_mouse_and_with_a_finger() {
    let ways = [false, true].map(|cells| Density::ALL.map(|density| (cells, density)));
    for (cells, density) in ways.into_iter().flatten() {
        let mut rig = rig(cells);
        rig.app.density = density;
        rig.frame();
        let at = arrow(&mut rig, "garden");
        rig.click(at);
        assert_eq!(rig.app.shown(), [0, 4, 5]);
        let id = touch::Finger(1);
        for event in [
            touch::Event::FingerPressed { id, position: at },
            touch::Event::FingerLifted { id, position: at },
        ] {
            rig.send(Input::Touch(event));
        }
        assert_eq!(rig.app.shown(), [0, 4]);
        let cursor = rig
            .app
            .cells
            .as_ref()
            .map_or(&rig.app.chosen, CellChoice::rows)
            .cursor();
        assert_eq!(cursor, Some(&0), "it chooses nothing");
    }
}

/// The room of the arrow of a deep row does not reach into the next column.
#[test]
fn the_arrows_are_in_the_first_column_whichever_that_is() {
    let mut rig = rig(true);
    rig.app.open.extend([0, 1]);
    rig.app.columns.reverse();
    rig.frame();
    let at = arrow(&mut rig, "size 0");
    rig.click(at);
    assert_eq!(rig.app.shown(), [0, 4]);
    let name = arrow(&mut rig, "garden");
    rig.click(Point::new(name.x + 14.0, name.y));
    assert_eq!((rig.app.shown(), cell(&rig)), (vec![0, 4], (4, Of::Name)));
}

#[test]
fn the_cursor_does_not_vanish_with_what_is_closed() {
    let mut rig = rig(true);
    rig.app.open.extend([0, 1]);
    rig.app.cells = Some(CellChoice::one(2, Of::Size));
    rig.frame();
    let at = arrow(&mut rig, "house");
    rig.app.edit = Some((2, Of::Size, "x".to_owned()));
    rig.app.is_wrong = true;
    rig.frame();
    rig.click(at);
    assert_eq!(
        (rig.app.shown().len(), cell(&rig)),
        (5, (2, Of::Size)),
        "the text is wrong"
    );
    rig.app.edit = None;
    rig.frame();
    rig.click(at);
    assert_eq!((rig.app.shown(), cell(&rig)), (vec![0, 4], (0, Of::Size)));
}

/// The field covers the name and not the arrow, for a name and for a cell.
#[test]
fn a_field_begins_behind_the_arrow() {
    let mut rig = rig(true);
    rig.app.open.extend([0, 1]);
    rig.frame();
    for of in [Of::Name, Of::Size] {
        let words = |of| if of == Of::Name { "beam" } else { "size 2" };
        let name = |rig: &mut Parts| {
            let texts = rig.texts();
            let mut found = texts.into_iter().filter(|(text, _)| text == words(of));
            found.next_back().expect("the text").1.x
        };
        let before = name(&mut rig);
        rig.app.edit = Some((2, of, words(of).to_owned()));
        rig.frame();
        let field = name(&mut rig);
        assert!(
            (before..before + 12.0).contains(&field),
            "{of:?}: {before} {field}"
        );
        rig.app.edit = None;
        rig.frame();
    }
    let before = arrow(&mut rig, "beam").x;
    rig.app.cells = None;
    rig.app.renamed = Some(2);
    rig.frame();
    let texts = rig.texts();
    let field = texts
        .iter()
        .rfind(|(text, _)| text == "beam")
        .expect("the field")
        .1;
    assert!(
        (before + 12.0..before + 26.0).contains(&field.x),
        "{before} {field:?}"
    );
}

#[test]
fn a_reader_hears_how_deep_a_row_is_and_whether_it_is_open() {
    let mut rig = rig(true);
    rig.app.open.insert(0);
    rig.app.cells = Some(CellChoice::one(1, Of::Name));
    rig.frame();
    let nodes = rig.result(access::tree()).expect("the nodes");
    let mut rows = nodes.iter().filter(|node| node.info.role == Role::Row);
    let row = rows.nth(1).expect("a row");
    assert_eq!(
        (row.info.state.level, row.info.state.expanded),
        (Some(2), Some(false))
    );
    let cells = nodes.iter().filter(|node| node.info.role == Role::GridCell);
    let told: Vec<_> = cells
        .map(|cell| (cell.info.state.level, cell.info.state.expanded))
        .collect();
    assert_eq!(told, [(Some(2), Some(false)), (None, None)]);
}

/// However deep a row is, its arrow does not reach into the next column, and a field in it has room.
#[test]
fn a_deep_row_stays_in_its_column() {
    let shape = crate::look::Tree {
        column: Some((10.0, 80.0)),
        ..crate::look::Tree::default()
    };
    assert!(shape.sign_in(20).end <= 90.0);
    assert!(shape.name(20, 80.0) <= 40.0);
}
