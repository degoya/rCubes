# Look of your program

A program that has a look already can keep it. Each block then shows your own style, your own distances and, if you want, leaves the keyboard to you. Without a look a block is as the other pages show it.

| Light | Dark |
| --- | --- |
| ![A field, a round button with its hint and a switch, all in the look of the program, in light colours](pictures/own-look-light.png) | ![The same controls in dark colours](pictures/own-look-dark.png) |

```rust
use iced::widget::{button, column, row};
use iced::{Border, Theme};
use rcubes::Element;
use rcubes::float::Tooltip;
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::look;
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Play,
    Name(String),
    Loud(bool),
}

/// The buttons of this program are round.
fn round(theme: &Theme, status: button::Status) -> button::Style {
    let usual = button::primary(theme, status);
    button::Style {
        border: Border::default().rounded(16),
        ..usual
    }
}

/// One function for each kind of control, used wherever the program has one.
fn play_button() -> look::Button {
    look::Button::new(round)
        .padding([7, 18])
        .text(14)
        .icon(18, 8.0)
}

fn field() -> look::Field {
    look::Field::new(iced::widget::text_input::default)
        .padding([6, 10])
        .text(14)
        .label(12)
}

fn hint() -> look::Tooltip {
    look::Tooltip::new(|theme: &Theme| {
        let palette = theme.palette();
        iced::widget::container::Style::default()
            .background(palette.text)
            .color(palette.background)
            .border(Border::default().rounded(6))
    })
    .padding([5, 9])
    .text(13)
}

fn view(name: &str, loud: bool) -> Element<'_, Message> {
    let play = input::button("Play", Some(Message::Play)).icon(Icon::Play);
    let loud = input::switch("Loud", loud, Some(Message::Loud(!loud)));
    column![
        input::field("Name of the song", name)
            .on_input(Message::Name)
            .look(field()),
        row![
            Tooltip::new(play.look(play_button()), "From the beginning").look(hint()),
            loud.look(look::Tick::switch(iced::widget::toggler::default).text(14)),
        ]
        .spacing(space::LARGE)
        .align_y(iced::Center),
    ]
    .spacing(space::MEDIUM)
    .into()
}
```

The style functions are those of iced: what you gave to `button(…).style(…)` you give to `look::Button::new(…)`. The control inside is the one of iced, so it is painted as before.

## Looks

| Look | For | What it sets besides the style |
| --- | --- | --- |
| `look::Button` | [Buttons](Buttons.md) | `padding`, `text`, `font`, `icon`, `icon_color`, `whole_icon`, `left`, `wrap`, `letters`, `focus` |
| `look::Tick` | [Checkbox and switch](Checkbox-radio-switch.md) | `size`, `gap`, `text`, `font`, `letters`, `focus`. Made with `Tick::checkbox` or `Tick::switch`. |
| `look::Field` | [Text field](Text-field.md) and [Shortcut](Shortcut.md) | `padding`, `text`, `font`, `centred`, `label`, `letters`, `focus`, and `place`: the label stands `Place::Above`, `Place::Beside` or is `Place::Hidden` |
| `look::Select` | [Select](Select.md) | `padding`, `text`, `font`, `handle` for an icon in place of the arrow, `focus` |
| `look::Knob` | [Knob](Knob.md) | `focus`, and `always_ends` for a program that wants an end each time it is let go. Its colours are a `KnobStyle`; `KnobStyle::of(theme, status)` has the usual ones for a `KnobStatus`. |
| `look::Combo` | [Choice with a search](Choice-with-search.md) | Made of a `look::Field` and a `look::Menu`. `gap`, `highest` or `height` for the list, `scrollable` for a bar that can be dragged, `signs` for the arrow and the marks, `eager` for the ways of the combo box of iced |
| `look::Palette` | [Command palette](Command-palette.md) | `width`, `margin`, `padding`, `spacing`, `row`, `columns`, `text`, `title`, `heading`, `kerning`, `signs`, `click_beside_stays`, `still`, `on_press`, `focus`. Its colours are a `PaletteStyle`, its entries are painted as the rows of a list. |
| `look::Slider` | [Slider](Slider.md) | `thick`, `upright`, `focus` |
| `look::Progress` | [Progress](Progress.md) | `girth`, `length` |
| `look::Menu` | [Menu](Menu.md) | `row`, `padding`, `line`, `text`, `font`, `heading`, `icon`, `keys_gap`, `keys_text`, `width`, `highest`, `rest`. Its colours are a `MenuStyle`; `MenuStyle::of(theme)` has the usual ones. |
| `look::Tooltip` | [Tooltip](Tooltip.md) | `padding`, `text`, `font`, `widest`, `gap`, `edge`, `delay`, `pointer_only`, `stays` |
| `look::Popover` | [Popover](Popover.md) | `padding`, `gap`, `above`, `centred` |
| `look::List` | [List](List.md) and the rows of a [Table](Table.md) | `row`, `heading`, `padding`, `around` for room that scrolls along, `line`, `notch`, `whole_rows`, `edge`, `on_release`, `drag`, `focus`, and `bar` with a `Bar` or `scrollable` |
| `look::Head` | The head of a [Table](Table.md) | `height`, `gap`, `inset`, `line`, `text`, `font`, `kerning`, `ring`, `tip`, and `arrow`, `arrow_at_edge` or `no_arrow`. Its colours are a `HeadStyle`, its titles take the style of a button. |
| `look::Drag` | Rows that are [moved](Moving-rows.md), for `look::List::drag` | `line`, `corners`, `words`, `text`, `font`, `letter`, `alone`, `below`. Its colours are a `DragStyle`. |
| `look::Tree` | The [tree](Tree.md), for `Tree::shape` | `new` with the indent and the room of the sign, `gaps`, `inset` for a ground that begins at the content |
| `look::Tiles` | The [tiles](Tiles.md), for `Tiles::shape` | `new` with the least width and how much higher than wide, `gap`, `lead` for the room above the first |
| `look::Tabs` | [Tabs](Tabs.md) | `text`, `font`, `chosen_font`, `steady` for tabs that keep their width then, `kerning`, `widest`, `padding`, `icon`, `spacing`, `mark` and `mark_inset` for the bar of the chosen one, `line`, `focus`, `ring_round_all`, `on_press`, `tip`, `list`. Made from a function that gets a `TabStatus` and gives a `TabStyle`, and one that gives a `TabsStyle`. |
| `look::Split` | [Split](Split.md) | `gap`, `line`, `focus`. Made from a function that gets a `SplitStatus` and gives the colour of the line, or `None`. |

A row is painted by a function that gets its `RowStatus` and gives a `RowStyle`. `Line` is the line between two rows. The bar is painted by its `BarStatus`; `look::thumb(color, radius)` is one without a ground, and `.scrollable(spacing, style)` takes the style of a `scrollable` of iced and also scrolls like one.

Sizes and distances are in dots. A size that you do not give is the one of your program.

Menus differ most in what they do, so `look::Menu` has that, too:

| Call | What it does |
| --- | --- |
| `.on_press()` | An entry acts when the button goes down, not when it comes up |
| `.right_click_stays()` | A right click beside the menu only closes it |
| `.ticked_stays()` | Choosing what is on already only closes the menu |
| `.first_letters()` | A letter goes to the entry that begins with it, and chooses it if there is only one |

A slider and a bar are then those of iced and nothing more. Your program shows the label, the words and the button of a [progress](Progress.md) where it wants, and the slider does what the one of iced does:

| What | With `look::Slider` |
| --- | --- |
| The usual value | comes with a click while Ctrl is held, on a Mac the command key, and not with a double click |
| The wheel | moves it only with Ctrl, else the page scrolls |
| The keys | are those of the [slider](Slider.md) without a look, for the one with the focus. With `Focus::Program` only Up and Down do something, and they move the one under the pointer. |
| `.on_end(message)` | comes whenever the hand lets go after a click or a drag, also when nothing changed. Not after wheel or keys, nor after the click for the usual value. |

These calls change what a block does, not only how it looks:

| Call | What it does |
| --- | --- |
| `look::Tooltip::stays` | A click or a key leaves the words there, as long as the pointer rests on the control |
| `look::Tooltip::edge` | How close the words come to the edge of the window. Where they have room neither above nor below, they lie over the control instead of being cut. |
| `look::List::edge` | So much at the edges of a row takes no click. The sign that opens and closes a row of a [tree](Tree.md) still does there. |
| `look::List::on_release` | A click chooses a row when the button comes up, not when it goes down |

## Keyboard

With a look the keys are the same as without. `Focus::Ring(Ring)` sets how the ring looks. A program that has a keyboard of its own takes the focus and the keys away from a block:

```rust
/// For a program that finds the next control itself. The button takes no focus and no key.
fn without_keys() -> look::Button {
    play_button().focus(look::Focus::Program)
}
```

The block still tells its name and role to whoever asks, see [Accessibility](Accessibility.md).

## Take care

- What the blocks promise about contrast, the size for a finger and marks that need no colour is then up to your style.
- A disabled control has no dotted edge. Your style gets `Status::Disabled`. Only the slider of iced has no such status: a disabled one is painted as `Status::Active`, so show it beside the slider.
- A box that is half on is painted as one that is on, with a dash instead of the tick. `.partly(glyph)` gives it another sign.
- Tooltips have no time to wait with `.delay(Duration::ZERO)`. With `.pointer_only()` nobody reads them with the keyboard.
- In the gallery, "As in rCommander" shows a whole look.
