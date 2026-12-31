//! Small panels that float over a page.

use iced::widget::{column, container, row, scrollable, text};
use iced::{Element, Fill, Point};
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::panels::{Panel, PanelEvent, Panels, Place, Places, Words};
use rcubes::text::note;
use rcubes::theme::space;

use crate::app::{App, Texts};

const PENS: Texts = ["Pens", "Stifte", "Stylos", "Lápices"];
const FACTS: Texts = ["Facts", "Angaben", "Informations", "Datos"];
const THIN: Texts = ["Thin", "Dünn", "Fin", "Fino"];
const THICK: Texts = ["Thick", "Dick", "Épais", "Grueso"];
const FOLD: Texts = ["Fold", "Einklappen", "Replier", "Plegar"];
const UNFOLD: Texts = ["Unfold", "Ausklappen", "Déplier", "Desplegar"];
const CLOSE: Texts = ["Close", "Schließen", "Fermer", "Cerrar"];
const SNAP: Texts = [
    "Panels go to an edge that is near",
    "Fensterchen rasten am Rand ein",
    "Les panneaux s’alignent sur un bord proche",
    "Los paneles se ajustan a un borde cercano",
];
const AGAIN: Texts = [
    "Open both panels",
    "Beide Fensterchen öffnen",
    "Ouvrir les deux panneaux",
    "Abrir los dos paneles",
];
const GRIP: Texts = [
    "The arrows move it, with Shift they change its size",
    "Die Pfeile bewegen es, mit Umschalt ändern sie die Größe",
    "Les flèches le déplacent, avec Maj elles changent sa taille",
    "Las flechas lo mueven, con Mayús cambian su tamaño",
];
const GARDEN: Texts = [
    "A garden with twelve beds, seen from above. North is at the top.",
    "Ein Garten mit zwölf Beeten, von oben gesehen. Norden ist oben.",
    "Un jardin avec douze parterres, vu d’en haut. Le nord est en haut.",
    "Un jardín con doce arriates, visto desde arriba. El norte está arriba.",
];
const HELP: Texts = [
    "Drag a panel at its head, or give the head the keyboard and use the arrows. A double click or Enter folds it, and Escape leads back to the page.",
    "Ein Fensterchen am Kopf ziehen, oder den Kopf mit Tab erreichen und die Pfeile nehmen. Ein Doppelklick oder Enter klappt es ein, und Escape führt zurück zur Seite.",
    "Faites glisser un panneau par son en-tête, ou atteignez-le avec Tab et utilisez les flèches. Un double clic ou Entrée le replie, et Échap ramène à la page.",
    "Arrastre un panel por su cabecera, o llegue a ella con Tab y use las flechas. Un doble clic o Intro lo pliega, y Escape vuelve a la página.",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Pens,
    Facts,
}

pub struct State {
    places: Places<Tool>,
    snap: bool,
    thick: bool,
}

/// Where both begin.
fn begin() -> [Place<Tool>; 2] {
    [
        Place::new(Tool::Pens, Point::new(16.0, 24.0)),
        Place::new(Tool::Facts, Point::new(230.0, 60.0)).size(260.0, 170.0),
    ]
}

impl Default for State {
    fn default() -> Self {
        Self {
            places: Places::of(begin()),
            snap: true,
            thick: false,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Panel(PanelEvent<Tool>),
    Snap,
    Thick(bool),
    Again,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Panel(event) => {
                self.places.follow(&event);
            }
            Message::Snap => self.snap = !self.snap,
            Message::Thick(thick) => self.thick = thick,
            Message::Again => {
                for place in begin() {
                    self.places.open(place);
                }
            }
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.panels;
    let switches = row![
        input::switch(app.say(SNAP), state.snap, Some(Message::Snap)),
        input::button(app.say(AGAIN), Some(Message::Again)),
    ];
    let words = Words {
        grip: app.say(GRIP).into(),
        fold: app.say(FOLD).into(),
        unfold: app.say(UNFOLD).into(),
        close: app.say(CLOSE).into(),
    };
    let panel = |tool: &Tool| match tool {
        Tool::Pens => {
            let pen = |name, thick| {
                input::button(app.say(name), Some(Message::Thick(thick)))
                    .on(state.thick == thick)
                    .width(Fill)
            };
            let pens = column![pen(THIN, false), pen(THICK, true)].spacing(space::SMALL);
            Panel::new(app.say(PENS), pens.width(120)).icon(Icon::Edit)
        }
        Tool::Facts => {
            let facts = scrollable(text(app.say(GARDEN))).width(Fill);
            Panel::new(app.say(FACTS), facts).sizable(150.0, 100.0)
        }
    };
    let page = container("").width(Fill).height(Fill);
    let page = page.style(container::bordered_box);
    let snap = if state.snap { 12.0 } else { 0.0 };
    let panels = Panels::new(page, &state.places, words, panel, Message::Panel).snap(snap);
    column![
        switches.spacing(space::LARGE).align_y(iced::Center).wrap(),
        container(panels).height(300),
        note(app.say(HELP), iced::Settings::default().default_text_size),
    ]
    .spacing(space::MEDIUM)
    .width(Fill)
    .into()
}
