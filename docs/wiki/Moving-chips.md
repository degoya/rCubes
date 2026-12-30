# Moving chips

An entry of a field with [chips](Chips.md) goes into another field: with the mouse, with a finger or with the keyboard.

| Light | Dark |
| --- | --- |
| ![Two fields, Must come and May come. The chip Ben is on its way from the first to the second, which has the edge of a field that is typed in](pictures/moving-chips-light.png) | ![The same in dark colours](pictures/moving-chips-dark.png) |

```rust
use iced::Task;
use iced::widget::column;
use rcubes::Element;
use rcubes::chips::{Chip, Chips, Event};
use rcubes::list::Hand;

#[derive(Default)]
struct App {
    /// The guests that must come and those that may, and what is typed for them.
    guests: [Vec<String>; 2],
    typed: [String; 2],
    /// The field and the number of the chip in the hand.
    held: Option<(usize, usize, Hand)>,
}

#[derive(Debug, Clone)]
enum Message {
    Guests(usize, Event),
}

fn view(app: &App) -> Element<'_, Message> {
    let field = |label, at: usize| {
        let chips: Vec<_> = app.guests[at].iter().map(Chip::new).collect();
        Chips::new(label, chips, &app.typed[at], move |event| {
            Message::Guests(at, event)
        })
        .cross("Remove")
        // Both fields get the same hand.
        .moves(app.held.as_ref().map(|(_, _, hand)| hand))
    };
    column![field("Must come", 0), field("May come", 1)]
        .spacing(12)
        .into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    let Message::Guests(at, event) = message;
    match event {
        Event::Take { at: chip, hand } => app.held = Some((at, chip, hand)),
        Event::Put => {
            if let Some((from, chip, _)) = app.held.take() {
                let guest = app.guests[from].remove(chip);
                app.guests[at].push(guest);
            }
        }
        Event::LetGo => app.held = None,
        event => event.apply(&mut app.guests[at], &mut app.typed[at]),
    }
    Task::none()
}
```

The fields only tell what somebody does. The program moves the entry, so nothing gets lost and nothing is there twice.

## What happens

| Event | What happened |
| --- | --- |
| `Event::Take { at, hand }` | The chip with this number is in the hand. It stays in its field until it is put somewhere. |
| `Event::Over(bool)` | What is in the hand comes over this field or leaves it. The field shows that by itself; this is for a program that wants to mark more. |
| `Event::Put` | It is put into this field. It never comes for a chip of the field itself. |
| `Event::LetGo` | The hand is empty and nothing has moved |

## Ways to do it

| With | How |
| --- | --- |
| Mouse | Drag the chip and let it go over the other field |
| Finger | Rest on the chip for half a second, then drag |
| Keyboard | Ctrl+X on a chip, then Ctrl+V in the other field. On a Mac it is Command. |

Escape, or letting go beside a field, leaves all as it was.

## Take care

- Fields that give to each other need different labels.
- `.moves(hand)` lets a field give and take. A disabled field does neither, and a chip that is `.fixed()` stays.
- The `Hand` is the one of a [list](Moving-rows.md). A field takes a row out of a list, too, if both get the same hand.
