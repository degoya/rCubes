//! Commands that are said once, and undo for the whole page.

use iced::widget::{Column, column, row, text};
use iced::{Center, Element};
use rcubes::command::{Command, Shortcuts};
use rcubes::float::Menu;
use rcubes::icon::Icon;
use rcubes::input::{self, field};
use rcubes::notice::Kind;
use rcubes::shortcut::Chord;
use rcubes::status;
use rcubes::text::note;
use rcubes::theme::space;
use rcubes::toolbar::{Tool, toolbar};
use rcubes::undo::History;

use crate::app::{App, Texts};

const HELP: Texts = [
    "Each command is said once: the tools, the menu and the keys take it from there. The keys rest while somebody writes in the field, which takes back its own letters. A program puts the keys round its whole window, never round a part.",
    "Jeder Befehl steht einmal da: Leiste, Menü und Tasten nehmen ihn von dort. Die Tasten ruhen, während jemand im Feld schreibt; das nimmt seine Buchstaben selbst zurück. Ein Programm legt die Tasten um das ganze Fenster, nie um einen Teil.",
    "Chaque commande n’est décrite qu’une fois : la barre, le menu et les touches la reprennent. Les touches se taisent pendant la saisie dans le champ, qui annule lui-même ses lettres. Un programme place les touches autour de toute la fenêtre, jamais d’une partie.",
    "Cada comando se describe una vez: la barra, el menú y las teclas lo toman de ahí. Las teclas descansan mientras se escribe en el campo, que deshace sus propias letras. Un programa pone las teclas alrededor de toda la ventana, nunca de una parte.",
];
const TOOLS: Texts = ["Tools", "Werkzeuge", "Outils", "Herramientas"];
const MORE: Texts = ["More", "Mehr", "Plus", "Más"];
const EDIT: Texts = ["&Edit", "&Bearbeiten", "&Édition", "&Edición"];
const NEW: Texts = ["&New row", "&Neue Zeile", "&Nouvelle ligne", "&Nueva fila"];
const DELETE: Texts = ["&Delete", "&Löschen", "&Supprimer", "&Eliminar"];
const LARGE: Texts = [
    "&Large letters",
    "&Große Schrift",
    "&Grandes lettres",
    "&Letras grandes",
];
const UNDO: Texts = ["&Undo", "&Rückgängig", "&Annuler", "&Deshacer"];
const REDO: Texts = ["&Redo", "&Wiederholen", "&Rétablir", "&Rehacer"];
const SAVE: Texts = ["&Save", "&Speichern", "&Enregistrer", "&Guardar"];
const ONE_LEFT: Texts = [
    "The last row stays",
    "Die letzte Zeile bleibt",
    "La dernière ligne reste",
    "La última fila se queda",
];
const NOTHING_NEW: Texts = [
    "Nothing has changed",
    "Nichts hat sich geändert",
    "Rien n’a changé",
    "No ha cambiado nada",
];
const FIRST: Texts = ["First row", "Erste Zeile", "Première ligne", "Primera fila"];
const ROW: Texts = ["Row", "Zeile", "Ligne", "Fila"];
const SAVED: Texts = ["Saved", "Gespeichert", "Enregistré", "Guardado"];
const CHANGED: Texts = [
    "Not saved",
    "Nicht gespeichert",
    "Non enregistré",
    "Sin guardar",
];
/// What the steps are called behind "Undo".
const ADDED: Texts = ["new row", "neue Zeile", "nouvelle ligne", "nueva fila"];
const DELETED: Texts = ["delete", "Löschen", "supprimer", "eliminar"];
const RENAMED: Texts = ["typing", "Eingabe", "saisie", "escritura"];
const KEYS: [(&str, Texts); 2] = [
    ("Ctrl", ["Ctrl", "Strg", "Ctrl", "Ctrl"]),
    ("Delete", ["Delete", "Entf", "Suppr", "Supr"]),
];

/// What was changed. The name of a step comes from here, so it is right in each language.
#[derive(Debug, Clone)]
enum Step {
    Added(String),
    Deleted(String),
    /// The other name of the first row.
    Renamed(String),
}

impl Step {
    fn name(&self) -> Texts {
        match self {
            Self::Added(_) => ADDED,
            Self::Deleted(_) => DELETED,
            Self::Renamed(_) => RENAMED,
        }
    }
}

pub struct State {
    rows: Vec<String>,
    history: History<Step>,
    count: usize,
    large: bool,
    menu: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            rows: ["Lisboa", "Porto", "Faro"].map(str::to_owned).into(),
            history: History::new().bytes(1024 * 1024, |step| {
                let (Step::Added(row) | Step::Deleted(row) | Step::Renamed(row)) = step;
                size_of::<Step>() + row.len()
            }),
            count: 3,
            large: false,
            menu: false,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    New(String),
    Delete,
    Typed(String),
    Large,
    Undo,
    Redo,
    Save,
    Menu(bool),
}

impl State {
    pub fn update(&mut self, message: Message) {
        self.menu = false;
        match message {
            Message::New(row) => {
                self.count += 1;
                self.rows.push(row.clone());
                self.add(Step::Added(row));
            }
            // Two can come at once, before the view has disabled the command. One row stays.
            Message::Delete if self.rows.len() > 1 => {
                if let Some(row) = self.rows.pop() {
                    self.add(Step::Deleted(row));
                }
            }
            Message::Delete => {}
            Message::Typed(name) => {
                let step = Step::Renamed(std::mem::replace(&mut self.rows[0], name));
                let merge = |last: &mut Step, step| match last {
                    Step::Renamed(_) => Ok(()),
                    _ => Err(step),
                };
                self.history.join(RENAMED[0], step, merge);
            }
            Message::Large => self.large = !self.large,
            Message::Undo => match self.history.undo() {
                Some(Step::Added(_)) => drop(self.rows.pop()),
                Some(Step::Deleted(row)) => self.rows.push(row.clone()),
                Some(Step::Renamed(name)) => std::mem::swap(&mut self.rows[0], name),
                None => {}
            },
            Message::Redo => match self.history.redo() {
                Some(Step::Added(row)) => self.rows.push(row.clone()),
                Some(Step::Deleted(_)) => drop(self.rows.pop()),
                Some(Step::Renamed(name)) => std::mem::swap(&mut self.rows[0], name),
                None => {}
            },
            Message::Save => self.history.mark_saved(),
            Message::Menu(open) => self.menu = open,
        }
    }

    fn add(&mut self, step: Step) {
        self.history.add(step.name()[0], step);
    }
}

/// "Undo: delete", in the language that is chosen now.
fn next(app: &App, plain: Texts, step: Option<&Step>) -> String {
    let plain = app.say(plain).replace('&', "");
    match step {
        Some(step) => format!("{plain}: {}", app.say(step.name())),
        None => plain,
    }
}

fn commands(app: &App) -> [Command<Message>; 6] {
    let state = &app.pages.commands;
    let history = &state.history;
    let keys = |keys: &str| keys.parse().ok();
    let language = app.language;
    let name = move |key: &str| {
        let known = KEYS.iter().find(|(name, _)| *name == key);
        known.map(|(_, texts)| texts[language].to_owned())
    };
    let shown = move |chord: &Chord| chord.shown(name);
    let row = format!("{} {}", app.say(ROW), state.count + 1);
    let delete = (state.rows.len() > 1).then_some(Message::Delete);
    [
        Command::new(app.say(NEW), Some(Message::New(row)))
            .icon(Icon::Add)
            .shortcut(keys("Ctrl+N"), shown),
        Command::new(app.say(DELETE), delete)
            .icon(Icon::Delete)
            .shortcut(keys("Delete"), shown)
            .reason(app.say(ONE_LEFT)),
        Command::new(app.say(LARGE), Some(Message::Large))
            .shortcut(keys("Ctrl+L"), shown)
            .on(state.large),
        Command::new(app.say(UNDO), history.can_undo().then_some(Message::Undo))
            .says(next(app, UNDO, history.next_undo()))
            .icon(Icon::Undo)
            .shortcut(keys("Ctrl+Z"), shown)
            .repeats(),
        Command::new(app.say(REDO), history.can_redo().then_some(Message::Redo))
            .says(next(app, REDO, history.next_redo()))
            .icon(Icon::Redo)
            .shortcut(keys("Ctrl+Y"), shown)
            .also(keys("Ctrl+Shift+Z"))
            .repeats(),
        Command::new(app.say(SAVE), history.is_changed().then_some(Message::Save))
            .icon(Icon::Save)
            .shortcut(keys("Ctrl+S"), shown)
            .reason(app.say(NOTHING_NEW)),
    ]
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.commands;
    let all = commands(app);
    let [new, delete, large, undo, redo, save] = &all;
    let tools = [
        new.tool(),
        delete.tool(),
        Tool::line(),
        large.tool(),
        Tool::line(),
        undo.tool(),
        redo.tool(),
    ];
    let entries = all.iter().map(|command| command.entry().into());
    let entries = state.menu.then(|| entries.collect());
    let name = rcubes::focus::Marked::parse(app.say(EDIT));
    let label = name.text.clone();
    let menu = input::button(name, Some(Message::Menu(true)));
    let menu = Menu::new(
        menu.stop().expanded(state.menu),
        label,
        entries,
        Message::Menu(false),
    );
    let size = if state.large { 20 } else { 14 };
    let rows = state.rows.iter().map(|row| text(row).size(size).into());
    let sign = if state.history.is_changed() {
        status::state(Kind::Warning, app.say(CHANGED))
    } else {
        status::state(Kind::Success, app.say(SAVED))
    };
    let page = column![
        note(app.say(HELP), 16),
        toolbar(app.say(TOOLS), app.say(MORE), tools),
        row![menu, save.button(), sign]
            .spacing(space::MEDIUM)
            .align_y(Center)
            .wrap(),
        field(app.say(FIRST), &state.rows[0])
            .id("commands-first")
            .on_input(Message::Typed)
            .width(260),
        Column::with_children(rows).spacing(space::TINY),
    ];
    // A program puts it round its whole window, never round a part. Here the page stands for a window.
    Shortcuts::new(page.spacing(space::LARGE), &all).into()
}
