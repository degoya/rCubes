//! Themes that somebody makes, shares as files and sees while they change.

use iced::widget::{column, container, themer};
use iced::{Element, Fill};
use rcubes::input::{self, ColorWords};
use rcubes::layout::card;
use rcubes::theme::{Colors, Filled, Missing, Rgb, Role, Saved, Slot, space};
use rcubes::themes::{Event, Group, Kit, Known, Outcome, Themes, Words};

use crate::app::{App, Texts};

const LABEL: Texts = ["Themes", "Themes", "Thèmes", "Temas"];
const GROUNDS: Texts = ["Grounds", "Flächen", "Fonds", "Fondos"];
const TEXTS: Texts = ["Text", "Text", "Texte", "Texto"];
const WRONG: Texts = [
    "This file is no theme.",
    "Diese Datei ist kein Theme.",
    "Ce fichier n’est pas un thème.",
    "Este archivo no es un tema.",
];
const SAMPLE: Texts = ["Preview", "Vorschau", "Aperçu", "Vista previa"];
const LINE: Texts = [
    "So it looks in the program.",
    "So sieht es im Programm aus.",
    "Voici le rendu dans le programme.",
    "Así se ve en el programa.",
];
const NAMES: [(&str, Texts); 6] = [
    ("window", ["Window", "Fenster", "Fenêtre", "Ventana"]),
    ("surface", ["Cards", "Karten", "Cartes", "Tarjetas"]),
    ("stroke", ["Lines", "Linien", "Lignes", "Líneas"]),
    ("text", ["Text", "Text", "Texte", "Texto"]),
    (
        "text_secondary",
        ["Hints", "Hinweise", "Indications", "Indicaciones"],
    ),
    ("selected_fill", ["Chosen", "Gewählt", "Choisi", "Elegido"]),
];

/// A colour that is the one of the library unless a theme sets it.
const fn slot(token: &'static str, role: Role, on: &'static [&'static str]) -> Slot {
    let missing = Missing::Role(role);
    Slot { token, missing, on }
}

const GROUND: &[&str] = &["window", "surface", "selected_fill"];
const SLOTS: &[Slot] = &[
    slot("window", Role::Background, &[]),
    slot("surface", Role::Surface, &[]),
    slot("selected_fill", Role::Selection, &[]),
    slot("stroke", Role::Border, &[]),
    slot("text", Role::Text, GROUND),
    slot("text_secondary", Role::TextMuted, GROUND),
];

/// A file as another program might have written it.
const FILE: &str = r##"{"format": "rcommander-theme", "version": 1, "name": "Evening", "dark": true,
"accent": "#ffb454", "tokens": {"window": "#1f1a24", "surface": "#2d2633", "syntax.string": "#a5d6a7"}}"##;

pub struct State {
    kits: [Kit; 4],
    themes: Vec<Known>,
    state: rcubes::themes::State,
    /// For the next key.
    made: u32,
    file: Vec<u8>,
}

fn kit(language: usize) -> Kit {
    let group = |title: Texts, tokens: [&str; 3]| {
        let colors = NAMES.iter().filter(|(token, _)| tokens.contains(token));
        let colors = colors.map(|(token, texts)| (*token, texts[language].to_owned()));
        Group {
            name: title[language].to_owned(),
            colors: colors.collect(),
        }
    };
    Kit {
        slots: SLOTS,
        groups: vec![
            group(GROUNDS, ["window", "surface", "selected_fill"]),
            group(TEXTS, ["text", "text_secondary", "stroke"]),
        ],
        tile: &["window", "surface", "selected_fill", "text"],
        accent: Colors::LIGHT.get(Role::Accent),
    }
}

impl Default for State {
    fn default() -> Self {
        let known = |key: &str, name: &str, dark, own| {
            let theme = Saved::new(name, dark).expect("a name");
            let key = key.to_owned();
            Known {
                key,
                theme,
                own,
                used: !own,
            }
        };
        let mut sea = known("sea", "Sea", false, true);
        // fixed-colour: a theme that somebody made
        sea.theme.set("window", Some(Rgb([225, 240, 245])));
        let mut state = rcubes::themes::State::default();
        state.choose("sea");
        Self {
            kits: [0, 1, 2, 3].map(kit),
            themes: vec![
                known("day", "Day", false, false),
                known("night", "Night", true, false),
                sea,
            ],
            state,
            made: 0,
            file: FILE.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Themes(Event),
    /// A button of the preview.
    Nothing,
}

impl State {
    pub fn update(&mut self, message: Message) {
        let Message::Themes(event) = message else {
            return;
        };
        let mut todo = self.state.update(&self.themes, event);
        if todo == Some(Outcome::Import) {
            let knows = |token: &str| SLOTS.iter().any(|slot| slot.token == token);
            todo = match Saved::read(&self.file, knows) {
                Ok(theme) => self.state.import(&self.themes, theme),
                // The words have no language here, because nobody can choose another file.
                Err(_) => {
                    self.state.refuse(WRONG[0]);
                    None
                }
            };
        }
        match todo {
            Some(Outcome::Save { key, theme }) => self.save(key, theme),
            Some(Outcome::Delete(key)) => self.themes.retain(|known| known.key != key),
            Some(Outcome::Export(theme)) => match theme.write() {
                Ok(file) => self.file = file,
                Err(fault) => self.state.refuse(fault.to_string()),
            },
            _ => {}
        }
    }

    fn save(&mut self, key: Option<String>, theme: Saved) {
        let old = self.themes.iter_mut();
        if let Some(known) = old
            .into_iter()
            .find(|known| Some(&known.key) == key.as_ref())
        {
            known.theme = theme;
            return;
        }
        self.made += 1;
        let key = format!("own-{}", self.made);
        self.state.choose(key.clone());
        self.themes.push(Known {
            key,
            theme,
            own: true,
            used: false,
        });
    }
}

fn words(app: &App) -> Words {
    let own = |texts: Texts| app.say(texts).to_owned();
    Words {
        light: own(["Light", "Hell", "Clair", "Claro"]),
        dark: own(["Dark", "Dunkel", "Sombre", "Oscuro"]),
        built_in: own(["built in", "eingebaut", "fourni", "incluido"]),
        own: own(["own", "eigenes", "personnel", "propio"]),
        new: own(["New", "Neu", "Nouveau", "Nuevo"]),
        new_name: own(["New theme", "Neues Theme", "Nouveau thème", "Tema nuevo"]),
        duplicate: own(["Duplicate", "Duplizieren", "Dupliquer", "Duplicar"]),
        edit: own(["Edit", "Bearbeiten", "Modifier", "Editar"]),
        delete: own(["Delete", "Löschen", "Supprimer", "Eliminar"]),
        import: own(["Import", "Importieren", "Importer", "Importar"]),
        export: own(["Export", "Exportieren", "Exporter", "Exportar"]),
        only_duplicate: own([
            "This theme comes with the program. Duplicate it to change it.",
            "Dieses Theme gehört zum Programm. Zum Ändern duplizieren.",
            "Ce thème fait partie du programme. Dupliquez-le pour le modifier.",
            "Este tema viene con el programa. Duplíquelo para cambiarlo.",
        ]),
        in_use: own([
            "A theme in use cannot be deleted.",
            "Ein benutztes Theme lässt sich nicht löschen.",
            "Un thème utilisé ne peut pas être supprimé.",
            "Un tema en uso no se puede eliminar.",
        ]),
        delete_title: own([
            "Delete this theme?",
            "Dieses Theme löschen?",
            "Supprimer ce thème ?",
            "¿Eliminar este tema?",
        ]),
        taken_title: own([
            "There is a theme with this name",
            "Ein Theme mit diesem Namen gibt es schon",
            "Un thème porte déjà ce nom",
            "Ya hay un tema con este nombre",
        ]),
        replace: own(["Replace", "Ersetzen", "Remplacer", "Reemplazar"]),
        keep_both: own([
            "Keep both",
            "Beide behalten",
            "Garder les deux",
            "Conservar ambos",
        ]),
        cancel: own(["Cancel", "Abbrechen", "Annuler", "Cancelar"]),
        theme: own(["Theme", "Theme", "Thème", "Tema"]),
        name: own(["Name", "Name", "Nom", "Nombre"]),
        name_missing: own([
            "Enter a name.",
            "Einen Namen eingeben.",
            "Saisissez un nom.",
            "Escriba un nombre.",
        ]),
        system_accent: own([
            "Accent of the system",
            "Akzent des Systems",
            "Accent du système",
            "Acento del sistema",
        ]),
        accent: own(["Accent", "Akzent", "Accent", "Acento"]),
        reset: own(["Reset", "Zurücksetzen", "Réinitialiser", "Restablecer"]),
        save: own(["Save", "Speichern", "Enregistrer", "Guardar"]),
        warning: own(["Warning", "Warnung", "Avertissement", "Advertencia"]),
        weak: own([
            "Hard to read:",
            "Schlecht zu lesen:",
            "Difficile à lire :",
            "Difícil de leer:",
        ]),
        error: own(["Error", "Fehler", "Erreur", "Error"]),
        color: ColorWords {
            shade: own([
                "Saturation and brightness",
                "Sättigung und Helligkeit",
                "Saturation et luminosité",
                "Saturación y brillo",
            ]),
            hue: own(["Hue", "Farbton", "Teinte", "Tono"]),
            hex: app.say(["Value", "Wert", "Valeur", "Valor"]).into(),
            wrong: own([
                "Please a colour such as #1db954.",
                "Bitte eine Farbe wie #1db954.",
                "Une couleur comme #1db954.",
                "Un color como #1db954.",
            ]),
        },
    }
}

/// The colours that the program draws itself with.
fn colors(all: &Filled, theme: &Saved) -> Colors {
    let mut colors = if theme.dark {
        Colors::DARK
    } else {
        Colors::LIGHT
    };
    for slot in SLOTS {
        if let (Missing::Role(role), Some(color)) = (slot.missing, all.get(slot.token)) {
            colors.set(role, color);
        }
    }
    if let Some(accent) = theme.accent {
        colors = colors.with_accent(accent);
    }
    // That gives what is chosen the shade of the accent, unless the theme has a colour for it.
    if let Some(chosen) = theme.get("selected_fill") {
        colors.set(Role::Selection, chosen);
    }
    colors
}

/// A piece of a program in the colours of the theme.
fn sample<'a>(app: &'a App, kit: &Kit, theme: &Saved) -> Element<'a, Message> {
    let colors = colors(&theme.fill(kit.slots, kit.accent), theme);
    let button = input::button(app.say(SAMPLE), Some(Message::Nothing));
    let content = column![app.say(LINE), button.kind(input::Kind::Main)];
    let content = card(content.spacing(space::SMALL)).title(app.say(SAMPLE));
    let page = container(content).padding(space::MEDIUM).width(Fill);
    let page = page.style(|theme: &iced::Theme| container::background(theme.palette().background));
    themer(Some(colors.theme(theme.name())), page).into()
}

fn block(app: &App) -> Themes<'_, Message> {
    let state = &app.pages.themes;
    let kit = &state.kits[app.language];
    Themes::new(
        app.say(LABEL),
        words(app),
        kit,
        &state.themes,
        &state.state,
        Message::Themes,
    )
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.themes;
    let kit = &state.kits[app.language];
    match state.state.preview() {
        Some(theme) => block(app).sample(sample(app, kit, theme)).into(),
        None => block(app).into(),
    }
}

pub fn over(app: &App) -> Option<Element<'_, Message>> {
    block(app).dialog()
}
