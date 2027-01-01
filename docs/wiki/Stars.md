# Stars

Stars to rate something, or to show how it was rated.

| Light | Dark |
| --- | --- |
| ![Three and a half of five stars, with the focus](pictures/stars-light.png) | ![The same in dark colours](pictures/stars-dark.png) |
| ![The same in light colours with high contrast](pictures/stars-high-contrast-light.png) | ![The same in dark colours with high contrast](pictures/stars-high-contrast.png) |

```rust
use rcubes::Element;
use rcubes::input;
use rcubes::theme::Rgb;

struct Song {
    stars: f64,
    /// What all listeners gave.
    average: f64,
}

#[derive(Debug, Clone)]
enum Message {
    /// 0 when somebody takes the stars back.
    Rated(f64),
}

fn view(song: &Song) -> Element<'_, Message> {
    input::stars("Rating", song.stars, format!("{} of 5", song.stars))
        .halves()
        .on_change(Message::Rated)
        .into()
}

fn update(song: &mut Song, message: Message) {
    match message {
        Message::Rated(stars) => song.stars = stars,
    }
}
```

The program keeps the number and says it in words: they stand beside the stars, and a screen reader says them. Without `.on_change(message)` the stars are disabled:

| Light | Dark |
| --- | --- |
| ![Grey stars in a dotted frame](pictures/stars-disabled-light.png) | ![The same in dark colours](pictures/stars-disabled-dark.png) |

## Only shown

With `.read_only()` they are a picture with a value, and the keyboard passes them over. Any value fits and is drawn to the nearest half.

| Light | Dark |
| --- | --- |
| ![Small golden stars for 4.3](pictures/stars-average-light.png) | ![The same in dark colours](pictures/stars-average-dark.png) |

```rust
/// Only shown, in another colour, and small enough for a list.
fn average(song: &Song) -> Element<'_, Message> {
    // fixed-colour: gold, as many programs show stars
    let gold = Rgb([0xf2, 0xb0, 0x1e]);
    input::stars("Average", song.average, format!("{} of 5", song.average))
        .size(16.0)
        .tint(gold)
        .read_only()
        .into()
}
```

## Settings

| Call | What it does |
| --- | --- |
| `stars(label, value, words)` | `Stars` under their label. The words say the value |
| `.count(number)` | How many there are, from 1 to 100, 5 without a call |
| `.halves()` | The left half of a star gives half of it, and the arrows go by halves |
| `.on_change(message)` | What is sent with another number of stars, 0 for none. A drag sends it once, at its end |
| `.read_only()` | They only show |
| `.size(points)` | How large a star is, 21 in the usual density. The part to press grows with it: with 36 it has the 44 points that a finger needs |
| `.tint(Rgb)` | Another colour for full stars. It is made lighter or darker where nobody could see it |
| `.bare()` | Without label and words. A screen reader still says them |
| `.id(Id)` | The name for `focus` of iced |
| `.density(Density)` | How large the part to press is, and the star in it, see [Distances and density](Distances-and-density.md) |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the next and the previous control; all stars are one |
| Right or Up, Left or Down | one more, one less |
| 1 to 9 | so many |
| End | all |
| Home, 0, Delete, Backspace | none |
| Alt and a letter, on a Mac Ctrl+Option | leads to them, when the label marks a letter, see [Keyboard and focus](Keyboard-and-focus.md) |

With the mouse or a finger, a press on a star gives so many, and a drag shows the number until the hand lets go. A drag that ends far above or below changes nothing. A press on the last full star takes all back, and so does a drag to the left out of them.

## Take care

- In a room that is too narrow all stars get smaller.
- The second click of a double click takes nothing back.
- The wheel does not change them, so a page with many of them scrolls.
- Each thing that is rated has its own `.id(Id)`, such as one with the number of the song. Without it the label says which stars they are: another song in the same place takes over the focus and a drag, and a label that changes loses both.
- When the window loses the keyboard, a drag ends and changes nothing.
- They do not turn round for scripts that are written from right to left: the first star is at the left.
