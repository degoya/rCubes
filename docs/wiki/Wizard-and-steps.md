# Wizard and steps

A wizard leads through a task, one page after the other. It shows which step it is, says what is still missing, and has the buttons that lead on and back.

| Light | Dark |
| --- | --- |
| ![The second of three steps, with a checkbox and the buttons "Back", "Next" and "Cancel"](pictures/wizard-light.png) | ![The same in dark colours](pictures/wizard-dark.png) |

```rust
use rcubes::Element;
use rcubes::input::{self, field};
use rcubes::layout::{Step, steps, wizard};

#[derive(Default)]
struct Album {
    step: usize,
    name: String,
    sorted: bool,
    made: bool,
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    To(usize),
    Name(String),
    Sorted(bool),
    Make,
    Cancel,
}

const NAMES: [&str; 3] = ["Name", "Options", "Check"];

fn view(album: &Album) -> Element<'_, Message> {
    let all = NAMES.into_iter().enumerate().map(|(at, name)| {
        // Only what is done leads back, so each step can have its message.
        let step = Step::new(name).on_press(Message::To(at));
        if at < album.step {
            step.done("done")
        } else {
            step
        }
    });
    let place = format!("Step {} of {}", album.step + 1, NAMES.len());
    let all = steps("New album", all, album.step, place);

    let (heading, page): (_, Element<'_, Message>) = match album.step {
        0 => {
            let name = field("Name of the album", &album.name).on_input(Message::Name);
            ("What is it called?", name.into())
        }
        1 => {
            let sorted = input::checkbox(
                "Sort the pictures by day",
                album.sorted,
                Some(Message::Sorted(!album.sorted)),
            );
            ("How shall it look?", sorted.into())
        }
        _ => ("Is this right?", album.name.as_str().into()),
    };
    let missing = album.name.is_empty().then(|| "Enter a name.".to_owned());

    let back = album.step.checked_sub(1).map(Message::To);
    let shown = wizard(all, page)
        .heading(heading)
        .missing(missing)
        .back("Back", back)
        .cancel("Cancel", Message::Cancel)
        .height(Some(150.0));
    if album.step + 1 < NAMES.len() {
        let next = Message::To(album.step + 1);
        shown.next("Next", Some(next)).into()
    } else {
        shown.finish("Make the album", Some(Message::Make)).into()
    }
}

fn update(album: &mut Album, message: Message) {
    match message {
        Message::To(step) => album.step = step,
        Message::Name(name) => album.name = name,
        Message::Sorted(sorted) => album.sorted = sorted,
        Message::Make => album.made = true,
        Message::Cancel => *album = Album::default(),
    }
}
```

While something is missing, Next is disabled and the words above the buttons say why:

| Light | Dark |
| --- | --- |
| ![The first step with an empty field, "Enter a name." and "Next" with a dotted edge](pictures/wizard-missing-light.png) | ![The same in dark colours](pictures/wizard-missing-dark.png) |

Without room for all steps, only the words for the place stand there:

| Light | Dark |
| --- | --- |
| !["Step 2 of 3" above the page](pictures/wizard-narrow-light.png) | ![The same in dark colours](pictures/wizard-narrow-dark.png) |

In a dialog it is `wizard.dialog("New album").close("Close", Message::Cancel)`, for `over` as every [dialog](Dialog.md).

## Settings

| Call | What it does |
| --- | --- |
| `wizard(steps, page)` | A `Wizard` with the page of the step that shows |
| `.heading(words)` | What the page asks. Without a call it is the name of the step. |
| `.at_left()` | The steps stand at the left, and above the page where the room is narrow or low |
| `.back(words, message)` | The button to the step before. Without a message (`None`) it is disabled. |
| `.next(words, message)` | The button to the next step. Leave it out on the last page. |
| `.finish(words, message)` | The button that does it. On a page with Next it stands behind that, for a task that can end early. |
| `.cancel(words, message)` | Leaves everything as it is. In a dialog Escape does the same. |
| `.missing(words)` | What is missing, or `None`. With words Next and Finish are disabled. |
| `.height(height)` | How high every page is, 260 without a call. A longer one scrolls. With `None` each is as high as its content, and the buttons move. |
| `.density(Density)` | The height of the buttons and the steps, see [Distances and density](Distances-and-density.md) |
| `.dialog(title)` | The wizard as a [dialog](Dialog.md), 640 wide |
| `.look(look::Wizard)` | The buttons and habits of your program, see [Look of your program](Look-of-your-program.md) |

## Steps alone

The row of steps can stand alone, too, such as above an order:

| Light | Dark |
| --- | --- |
| ![Four steps: one with a tick, one with an exclamation mark, the third filled, the last a number](pictures/steps-light.png) | ![The same in dark colours](pictures/steps-dark.png) |
| ![The same in high contrast](pictures/steps-high-contrast.png) | ![The same in high contrast on light ground](pictures/steps-high-contrast-light.png) |

```rust
/// Steps alone, one of them with a fault.
fn order<'a>() -> Element<'a, Message> {
    let all = [
        Step::new("Address").done("done"),
        Step::new("Payment").fault("The card has expired"),
        Step::new("Delivery"),
        Step::new("Confirm"),
    ];
    steps("Order", all, 2, "Step 3 of 4").into()
}
```

| Call | What it does |
| --- | --- |
| `steps(label, all, now, place)` | `Steps` with a name for all of them, the one that shows, counted from 0, and that place in words |
| `.upright()` | Below each other |
| `.density(Density)` | The height of a step |
| `Step::new(name)` | One that is to come |
| `.done(word)` | It is done and has a tick. The word is [told](Accessibility.md) and does not show. |
| `.fault(words)` | Something is wrong. The words say what, in a hint. |
| `.on_press(message)` | Leads back to it, once it is done or has a fault |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go through the page, then to the buttons, then to the steps that lead back |
| Enter on the heading | goes on, as the main button does |
| Left, Right | go between the buttons, and between the steps that lead back |
| Space, Enter | press what has the focus |
| Escape, in a dialog | does the same as the cross, else as Cancel |

When the step changes, the focus goes to the first control of the new page. A page that is only to be read has its heading for that.

## Take care

- Your program keeps the step and everything that is typed. So it is still there when somebody goes back.
- Enter in a field does nothing by itself. Give the field an `.on_submit(message)` when it shall lead on, and only while nothing is missing.
- Steps, buttons and what is missing always have their room, and the page scrolls between them. In a window lower than about 300 points nothing is left for it. Give your window a smallest size.
- Two wizards at one place need steps with different labels, or the second one counts as the first.
- When the name of the step that shows changes, it counts as another page: it begins at its top and takes the focus.
- For 0.4 seconds after a step it takes no click. The second click of a double click would else turn on once more, or finish. A test that clicks has to wait for that long.
