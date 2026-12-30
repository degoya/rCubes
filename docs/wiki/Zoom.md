# Zoom

Minus, how large something is shown, and plus. It stands below a [picture](Picture.md) or in a [status bar](Status-bar.md).

| Light | Dark |
| --- | --- |
| ![A status bar with Page 1 of 3 at the left, and minus, 125 % and plus at the right](pictures/zoom-light.png) | ![The same in dark colours](pictures/zoom-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/zoom-high-contrast.png) | ![The same in light high contrast](pictures/zoom-high-contrast-light.png) |

```rust
use rcubes::Element;
use rcubes::input::zoom;
use rcubes::status::status_bar;

/// What can be chosen, in percent.
const STEPS: [u16; 6] = [50, 75, 100, 125, 150, 200];

#[derive(Debug, Clone)]
enum Message {
    Zoom(u16),
}

fn view(percent: &u16) -> Element<'_, Message> {
    let smaller = STEPS.iter().rev().find(|step| *step < percent);
    let larger = STEPS.iter().find(|step| *step > percent);
    // At an end there is nothing to send, and the button is disabled.
    let ways = [smaller, larger].map(|step| step.map(|step| Message::Zoom(*step)));
    let zoom = zoom(format!("{percent} %"), ["Smaller", "Larger"], ways);
    status_bar("Status", "Page 1 of 3").part(zoom).into()
}
```

At its end a button is disabled:

| Light | Dark |
| --- | --- |
| ![200 %, and the plus is grey](pictures/zoom-end-light.png) | ![The same in dark colours](pictures/zoom-end-dark.png) |

## Settings

| Call | What it does |
| --- | --- |
| `zoom(words, names, ways)` | The words between the buttons, the names in their hints, and what each sends. `None` disables one. |
| `.fit(name, on, message)` | A third button that shows all of it. While it is on, that is so already. |
| `.density(Density)` | How high the buttons are, see [Distances and density](Distances-and-density.md) |
| `.look(look::Zoom)` | Your own style, see [Look of your program](Look-of-your-program.md) |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab | goes to the buttons. In a status bar all of its buttons are one stop. |
| Arrows | go from one button to the next |
| Enter, Space | press it |

## Take care

- The words always have the same room, so no button moves away below the pointer.
- The program chooses the steps. For a picture `View::nearer` and `View::farther` have them.
