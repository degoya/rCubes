# Toggle button, group, segments

A button that stays pressed says whether something is on. Buttons that belong together stand in one frame. Segments are two to four options beside each other, of which one holds.

| Light | Dark |
| --- | --- |
| ![A button that is on, a group of two buttons and three options in one frame, in light colours](pictures/toggle-group-segments-light.png) | ![The same in dark colours](pictures/toggle-group-segments-dark.png) |

```rust
use iced::widget::column;
use rcubes::Element;
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::theme::space;

#[derive(Debug, Default)]
struct Calendar {
    notes: bool,
    bold: bool,
    wide: bool,
    period: Period,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Period {
    Day,
    #[default]
    Week,
    Month,
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Notes(bool),
    Bold(bool),
    Wide(bool),
    Show(Period),
}

fn view(calendar: &Calendar) -> Element<'_, Message> {
    // Each message says what is wanted, and the next view shows it.
    let notes = input::button("Notes", Some(Message::Notes(!calendar.notes)))
        .icon(Icon::Edit)
        .on(calendar.notes);
    let bold = input::button("Bold", Some(Message::Bold(!calendar.bold))).on(calendar.bold);
    let wide = input::button("Wide", Some(Message::Wide(!calendar.wide))).on(calendar.wide);
    let periods = [
        (Period::Day, "Day"),
        (Period::Week, "Week"),
        (Period::Month, "Month"),
    ];
    column![
        notes,
        input::button_group("Titles", [bold, wide]),
        input::segments("Period", periods, Some(calendar.period)).on_choose(Message::Show),
    ]
    .spacing(space::MEDIUM)
    .into()
}
```

What is on has the ground of the selection and a thicker edge, so it can be told without colours:

| High contrast | High contrast, light |
| --- | --- |
| ![The same with high contrast](pictures/toggle-group-segments-high-contrast.png) | ![The same with high contrast on a light ground](pictures/toggle-group-segments-high-contrast-light.png) |

## Settings

| Call | What it does |
| --- | --- |
| `.on(bool)` | For a [`Button`](Buttons.md), also one with an icon alone: it stays pressed while it is on. Everything else is as for every button. |
| `button_group(label, buttons)` | A `ButtonGroup`: buttons in one frame. Each keeps its message, its icon and its `.on(bool)`; kind, height and look come from the group. |
| `segments(label, options, chosen)` | `Segments`: each option is a value and its words. `None` as `chosen`: nothing is chosen yet. |
| `.on_choose(message)` | For `Segments`: what is sent with the new value. Without it all are disabled. |
| `.names(names)` | For `Segments`: what a screen reader says of the options, in their order, where a sign or a short word shows |
| `.equal()` | For `Segments`: all are equally wide and share the width there is, for a narrow place and short words |
| `.id(Id)` | For `Segments`: the name for `focus` of iced |
| `.density(Density)` | The height, see [Distances and density](Distances-and-density.md) |
| `.look(look::Segments)` | Your own style and distances for a group and for segments, see [Look of your program](Look-of-your-program.md). A single button that stays pressed gets another `look::Button` while it is on. |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the next and the previous button, also in a group; segments are one stop |
| Space, Enter | press the button |
| Left, Right | in a group: go to the button beside this one |
| Right or Down, Left or Up | in segments: choose the next and the previous option, and stop at the ends |

## Take care

- Nobody sees the label of a group or of segments. Where the options do not explain themselves, put the same words beside or above them.
- The words of a button that stays pressed do not change: "Bold", never "Bold is on". Or it counts as another one and loses the focus.
- For something that counts once a form is confirmed take a [checkbox](Checkbox-radio-switch.md), for a setting a switch. For more than four options, or long ones, take radio buttons or a [select](Select.md).
- Without room the buttons go on in another line. Better give them short words.
