# Drawn keys

Shortcuts that look like keys, in a text, a tooltip and a menu, and a list of the keys that are possible next.

| Light | Dark |
| --- | --- |
| ![A sentence with Ctrl, S and K drawn as keys, and a tooltip with the same keys, in light colours](pictures/drawn-keys-light.png) | ![The same in dark colours](pictures/drawn-keys-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/drawn-keys-high-contrast.png) | ![The same in light high contrast](pictures/drawn-keys-high-contrast-light.png) |

```rust
use iced::widget::column;
use rcubes::Element;
use rcubes::float::Tooltip;
use rcubes::input;
use rcubes::shortcut::{Chord, Keys, NextKeys};
use rcubes::theme::space;

#[derive(Debug, Clone)]
enum Message {
    Save,
}

fn view(is_after_ctrl_k: bool) -> Element<'static, Message> {
    let save = input::button("Save", Some(Message::Save));
    let page = column![
        Keys::new("Press `Ctrl+S` to save, and `Ctrl+K, S` to save all."),
        Tooltip::new(save, "Saves the letter `Ctrl+S`").drawn_keys(),
    ];
    // Round the content of the window.
    NextKeys::new(
        page.spacing(space::MEDIUM),
        "After Ctrl+K",
        is_after_ctrl_k.then(next),
    )
    .into()
}

/// What is possible after the first keys, and what it does.
fn next() -> Vec<(String, String)> {
    let all = [("S", "Save all"), ("W", "Close all"), ("Ctrl+T", "Choose a theme")];
    all.map(|(keys, does)| (keys.to_owned(), does.to_owned())).into()
}
```

What stands between two backticks is a shortcut. Two backticks beside each other are one that is meant. Whoever cannot see the keys hears the words without the marks.

[`Chord::shown`](Shortcut.md) gives the words that suit the system, `Ctrl+S` or on a Mac `⌘S`:

```rust
/// A shortcut that the program keeps, in words that suit the system.
fn hint(chord: &Chord) -> Keys {
    Keys::new(format!("Press `{}` to save.", chord.shown(|_key| None)))
}
```

## Keys that are possible next

For shortcuts of several steps, such as Ctrl+K and then S. `NextKeys` goes round the content of the window, and the list stands at its lower edge:

| Light | Dark |
| --- | --- |
| ![A list at the lower edge of the window: S saves all, W closes all, Ctrl+T chooses a theme, in light colours](pictures/next-keys-light.png) | ![The same in dark colours](pictures/next-keys-dark.png) |

It takes no key, no click and no focus. The next key takes it away, also one that means nothing, and so does a click or another window. Shift, Ctrl and Alt alone do not.

## Settings

| Call | What it does |
| --- | --- |
| `Keys::new(words)` | A text with keys in it. It has the colour of the text around it and breaks into lines. |
| `.size(size)`, `.font(font)` | The size and the font of the words. The keys are a little smaller. |
| `Tooltip::drawn_keys()` | The same marks in the words of a [Tooltip](Tooltip.md) |
| `Menu::drawn_keys()`, `MenuBar::drawn_keys()` | The keys of the entries of a [Menu](Menu.md) or a [Menu bar](Menu-bar.md), without marks |
| `NextKeys::new(content, label, keys)` | `keys` are pairs of a shortcut and what it does, or `None`. The label stands above them. |

## Take care

- Your program knows the shortcuts and the steps. After the first keys it gives in what is possible, and `None` when that is over. The same list shows again only after a `None`.
- The list has as many columns as it needs. When the window is too small for all, `…` stands at the end. Longer words are shortened.
- A plus between two names divides keys, a comma with a space divides steps. The signs `⌃⌥⇧⌘` are keys of their own.
