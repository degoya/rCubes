# Row of buttons

The buttons of a dialog or a form. `Buttons` knows their order, so the program does not have to.

| Light | Dark |
| --- | --- |
| !["Help" at the left; "Save", "Cancel" and "Apply" at the right, in light colours](pictures/row-of-buttons-light.png) | ![The same row in dark colours](pictures/row-of-buttons-dark.png) |

```rust
use rcubes::Element;
use rcubes::layout::Buttons;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Help,
    Apply,
    Cancel,
    Save,
}

fn view(changed: &bool) -> Element<'_, Message> {
    // In any order: the row knows where each one stands.
    Buttons::new()
        .apart("Help", Some(Message::Help))
        // Without a message it is disabled.
        .apply("Apply", changed.then_some(Message::Apply))
        .cancel("Cancel", Message::Cancel)
        .accept("Save", Some(Message::Save))
        .into()
}
```

Where one line is too narrow, the answers stay at the right and the others get a line of their own:

| Light | Dark |
| --- | --- |
| !["Save", "Cancel" and "Apply" above "Help", in light colours](pictures/row-of-buttons-narrow-light.png) | ![The same two lines in dark colours](pictures/row-of-buttons-narrow-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `Buttons::new()` | A row without a button |
| `.accept(words, message)` | What the window is for, such as "Save". It is the main button. |
| `.danger(words, message)` | The same where something is lost. The button is red, and a [dialog](Dialog.md) opens with the focus on the safe answer. |
| `.other(words, message)` | One more answer, such as "Don't save". It can be called several times. |
| `.cancel(words, message)` | Leaves everything as it is. In a dialog without a cross, Escape does the same. |
| `.apply(words, message)` | Does it and leaves the window open |
| `.apart(words, message)` | What is no answer, such as "Help". It stands at the left and can be called several times. |
| `.density(Density)` | The height, see [Distances and density](Distances-and-density.md) |

Without a message (`None`) a button is disabled. Only Cancel always has one.

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the next and the previous button, the answers first; disabled ones are passed over |
| Left, Right | go to the next one too, and round the end |
| Up, Down | go to the nearest one of the next line, when there are several lines |
| Space, Enter | press it |
| Alt and a letter, on a Mac Ctrl+Option | press it, when its words mark a letter: `Marked::parse("&Save")` |

## Take care

- The order is that of Windows, on every system: the deed first, then Cancel, then Apply.
- The words of `.danger(…)` name the deed: "Delete the folder", not "OK".
- The last call of `.accept(…)` or `.danger(…)` counts, a row has only one of them.
- The safe answer is Cancel, else the last one of `.other(…)`. With neither of them the focus begins on the red button.
- `Buttons` takes the whole width of its room.
- Outside of a dialog Enter and Escape do nothing for the row while the focus is elsewhere.
