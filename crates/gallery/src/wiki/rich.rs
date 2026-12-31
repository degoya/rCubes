use iced::Task;
use iced::widget::column;
use iced::widget::operation::focus;
use rcubes::Element;
use rcubes::rich::doc::html_in::from_html;
use rcubes::rich::{Event, Rich, Words, editor, tools};
use rcubes::theme::space;
use rcubes::toolbar::toolbar;

struct State {
    text: Rich,
    /// Where the link goes that somebody wants to see.
    link: Option<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Text(Event),
    Tool(Event),
}

fn new(html: &str) -> State {
    // The second value says that it was too long and the end is missing.
    let (document, _) = from_html(html);
    State {
        text: Rich::new(document),
        link: None,
    }
}

fn view(state: &State) -> Element<'_, Message> {
    let tools = tools(&state.text, words(), |_| None, Message::Tool);
    column![
        toolbar("Formats", "More formats", tools),
        editor("Letter", &state.text)
            .on_event(Message::Text)
            .placeholder("Dear neighbours")
            .id("letter"),
    ]
    .spacing(space::SMALL)
    .into()
}

fn update(state: &mut State, message: Message) -> Task<Message> {
    let (event, next) = match message {
        Message::Text(event) => (event, Task::none()),
        // Whoever pressed a tool goes on writing.
        Message::Tool(event) => (event, focus("letter")),
    };
    match event {
        Event::Act(action) => _ = state.text.act(action),
        Event::Follow(link) => state.link = Some(link.target),
        // Event::Link, Event::Font and Event::Find ask for windows of the program.
        _ => {}
    }
    next
}

fn words() -> Words {
    Words {
        undo: "Undo".into(),
        redo: "Redo".into(),
        painter: "Copy format".into(),
        bold: "Bold".into(),
        italic: "Italic".into(),
        underline: "Underline".into(),
        strike: "Strikethrough".into(),
        superscript: "Superscript".into(),
        subscript: "Subscript".into(),
        clear: "Clear formats".into(),
        bullets: "Bullets".into(),
        numbers: "Numbers".into(),
        quote: "Quote".into(),
        outdent: "Indent less".into(),
        indent: "Indent more".into(),
        left: "Left".into(),
        center: "Centre".into(),
        right: "Right".into(),
        justify: "Justify".into(),
        link: "Link".into(),
    }
}

// Below: only for the picture and the test.

use iced::keyboard::Modifiers;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

const TEXT: &str = "<p>Dear neighbours,</p>\
<p>the <span style='color:#1a7f37'>garden</span> opens on <u>Saturday</u>. Please bring:</p>\
<ul><li>gloves<li>something to <span style='background:#fff3a3;color:#1f1f1f'>drink</span></ul>\
<p>There is a <a href='https://example.org/plan'>plan of the beds</a>.</p>";

fn open() -> Rig<State, Message> {
    Rig::new(new(TEXT), |state| framed(view(state)), update, (560.0, 290.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("rich", open);
    shoot.take("rich-hint", hinted);
}

/// A link that shows another address than its own.
fn with_hint(state: &State) -> Element<'_, Message> {
    let text = editor("Letter", &state.text).on_event(Message::Text);
    framed(text.hint(|link| {
        let goes = (link.target.clone(), false);
        vec![goes, ("The text says another address".to_owned(), true)]
    }))
}

/// The caret is in the link.
fn hinted() -> Rig<State, Message> {
    let text = "<p>See <a href='https://example.net/x'>example.org/plan</a></p><p></p><p></p>";
    let mut rig = Rig::new(new(text), with_hint, update, (400.0, 130.0));
    rig.named(Named::Tab);
    for _ in 0..8 {
        rig.named(Named::ArrowRight);
    }
    rig
}

#[test]
fn a_tool_changes_the_text_and_the_keyboard_stays_in_it() {
    let mut rig = open();
    rig.app = new("");
    let bold = rig.find(&rcubes::icon::Icon::Bold.glyph().to_string());
    rig.click(bold);
    rig.write("Hello");
    assert_eq!(rig.app.text.document().to_html(), "<div><b>Hello</b></div>");
}

#[test]
fn a_link_is_asked_for() {
    let mut rig = open();
    rig.app = new("<a href='https://example.org/'>here</a>");
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.press(iced::keyboard::Key::Named(Named::Enter), Modifiers::ALT);
    assert_eq!(rig.app.link.as_deref(), Some("https://example.org/"));
}
