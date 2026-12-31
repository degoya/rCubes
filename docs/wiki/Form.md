# Form

Fields that belong together, with rules for what may stand in them. What is wrong is said when somebody leaves the field or saves, not with the first letter, and it goes as soon as the value is right. Saving leads to the first fault.

| Light | Dark |
| --- | --- |
| ![Three fields and a choice. Below the password stands "Take 8 characters or more." with a sign, and the field has the keyboard, in light colours](pictures/form-light.png) | ![The same in dark colours](pictures/form-dark.png) |
| ![The same in high contrast](pictures/form-high-contrast.png) | ![The same in high contrast on light ground](pictures/form-high-contrast-light.png) |

Your program keeps its data as before, and one `Form` beside them. The rules are one function: for each field its key and what is wrong now, or `None`. It sees all of the data, so a rule can be about several fields.

```rust
use iced::Task;
use iced::widget::column;
use rcubes::Element;
use rcubes::float::Select;
use rcubes::focus::Window;
use rcubes::form::{Asked, Form, Submit};
use rcubes::input::field;
use rcubes::layout::{Buttons, over, question};
use rcubes::theme::space;

#[derive(Debug, Clone, Default, PartialEq)]
struct Account {
    name: String,
    password: String,
    again: String,
    kind: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Name,
    Password,
    Again,
    Kind,
}

/// What is wrong now, in the order of the fields.
fn rules(account: &Account) -> [(Key, Option<&'static str>); 4] {
    let name = account.name.trim().is_empty();
    let short = account.password.chars().count() < 8;
    let differs = account.password != account.again;
    [
        (Key::Name, name.then_some("Enter a name.")),
        (Key::Password, short.then_some("Take 8 characters or more.")),
        (Key::Again, differs.then_some("This is another password.")),
        (
            Key::Kind,
            account.kind.is_none().then_some("Choose a kind."),
        ),
    ]
}
```

Each control goes into a `part` of the form:

```rust
struct App {
    account: Account,
    form: Form<Key, Account>,
    /// The question before changes are lost.
    asks: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Name(String),
    Password(String),
    Again(String),
    Kind(&'static str),
    Left(Key),
    /// Whether the name is taken.
    Answer(Asked<Key>, bool),
    Save,
    Close,
    Discard,
    Stay,
}

fn view(app: &App) -> Element<'_, Message> {
    let App { account, form, .. } = app;
    let mut name = field("Name", &account.name)
        .on_input(Message::Name)
        .on_submit(Message::Save)
        .error(form.error(&Key::Name));
    if form.is_asked(&Key::Name) {
        name = name.help("Looking whether it is free …");
    }
    let password = field("Password", &account.password)
        .secret()
        .on_input(Message::Password)
        .on_submit(Message::Save)
        .error(form.error(&Key::Password));
    let again = field("Password again", &account.again)
        .secret()
        .on_input(Message::Again)
        .on_submit(Message::Save)
        .error(form.error(&Key::Again));
    let kind = Select::new("Kind", ["Reader", "Writer"], account.kind, Message::Kind)
        .placeholder("Kind of account");
    let page = column![
        form.part(&Key::Name, name, Message::Left(Key::Name)),
        form.part(&Key::Password, password, Message::Left(Key::Password)),
        form.part(&Key::Again, again, Message::Left(Key::Again)),
        // A select has no words of its own for what is wrong.
        form.part(&Key::Kind, kind, Message::Left(Key::Kind))
            .says_error(),
        Buttons::new()
            .accept("Save", Some(Message::Save))
            .cancel("Close", Message::Close),
    ];
    let page = page.spacing(space::MEDIUM).padding(space::LARGE);
    let ask = app.asks.then(|| {
        let buttons = Buttons::new()
            .danger("Discard the changes", Some(Message::Discard))
            .cancel("Go on editing", Message::Stay);
        question("Discard the changes?", "This account is not saved yet.").buttons(buttons)
    });
    Window::new(over(page, ask)).into()
}
```

The rules go with each step, so nothing can be forgotten:

```rust
fn update(app: &mut App, message: Message) -> Task<Message> {
    let App { account, form, .. } = app;
    match message {
        Message::Name(name) => {
            account.name = name;
            form.changed(&Key::Name, rules(account));
        }
        Message::Password(password) => {
            account.password = password;
            form.changed(&Key::Password, rules(account));
        }
        Message::Again(again) => {
            account.again = again;
            form.changed(&Key::Again, rules(account));
        }
        Message::Kind(kind) => {
            account.kind = Some(kind);
            form.changed(&Key::Kind, rules(account));
        }
        Message::Left(key) => {
            form.left(&key, rules(account));
            if key == Key::Name && form.error(&key).is_none() {
                let asked = form.ask(&key);
                return Task::perform(is_taken(account.name.clone()), move |taken| {
                    Message::Answer(asked.clone(), taken)
                });
            }
        }
        Message::Answer(asked, taken) => {
            // Somebody pressed Save meanwhile, so it goes on now.
            if form.answer(&asked, taken.then_some("Somebody has this name.")) {
                return update(app, Message::Save);
            }
        }
        Message::Save => match form.submit(rules(account)) {
            // Here the program would also save it.
            Submit::Ready => form.begin(account.clone()),
            Submit::Wrong(key) => return form.jump(&key),
            // `Submit::Waits`: a check is still running.
            _ => {}
        },
        Message::Close if form.is_changed(account) => app.asks = true,
        Message::Stay => app.asks = false,
        // Here the program would also close the window.
        Message::Close | Message::Discard => {
            app.asks = false;
            *account = form.saved().clone();
            form.begin(account.clone());
        }
    }
    Task::none()
}

/// Asks a server, for example.
async fn is_taken(name: String) -> bool {
    name == "Ada"
}
```

## Settings

| Call | What it does |
| --- | --- |
| `Form::new(data)` | A form in which nobody was yet, with the data as they are saved |
| `.changed(&key, rules)` | The value of a field is another one. What was said there goes if it is right. |
| `.left(&key, rules)` | Somebody has left the field. Now it is said what is wrong there, and at each field that somebody has left before. |
| `.submit(rules)` | Says all that is wrong. Gives `Submit::Ready`, `Submit::Wrong(key)` with the first field, or `Submit::Waits` while a slow check runs. |
| `.error(&key)` | What is to be said at a field now, for `Field::error` |
| `.jump(&key)` | A `Task` that gives the keyboard to the field and scrolls until all of it is in sight, with its label and its words |
| `.jump_in(window, &key)` | The same in one of several windows |
| `.is_changed(&data)` | Whether the data are others than the saved ones |
| `.saved()` | The saved data, to go back to them |
| `.begin(data)` | Begins again with these data as the saved ones: after saving, and after discarding |
| `.tell(&key, words)` | Says something that no rule can know, such as what came back from saving. It holds until the value changes. |
| `.take_back(&key)` | What `.tell(…)` or an answer has said there no longer holds, such as that a server could not be reached |
| `.part(&key, control, on_left)` | A `Part` round the control of a field. It sends `on_left` when the keyboard leaves it. |
| `.says_error()` of a `Part` | Says below the control what is wrong, for one that has no `.error(…)` itself, such as a checkbox or a [select](Select.md) |

## A slow check

Whether a name is taken only a server knows. The example above does it like this:

1. When the field is left and no rule finds a fault, `.ask(&key)` gives an `Asked`. It goes with the check. Until the answer comes `.is_asked(&key)` is true, so the view can say so.
2. The answer goes to `.answer(&asked, words)`, with `None` when all is right. It takes the place of the answer before, also where that was a fault. When the value has changed since then, nothing happens.
3. When somebody saves meanwhile, `submit` gives `Submit::Waits`. Then `.answer(…)` says `true`, and the program submits again.

Whoever presses Enter in the field has not left it, so nothing has asked yet. The server says it when the program saves; hand its words to `.tell(&key, words)` then, and `.jump(&key)`.

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab, Alt and a letter | leave the field, and what is wrong with it is said |
| Enter in a field | saves, with `.on_submit(message)` of the [field](Text-field.md) |

What is wrong is told with its control: it is `invalid`, and its description has the words. See [Accessibility](Accessibility.md).

## Take care

- Write the rules in the order of the fields. The first fault is the first one in that order. Of several rules for one field the first that finds something counts.
- A control has to have the keyboard to be left. Who only clicks a checkbox or a select hears what is wrong with it when the form is sent.
- While the button of the mouse is down nothing is said. Else the words would move the button away that somebody is just pressing.
- A [popover](Popover.md) or a dialog that opens from a control takes the keyboard, so the control is left. An open list, month or menu belongs to its control.
- A control that is disabled does not get the keyboard, so let no rule complain about it.
- The words are those from the last step. After another language is chosen, call `changed`, `left` or `submit` once more.
- The `Form` holds a copy of the saved data. Think of that when a password is among them.
