# Chips in a line

A few labels in one line, for example in a row of a list. What has no room is counted.

| Light | Dark |
| --- | --- |
| ![Two labels, Travel and Invoice, each with a small coloured square, and behind them +3](pictures/chips-in-a-line-light.png) | ![The same in dark colours](pictures/chips-in-a-line-dark.png) |

```rust
use iced::Color;
use rcubes::Element;
use rcubes::chips::{self, Chip};

struct App {
    labels: Vec<(String, Color)>,
}

fn view(app: &App) -> Element<'_, ()> {
    let label = |(name, color): &'_ (String, Color)| Chip::new(name.clone()).color(*color);
    let labels: Vec<_> = app.labels.iter().map(label).collect();
    chips::line("Labels", labels, None)
}
```

They are only to look at. The keyboard passes them over, and the pointer on `+3` shows the names of the others. A screen reader hears of all.

## Settings

| Call | What it does |
| --- | --- |
| `chips::line(label, chips, look)` | The label is for whoever cannot see the chips. `None` takes the usual look. |
| `Chip::color(Color)` | A small square of this colour before the words |
| `look::Chips::widest(width)` | A chip that is wider is shortened, and a hint shows all of it |
| `look::Chips::square(size, gap)` | How large the square is, and how far away from the words |
| `look::Chips::more(color)` | The colour of the number |

At least one chip shows, and be it short.

To let somebody change them, take a [field with chips](Chips.md).
