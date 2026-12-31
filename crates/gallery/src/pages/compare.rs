//! Two versions of a text, and what is different.

use iced::widget::{column, container, row, text};
use iced::{Element, Fill};
use rcubes::compare::{Compared, Form, Ignore, Words, compare};
use rcubes::input;
use rcubes::list::{Arrows, Chosen, Event, Keys};
use rcubes::text::muted;
use rcubes::theme::space;

use crate::app::{App, Texts};

const BEFORE: &str = "\
fn water(bed: &Bed) -> Litres {
    let area = bed.width * bed.length;
    let dry = bed.moisture < 0.3;
    if dry {
        Litres(area * 12.0)
    } else {
        Litres(0.0)
    }
}

// The hose is in the shed.
fn open(gate: &mut Gate) {
    gate.open = true;
}
";
const AFTER: &str = "\
fn water(bed: &Bed, rain: Litres) -> Litres {
    let area = bed.width * bed.length;
    let dry = bed.moisture < 0.25;
    if dry {
        Litres(area * 12.0) - rain
    } else {
        Litres(0.0)
    }
}

fn open(gate: &mut Gate) {
    gate.open = true;
    gate.opened += 1;
    log(\"The gate is open\");
}
";
const VERSIONS: Texts = ["Versions", "Fassungen", "Versions", "Versiones"];
const CHANGED: Texts = ["Changed", "Geändert", "Modifiée", "Cambiada"];
const REMOVED: Texts = ["Removed", "Entfernt", "Supprimée", "Eliminada"];
const ADDED: Texts = ["Added", "Hinzugefügt", "Ajoutée", "Añadida"];
const NEXT: Texts = ["Next", "Weiter", "Suivante", "Siguiente"];
const PREVIOUS: Texts = ["Previous", "Zurück", "Précédente", "Anterior"];
const BESIDE: Texts = [
    "Beside each other",
    "Nebeneinander",
    "Côte à côte",
    "Lado a lado",
];
const SPACES: Texts = [
    "Ignore spaces",
    "Leerzeichen ignorieren",
    "Ignorer les espaces",
    "Ignorar espacios",
];
const COUNT: Texts = [
    "Difference {} of {}",
    "Unterschied {} von {}",
    "Différence {} sur {}",
    "Diferencia {} de {}",
];

pub struct State {
    compared: Compared,
    chosen: Chosen<usize>,
    ignore: Ignore,
}

impl Default for State {
    fn default() -> Self {
        let ignore = Ignore::default();
        let compared = Compared::new(BEFORE, AFTER, ignore);
        Self {
            chosen: compared
                .next(None)
                .map_or_else(Chosen::default, Chosen::one),
            compared,
            ignore,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Row(Event<usize>),
    To(usize),
    Beside(bool),
    Spaces(bool),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Row(event) => {
                let keys = Keys::new(self.compared.rows().len(), |row| row);
                self.chosen.follow(&event, Arrows::Choose, &keys);
            }
            Message::To(row) => self.chosen = Chosen::one(row),
            Message::Beside(beside) => {
                let form = if beside { Form::Beside } else { Form::Below };
                self.show(self.compared.clone().form(form));
            }
            Message::Spaces(spaces) => {
                self.ignore.spaces = spaces;
                let compared = Compared::new(BEFORE, AFTER, self.ignore);
                self.show(compared.form(self.compared.has_form()));
            }
        }
    }

    /// The rows have other numbers now, so it begins with the first difference again.
    fn show(&mut self, compared: Compared) {
        self.chosen = compared
            .next(None)
            .map_or_else(Chosen::default, Chosen::one);
        self.compared = compared;
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.compare;
    let compared = &state.compared;
    let words = Words {
        changed: app.say(CHANGED).into(),
        removed: app.say(REMOVED).into(),
        added: app.say(ADDED).into(),
    };
    let at = state.chosen.cursor().copied();
    let beside = compared.has_form() == Form::Beside;
    let spaces = state.ignore.spaces;
    let number = at.and_then(|row| compared.difference_at(row));
    let number = number.map_or_else(|| "\u{2013}".into(), |number| (number + 1).to_string());
    let count = app.say(COUNT).replacen("{}", &number, 1);
    let count = count.replacen("{}", &compared.differences().to_string(), 1);
    let previous = at.and_then(|row| compared.previous(row));
    let bar = row![
        input::button(app.say(PREVIOUS), previous.map(Message::To)),
        input::button(app.say(NEXT), compared.next(at).map(Message::To)),
        input::checkbox(app.say(BESIDE), beside, Some(Message::Beside(!beside))),
        input::checkbox(app.say(SPACES), spaces, Some(Message::Spaces(!spaces))),
    ]
    .spacing(space::MEDIUM)
    .align_y(iced::Center)
    .wrap();
    let versions =
        compare(app.say(VERSIONS), compared, &state.chosen, words).on_event(Message::Row);
    column![
        bar,
        text(count).style(muted),
        container(versions).height(380).width(Fill)
    ]
    .spacing(space::MEDIUM)
    .into()
}
