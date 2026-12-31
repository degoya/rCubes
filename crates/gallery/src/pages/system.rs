//! What a program does with the settings of the system. The gallery does not read those of the machine: each is a
//! switch here, so that everybody can see it. And what a program would save of this window.

use iced::widget::{column, container, text, themer};
use iced::{Element, Fill, Task, window};
use rcubes::geometry::{self, Action, Geometry, Keeper};
use rcubes::input::{self, Kind, switch};
use rcubes::notice::{Amount, Progress, spinner};
use rcubes::system::Settings;
use rcubes::text::note;
use rcubes::theme::{Rgb, space};

use crate::app::{App, Texts};

const HELP: Texts = [
    "As if somebody had set this in the system. The frame below follows it.",
    "Als hätte jemand das im System eingestellt. Der Rahmen unten richtet sich danach.",
    "Comme si quelqu’un l’avait réglé dans le système. Le cadre ci-dessous s’y conforme.",
    "Como si alguien lo hubiera ajustado en el sistema. El marco de abajo lo sigue.",
];
const MOTION: Texts = [
    "Less motion",
    "Weniger Bewegung",
    "Moins d’animations",
    "Menos movimiento",
];
const CONTRAST: Texts = [
    "High contrast",
    "Hoher Kontrast",
    "Contraste élevé",
    "Contraste alto",
];
const ACCENT: Texts = [
    "Orange as the accent",
    "Orange als Akzentfarbe",
    "Orange comme couleur d’accent",
    "Naranja como color de acento",
];
const COUNTING: Texts = [
    "Counting the pictures",
    "Bilder werden gezählt",
    "Comptage des images",
    "Contando las imágenes",
];
const LOOKING: Texts = [
    "Looking for more",
    "Weitere werden gesucht",
    "Recherche en cours",
    "Buscando más",
];
const WINDOW: Texts = [
    "Saved of this window, as width, height and place:",
    "Von diesem Fenster gemerkt, als Breite, Höhe und Platz:",
    "Retenu de cette fenêtre : largeur, hauteur et position :",
    "Guardado de esta ventana: ancho, alto y posición:",
];
const SAVE: Texts = ["Save", "Speichern", "Enregistrer", "Guardar"];

pub struct State {
    settings: Settings,
    keeper: Keeper,
}

impl Default for State {
    fn default() -> Self {
        let mut settings = Settings::default();
        settings.less_motion = true;
        // fixed-colour: an orange that somebody could have set in the system
        settings.accent = Some(Rgb([233, 84, 32]));
        Self {
            settings,
            keeper: Keeper::new(Geometry::new(window::Settings::default().size)),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Set(Settings),
    Window(geometry::Event),
    Nothing,
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Set(settings) => self.settings = settings,
            Message::Window(event) => {
                // A program would save what `Action::Save` brings. Here it is only shown.
                if let Action::Run(task) = self.keeper.update(event) {
                    return task.map(Message::Window);
                }
            }
            Message::Nothing => {}
        }
        Task::none()
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let settings = app.pages.system.settings;
    let accent = State::default().settings.accent;
    let [mut motion, mut contrast, mut colored] = [settings; 3];
    motion.less_motion = !settings.less_motion;
    contrast.high_contrast = !settings.high_contrast;
    colored.accent = accent.filter(|_| settings.accent.is_none());
    let switches = column![
        note(app.say(HELP), 16),
        switch(
            app.say(MOTION),
            settings.less_motion,
            Some(Message::Set(motion)),
        ),
        switch(
            app.say(CONTRAST),
            settings.high_contrast,
            Some(Message::Set(contrast)),
        ),
        switch(
            app.say(ACCENT),
            settings.accent.is_some(),
            Some(Message::Set(colored)),
        ),
    ];
    let still = settings.less_motion;
    let shown = column![
        Progress::<Message>::new(app.say(COUNTING), Amount::Unknown).still(still),
        spinner(app.say(LOOKING)).still(still),
        input::button(app.say(SAVE), Some(Message::Nothing)).kind(Kind::Main),
    ];
    let shown = container(shown.spacing(space::MEDIUM))
        .padding(space::LARGE)
        .width(Fill);
    let theme = settings.colors(app.colors().1).theme("System");
    let shown = themer(Some(theme), shown)
        .text_color(|theme| theme.palette().text)
        .background(|theme| theme.palette().background.into());
    let window = column![
        note(app.say(WINDOW), 16),
        text(app.pages.system.keeper.geometry().to_string()),
    ];
    column![
        switches.spacing(space::SMALL),
        shown,
        window.spacing(space::TINY)
    ]
    .spacing(space::HUGE)
    .into()
}
