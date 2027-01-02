# Checkbox, radio buttons, switch

A checkbox is on or off and counts once it is confirmed, a switch counts at once, and radio buttons choose one of a few.

| Light | Dark |
| --- | --- |
| ![A checkbox for everything with a dash, one with a tick and an empty one below it, two radio buttons with the focus round both, and a switch that is on](pictures/checkbox-radio-switch-light.png) | ![The same in dark colours](pictures/checkbox-radio-switch-dark.png) |

```rust
use iced::widget::{column, container};
use rcubes::Element;
use rcubes::input::{self, Check};
use rcubes::theme::space;

struct Backup {
    pictures: bool,
    letters: bool,
    rhythm: Option<Rhythm>,
    at_night: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Rhythm {
    Daily,
    Weekly,
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    All(bool),
    Pictures(bool),
    Letters(bool),
    Rhythm(Rhythm),
    AtNight(bool),
}

fn view(backup: &Backup) -> Element<'_, Message> {
    let (pictures, letters) = (backup.pictures, backup.letters);
    let all = match (pictures, letters) {
        (true, true) => Check::On,
        (false, false) => Check::Off,
        _ => Check::Mixed,
    };
    let parts = column![
        input::checkbox("Pictures", pictures, Some(Message::Pictures(!pictures))),
        input::checkbox("Letters", letters, Some(Message::Letters(!letters))),
    ];
    let rhythms = [
        (Rhythm::Daily, "Every day"),
        (Rhythm::Weekly, "Every week"),
    ];
    let at_night = Message::AtNight(!backup.at_night);
    column![
        input::checkbox("Everything", all, Some(Message::All(all != Check::On))),
        container(parts).padding([0.0, space::HUGE]),
        input::radio("How often", rhythms, backup.rhythm).on_choose(Message::Rhythm),
        input::switch("Only at night", backup.at_night, Some(at_night)),
    ]
    .spacing(space::SMALL)
    .into()
}
```

The program keeps what is on. Each message says what is wanted, and the next view shows it.

Without a message they are disabled. Then they have no fill, pale words and a dotted edge, and still show what is on:

| Light | Dark |
| --- | --- |
| ![Disabled checkboxes, radio buttons and switches with dotted edges](pictures/checkbox-radio-switch-disabled-light.png) | ![The same in dark colours](pictures/checkbox-radio-switch-disabled-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `checkbox(words, on, message)` | A box before its words. `on` is a `bool` or a `Check`. `None` as the message disables it. |
| `switch(words, on, message)` | A switch before its words. `None` as the message disables it. |
| `Check` | `On`, `Off` or `Mixed`, for a checkbox that stands for several of which only some are on |
| `radio(label, options, chosen)` | A group below its label. Each option is a value and its words. `None` as `chosen`: nothing is chosen yet. |
| `.on_choose(message)` | For a `Radio`: what is sent with the new value. Without it the group is disabled. |
| `.bare()` | For a `Radio` or a `Tick`: leaves the words out, because your program shows them elsewhere. A screen reader still says them. |
| `.beside(spacing)` | For a `Radio`: the options stand beside each other |
| `.apart()` | For a `Radio`: gives each option on its own, to put them where you want, such as with a field below each. They stay one group for the keyboard. Your program shows the label |
| `.id(Id)` | For a `Radio`: the name for `focus` of iced |
| `.stop()` | For a `Tick`, which is what `checkbox` and `switch` make: the `Stop` round it, to give it an `id` or a description |
| `.name(name)` | For a `Tick` without words, such as one in a row of a list: its name for a screen reader. Nobody sees it. |
| `.width(width)` | For a `Tick`: how wide it is, else as its words. With `Fill` a click counts on the whole row. |
| `.look(look::Tick)`, `.look(look::Radio)` | Your own style and distances, see [Look of your program](Look-of-your-program.md) |
| `.density(Density)` | The height of each line, see [Distances and density](Distances-and-density.md) |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the next and the previous one; a group of radio buttons is one stop, disabled ones are passed over |
| Space | switches a checkbox or a switch; in a group without a choice it takes the first |
| Down or Right, Up or Left | choose the next and the previous radio button, and stop at the ends |
| Alt and a letter, on a Mac Ctrl+Option | switches a checkbox or a switch, and leads to a group, when the words mark a letter: `Marked::parse("&Pictures")`, see [Keyboard and focus](Keyboard-and-focus.md) |

A click on the words does the same as one on the mark. Enter does nothing here.

## Take care

- The program decides what a click on `Check::Mixed` does. In the example it turns everything on.
- A choice cannot be taken back in a group. Where that is wanted, add an option such as "Never".
- One radio button alone cannot be disabled, only the whole group. Its label keeps its colour then.
- When the words of a checkbox or a switch change, or its `.name(name)` if it has one, it counts as another one and loses the focus. Then it needs an `id` on its `.stop()`. The same holds for the label of a group and its `.id(Id)`.
- A `.name(name)` says what the box is for, not whether it is on: `Choose Blues`, not `Remove Blues` once it is chosen. A letter for Alt comes from the words, never from the name.
- In a row of a list use `.width(Fill)` only where the whole row shall switch: a click beside the words no longer chooses the row then. In a page that scrolls, a finger that starts on the box does not scroll the page.
- For many options a [select](Select.md) takes less room.
