# Range

A slider with two ends, such as a lowest and a highest price.

| Light | Dark |
| --- | --- |
| ![Price from €20 to €65, the second knob has the focus. Below it Glow from 80 to 30 %, its second knob is a ring and a dot stands between both](pictures/range-light.png) | ![The same in dark colours](pictures/range-dark.png) |

```rust
use iced::widget::column;
use rcubes::Element;
use rcubes::input;
use rcubes::theme::space;

struct Filter {
    price: [f64; 2],
    /// From the first to the second, back and forth.
    glow: [f64; 2],
    /// Where the glow is now.
    now: f64,
    saved: [f64; 2],
}

#[derive(Debug, Clone)]
enum Message {
    Price([f64; 2]),
    Glow([f64; 2]),
    Done,
}

fn view(filter: &Filter) -> Element<'_, Message> {
    let names = ["Lowest price", "Highest price"];
    let euros = |value: f64| format!("€{value}");
    let price = input::range("Price", names, filter.price, 0.0..=100.0, euros)
        .step(5.0)
        .fine(1.0)
        .usual([0.0, 100.0])
        .on_change(Message::Price)
        .on_end(Message::Done);
    // The ends have a direction, so the second one is a ring.
    let names = ["Glow at the start", "Glow at the end"];
    let percent = |value: f64| format!("{value}\u{a0}%");
    let [from, to] = filter.glow;
    let glow = input::range("Glow", names, filter.glow, 0.0..=100.0, percent)
        .crossing()
        .now(Some(filter.now))
        .shows(format!("{from} → {to}\u{a0}%"))
        .on_change(Message::Glow);
    column![price, glow].spacing(space::LARGE).into()
}

fn update(filter: &mut Filter, message: Message) {
    match message {
        // Also in the middle of a drag.
        Message::Price(price) => filter.price = price,
        Message::Glow(glow) => filter.glow = glow,
        // Once after it: here a program writes its settings.
        Message::Done => filter.saved = filter.price,
    }
}
```

Without `.on_change(message)` it is disabled.

## Settings

| Call | What it does |
| --- | --- |
| `input::range(label, names, values, limits, words)` | A `Range` under its label. `names` are the two ends for those who cannot see them, `words` says a value, such as "€20". |
| `.step(size)`, `.fine(size)` | How far one step goes, 1 without a call, and how far with Shift |
| `.usual(values)` | What a double click brings back, and Delete for its end |
| `.shows(words)` | The words at the right, in place of both values with a dash |
| `.crossing()` | The ends have a direction and may pass each other. The second knob is a ring. |
| `.now(value)` | A dot at the value that is there now, for something that moves between both ends |
| `.on_change(message)` | What is sent with both values whenever one is new, also in the middle of a drag |
| `.on_end(message)` | What is sent once after a change, as with a [slider](Slider.md) |
| `.ids(ids)` | The names of both ends for `focus` of iced |
| `.density(Density)`, `.width(Length)` | As with a slider |
| `.look(look::Range)` | Your own colours and sizes. Only the line then, without label and words, see [Look of your program](Look-of-your-program.md) |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the next and the previous control; each end is one |
| The keys of a [slider](Slider.md) | move the end with the focus, as far as the other one |
| The same with Ctrl, on a Mac Command | move both ends, which keep their distance |
| Ctrl+Delete, on a Mac Command+Delete | brings back both usual values |
| Alt and the letter of the label, on a Mac Ctrl+Option | leads to the first end |

A drag takes one end, or both when it begins between them. A click on the line brings the closer end there. When both lie at one place, the way of the drag says which one goes. The wheel moves both. A finger does the same as the mouse.

## Take care

- Without `.crossing()` the first value is never above the second one. When your program gives them the other way round, they are shown in order.
- The wheel over a range changes its values and does not scroll the page.
- `.on_end(message)` also comes when Tab goes from one end to the other, so these are two things to undo.
