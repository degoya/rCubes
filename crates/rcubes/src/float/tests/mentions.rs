//! Names behind a sign, in a field, in a field of several lines and in the text editor.

use iced_core::input_method;
use iced_widget::column;
use iced_widget::text_editor::{self, Content};

use super::*;
use crate::float::{Mention, Mentions, Suggestions};
use crate::input::{field, text_area};
#[cfg(feature = "html")]
use crate::rich::{self, Rich};

#[derive(Debug, Clone)]
enum Message {
    Typed(String),
    Note(text_editor::Action),
    #[cfg(feature = "html")]
    Rich(rich::Event),
    Sent,
    Chose(Mention),
    Search(String),
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Host {
    Field,
    Area,
    #[cfg(feature = "html")]
    Rich,
}

struct App {
    host: Host,
    names: Vec<Mention>,
    /// What a server found, and for which letters.
    answer: Option<(String, Vec<Mention>)>,
    text: String,
    note: Content,
    #[cfg(feature = "html")]
    rich: Rich,
    sent: usize,
    chose: Vec<String>,
    asked: Vec<String>,
}

fn view(app: &App) -> Element<'_, Message> {
    let names = match &app.answer {
        Some((typed, found)) => Suggestions::to(typed, found),
        None => Suggestions::of(&app.names),
    };
    let mentions = match app.host {
        Host::Field => {
            let field = field("Text", &app.text).on_input(Message::Typed);
            Mentions::new(field.on_submit(Message::Sent), '@', names)
        }
        Host::Area => {
            let area = text_area("Text", &app.note).on_action(Message::Note);
            Mentions::area(area.on_submit(Message::Sent), '@', names)
        }
        #[cfg(feature = "html")]
        Host::Rich => {
            let editor = rich::editor("Text", &app.rich).height(150);
            Mentions::editor(editor.on_event(Message::Rich), '@', names)
        }
    };
    let mentions = mentions
        .on_choose(Message::Chose)
        .on_search(Message::Search);
    Window::new(column![mentions, plain("Last", Message::Other)].spacing(10)).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Typed(text) => app.text = text,
        Message::Note(action) => app.note.perform(action),
        #[cfg(feature = "html")]
        Message::Rich(rich::Event::Act(action)) => _ = app.rich.act(action),
        #[cfg(feature = "html")]
        Message::Rich(_) => {}
        Message::Sent => app.sent += 1,
        Message::Chose(one) => app.chose.push(one.key),
        Message::Search(typed) => app.asked.push(typed),
        Message::Other => {}
    }
    Task::none()
}

fn people() -> Vec<Mention> {
    vec![
        Mention::new("1", "Joanna Lind").detail("Office"),
        Mention::new("2", "Anna Becker").detail("Workshop"),
        Mention::new("3", "Anna Berg").detail("Office"),
        Mention::new("4", "Ben Ōta"),
    ]
}

fn with(host: Host, names: Vec<Mention>) -> Rig<App, Message> {
    load_icons();
    let app = App {
        host,
        names,
        answer: None,
        text: String::new(),
        note: Content::new(),
        #[cfg(feature = "html")]
        rich: Rich::default(),
        sent: 0,
        chose: Vec::new(),
        asked: Vec::new(),
    };
    let mut rig = Rig::new(app, view, update, (420.0, 460.0));
    rig.named(Named::Tab);
    // The text editor knows its lines after the first picture.
    rig.picture(&Theme::Light, 1.0);
    rig
}

fn rig(host: Host) -> Rig<App, Message> {
    with(host, people())
}

const HOSTS: &[Host] = &[
    Host::Field,
    Host::Area,
    #[cfg(feature = "html")]
    Host::Rich,
];

fn text(rig: &Rig<App, Message>) -> String {
    match rig.app.host {
        Host::Field => rig.app.text.clone(),
        Host::Area => rig.app.note.text().trim_end_matches('\n').to_owned(),
        #[cfg(feature = "html")]
        Host::Rich => rig.app.rich.document().to_text(),
    }
}

fn rows(rig: &mut Rig<App, Message>) -> Vec<String> {
    let rows = of_role(rig, Role::ListItem);
    // The text editor tells its own paragraphs, but no items here.
    rows.into_iter().map(|node| node.info.label).collect()
}

fn undo(rig: &mut Rig<App, Message>) {
    rig.press(Key::Character("z".into()), Modifiers::COMMAND);
}

fn compose(rig: &mut Rig<App, Message>, letters: &str) {
    let letters = letters.to_owned();
    rig.send(Event::InputMethod(input_method::Event::Preedit(
        letters, None,
    )));
}

#[test]
fn the_sign_proposes_names_and_enter_takes_the_first() {
    for &host in HOSTS {
        let mut rig = rig(host);
        rig.write("Hi ");
        assert!(rows(&mut rig).is_empty(), "{host:?}");
        rig.write("@");
        assert_eq!(rows(&mut rig).len(), 4, "{host:?}: all of them");
        rig.write("an");
        // Those that begin with it come first.
        let found = ["Anna Becker", "Anna Berg", "Joanna Lind"];
        assert_eq!(rows(&mut rig), found, "{host:?}");
        rig.named(Named::ArrowDown);
        rig.named(Named::Enter);
        assert_eq!(text(&rig), "Hi @Anna Berg ", "{host:?}");
        assert_eq!(rig.app.chose, ["3"], "{host:?}");
        assert_eq!(rig.app.sent, 0, "{host:?}: nothing is sent");
        assert!(rows(&mut rig).is_empty(), "{host:?}");
        rig.write("x");
        assert_eq!(text(&rig), "Hi @Anna Berg x", "{host:?}");
        assert!(rows(&mut rig).is_empty(), "{host:?}: the name is done");
    }
}

#[test]
fn tab_and_a_click_take_a_name_too() {
    for &host in HOSTS {
        let mut rig = rig(host);
        rig.write("@be");
        rig.named(Named::Tab);
        assert_eq!(text(&rig), "@Ben Ōta ", "{host:?}");
        rig.write("@");
        let at = rig.find("Joanna Lind");
        rig.click(at);
        assert_eq!(text(&rig), "@Ben Ōta @Joanna Lind ", "{host:?}");
        rig.write("!");
        assert_eq!(text(&rig), "@Ben Ōta @Joanna Lind !", "{host:?}");
    }
}

#[test]
fn a_name_that_was_taken_is_done() {
    for &host in HOSTS {
        let names = vec![Mention::new("1", "Anna"), Mention::new("2", "Anna Berg")];
        let mut rig = with(host, names);
        rig.write("@an");
        rig.named(Named::Enter);
        rig.write("be");
        assert!(rows(&mut rig).is_empty(), "{host:?}");
        assert_eq!(text(&rig), "@Anna be", "{host:?}");
    }
}

#[test]
fn a_name_goes_into_the_middle_of_a_text() {
    for &host in HOSTS {
        let mut rig = rig(host);
        rig.write("a a");
        rig.named(Named::ArrowLeft);
        rig.write("@a");
        rig.named(Named::Enter);
        // A letter follows, so there is a blank.
        assert_eq!(text(&rig), "a @Anna Becker a", "{host:?}");
        rig.write("x");
        assert_eq!(text(&rig), "a @Anna Becker xa", "{host:?}");
    }
}

#[test]
fn a_name_is_one_step_to_take_back() {
    for &host in HOSTS {
        let mut rig = rig(host);
        rig.write("Hi @an");
        rig.named(Named::Enter);
        undo(&mut rig);
        assert_eq!(text(&rig), "Hi @an", "{host:?}");
        assert!(rows(&mut rig).is_empty(), "{host:?}");
        // The caret is where it was.
        rig.write("n");
        assert_eq!(text(&rig), "Hi @ann", "{host:?}");
    }
}

#[test]
fn escape_closes_only_the_list_and_for_good() {
    for &host in HOSTS {
        let mut rig = rig(host);
        rig.write("@an");
        rig.named(Named::Escape);
        assert!(rows(&mut rig).is_empty(), "{host:?}");
        assert_eq!(text(&rig), "@an");
        rig.write("n");
        assert!(rows(&mut rig).is_empty(), "{host:?}: not for this sign");
        rig.write(" @an");
        assert_eq!(rows(&mut rig).len(), 3, "{host:?}: but for the next one");
        assert_eq!(node(&mut rig, "Text").info.role, Role::Field);
    }
}

#[test]
fn a_key_that_took_a_name_does_nothing_more_while_it_is_held() {
    for &host in HOSTS {
        for key in [Named::Enter, Named::Escape] {
            let mut rig = rig(host);
            rig.write("@an");
            assert_eq!(held(rig, key), 0, "{host:?} {key:?}");
        }
    }
}

#[test]
fn a_mail_address_is_no_mention() {
    for &host in HOSTS {
        let mut rig = rig(host);
        for before in ["mail", "a.b_", "x+", "https://x.test/", "@"] {
            rig.write(before);
            rig.write("@an");
            assert!(rows(&mut rig).is_empty(), "{host:?}: {before}");
            rig.write(" ");
        }
        for before in ["(", "\"", "漢"] {
            rig.write(before);
            rig.write("@an");
            assert_eq!(rows(&mut rig).len(), 3, "{host:?}: {before}");
            rig.named(Named::Escape);
            rig.write(" ");
        }
    }
}

#[test]
fn where_nothing_fits_enter_belongs_to_the_field() {
    let mut rig = rig(Host::Field);
    rig.write("@nobody");
    assert!(rows(&mut rig).is_empty());
    rig.named(Named::Enter);
    assert_eq!(rig.app.sent, 1);
    // A name that stands there already is no question either.
    let mut rig = with(Host::Field, vec![Mention::new("1", "Ben")]);
    rig.write("@Ben");
    assert!(rows(&mut rig).is_empty());
    let mut rig = with(Host::Field, Vec::new());
    rig.write("@");
    assert!(rows(&mut rig).is_empty());
    rig.named(Named::Enter);
    assert_eq!(rig.app.sent, 1);
}

#[test]
fn a_name_of_two_words_is_found_and_a_sentence_is_none() {
    for &host in HOSTS {
        let mut rig = rig(host);
        rig.write("@anna b");
        assert_eq!(rows(&mut rig), ["Anna Becker", "Anna Berg"], "{host:?}");
        rig.write("ut");
        assert!(rows(&mut rig).is_empty(), "{host:?}");
        let mut rig = self::rig(host);
        rig.write("@workshop");
        assert_eq!(rows(&mut rig), ["Anna Becker"], "{host:?}: by its detail");
    }
}

#[test]
fn an_input_method_has_the_keys_while_it_composes() {
    for &host in HOSTS {
        let mut rig = rig(host);
        rig.write("@");
        rig.send(Event::InputMethod(input_method::Event::Opened));
        compose(&mut rig, "ōt");
        assert!(rows(&mut rig).is_empty(), "{host:?}: its own list is open");
        rig.named(Named::Enter);
        assert!(rig.app.chose.is_empty(), "{host:?}");
        let mut rig = self::rig(host);
        rig.write("@");
        compose(&mut rig, "ō");
        compose(&mut rig, "");
        let done = input_method::Event::Commit("ō".into());
        rig.send(Event::InputMethod(done));
        assert_eq!(rows(&mut rig), ["Ben Ōta"], "{host:?}");
    }
}

#[test]
fn moving_the_caret_and_leaving_close_the_list() {
    for &host in HOSTS {
        let mut rig = rig(host);
        rig.write("a @an");
        rig.named(Named::ArrowLeft);
        assert!(rows(&mut rig).is_empty(), "{host:?}");
        rig.named(Named::ArrowRight);
        assert!(rows(&mut rig).is_empty(), "{host:?}: nobody typed");
        rig.write("n");
        assert!(!rows(&mut rig).is_empty(), "{host:?}");
        rig.send(Event::Window(window::Event::Unfocused));
        rig.operate(&mut Leave);
        rig.frame();
        assert!(rows(&mut rig).is_empty(), "{host:?}");
    }
}

/// Takes the keyboard away.
struct Leave;

impl iced_core::widget::Operation for Leave {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn iced_core::widget::Operation)) {
        visit(self);
    }

    fn focusable(
        &mut self,
        _: Option<&Id>,
        _: Rectangle,
        state: &mut dyn iced_core::widget::operation::Focusable,
    ) {
        state.unfocus();
    }
}

fn down(key: Key, text: Option<&str>) -> Event {
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: Physical::Unidentified(NativeCode::Unidentified),
        location: Location::Standard,
        modifiers: Modifiers::empty(),
        text: text.map(Into::into),
        repeat: false,
    })
}

/// All keys of a fast hand may come within one frame.
#[test]
fn enter_never_takes_a_name_for_older_letters() {
    for &host in HOSTS {
        let mut rig = rig(host);
        rig.write("@");
        let letter = down(Key::Character("b".into()), Some("b"));
        let enter = down(Key::Named(Named::Enter), None);
        rig.together(&[letter, enter.clone()]);
        rig.frame();
        assert_eq!(text(&rig), "@Ben Ōta ", "{host:?}");
        let sign = down(Key::Character("@".into()), Some("@"));
        rig.together(&[sign, enter]);
        rig.frame();
        assert_eq!(text(&rig), "@Ben Ōta @Joanna Lind ", "{host:?}");
        assert_eq!(rig.app.sent, 0);
    }
    // Where it belongs to nobody the field has it after all.
    let mut rig = rig(Host::Field);
    rig.write("@b");
    let letter = down(Key::Character("x".into()), Some("x"));
    rig.together(&[letter, down(Key::Named(Named::Enter), None)]);
    rig.frame();
    assert_eq!((text(&rig).as_str(), rig.app.sent), ("@bx", 1));
}

#[test]
fn a_program_that_searches_itself_is_asked() {
    let mut rig = with(Host::Field, Vec::new());
    rig.write("@an");
    assert_eq!(rig.app.asked, ["", "a", "an"]);
    assert!(rows(&mut rig).is_empty());
    // It knows better what fits.
    let found = vec![Mention::new("9", "Rosa"), Mention::new("2", "Anna Becker")];
    rig.app.answer = Some(("an".into(), found));
    rig.frame();
    assert_eq!(rows(&mut rig), ["Rosa", "Anna Becker"]);
    rig.write("n");
    // Until the next answer only those that still fit.
    assert_eq!(rows(&mut rig), ["Anna Becker"]);
    rig.named(Named::Enter);
    assert_eq!(rig.app.chose, ["2"]);
}

#[test]
fn names_that_come_later_leave_the_light_where_it_is() {
    let mut rig = rig(Host::Field);
    rig.write("@an");
    rig.named(Named::ArrowDown);
    rig.app.names.insert(0, Mention::new("7", "Anka"));
    rig.frame();
    rig.named(Named::Enter);
    assert_eq!(rig.app.chose, ["3"]);
}

#[test]
fn of_two_with_one_name_the_lit_one_is_meant() {
    let names = || {
        let one = |key| Mention::new(key, "Anna Berg").detail(key);
        vec![one("sales"), one("office")]
    };
    for &host in HOSTS {
        let mut rig = with(host, names());
        rig.write("@an");
        rig.named(Named::ArrowDown);
        // Something else changed in the window.
        rig.frame();
        rig.named(Named::Enter);
        assert_eq!(rig.app.chose, ["office"], "{host:?}");
    }
}

#[test]
fn others_that_come_after_the_choice_do_not_change_it() {
    for &host in HOSTS {
        let mut rig = rig(host);
        rig.write("@an");
        let said = rig.ask(down(Key::Named(Named::Enter), None));
        rig.carry_out(said);
        rig.app.names = vec![Mention::new("8", "Andrea"), Mention::new("9", "Anton")];
        rig.frame();
        rig.frame();
        assert_eq!(rig.app.chose, ["2"], "{host:?}");
        assert!(text(&rig).starts_with("@Anna Becker"), "{host:?}");
    }
}

#[test]
fn a_list_that_was_closed_stays_so_wherever_the_caret_was() {
    for &host in HOSTS {
        let mut rig = rig(host);
        rig.write("@an");
        rig.named(Named::Escape);
        rig.named(Named::Home);
        rig.named(Named::End);
        rig.write("n");
        assert!(rows(&mut rig).is_empty(), "{host:?}");
        // Marked and not marked any more.
        rig.press(Key::Named(Named::Home), Modifiers::SHIFT);
        rig.named(Named::End);
        rig.write("a");
        assert!(rows(&mut rig).is_empty(), "{host:?}");
        // A new sign in its place is another one.
        rig.press(Key::Character("a".into()), Modifiers::COMMAND);
        rig.named(Named::Delete);
        rig.write("@an");
        assert_eq!(rows(&mut rig).len(), 3, "{host:?}");
    }
}

#[test]
fn what_follows_an_enter_stays_behind_it() {
    let mut rig = rig(Host::Area);
    let letter = |one: &str| down(Key::Character(one.into()), Some(one));
    let enter = down(Key::Named(Named::Enter), None);
    rig.together(&[letter("@"), letter("x"), enter, letter("b"), letter("c")]);
    rig.frame();
    rig.frame();
    assert_eq!(text(&rig), "@x\nbc");
    // The same while the list is open.
    for &host in HOSTS {
        let mut rig = with(
            host,
            vec![Mention::new("1", "Anna"), Mention::new("2", "Ben")],
        );
        rig.write("@");
        let enter = down(Key::Named(Named::Enter), None);
        rig.together(&[letter("b"), enter, letter("x")]);
        rig.frame();
        rig.frame();
        assert_eq!(text(&rig), "@Ben x", "{host:?}");
    }
}

#[test]
fn a_screen_reader_hears_the_list_and_the_row() {
    for &host in HOSTS {
        let mut rig = rig(host);
        assert_eq!(node(&mut rig, "Text").info.state.expanded, None);
        rig.write("@an");
        let field = node(&mut rig, "Text");
        assert_eq!(field.info.state.expanded, Some(true), "{host:?}");
        let lit = of_role(&mut rig, Role::ListItem);
        let lit: Vec<_> = lit.iter().filter(|node| node.focused).collect();
        assert_eq!(lit.len(), 1, "{host:?}: {lit:?}");
        assert_eq!(lit[0].info.label, "Anna Becker");
        assert_eq!(lit[0].info.state.position, Some((1, 3)), "{host:?}");
    }
}

#[test]
fn ten_thousand_names_are_no_burden() {
    let names = (0..10_000).map(|at| Mention::new(at.to_string(), format!("Name {at:05}")));
    let mut rig = with(Host::Field, names.collect());
    let begin = std::time::Instant::now();
    rig.write("@name 0999");
    // Seven frames for each letter, and that without any optimisation.
    assert!(
        begin.elapsed() < Duration::from_secs(60),
        "{:?}",
        begin.elapsed()
    );
    assert_eq!(rows(&mut rig).len(), 10);
    rig.named(Named::ArrowUp);
    rig.named(Named::Enter);
    assert_eq!(rig.app.text, "@Name 09999 ");
}

#[test]
fn the_list_stays_in_a_narrow_window() {
    for &host in HOSTS {
        let mut rig = rig(host);
        rig.resize((160.0, 300.0));
        rig.write("Hello to @an");
        for row in of_role(&mut rig, Role::ListItem) {
            let (left, right) = (row.bounds.x, row.bounds.x + row.bounds.width);
            assert!(left >= 0.0 && right <= 160.0, "{host:?}: {:?}", row.bounds);
        }
        assert_eq!(rows(&mut rig).len(), 3, "{host:?}");
    }
}

#[test]
fn a_disabled_field_and_a_password_propose_nothing() {
    fn view(text: &String) -> Element<'_, Message> {
        let field = field("Text", text).on_input(Message::Typed).secret();
        let names = Suggestions::of(people());
        Window::new(Element::from(Mentions::new(field, '@', names))).into()
    }
    let update = |text: &mut String, message| {
        if let Message::Typed(typed) = message {
            *text = typed;
        }
        Task::none()
    };
    let mut rig = Rig::new(String::new(), view, update, (300.0, 300.0));
    rig.named(Named::Tab);
    rig.write("@an");
    assert_eq!(rig.app, "@an");
    assert!(of_role(&mut rig, Role::ListItem).is_empty());
}

#[cfg(feature = "html")]
mod in_the_editor {
    use super::*;
    use crate::rich::doc::{html_in, mentions::key_of};
    use crate::rich::edit::Move;

    /// "Hi @Anna Becker " with the caret at the end.
    fn named() -> Rig<App, Message> {
        let mut rig = rig(Host::Rich);
        rig.write("Hi @an");
        rig.named(Named::Enter);
        rig
    }

    fn keys(rig: &Rig<App, Message>) -> Vec<String> {
        let mentions = rig.app.rich.document().mentions();
        mentions.into_iter().map(|one| one.key).collect()
    }

    fn caret(rig: &Rig<App, Message>) -> usize {
        rig.app.rich.editor().selection().caret.offset
    }

    #[test]
    fn it_knows_who_is_meant() {
        let rig = named();
        let mentions = rig.app.rich.document().mentions();
        assert_eq!(mentions.len(), 1);
        assert_eq!(mentions[0].key, "2");
        assert_eq!(mentions[0].words, "@Anna Becker");
        assert_eq!(mentions[0].place, 3..15);
    }

    #[test]
    fn the_caret_goes_over_it() {
        let mut rig = named();
        rig.named(Named::ArrowLeft);
        assert_eq!(caret(&rig), 15);
        rig.named(Named::ArrowLeft);
        assert_eq!(caret(&rig), 3);
        rig.named(Named::ArrowRight);
        assert_eq!(caret(&rig), 15);
        rig.press(Key::Named(Named::ArrowLeft), Modifiers::SHIFT);
        assert_eq!(rig.app.rich.copy(true).as_deref(), Some("@Anna Becker"));
        // What is written in its place is a text again, and means nobody.
        rig.write("you");
        assert_eq!(text(&rig), "Hi you ");
        assert!(keys(&rig).is_empty());
    }

    #[test]
    fn it_goes_as_a_whole_and_comes_back_as_one() {
        for (steps, key) in [(0, Named::Backspace), (1, Named::Delete)] {
            let mut rig = named();
            rig.named(Named::ArrowLeft);
            for _ in 0..steps {
                rig.named(Named::ArrowLeft);
            }
            rig.named(key);
            assert_eq!(text(&rig), "Hi  ", "{key:?}");
            undo(&mut rig);
            assert_eq!(text(&rig), "Hi @Anna Becker ", "{key:?}");
            assert_eq!(keys(&rig), ["2"], "{key:?}");
        }
    }

    #[test]
    fn a_click_into_it_stands_beside_it_and_a_double_click_takes_all() {
        let mut rig = named();
        rig.picture(&Theme::Light, 1.0);
        let node = node(&mut rig, "@Anna Becker");
        assert_eq!(node.info.role, Role::Link);
        assert_eq!(
            node.info.state.value, None,
            "nobody can do anything with it"
        );
        rig.click(node.bounds.center());
        assert!([3, 15].contains(&caret(&rig)), "{}", caret(&rig));
        rig.click(node.bounds.center());
        let marked = rig.app.rich.copy(true);
        assert_eq!(marked.as_deref(), Some("@Anna Becker"));
    }

    #[test]
    fn it_is_copied_with_who_is_meant() {
        let mut rig = named();
        rig.press(Key::Character("a".into()), Modifiers::COMMAND);
        rig.press(Key::Character("c".into()), Modifiers::COMMAND);
        rig.named(Named::ArrowRight);
        rig.press(Key::Character("v".into()), Modifiers::COMMAND);
        assert_eq!(text(&rig), "Hi @Anna Becker Hi @Anna Becker ");
        assert_eq!(keys(&rig), ["2", "2"]);
    }

    #[test]
    fn it_is_no_link_and_no_word_to_correct() {
        let mut rig = named();
        rig.named(Named::ArrowLeft);
        let editor = rig.app.rich.editor();
        assert!(editor.link_here().is_none());
        assert!(editor.mention_here().is_some());
        let find = crate::find::Find::new("Becker");
        rig.app.rich.edit(|editor| {
            assert_eq!(editor.replace_all(&find, "Baker"), Some(0));
            assert!(editor.find_next(&find, false));
            editor.change_case(rich::edit::Case::Upper);
            editor.remove_link();
        });
        assert_eq!(rig.app.rich.copy(true).as_deref(), Some("@Anna Becker"));
        assert_eq!(keys(&rig), ["2"]);
        assert_eq!(text(&rig), "Hi @Anna Becker ");
    }

    /// Two lines are not enough for this name.
    #[test]
    fn up_and_down_go_past_one_over_several_lines() {
        let mut rig = with(
            Host::Rich,
            vec![Mention::new("1", "An endless name ".repeat(12).trim())],
        );
        rig.write("@an");
        rig.named(Named::Enter);
        let end = caret(&rig);
        rig.picture(&Theme::Light, 1.0);
        for _ in 0..8 {
            rig.named(Named::ArrowUp);
        }
        assert_eq!(caret(&rig), 0);
        for _ in 0..8 {
            rig.named(Named::ArrowDown);
        }
        assert!(caret(&rig) >= end - 1);
    }

    #[test]
    fn only_a_text_of_the_program_brings_mentions_along() {
        let mut rig = rig(Host::Rich);
        let odd = "Jö/1 %\"<";
        rig.app.names = vec![Mention::new(odd, "Anna")];
        rig.write("@an");
        rig.named(Named::Enter);
        let html = rig.app.rich.document().to_html();
        let (own, _) = html_in::with_mentions(&html, &|_| None);
        assert_eq!(own.mentions().len(), 1, "{html}");
        assert_eq!(own.mentions()[0].key, odd);
        let (foreign, _) = html_in::from_html(&html);
        assert!(foreign.mentions().is_empty());
        assert_eq!(foreign.to_text().trim(), "@Anna");
        assert_eq!(key_of("https://example.org"), None);
        assert_eq!(key_of("mention:"), None);
        assert_eq!(key_of("mention:%4"), None);
    }

    #[test]
    fn a_step_that_comes_too_late_changes_nothing() {
        let mut rig = rig(Host::Rich);
        rig.write("@anna");
        let late = |typed: &str| rich::Action::Mention {
            typed: typed.into(),
            words: "@Anna".into(),
            key: "2".into(),
        };
        assert!(rig.app.rich.act(late("@an")));
        assert_eq!(text(&rig), "@anna");
        assert!(rig.app.rich.act(late("@anna")));
        assert_eq!(text(&rig), "@Anna ");
        rig.app.rich.act(rich::Action::Delete(Move::Left));
        rig.app.rich.act(rich::Action::Delete(Move::Left));
        assert_eq!(text(&rig), "");
    }
}
