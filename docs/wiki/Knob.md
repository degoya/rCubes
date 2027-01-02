# Knob

A knob sets a value of which the size counts more than the digits, as a [slider](Slider.md) does. It needs less room, so many of them stand beside each other, as on a device for sound.

| Light | Dark |
| --- | --- |
| ![Two knobs named Mix and Balance, the first one with the focus](pictures/knob-light.png) | ![The same in dark colours](pictures/knob-dark.png) |

It is drawn with the canvas of iced. A program that has no knob need not build that, so it is a feature:

```toml
rcubes = { version = "0.15", features = ["knob"] }
```

```rust
use rcubes::Element;
use rcubes::input::{self, Numbers, Separators};

struct Echo {
    mix: f64,
    balance: f64,
    saved: (f64, f64),
    off: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Mix(f64),
    Balance(f64),
    Done,
}

fn view(echo: &Echo) -> Element<'_, Message> {
    let numbers = Numbers::new(Separators::ENGLISH).units(&["%"]);
    let percent = |value| format!("{}\u{a0}%", numbers.write(value));
    let mut mix = input::knob("Mix", echo.mix, 0.0..=100.0, percent(echo.mix))
        .usual(35.0)
        .typed("Mix in percent", numbers)
        .on_end(Message::Done);
    // The arc begins in the middle, and the value cannot be typed.
    let words = percent(echo.balance);
    let mut balance = input::knob("Balance", echo.balance, -100.0..=100.0, words)
        .step(5.0)
        .fine(1.0)
        .usual(0.0)
        .zero(0.0)
        .on_end(Message::Done);
    if !echo.off {
        // Without it they are disabled.
        mix = mix.on_change(Message::Mix);
        balance = balance.on_change(Message::Balance);
    }
    // Beside each other where each has 100 points of room.
    input::knobs([mix.into(), balance.into()], 100.0)
}

fn update(echo: &mut Echo, message: Message) {
    match message {
        // Also in the middle of a drag.
        Message::Mix(mix) => echo.mix = mix,
        Message::Balance(balance) => echo.balance = balance,
        // Once after it: here a program writes its settings.
        Message::Done => echo.saved = (echo.mix, echo.balance),
    }
}
```

Without `.on_change(message)` it is disabled. In place of the cap there is a ring of dots then:

| Light | Dark |
| --- | --- |
| ![Both knobs are grey, with a ring of dots](pictures/knob-disabled-light.png) | ![The same in dark colours](pictures/knob-disabled-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `knob(label, value, range, words)` | A `Knob` below its label. The words say the value and stand below it. |
| `.step(size)` | How far one step goes, 1 without a call |
| `.fine(size)` | How far one step goes while Shift is held, as far as without Shift when there is no call |
| `.usual(value)` | What a double click and Delete bring back |
| `.zero(value)` | Where the arc begins, such as the middle for a balance. Without a call it begins at the lowest value. |
| `.typed(name, Numbers)` | The value below the knob is a field with this name, to type a number. How a number is written and which units it may have say the `Numbers` of the [number field](Number-field.md). |
| `.on_change(message)` | What is sent with each new value, also in the middle of a drag |
| `.on_end(message)` | What is sent once after a change: when the hand lets go, with a typed number, or half a second after the last key or turn of the wheel. Good for saving, and for one step to undo. |
| `.id(Id)` | The name for `focus` of iced |
| `.size(points)` | How wide the knob is, 72 without a call |
| `.bare()` | Only the knob, when the program shows the label and the value in its own way |
| `.look(look::Knob)` | The colours and habits of your program, see [Look of your program](Look-of-your-program.md) |
| `knobs(knobs, least)` | Puts them beside each other, at most four, and into more rows where one would have less room than `least` |
| `knob_grid(count, width, least)` | Only the calculation for it: how many lie in a row, and the room of each |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the next and the previous control; a disabled knob is passed over |
| Up or Right, Down or Left | one step more, one step less; with Shift a fine one |
| Page up, Page down | about a tenth of the way |
| Home, End | the lowest and the highest value |
| Delete | the usual value, if there is one |
| Alt and a letter, on a Mac Ctrl+Option | leads to it, when the label marks a letter: `Marked::parse("&Mix")`, see [Keyboard and focus](Keyboard-and-focus.md) |
| Enter, in the field | takes the number that was typed; Tab does it, too |
| Escape, in the field | drops it |

With the mouse or a finger, a drag up makes it more and a drag down less; 200 points are the whole way, wherever the pointer goes meanwhile. With Shift it needs ten times as many and goes in fine steps. The wheel goes in steps while the pointer is over the knob.

## Take care

- `.on_end(message)` does not come when the knob leaves the view before. Save there, too.
- The field for a number is as wide as the knob. Longer words need a larger `.size(points)`.
- A typed number outside of the range becomes the lowest or the highest value. What is no number changes nothing.
- A click or a drag does not give it the focus, it even takes the focus from what had it. The keys work after Tab or its letter.
- When the label changes, it counts as another knob and loses the focus. Then it needs an `.id(Id)`.
- The wheel over a knob changes its value and does not scroll the page. On a long page somebody may do that by accident.
