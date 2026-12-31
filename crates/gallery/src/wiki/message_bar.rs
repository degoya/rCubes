use iced::widget::column;
use rcubes::Element;
use rcubes::focus::Marked;
use rcubes::notice::{Bar, Kind, Notice};
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    CleanUp,
    More,
    Away,
}

#[derive(Default)]
struct App {
    open: bool,
    away: bool,
}

fn view(app: &App) -> Element<'_, Message> {
    let notices = [
        Notice::new(Kind::Info, "Information", "A new version is there."),
        Notice::new(Kind::Success, "Done", "All letters were sent."),
        Notice::new(Kind::Warning, "Warning", "The disk is almost full.")
            .action(Marked::parse("&Clean up"), Message::CleanUp),
    ];
    let bar = Bar::new(notices.into_iter().filter(|_| !app.away))
        .more(|count| format!("and {count} more"), app.open, Message::More)
        .close("Put away", Message::Away);
    column![bar, "Here is the page."]
        .spacing(space::MEDIUM)
        .into()
}

fn update(app: &mut App, message: Message) {
    match message {
        Message::CleanUp => println!("Something is cleaned up."),
        Message::More => app.open = !app.open,
        Message::Away => app.away = true,
    }
}

/// The bar of this program: low, with small buttons.
fn own_bar() -> look::MessageBar {
    let small = look::Button::new(iced::widget::button::text)
        .padding([4, 8])
        .text(12);
    look::MessageBar::new(
        |theme, _| iced::widget::container::bordered_box(theme),
        |theme, kind| match kind {
            Kind::Danger => theme.palette().danger,
            _ => theme.palette().primary,
        },
    )
    .padding([4, 12])
    .spacing(8.0, 4.0)
    .text(13)
    .icon(16)
    .button(small.clone())
    .more(small.clone())
    .close(Icon::Close, small.padding(4).icon(16, 0.0))
    .focus(look::Focus::Program)
}

fn folder_is_gone() -> Element<'static, Message> {
    let notice = Notice::new(Kind::Danger, "Folder", "The folder is not there any more.");
    Bar::new([notice.icon(Icon::Folder)])
        .close("Put away", Message::Away)
        .look(own_bar())
        .into()
}

// Below: only for the picture and the test.

use iced::Task;
use rcubes::icon::Icon;
use rcubes::look;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(open: bool) -> Rig<App, Message> {
    let height = if open { 206.0 } else { 146.0 };
    Rig::new(
        App { open, away: false },
        |app| framed(view(app)),
        |app, message| {
            update(app, message);
            Task::none()
        },
        (440.0, height),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("message-bar", || open(false));
    shoot.take("message-bar-open", || open(true));
}

#[test]
fn the_most_important_stands_first_and_the_others_open() {
    let mut rig = open(false);
    let shows = |rig: &mut Rig<App, Message>, words: &str| {
        rig.texts().iter().any(|(text, _)| text == words)
    };
    assert!(shows(&mut rig, "The disk is almost full."));
    assert!(!shows(&mut rig, "A new version is there."));
    let more = rig.find("and 2 more");
    rig.click(more);
    assert!(rig.app.open);
    rig.resize((440.0, 206.0));
    assert!(shows(&mut rig, "A new version is there."));
}

#[test]
fn with_a_look_the_program_has_the_keys_and_the_pointer_puts_it_away() {
    use iced::keyboard::key::Named;
    let mut rig = Rig::new(
        App::default(),
        |_| framed(folder_is_gone()),
        |app, message| {
            update(app, message);
            Task::none()
        },
        (440.0, 80.0),
    );
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(!rig.app.away);
    // Room round the example, the padding of the bar, and the cross.
    rig.click(iced::Point::new(
        440.0 - 16.0 - 12.0 - 12.0,
        16.0 + 4.0 + 12.0,
    ));
    assert!(rig.app.away);
}

#[test]
fn the_keyboard_puts_it_away_and_the_page_stays() {
    use iced::keyboard::key::Named;
    let mut rig = open(false);
    // The cross, "and 2 more", "Clean up": as they stand in a narrow bar.
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(rig.app.away);
    let left: Vec<_> = rig.texts().into_iter().map(|(text, _)| text).collect();
    assert_eq!(left, ["Here is the page."]);
}
