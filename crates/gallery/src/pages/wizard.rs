//! Steps, a wizard, a ring that fills and one that turns.

use iced::widget::{column, container, row, text};
use iced::{Center, Element, Fill, Theme};
use rcubes::focus::Marked;
use rcubes::input::{self, field};
use rcubes::layout::{Step, Steps, Wizard, steps, wizard};
use rcubes::notice::{Amount, ring, spinner};
use rcubes::text::{heading, muted};
use rcubes::theme::{Colors, RADIUS, Role, space};

use crate::app::{App, Texts};

const WIZARD: Texts = ["Wizard", "Assistent", "Assistant", "Asistente"];
const TITLE: Texts = [
    "New collection",
    "Neue Sammlung",
    "Nouvelle collection",
    "Nueva colección",
];
const OPEN: Texts = [
    "Open it as a dialog",
    "Als Dialog öffnen",
    "Ouvrir en dialogue",
    "Abrir como diálogo",
];
const LEFT: Texts = [
    "Steps at the left",
    "Schritte links",
    "Étapes à gauche",
    "Pasos a la izquierda",
];
const NAMES: [Texts; 4] = [
    ["Start", "Anfang", "Début", "Inicio"],
    ["Name", "Name", "Nom", "Nombre"],
    ["Options", "Optionen", "Options", "Opciones"],
    ["Check", "Prüfen", "Vérifier", "Revisar"],
];
const HEADINGS: [Texts; 4] = [
    [
        "This makes a new collection",
        "Hier entsteht eine neue Sammlung",
        "Une nouvelle collection va être créée",
        "Aquí se crea una nueva colección",
    ],
    [
        "What is it called?",
        "Wie soll sie heißen?",
        "Quel est son nom ?",
        "¿Cómo se llama?",
    ],
    [
        "What else shall happen?",
        "Was soll noch geschehen?",
        "Que faut-il faire d’autre ?",
        "¿Qué más hay que hacer?",
    ],
    [
        "Is all of this right?",
        "Ist alles richtig?",
        "Tout est-il correct ?",
        "¿Está todo bien?",
    ],
];
const WELCOME: Texts = [
    "Three questions, and it is done. You can go back at any time, and nothing you typed is lost.",
    "Drei Fragen, dann ist es geschafft. Zurück geht es jederzeit, und nichts Eingetipptes geht verloren.",
    "Trois questions et c’est fait. Vous pouvez revenir en arrière à tout moment sans rien perdre.",
    "Tres preguntas y listo. Puede volver atrás en cualquier momento y no se pierde nada de lo escrito.",
];
const NAME: Texts = [
    "Name of the collection",
    "Name der Sammlung",
    "Nom de la collection",
    "Nombre de la colección",
];
const COPY: Texts = [
    "Copy the pictures into it",
    "Bilder hineinkopieren",
    "Y copier les images",
    "Copiar las imágenes",
];
const SORT: Texts = [
    "Sort them by day",
    "Nach Tagen ordnen",
    "Les trier par jour",
    "Ordenarlas por día",
];
const MISSING: Texts = [
    "Enter a name first.",
    "Zuerst einen Namen eingeben.",
    "Saisissez d’abord un nom.",
    "Escriba primero un nombre.",
];
const BACK: Texts = ["&Back", "&Zurück", "&Retour", "&Atrás"];
const NEXT: Texts = ["Ne&xt", "&Weiter", "&Suivant", "&Siguiente"];
const FINISH: Texts = ["&Finish", "&Fertig", "&Terminer", "&Finalizar"];
const CANCEL: Texts = ["&Cancel", "&Abbrechen", "A&nnuler", "&Cancelar"];
const CLOSE: Texts = ["Close", "Schließen", "Fermer", "Cerrar"];
const DONE: Texts = ["done", "erledigt", "terminé", "hecho"];

const STEPS: Texts = ["Steps", "Schritte", "Étapes", "Pasos"];
const ORDER: Texts = ["Order", "Bestellung", "Commande", "Pedido"];
const ORDERED: [Texts; 4] = [
    ["Address", "Adresse", "Adresse", "Dirección"],
    ["Payment", "Zahlung", "Paiement", "Pago"],
    ["Delivery", "Lieferung", "Livraison", "Entrega"],
    ["Confirm", "Bestätigen", "Confirmer", "Confirmar"],
];
const FAULT: Texts = [
    "The card has expired",
    "Die Karte ist abgelaufen",
    "La carte a expiré",
    "La tarjeta ha caducado",
];

const RUNNING: Texts = [
    "While something runs",
    "Während etwas läuft",
    "Pendant une opération",
    "Mientras algo está en marcha",
];
const MOTION: Texts = ["Motion", "Bewegung", "Animation", "Movimiento"];
const LOADING: Texts = [
    "Loading the pictures",
    "Bilder werden geladen",
    "Chargement des images",
    "Cargando las imágenes",
];
const SAVING: Texts = ["Saving", "Wird gespeichert", "Enregistrement", "Guardando"];
const SAVED: Texts = ["Saved", "Gespeichert", "Enregistré", "Guardado"];

pub struct State {
    pub open: bool,
    step: usize,
    left: bool,
    motion: bool,
    name: String,
    copy: bool,
    sort: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            open: false,
            step: 1,
            left: false,
            // Else the window would never rest.
            motion: false,
            name: String::new(),
            copy: true,
            sort: false,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Open,
    /// Cancel and Finish.
    Leave,
    To(usize),
    Left(bool),
    Motion(bool),
    Name(String),
    Copy(bool),
    Sort(bool),
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Open => (self.open, self.step) = (true, 0),
            Message::Leave => (self.open, self.step) = (false, 0),
            Message::To(step) => self.step = step,
            Message::Left(left) => self.left = left,
            Message::Motion(motion) => self.motion = motion,
            Message::Name(name) => self.name = name,
            Message::Copy(copy) => self.copy = copy,
            Message::Sort(sort) => self.sort = sort,
        }
    }
}

/// "Step 2 of 4" in the chosen language.
fn place(app: &App, step: usize, count: usize) -> String {
    let step = step + 1;
    match app.language {
        1 => format!("Schritt {step} von {count}"),
        2 => format!("Étape {step} sur {count}"),
        3 => format!("Paso {step} de {count}"),
        _ => format!("Step {step} of {count}"),
    }
}

fn page(app: &App) -> Element<'_, Message> {
    let state = &app.pages.wizard;
    match state.step {
        0 => text(app.say(WELCOME)).into(),
        1 => {
            let name = field(app.say(NAME), &state.name).on_input(Message::Name);
            // Enter leads on, as Next does.
            let name = if state.name.trim().is_empty() {
                name
            } else {
                name.on_submit(Message::To(2))
            };
            name.width(360).into()
        }
        2 => column![
            input::checkbox(app.say(COPY), state.copy, Some(Message::Copy(!state.copy))),
            input::checkbox(app.say(SORT), state.sort, Some(Message::Sort(!state.sort))),
        ]
        .spacing(space::SMALL)
        .into(),
        _ => {
            let on = [(state.copy, COPY), (state.sort, SORT)];
            let on = on.into_iter().filter(|(on, _)| *on);
            let on = on.map(|(_, words)| text(app.say(words)).into());
            column![text(&state.name)]
                .extend(on)
                .spacing(space::SMALL)
                .into()
        }
    }
}

fn guide(app: &App) -> Wizard<'_, Message> {
    let state = &app.pages.wizard;
    let marked = |words| Marked::parse(app.say(words));
    let all = NAMES.into_iter().enumerate().map(|(at, name)| {
        let step = Step::new(app.say(name)).on_press(Message::To(at));
        if at < state.step {
            step.done(app.say(DONE))
        } else {
            step
        }
    });
    let place = place(app, state.step, NAMES.len());
    let all = steps(app.say(TITLE), all, state.step, place);
    let missing = state.step == 1 && state.name.trim().is_empty();
    let back = state.step.checked_sub(1).map(Message::To);
    let guide = wizard(all, page(app))
        .heading(app.say(HEADINGS[state.step]))
        .back(marked(BACK), back)
        .cancel(marked(CANCEL), Message::Leave)
        .missing(missing.then(|| app.say(MISSING).to_owned()))
        .height(Some(200.0));
    let guide = if state.step + 1 < NAMES.len() {
        guide.next(marked(NEXT), Some(Message::To(state.step + 1)))
    } else {
        guide.finish(marked(FINISH), Some(Message::Leave))
    };
    if state.left { guide.at_left() } else { guide }
}

/// All that a step can be.
fn ordered(app: &App) -> Steps<Message> {
    let [address, payment, delivery, confirm] = ORDERED.map(|name| Step::new(app.say(name)));
    let all = [
        address.done(app.say(DONE)),
        payment.fault(app.say(FAULT)),
        delivery,
        confirm,
    ];
    steps(app.say(ORDER), all, 2, place(app, 2, 4))
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.wizard;
    let body = iced::Settings::default().default_text_size;
    // While it lies above the page it is not on it, too.
    let shown = if state.open {
        text(app.say(TITLE)).style(muted).into()
    } else {
        Element::from(guide(app))
    };
    let framed = container(shown)
        .padding(space::LARGE)
        .max_width(640)
        .style(frame);
    let guided = column![
        heading(app.say(WIZARD), body),
        row![
            input::button(app.say(OPEN), Some(Message::Open)),
            input::switch(app.say(LEFT), state.left, Some(Message::Left(!state.left))),
        ]
        .spacing(space::LARGE)
        .align_y(Center)
        .wrap(),
        framed,
    ];
    let upright = Element::from(ordered(app).upright());
    let shown = column![
        heading(app.say(STEPS), body),
        ordered(app),
        container(upright).width(180),
    ];
    let still = !state.motion;
    let runs = column![
        heading(app.say(RUNNING), body),
        input::switch(app.say(MOTION), state.motion, Some(Message::Motion(still))),
        spinner(app.say(LOADING)).still(still),
        ring(app.say(SAVING), Amount::Part(0.4)).words("40\u{a0}%"),
        ring(app.say(SAVED), Amount::Done),
        ring(app.say(SAVING), Amount::Part(0.4)).size(48.0).alone(),
    ];
    column![
        guided.spacing(space::MEDIUM),
        shown.spacing(space::MEDIUM),
        runs.spacing(space::MEDIUM),
    ]
    .spacing(space::HUGE)
    .width(Fill)
    .into()
}

/// The wizard above the page.
pub fn over(app: &App) -> Option<Element<'_, Message>> {
    let dialog = app.pages.wizard.open.then(|| guide(app))?;
    let dialog = dialog.dialog(app.say(TITLE));
    Some(dialog.close(app.say(CLOSE), Message::Leave).into())
}

fn frame(theme: &Theme) -> container::Style {
    let edge = Colors::of(theme).get(Role::Border);
    container::Style::default().border(iced::border::rounded(RADIUS).color(edge).width(1))
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use rcubes::access;
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::checks::WINDOWS;
    use crate::pages::Page;

    fn rig(language: usize, step: usize, left: bool) -> Rig<App, Message> {
        load_font(rcubes::icon::FONT);
        let mut app = App {
            language,
            page: Page::Wizard,
            ..App::default()
        };
        let state = &mut app.pages.wizard;
        (state.open, state.step, state.left) = (true, step, left);
        Rig::new(app, App::view, App::update, WINDOWS[0])
    }

    fn alone(app: &App) -> Element<'_, Message> {
        let all = over(app).map(|open| open.map(crate::pages::Message::Wizard));
        let all = all.map(|open| open.map(Message::In));
        rcubes::focus::Window::new(rcubes::layout::over("", all)).into()
    }

    #[test]
    fn every_page_can_be_read() {
        for (language, tongue) in LANGUAGES.iter().enumerate() {
            for step in 0..NAMES.len() {
                for left in [false, true] {
                    let mut rig = rig(language, step, left);
                    let theme = rig.app.theme();
                    let mut found = rig.misfits_in(&theme, &WINDOWS);
                    // Without the side bar, or a narrow window has no room for anything.
                    let mut rig = Rig::new(rig.app, alone, App::update, WINDOWS[0]);
                    found.extend(rig.misfits_in(&theme, &[(600.0, 700.0), (800.0, 560.0)]));
                    assert!(found.is_empty(), "{step}, {tongue}\n{}", found.join("\n"));
                }
            }
        }
    }

    #[test]
    fn the_keyboard_alone_leads_through_it() {
        let mut rig = rig(1, 0, false);
        rig.named(Named::Enter);
        assert_eq!(rig.app.pages.wizard.step, 1);
        rig.named(Named::Enter);
        assert_eq!(rig.app.pages.wizard.step, 1, "the name is missing");
        rig.write("Sommer");
        rig.named(Named::Enter);
        assert_eq!(rig.app.pages.wizard.step, 2);
        rig.named(Named::Space);
        assert!(!rig.app.pages.wizard.copy, "the first control of the page");
        let focused = |rig: &mut Rig<App, Message>| {
            let all = rig.result(access::tree()).unwrap_or_default();
            let focused = all.into_iter().filter(|node| node.focused);
            focused.map(|node| node.info.label).collect::<Vec<_>>()
        };
        while focused(&mut rig) != ["Weiter"] {
            rig.named(Named::Tab);
        }
        rig.named(Named::Enter);
        assert_eq!(focused(&mut rig), [HEADINGS[3][1]]);
        rig.named(Named::Enter);
        assert!(!rig.app.pages.wizard.open);
    }

    #[test]
    fn it_moves_only_with_motion() {
        let mut rig = rig(0, 0, false);
        rig.app.pages.wizard.open = false;
        rig.resize((1280.0, 1600.0));
        assert_eq!(rig.restless(), None);
        rig.app.pages.wizard.motion = true;
        assert!(rig.restless().is_some());
    }
}
