//! A talk with an answer that arrives bit by bit, and names that are proposed after a sign.

use iced::Element;
use iced::widget::{column, container};
use rcubes::chat::{Chat, Entry, Post, Side, reading};
use rcubes::float::{Mention, Mentions, Suggestions};
use rcubes::focus::{Marked, assign};
use rcubes::input::text_editor::{Action, Content};
use rcubes::input::{button, field};
use rcubes::list::Keys;
use rcubes::rich::doc::Document;
use rcubes::rich::doc::markdown::from_markdown;
use rcubes::rich::{self, Rich, editor};
use rcubes::text::heading;
use rcubes::theme::space;

use crate::app::{App, Texts};

const TALK: Texts = ["Chat", "Unterhaltung", "Discussion", "Conversación"];
const MESSAGES: Texts = ["Messages", "Nachrichten", "Messages", "Mensajes"];
const MESSAGE: Texts = ["Message", "Nachricht", "Message", "Mensaje"];
const SEND: Texts = ["Send", "Senden", "Envoyer", "Enviar"];
const STOP: Texts = [
    "Stop the answer",
    "Antwort abbrechen",
    "Arrêter la réponse",
    "Detener la respuesta",
];
const MORE: Texts = [
    "More words arrive",
    "Weitere Worte treffen ein",
    "D’autres mots arrivent",
    "Llegan más palabras",
];
const TO_END: Texts = [
    "To the newest",
    "Zur neuesten",
    "Aux plus récents",
    "A lo más reciente",
];
const WRITING: Texts = ["Writing …", "Schreibt …", "Écrit…", "Escribiendo…"];
const YOU: Texts = ["You", "Sie", "Vous", "Usted"];
const HELPER: Texts = ["Helper", "Helfer", "Assistant", "Ayudante"];
const ANSWER: Texts = ["Answer", "Antwort", "Réponse", "Respuesta"];
const QUESTION: Texts = [
    "What do I do in the garden this week?",
    "Was ist diese Woche im Garten zu tun?",
    "Que faire au jardin cette semaine ?",
    "¿Qué hago esta semana en el jardín?",
];
const WORDS: Texts = [
    "**Water** the roses in the morning, *not* over the leaves.\n\n- cut the hedge\n- sow the beans\n",
    "**Gießen** Sie die Rosen am Morgen, *nicht* über die Blätter.\n\n- Hecke schneiden\n- Bohnen säen\n",
    "**Arrosez** les rosiers le matin, *pas* sur les feuilles.\n\n- tailler la haie\n- semer les haricots\n",
    "**Riegue** las rosas por la mañana, *no* sobre las hojas.\n\n- cortar el seto\n- sembrar las judías\n",
];

const NAMES: Texts = [
    "Names after @",
    "Namen nach @",
    "Noms après @",
    "Nombres tras @",
];
const TO: Texts = ["Task", "Aufgabe", "Tâche", "Tarea"];
const TO_HELP: Texts = [
    "Type @ and a few letters of a name.",
    "@ und ein paar Buchstaben eines Namens tippen.",
    "Tapez @ et quelques lettres d’un nom.",
    "Escriba @ y unas letras de un nombre.",
];
const LETTER: Texts = [
    "Letter in which a name stays one piece",
    "Brief, in dem ein Name ein Stück bleibt",
    "Lettre où un nom reste d’un seul tenant",
    "Carta en la que un nombre queda entero",
];
const PLACES: [Texts; 2] = [
    ["Workshop", "Werkstatt", "Atelier", "Taller"],
    ["Office", "Büro", "Bureau", "Oficina"],
];

fn people(language: usize) -> Vec<Mention> {
    let all = [
        ("Anna Becker", 0),
        ("Anna Berg", 1),
        ("Ben Ott", 1),
        ("Joanna Lind", 0),
    ];
    let all = all.iter().enumerate();
    all.map(|(at, (name, place))| {
        Mention::new(at.to_string(), *name).detail(PLACES[*place][language])
    })
    .collect()
}

/// One message.
enum Said {
    /// What somebody wrote here, or `None` for the question at the beginning, in each language.
    Own(Option<String>),
    /// The answer in each language, as much of it as has arrived.
    Other(Box<[Rich; 4]>, usize),
}

fn answer(words: usize) -> Said {
    let written = std::array::from_fn(|language| Rich::new(arrived(language, words)));
    Said::Other(Box::new(written), words)
}

/// So many words of the answer.
fn arrived(language: usize, words: usize) -> Document {
    let whole = WORDS[language];
    let end = whole.match_indices([' ', '\n']).nth(words);
    from_markdown(&whole[..end.map_or(whole.len(), |(at, _)| at)]).0
}

pub struct State {
    talk: Vec<Said>,
    draft: Content,
    /// The last answer is not complete.
    answers: bool,
    task: String,
    letter: Rich,
}

impl Default for State {
    fn default() -> Self {
        Self {
            talk: vec![Said::Own(None), answer(usize::MAX)],
            draft: Content::new(),
            answers: false,
            task: String::new(),
            letter: Rich::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Edit(Action),
    Send,
    More,
    Stop,
    /// What somebody does in the answer of this number, in this language.
    Read(usize, usize, rich::Event),
    Task(String),
    Letter(rich::Event),
    Chose,
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Edit(action) => self.draft.perform(action),
            Message::Send => {
                let words = self.draft.text().trim().to_owned();
                self.draft = Content::new();
                self.talk.extend([Said::Own(Some(words)), answer(1)]);
                self.answers = true;
            }
            Message::More => {
                if let Some(Said::Other(written, words)) = self.talk.last_mut() {
                    *words = words.saturating_add(2);
                    let mut left = false;
                    for (language, rich) in written.iter_mut().enumerate() {
                        rich.renew(arrived(language, *words));
                        left |= WORDS[language].matches([' ', '\n']).count() > *words;
                    }
                    self.answers = left;
                }
            }
            Message::Stop => self.answers = false,
            Message::Read(at, language, rich::Event::Act(action)) => {
                if let Some(Said::Other(written, _)) = self.talk.get_mut(at) {
                    written[language].act(action);
                }
            }
            Message::Task(task) => self.task = task,
            Message::Letter(rich::Event::Act(action)) => _ = self.letter.act(action),
            Message::Read(..) | Message::Letter(_) | Message::Chose => {}
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let body = iced::Settings::default().default_text_size;
    let part = |name, content| column![heading(app.say(name), body), content].spacing(space::SMALL);
    let marked = assign(&[MESSAGE, TO, MORE].map(|texts| app.say(texts)));
    let [message, task, more] = marked.as_slice() else {
        unreachable!("one for each word");
    };
    column![
        part(TALK, talk(app, message, more)),
        part(NAMES, names(app, task)),
    ]
    .spacing(space::HUGE)
    .max_width(560)
    .into()
}

fn talk<'a>(app: &'a App, message: &Marked, more: &Marked) -> Element<'a, Message> {
    let (state, language) = (&app.pages.chat, app.language);
    let keys = Keys::new(state.talk.len(), |at| at);
    let chat = Chat::new(app.say(MESSAGES), keys, move |at| match &state.talk[at] {
        Said::Own(words) => {
            let words = words.as_deref().unwrap_or(QUESTION[language]);
            Post::text(Side::Own, YOU[language], words)
        }
        Said::Other(written, _) => {
            let rich = &written[language];
            let shown = reading(Side::Other, ANSWER[language], rich)
                .on_event(move |event| Message::Read(at, language, event));
            let words = rich.document().to_text();
            let post = Post::new(Side::Other, HELPER[language], words, shown);
            if state.answers && at + 1 == state.talk.len() {
                post.grows(WRITING[language])
            } else {
                post
            }
        }
    });
    let mut entry = Entry::new(message.clone(), app.say(SEND), &state.draft)
        .on_action(Message::Edit)
        .mentions(
            '@',
            Suggestions::of(people(language)),
            |_| Message::Chose,
            None::<fn(String) -> Message>,
        );
    if state.answers {
        entry = entry.on_cancel(app.say(STOP), Message::Stop);
    } else {
        entry = entry.on_send(Message::Send);
    }
    // no-keyboard: a `Button` is a stop already
    let more = button(more.clone(), state.answers.then_some(Message::More));
    column![
        container(chat.to_end(app.say(TO_END))).height(300),
        entry,
        more,
    ]
    .spacing(space::SMALL)
    .into()
}

fn names<'a>(app: &'a App, task: &Marked) -> Element<'a, Message> {
    let state = &app.pages.chat;
    let people = || Suggestions::of(people(app.language));
    let task = field(task.clone(), &state.task)
        .help(app.say(TO_HELP))
        .on_input(Message::Task);
    let letter = editor(app.say(LETTER), &state.letter)
        .placeholder(app.say(LETTER))
        .height(140)
        .on_event(Message::Letter);
    column![
        Mentions::new(task, '@', people()),
        Mentions::editor(letter, '@', people()),
    ]
    .spacing(space::LARGE)
    .into()
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use iced::keyboard::{Key, Modifiers};
    use rcubes::access::{self, Role};
    use rcubes_test::Rig;

    use super::*;
    use crate::app::{LANGUAGES, Message};
    use crate::pages::Page;

    fn rig(language: usize, size: (f32, f32)) -> Rig<App, Message> {
        let app = App {
            language,
            page: Page::Chat,
            ..App::default()
        };
        Rig::new(app, App::view, App::update, size)
    }

    /// Goes on until this control has the keyboard.
    fn to(rig: &mut Rig<App, Message>, label: &str) {
        for _ in 0..200 {
            rig.named(Named::Tab);
            let now = rig.result(access::tree()).expect("the controls");
            // In an editor the paragraph with the caret says that it is focused, too.
            let mut now = now.iter().filter(|node| node.focused);
            if now.clone().any(|node| node.info.label == label) {
                return;
            }
            // Tab writes in the editor until Escape leads out of it.
            if now.any(|node| LETTER.contains(&node.info.label.as_str())) {
                rig.named(Named::Escape);
            }
        }
        panic!("the keyboard never came to {label}");
    }

    #[test]
    fn the_keyboard_does_all_of_it_in_every_language() {
        for language in 0..LANGUAGES.len() {
            for size in [(1000.0, 700.0), (500.0, 350.0)] {
                let mut rig = rig(language, size);
                to(&mut rig, MESSAGES[language]);
                to(&mut rig, MESSAGE[language]);
                rig.write("Hi @be");
                rig.named(Named::Tab);
                rig.named(Named::Enter);
                let state = &rig.app.pages.chat;
                assert!(state.answers && state.talk.len() == 4);
                let Said::Own(Some(words)) = &state.talk[2] else {
                    panic!("what was written")
                };
                assert_eq!(words, "Hi @Ben Ott");
                to(&mut rig, MORE[language]);
                for _ in 0..30 {
                    rig.named(Named::Enter);
                }
                assert!(!rig.app.pages.chat.answers);
                let all = rig.result(access::tree()).expect("the controls");
                let news = all.iter().find(|node| node.info.role == Role::Status);
                let news = &news.expect("the answer").info.label;
                assert!(news.starts_with(HELPER[language]), "{news}");
                to(&mut rig, TO[language]);
                rig.write("@lin");
                rig.named(Named::Enter);
                assert_eq!(rig.app.pages.chat.task, "@Joanna Lind ");
                to(&mut rig, LETTER[language]);
                rig.write("@an");
                rig.press(Key::Named(Named::ArrowDown), Modifiers::empty());
                rig.named(Named::Enter);
                let mentions = rig.app.pages.chat.letter.document().mentions();
                assert_eq!(mentions[0].key, "1");
            }
        }
    }
}
