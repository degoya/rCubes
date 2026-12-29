//! People arrange a ribbon themselves: tabs, groups and the quick access bar.

use iced::widget::column;
use iced::{Element, Task};
use rcubes::icon::Icon;
use rcubes::ribbon::arrange::{Arrangement, GroupPlan, Part, QuickPlan, TabPlan};
use rcubes::ribbon::arranger::{self, Arranger, Offer};
use rcubes::ribbon::{self, Command, Group, Quick, Ribbon, Tab};
use rcubes::theme::space;

use crate::app::{App, Texts};

const LABEL: Texts = ["Commands", "Befehle", "Commandes", "Órdenes"];

const TABS: [(&str, Texts); 3] = [
    ("start", ["Start", "Start", "Accueil", "Inicio"]),
    ("view", ["View", "Ansicht", "Affichage", "Vista"]),
    ("help", ["Help", "Hilfe", "Aide", "Ayuda"]),
];

/// Each group with its tab and its commands.
type Built = (&'static str, &'static str, Texts, &'static [&'static str]);
const GROUPS: [Built; 6] = [
    (
        "start",
        "new",
        ["New", "Neu", "Nouveau", "Nuevo"],
        &["album", "import"],
    ),
    (
        "start",
        "edit",
        ["Edit", "Bearbeiten", "Modifier", "Editar"],
        &["cut", "copy", "paste"],
    ),
    (
        "start",
        "give",
        ["Give away", "Weitergeben", "Partager", "Compartir"],
        &["share", "print"],
    ),
    (
        "view",
        "order",
        ["Order", "Reihenfolge", "Ordre", "Orden"],
        &["sort"],
    ),
    (
        "view",
        "protect",
        ["Protect", "Schützen", "Protéger", "Proteger"],
        &["lock"],
    ),
    (
        "help",
        "learn",
        ["Learn", "Lernen", "Apprendre", "Aprender"],
        &["about"],
    ),
];

const COMMANDS: [(&str, Texts, Icon); 11] = [
    (
        "album",
        ["New album", "Neues Album", "Nouvel album", "Álbum nuevo"],
        Icon::FolderAdd,
    ),
    (
        "import",
        ["Import", "Importieren", "Importer", "Importar"],
        Icon::Import,
    ),
    (
        "cut",
        ["Cut", "Ausschneiden", "Couper", "Cortar"],
        Icon::Cut,
    ),
    ("copy", ["Copy", "Kopieren", "Copier", "Copiar"], Icon::Copy),
    (
        "paste",
        ["Paste", "Einfügen", "Coller", "Pegar"],
        Icon::Paste,
    ),
    (
        "share",
        ["Share", "Teilen", "Partager", "Compartir"],
        Icon::Share,
    ),
    (
        "print",
        ["Print", "Drucken", "Imprimer", "Imprimir"],
        Icon::Print,
    ),
    (
        "sort",
        ["Sort", "Sortieren", "Trier", "Ordenar"],
        Icon::Sort,
    ),
    (
        "lock",
        ["Lock", "Sperren", "Verrouiller", "Bloquear"],
        Icon::Lock,
    ),
    (
        "about",
        [
            "About albums",
            "Über Alben",
            "À propos des albums",
            "Sobre los álbumes",
        ],
        Icon::Info,
    ),
    (
        "undo",
        ["Undo", "Rückgängig", "Annuler", "Deshacer"],
        Icon::Undo,
    ),
];

pub struct State {
    all: Arrangement,
    page: arranger::State,
}

impl Default for State {
    fn default() -> Self {
        let groups = |tab| {
            let groups = GROUPS.iter().filter(move |(of, ..)| *of == tab);
            groups.map(|(_, key, ..)| GroupPlan::new(*key))
        };
        let tabs = TABS.map(|(key, _)| TabPlan::new(key, groups(key)));
        let all = Arrangement::new(tabs.into(), QuickPlan::new(["undo", "print"]))
            .offering(COMMANDS.map(|(name, ..)| name));
        Self {
            page: arranger::State::new(&all),
            all,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Page(arranger::Event),
    /// The ribbon is only a picture here.
    Picture,
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // Here a program saves what was arranged.
            Message::Page(event) => self.page.update(event, &mut self.all),
            Message::Picture => Task::none(),
        }
    }
}

fn command<'a>(app: &App, name: &str) -> Option<Command<'a, Message>> {
    let (name, words, icon) = COMMANDS.iter().find(|(one, ..)| *one == name)?;
    Some(Command::new(
        *name,
        app.say(*words),
        *icon,
        Some(Message::Picture),
    ))
}

fn group<'a>(app: &App, key: &str) -> Option<Group<'a, Message>> {
    let (_, _, name, commands) = GROUPS.iter().find(|(_, one, ..)| *one == key)?;
    let commands = commands.iter().filter_map(|name| command(app, name));
    Some(Group::new(app.say(*name)).stack(commands))
}

fn title(app: &App, key: &str) -> Option<String> {
    let (_, name) = TABS.iter().find(|(one, _)| *one == key)?;
    Some(app.say(*name).to_owned())
}

/// What the program itself calls a tab or a group.
fn named(app: &App, part: Part<'_>) -> String {
    match part {
        Part::Tab(key) => title(app, key).unwrap_or_default(),
        Part::Group(_, key) => {
            let group = GROUPS.iter().find(|(_, one, ..)| *one == key);
            group.map_or_else(String::new, |(_, _, name, _)| app.say(*name).to_owned())
        }
        _ => String::new(),
    }
}

fn picture(app: &App) -> Element<'_, Message> {
    let state = &app.pages.compose;
    let key = state.all.chosen(state.page.tab().unwrap_or_default());
    let make = |plan: &TabPlan| {
        let title = plan.title(|key| title(app, key))?;
        Some(Tab::new(plan.key.clone(), title))
    };
    let tabs = state.all.make_tabs("", make);
    let command = |name: &str| command(app, name);
    let groups = state.all.make_groups(key, |key| group(app, key), command);
    let words = ribbon::Words::new(app.say(LABEL));
    let open = ribbon::State::new(key.to_owned());
    let bar = state.all.make_quick(command);
    let bar = if state.all.quick().below {
        Quick::below(app.say(QUICK), bar)
    } else {
        Quick::above(app.say(QUICK), bar)
    };
    let ribbon = Ribbon::new(words, &open, tabs, groups, |_| Message::Picture);
    let ribbon = if state.all.quick().shown {
        ribbon.quick(bar)
    } else {
        ribbon
    };
    ribbon.still().into()
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.compose;
    let offers = COMMANDS.map(|(name, words, _)| Offer::new(name, app.say(words)));
    let command = |name: &str| command(app, name);
    let tab = state.page.tab().unwrap_or_default();
    let page = Arranger::new(
        words(app),
        &state.page,
        &state.all,
        |part| named(app, part),
        offers.to_vec(),
        Message::Page,
    )
    .twice(state.all.twice(tab, |key| group(app, key), command))
    .picture(picture(app));
    column![page].max_width(space::HUGE * 24.0).into()
}

const QUICK: Texts = [
    "Quick access bar",
    "Schnellzugriffsleiste",
    "Barre d’accès rapide",
    "Barra de acceso rápido",
];

#[rustfmt::skip]
fn words(app: &App) -> arranger::Words {
    let say = |words: Texts| app.say(words).to_owned();
    arranger::Words {
        preview: say(["Preview", "Vorschau", "Aperçu", "Vista previa"]),
        reset: say(["Reset ribbon and quick access bar", "Menüband und Schnellzugriffsleiste zurücksetzen", "Rétablir le ruban et la barre d’accès rapide", "Restablecer la cinta y la barra de acceso rápido"]),
        ask_reset: say(["Put the ribbon and the quick access bar back to the standard? This is lost:", "Sollen Menüband und Schnellzugriffsleiste auf den Standard zurückgesetzt werden? Das geht verloren:", "Rétablir le ruban et la barre d’accès rapide d’origine\u{a0}? Ceci sera perdu\u{a0}:", "¿Restablecer la cinta y la barra de acceso rápido originales? Se perderá esto:"]),
        goes_own: say(["Your own tabs and groups: {}", "Ihre eigenen Tabs und Gruppen: {}", "Vos propres onglets et groupes\u{a0}: {}", "Sus propias pestañas y grupos: {}"]),
        goes_arranged: say(["What you have hidden, moved or renamed in the ribbon", "Was Sie im Menüband ausgeblendet, verschoben oder umbenannt haben", "Ce que vous avez masqué, déplacé ou renommé dans le ruban", "Lo que ha ocultado, movido o renombrado en la cinta"]),
        goes_quick: say(["Your settings for the quick access bar", "Ihre Einstellungen der Schnellzugriffsleiste", "Vos réglages de la barre d’accès rapide", "Sus ajustes de la barra de acceso rápido"]),
        reset_now: say(["Reset", "Zurücksetzen", "Rétablir", "Restablecer"]),
        ribbon: say(["Ribbon", "Menüband", "Ruban", "Cinta de opciones"]),
        ribbon_note: say(["Choose a tab or a group to hide, move or rename it. One tab always shows.", "Wählen Sie einen Tab oder eine Gruppe, um sie auszublenden, zu verschieben oder umzubenennen. Ein Tab ist immer zu sehen.", "Choisissez un onglet ou un groupe pour le masquer, le déplacer ou le renommer. Un onglet reste toujours visible.", "Elija una pestaña o un grupo para ocultarlo, moverlo o cambiarle el nombre. Siempre se ve una pestaña."]),
        shown: say(["shown", "sichtbar", "visible", "visible"]),
        hidden: say(["hidden", "ausgeblendet", "masqué", "oculto"]),
        own_shown: say(["own, shown", "eigene, sichtbar", "personnel, visible", "propio, visible"]),
        own_hidden: say(["own, hidden", "eigene, ausgeblendet", "personnel, masqué", "propio, oculto"]),
        show: say(["Show", "Einblenden", "Afficher", "Mostrar"]),
        hide: say(["Hide", "Ausblenden", "Masquer", "Ocultar"]),
        up: say(["Move up", "Nach oben", "Monter", "Subir"]),
        down: say(["Move down", "Nach unten", "Descendre", "Bajar"]),
        rename: say(["Rename", "Umbenennen", "Renommer", "Renombrar"]),
        remove: say(["Remove", "Entfernen", "Retirer", "Quitar"]),
        new_tab: say(["New tab", "Neuer Tab", "Nouvel onglet", "Pestaña nueva"]),
        new_group: say(["New group", "Neue Gruppe", "Nouveau groupe", "Grupo nuevo"]),
        name_tab: say(["Name of the new tab", "Name des neuen Tabs", "Nom du nouvel onglet", "Nombre de la pestaña nueva"]),
        name_group: say(["Name of the new group in “{}”", "Name der neuen Gruppe in „{}“", "Nom du nouveau groupe dans «\u{a0}{}\u{a0}»", "Nombre del grupo nuevo en «{}»"]),
        name_new: say(["New name", "Neuer Name", "Nouveau nom", "Nombre nuevo"]),
        save: say(["Save", "Speichern", "Enregistrer", "Guardar"]),
        cancel: say(["Cancel", "Abbrechen", "Annuler", "Cancelar"]),
        ask_tab: say(["Remove the tab “{}” with its groups? The commands themselves stay.", "Soll der Tab „{}“ mit seinen Gruppen entfernt werden? Die Befehle selbst bleiben erhalten.", "Retirer l’onglet «\u{a0}{}\u{a0}» et ses groupes\u{a0}? Les commandes elles-mêmes sont conservées.", "¿Quitar la pestaña «{}» con sus grupos? Las órdenes se conservan."]),
        ask_group: say(["Remove the group “{}”? The commands themselves stay.", "Soll die Gruppe „{}“ entfernt werden? Die Befehle selbst bleiben erhalten.", "Retirer le groupe «\u{a0}{}\u{a0}»\u{a0}? Les commandes elles-mêmes sont conservées.", "¿Quitar el grupo «{}»? Las órdenes se conservan."]),
        commands: say(["Commands in “{}”", "Befehle in „{}“", "Commandes dans «\u{a0}{}\u{a0}»", "Órdenes en «{}»"]),
        commands_none: say(["This group is still empty and does not show in the ribbon. Add a command.", "Diese Gruppe ist noch leer und erscheint nicht im Menüband. Fügen Sie einen Befehl hinzu.", "Ce groupe est encore vide et n’apparaît pas dans le ruban. Ajoutez une commande.", "Este grupo aún está vacío y no aparece en la cinta. Añada una orden."]),
        unknown: say(["not known to this version, stays kept", "dieser Fassung unbekannt, bleibt gespeichert", "inconnue de cette version, reste enregistrée", "desconocida en esta versión, se conserva"]),
        twice: say(["not shown: its menu is on this tab already", "nicht zu sehen: Sein Menü steht schon auf diesem Tab", "non affichée\u{a0}: son menu est déjà dans cet onglet", "no se muestra: su menú ya está en esta pestaña"]),
        command: say(["Command", "Befehl", "Commande", "Orden"]),
        find: say(["Type to find a command", "Tippen, um einen Befehl zu finden", "Tapez pour trouver une commande", "Escriba para buscar una orden"]),
        nothing: say(["No command has these words.", "Kein Befehl hat diese Worte.", "Aucune commande ne contient ces mots.", "Ninguna orden tiene estas palabras."]),
        add: say(["Add", "Hinzufügen", "Ajouter", "Añadir"]),
        quick: say(QUICK),
        quick_shown: say(["Show the quick access bar", "Schnellzugriffsleiste anzeigen", "Afficher la barre d’accès rapide", "Mostrar la barra de acceso rápido"]),
        place: say(["Place", "Position", "Emplacement", "Posición"]),
        above: say(["Above the ribbon", "Über dem Menüband", "Au-dessus du ruban", "Encima de la cinta"]),
        below: say(["Below the ribbon", "Unter dem Menüband", "Au-dessous du ruban", "Debajo de la cinta"]),
    }
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::app::LANGUAGES;

    #[test]
    fn somebody_makes_a_tab_in_every_language() {
        for language in 0..LANGUAGES.len() {
            load_font(rcubes::icon::FONT);
            let app = App {
                language,
                page: crate::pages::Page::Compose,
                ..App::default()
            };
            let mut rig = Rig::new(app, App::view, App::update, (1000.0, 1400.0));
            let button =
                rig.find(["New tab", "Neuer Tab", "Nouvel onglet", "Pestaña nueva"][language]);
            rig.click(button);
            rig.write("Mein 1");
            rig.named(Named::Enter);
            let texts = rig.texts();
            let seen = texts.iter().filter(|(words, _)| words == "Mein 1").count();
            assert_eq!(seen, 1);
        }
    }
}
