# Testing

`rcubes-test` opens your real view without a screen, presses real keys in it and finds what people cannot read. It knows iced but not `rcubes`, so it also tests windows without these blocks.

```rust
use iced::Task;
use iced::keyboard::key::Named;
use iced::widget::column;
use rcubes::access::{Role, tree};
use rcubes::focus::Window;
use rcubes::input::{self, field};
use rcubes::theme::{Colors, space};
use rcubes_test::{Element, Rig};

#[derive(Default)]
struct App {
    name: String,
    saved: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Name(String),
    Save,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Name(name) => app.name = name,
        Message::Save => app.saved = true,
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let save = (!app.name.is_empty()).then_some(Message::Save);
    let page = column![
        field("Name", &app.name).on_input(Message::Name),
        input::button("Save", save),
    ];
    Window::new(page.spacing(space::MEDIUM)).into()
}

#[test]
fn a_name_can_be_saved_with_the_keyboard() {
    let mut rig = Rig::new(App::default(), view, update, (400.0, 300.0));
    rig.named(Named::Tab);
    rig.write("Mia Example");
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(rig.app.saved);
}

#[test]
fn the_window_can_be_read_and_rests() {
    let mut rig = Rig::new(App::default(), view, update, (400.0, 300.0));
    let theme = Colors::LIGHT.theme("Light");
    let sizes = [(1280.0, 800.0), (640.0, 480.0)];
    assert_eq!(rig.misfits_in(&theme, &sizes), Vec::<String>::new());
    assert_eq!(rig.restless(), None);
}

#[test]
fn every_control_says_what_it_is() {
    let mut rig = Rig::new(App::default(), view, update, (400.0, 300.0));
    let controls = rig.result(tree()).expect("the controls");
    assert_eq!(controls[1].info.label, "Save");
    assert_eq!(controls[1].info.role, Role::Button);
    assert!(controls[1].info.state.disabled);
}
```

## What it finds

| Call | What it finds |
| --- | --- |
| `.misfits(&theme)` | text that is squeezed, cut off, outside of the window or below other text |
| `.misfits_in(&theme, &windows)` | the same for windows of several sizes, each at 100, 150 and 200 percent |
| `.restless()` | a window that asks to be drawn again although nothing happens |
| `pictures::compare(folder, &pictures)` | pictures that changed. `RCUBES_PICTURES=renew` writes them anew. |
| `lint::check(folder, &rules)` | in the source: controls without the keyboard, fields without a label, fixed colours |

Each one returns lines of text, only `.restless()` one text or `None`. A test asserts that there is nothing.

`misfits` does not see a long value or a long example in a field, nor a letter that no font has. It does not look at contrast, that does `weak()` of [`Colors`](Colours-and-themes.md).

The check of the source has to know the names that your program uses:

```rust
#[test]
fn the_source_keeps_the_rules() {
    use rcubes_test::lint::{Rules, check};

    let rules = Rules {
        // `choice` is a function of this program that puts a `Stop` round a control.
        stops: &["Stop", "choice"],
        labels: &["Stop::field", "Label"],
        colours: &["Rgb"],
    };
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    assert_eq!(check(folder.as_ref(), &rules), Vec::<String>::new());
}
```

| `Rules` | What it names |
| --- | --- |
| `stops` | what gives a control the keyboard and is put round it |
| `labels` | what draws the label of a field: round it, or at most three lines above it |
| `colours` | what makes a fixed colour, besides the `Color` of iced |

## Using the window

| Call | What it does |
| --- | --- |
| `.named(Named::Tab)`, `.press(key, modifiers)`, `.write("words")` | keys |
| `.find("words")` | the middle of a text in sight, for `.click(point)`. It needs the whole text, and the test fails when it is not there. |
| `.click(point)`, `.point(point)`, `.wheel(point, lines)` | the mouse |
| `.weight(&theme, "words")` | how bold a text is drawn: 400 for the usual, 700 for bold |
| `.interaction()` | what the pointer looks like where it is, such as a hand |
| `.texts()` | all texts in sight with their places |
| `.result(tree())` | what every control says about itself |
| `.picture(&theme, scale)` | the size and the dots of the window. With a name they are a `Picture` for `pictures::compare`. |
| `.unroll()` | makes the window so high that nothing has to be scrolled, and says whether that worked |
| `load_font(bytes)` | a font of your program. For the icons: `load_font(rcubes::icon::FONT)` |

## Take care

- `Rig::new` takes an `update` that returns a `Task`. When yours returns nothing, end it with `Task::none()` as above.
- The tests draw with their own font and without a graphics card, so a picture is the same on every machine. Your program may look a little different.
- A letter is held with Alt, and on a Mac with Ctrl+Option. A test that always presses Alt fails there.
- For Ctrl take `Modifiers::COMMAND`, which is Cmd on a Mac. What goes over whole words or to the ends of a text is Option there.
- `Chord::shown` gives signs on a Mac, such as `⌘F`. For a picture that is the same on every system use `Chord::words`.
- A dialog takes no click for 0.4 seconds after it opened. A test that clicks in it has to wait. With `.unasked()` it also has to wait before its first key.
- A field with the focus is no window at rest, because its caret blinks.
- Tasks that wait, for example for the network, do not run to their end here.
