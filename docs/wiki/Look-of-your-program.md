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
| `look::Button` | [Buttons](Buttons.md) | `padding`, `text`, `font`, `icon`, `icon_color`, `whole_icon`, `arrow` for the sign of a tool that opens a menu, `left`, `wrap`, `letters`, `focus` |
| `look::Segments` | [Segments and groups of buttons](Toggle-group-segments.md) | Made of two `look::Button`, one of them for what is chosen or on, and the style of the frame. The frame lies below the buttons and takes no room. |
| `look::SplitButton` | [Split button](Split-button.md) | Made of a `look::Button` for each part and the colour of the line between them. `open` for the arrow while it is open, `inset` for the line, `arrow` for the width of that part and its sign, `tip` for the hints. |
| `look::Tick` | [Checkbox and switch](Checkbox-radio-switch.md) | `size`, `gap`, `text`, `font`, `letters`, `partly`, `tells_all`, `whole_words` to break no word, `one_line` to cut off what has no room, `focus`. Made with `Tick::checkbox` or `Tick::switch`. |
| `look::Radio` | [Checkbox, radio, switch](Checkbox-radio-switch.md) | `size`, `gap`, `spacing`, `text`, `font`, `snug` for options that are only as wide as their words, `focus`. They are the radio buttons of iced, with your style for them. |
| `look::Field` | [Text field](Text-field.md), [Text area](Text-area.md), [Search field](Search-field.md), [Path field](Path-field.md) and [Shortcut](Shortcut.md) | `padding`, `text`, `line`, `font`, `centred`, `icon` for its size and distance, `without_bar` for a text area without its scroll bar, `label`, `label_font`, `letters`, `focus`, `apart` for the distance to a unit or a button behind it, and `place`: the label stands `Place::Above`, `Place::Beside` or is `Place::Hidden` |
| `look::Select` | [Select](Select.md) | `padding`, `text`, `font`, `handle` for an icon in place of the arrow, `focus` |
| `look::Month` | [Date](Date.md) | `size`, `inset`, `text`, `font`, `today_font`, `head`, `title`, `kerning`, `arrows`, `weeks`, `on_press`, `arrow_pointer` for a pointer that is no hand over the days, `hints`, `focus`, `between` for the days of a [span](Span-of-days.md), and for a field `marks_text` to mark the whole text when the month closes, `sign`, `beside` for a button behind it, and `card` with a `look::Popover`. Its days are painted by a function that gets a `DayStatus` and gives a `DayStyle`; `DayStyle::of(theme, status)` has the usual ones. |
| `look::Calendar` | [Calendar](Calendar.md) | `text` for the sizes of the words, `fonts`, `rows` for the height between two lines and of a row, `focus`. One function gives the `CalendarStyle` of the days and lines, one the `EventStyle` of an event by its colour; `CalendarStyle::of(theme)` and `EventStyle::of(theme, color)` have the usual ones. |
| `look::Offers` | [Time](Time.md) | `new` with the `look::Menu` that the times stand in, `marks_text` to mark the whole text when the list closes, `hints`, `sign`, and `beside` for a button behind the field. The list is as high as the window lets it, else say `highest` on the menu. |
| `look::Knob` | [Knob](Knob.md) | `focus`, and `always_ends` for a program that wants an end each time it is let go. Its colours are a `KnobStyle`; `KnobStyle::of(theme, status)` has the usual ones for a `KnobStatus`. |
| `look::Disc` | [Disc](Disc.md) | `grooves` for how many there are, `outline` for the line round it, `focus`. Its colours are a `DiscStyle`; `DiscStyle::of(theme, status)` has the usual ones for a `DiscStatus`. With a colour for `grooves` and one for `shine` it looks like a record. |
| `look::Pads` | [Pads](Pads.md) | `number` for its number alone, large and in the middle, `font`, `spacing`, `focus`. The style gets a `PadStatus`, with the colour of the pad in it. |
| `look::Code` | [Code editor](Code-editor.md) | `text` for size and font, `line` for the height of a line, `bars` for the scroll bars of your lists, `focus`. Its colours are a `CodeStyle`; `CodeStyle::of(theme, status)` has the usual ones. |
| `look::Rich` | [Text editor](Text-editor.md) | `font`, `padding`, `bars` for the scroll bars of your lists, `focus`. Its colours are a `RichStyle`; `RichStyle::of(theme, status)` has the usual ones. |
| `look::Compare` | [Comparison](Comparison.md) | `list` for its rows, `text` for size and font, `numbers` for the room of the line numbers. The colours of a line are a `CompareStyle` for a `CompareStatus`. |
| `look::Combo` | [Choice with a search](Choice-with-search.md), [Choice of several](Choice-of-several.md) and [Suggestions](Suggestions.md) | Made of a `look::Field` and a `look::Menu`. `gap`, `highest` or `height` for the list, `scrollable` for a bar that can be dragged, `signs` for the arrow and the marks, `arrow` for the size, place and colour of that arrow, `eager` for the ways of the combo box of iced |
| `look::Chips` | [Chips](Chips.md) and [Filter bar](Filter-bar.md) | Made of a `look::Field` and a function that gets a `ChipStatus` and gives a `ChipStyle`; `ChipStyle::of(theme, status)` has the usual one. `text`, `font`, `kerning`, `height`, `sides` for the room at the left and the right in a chip, `cross` for its size and distance, `sign` for another cross, `gap`, `widest` for the width at which a chip is shortened, `typing` for the least room to type in, `inset` before that text, `lines` for the height at which the field scrolls, `one_line` to scroll sideways, `square` and `more` for [chips in a line](Chips-in-a-line.md), `tip` |
| `look::Fonts` | [Font](Font.md) | Made of a `look::Combo`, or of a `look::Select` for a list without a search. `name`, `gap`, `note` and `plain` for the sample |
| `look::Palette` | [Command palette](Command-palette.md) | `width`, `margin`, `padding`, `spacing`, `row`, `columns`, `text`, `title`, `heading`, `kerning`, `signs`, `click_beside_stays`, `still`, `on_press`, `focus`. Its colours are a `PaletteStyle`, its entries are painted as the rows of a list. |
| `look::Signs` | [Signs](Signs.md) | `square`, `sign`, `height`, `spacing`, `quiet`. The field is a `look::Field`, the signs are painted as the rows of a list. |
| `look::Branches` | [Choice in a tree](Choice-in-a-tree.md) | `tree`, `popover`, `highest`, `least`, `spacing`, `quiet`. The closed field and the search are each a `look::Field`, the rows are those of a list. |
| `look::Slider` | [Slider](Slider.md) | `thick`, `upright`, `focus` |
| `look::Range` | [Range](Range.md) | `thick`, `knob` for the place of a knob, `inset` for a line that ends in the middle of the knobs, `closer` for a press between both ends that takes the closer one, `focus`. Its colours are a `RangeStyle`; `RangeStyle::of(theme, status)` has the usual ones for a `RangeStatus`. |
| `look::Progress` | [Progress](Progress.md) | `girth`, `length` |
| `look::Spinner` | [Ring and spinner](Ring-and-spinner.md) | `size` with the width and how thick the line is. Its colours are a `SpinnerStyle`; `SpinnerStyle::of(theme)` has the usual ones. A feature, as the ring is. |
| `look::Wizard` | [Wizard](Wizard-and-steps.md) | Made of two `look::Button`, one for Finish and one for all others. `heading`, `reason` for what is missing, `gap` above the buttons, `cancel_first` for Cancel alone at the left, `steps_unseen` for a program that says the step in its page, `next_stays` for one that says what is missing only after Next. |
| `look::Menu` | [Menu](Menu.md) | `row`, `padding`, `line`, `text`, `font`, `heading`, `icon`, `keys_gap`, `keys_text`, `keys_column`, `drawn_keys`, `width`, `highest`, `rest`, `underline`, `heading_down`, `heading_height`, `foot` for the height and the size of the words below the entries, `hovered` for another ground under the pointer than under the keyboard, `thumb_gap`, `signs` for the tick and the arrow of an entry that opens more, `folds` for the two of a submenu that opens in place. Its colours are a `MenuStyle`; `MenuStyle::of(theme)` has the usual ones. End yours with two dots and that call, because a later version may add some. |
| `look::MenuBar` | [Menu bar](Menu-bar.md) | `title` for the height and the room at the sides, `spacing`, `menu_at` for the gap to the menu and to the edge of the window, `text`, `font`, `kerning`, `letters` to underline those of the titles always, `focus`. Made from a function that gets a `TitleStatus` and gives a `TitleStyle`, and the `look::Menu` of its menus. `TitleStyle::of(theme, status)` has the usual colours. |
| `look::Tooltip` | [Tooltip](Tooltip.md) | `padding`, `text`, `font`, `widest`, `gap`, `edge`, `delay`, `pointer_only`, `stays` |
| `look::Toasts` | [Toasts](Toasts.md) | `new` with the style of a container, `padding`, `spacing`, `margin`, `widest`, `fills`, `words` for the width of the words, `narrow`, `text`, `font`, `button`, `close` with its sign, `focus` |
| `look::MessageBar` | [Message bar](Message-bar.md) | Made from a function for the ground and one for the colour of the icons, both get the `Kind`. `padding`, `spacing`, `lines`, `words` for the width of the words, `narrow`, `text`, `font`, `icon`, `button`, `more` with its `signs`, `close` with its sign and its `tip`, `focus` |
| `look::Pane` | [Loading, empty, error](Loading-empty-error.md) | `text`, `font` and `color` of the words, `words` for their width, `spacing`, `padding`, `button` with a `look::Button`, `focus` |
| `look::Popover` | [Popover](Popover.md) | `padding`, `gap`, `above`, `centred`, `right`, and `bottom` to keep clear of the lower edge of the window |
| `look::List` | [List](List.md) and the rows of a [Table](Table.md) | `row`, `heading`, `padding`, `around` for room that scrolls along, `line`, `notch`, `whole_rows`, `only_whole_rows`, `pointer`, `edge`, `on_release`, `opens_held`, `drag`, `swipe`, `focus`, and `bar` with a `Bar` or `scrollable` |
| `look::Swipe` | The strip over a row that is [swiped](List.md#swiping-a-row), for `look::List::swipe` | `room`, `icon`, `text`, `font`, and `far` for how far a finger has to go. Its colours are a `SwipeStyle`, for what a `SwipeStatus` says. |
| `look::Head` | The head of a [Table](Table.md) | `height`, `gap`, `inset`, `line`, `text`, `font`, `kerning`, `ring`, `keyless`, `tip`, and `arrow`, `arrow_at_edge` or `no_arrow`. Its colours are a `HeadStyle`, its titles take the style of a button. |
| `look::Drag` | Rows that are [moved](Moving-rows.md), for `look::List::drag` | `line`, `corners`, `words`, `text`, `font`, `letter`, `alone`, `below`, `any_key`, `goes_on`, `line_alone`, `into_row`, `no_words`, `no_edge`. Its colours are a `DragStyle`. |
| `look::Tree` | The [tree](Tree.md), for `Tree::shape` | `new` with the indent and the room of the sign, `gaps`, `inset` for a ground that begins at the content |
| `look::Tiles` | The [tiles](Tiles.md), for `Tiles::shape` | `new` with the least width and how much higher than wide, `gap`, `lead` for the room above the first, `fixed` when the tiles do not share what is left of the width |
| `look::Tabs` | [Tabs](Tabs.md) | `text`, `font`, `chosen_font`, `steady` for tabs that keep their width then, `kerning`, `widest`, `padding`, `icon`, `spacing`, `mark`, `mark_inset`, `mark_apart` and `mark_as_words` for the bar of the chosen one, `line`, `focus`, `ring_round_all`, `on_press`, `tip`, `list`. Made from a function that gets a `TabStatus` and gives a `TabStyle`, and one that gives a `TabsStyle`. |
| `look::Ribbon` | [Ribbon](Ribbon.md) | `text`, `caption`, `letters`, `tabs`, `tick`, `tip`, `menu`, `list`, `panel`, `quick`, `one_row`, `in_row` and `beside` for commands in the row of the tabs, `closer` for tabs that move together, `signs` for the arrow, the button of the list and the one in a corner, `sign_less`, `focus`, and what it does, below. Made from a function that gets a `CommandStatus`, one that gets a `FieldStatus`, and one that gives a `RibbonStyle`. `RibbonStyle::of(theme)` has the usual colours. End yours with two dots and that call, because a later version may add some. A feature, as the ribbon is. |
| `look::Arranger` | The page for an [own ribbon](Own-ribbon.md) | `buttons` for the usual ones, the one that saves and the one that removes, `field`, `combo`, `tick`, `list` with a `look::List` and the frame round it, `highest` for a list before it scrolls, `picture` for what lies behind the ribbon, `heading`, `text` for the sizes of names and of what is small, `indent` for the groups, `note_gap`. Begin with `look::Arranger::default()`; what you leave out is as usual. A feature, as the ribbon is. |
| `look::TitleBar` | [Title bar](Title-bar.md) | `buttons` with a `look::Button` for two of them and one for the third, which closes, `height`, `padding`, `spacing`, `text`, `font`, `icon`. Made from a function that gets a `WindowStatus`, which says whether the window is `active` and `maximized`, and gives the style of a container. |
| `look::WindowFrame` | [Title bar](Title-bar.md) | Made from a function that gives the line round the window. |
| `look::Toolbar` | [Toolbar](Toolbar.md) | Made of a `look::Button` for a tool, one for a tool that is on, and the colour of the lines. `split` with a `look::SplitButton`, `spacing`, `line` for the room and the length of a line, `more` for the sign of the last button, `last` for that button itself, `tip`, `menu`. A button with a look of its own keeps that. |
| `look::Rail` | [Navigation bar](Navigation-bar.md) | Made of a `look::Button` for a place, one for the chosen place, and the style of the ground. `size`, `named_size`, `spacing`, `apart_spacing`, `fills` for places that share the whole height, `marked`, `aimed` for a place under something that it takes, `ring` for the one that your program lights, `dot`, `more`, `tip`, `tips_below`, `menu` |
| `look::StatusBar` | [Status bar](Status-bar.md) | Made of a `look::Sign` and the style of the ground. `spacing`, `height` |
| `look::Sign` | A [state](Status-bar.md) | `text`, `font`, `no_kerning`, `sizes` for the icon, the dot and their distance to the words, `tip`. Its colours are a `SignStyle`, for each kind of state. |
| `look::PathBar` | [Path bar](Path-bar.md) | `text`, `font`, `kerning`, `padding`, `step`, `least` for the width of a step and of the room for typing, `sign` for what stands between two steps, `root_ends` for a root that ends with it, `gap`, `below`, `line`, `on_press`, `focus`, `tip` for hints. Made from a function that hears whether the side is active and gives a `PathStyle`, where `border` rounds each corner by itself, and one that gets a `StepStatus` and gives a `StepStyle`. |
| `look::Card` | [Card and frame](Card.md) | `new` with the style of a container, `padding`, `spacing`, `title` and `font` for its name |
| `look::Dialog` | [Dialog](Dialog.md) | `new` with the style of a container for the card, `behind` for what lies over the page, `padding`, `spacing` below the head and above the buttons, `margin` to the edge of the window, `title`, `close` for the cross, `buttons` for the three kinds of them, `focus` |
| `look::Viewer` | [Picture](Picture.md) | `new` with the style of a scrollable of iced and of the ground, `bar` for how wide the scroll bars are, `inset` for room round the picture, `from_corner` for one that stands in the upper left, `focus`. A feature, as the picture is. |
| `look::Zoom` | [Zoom](Zoom.md) | `new` with a `look::Button` and a `look::Tooltip`, `signs` for other ones than minus and plus, `gap`, `text`, `font`, `color`, and `width` for the room of the words |
| `look::Drop` | [Place for files](Place-for-files.md) | `new` with the style of what lies over the page and of the card with the words, both get whether a file fits. `frame`, `padding`, `text`, `sign` for an icon and its size, `button` |
| `look::Divider` | [The line between parts](Card.md) | `new` with its colour, `width`, `gap` beside the word, `text` |
| `look::Chooser` | [Choosing columns](Choosing-columns.md) | `list`, `frame`, `tick`, `buttons`, `signs`, `tip`, `text`, `no_kerning`, `gap`, `spacing`. Begin with `look::Chooser::usual(density)`; what you leave out is as usual. |
| `look::Split` | [Split](Split.md) | `gap`, `line`, `focus`. Made from a function that gets a `SplitStatus` and gives the colour of the line, or `None`. |
| `look::Sections` | [Sections](Sections.md) | Made of a `look::List`, whose `row` and `heading` are the heights, and a function that paints the headings. Its `RowStatus` says when one is `held` and when it is the `goal` of one that is. `text`, `heading_text`, `quiet`, `signs`, `sign_color`, `sign_room`, `sign_letters` for letters in place of pictures, `icon`, `gap`, `indent`, `clipped` for names without an ellipsis, `label`, `label_stays`, `button`, `button_on_press`, `tip`, `whole_tip` for what is shortened, `tip_on_name`, `bar_gap` for the room before the scroll bar, `kerning` |
| `look::Dock` | [Dock](Dock.md) | `gap`, `padding`, `inset` for how close the content comes to the edge, and `border` with a `look::Split` for columns that can be moved. Made from a function that gets a `DockStatus` with the side and the keyboard, and gives the style of a container. |
| `look::Grid` | [Grid](Grid.md) | `padding`, `head` for the room around the tabs, `inset` for how close a page comes to the edge, `border` with a `look::Split`, `tabs` with a `look::Tabs`, `goal` for the place where a dragged page would go. Made from a function that gets an `AreaStatus`, which says whether somebody worked there last, and gives the style of a container. |
| `look::Panels` | [Floating panels](Floating-panels.md) | `padding` for the head and the content, `inset` for how close the content comes to the edge, `button` with a `look::Button`, `text`, `font`, `icon`, `focus` for the ring in the head. Made from a function that gets a `PanelStatus`, which says whether the panel is `focused` or `held`, and gives the style of a container. |
| `look::Timeline` | [Timeline](Timeline.md) | `strip` for room above the ruler that your program paints, `row` for the least and the greatest height of a track, `fonts`, `text`, `letter` for the width of the sign beside the hand, `focus`. Its colours are a `TimelineStyle`; `TimelineStyle::of(theme)` has the usual ones, and with `readable` the colours of the blocks and their names are moved until they can be read. |
| `look::Chart` | [Chart](Chart.md) | `colors` for the series, `text`, `font`, `focus`. The other colours are a `ChartStyle` with the ground, the grid, the lines, the words and the card with the values; `ChartStyle::of(theme)` gives those of `rcubes`. |
| `look::Board` | [Board](Board.md) | `text`, `font`, `radius`, `focus`. The colours are a `BoardStyle` with the ground, the grid, the items, their edge, the names, the lines that show what pulls and the overview; `BoardStyle::of(theme)` gives those of `rcubes`. |

A row is painted by a function that gets its `RowStatus` and gives a `RowStyle`. `naming` is true for the row that gets [another name](Renaming.md) just now. `begins` lets the colour of a row begin behind a box or an icon. `Line` is the line between two rows. The bar is painted by its `BarStatus`; `look::thumb(color, radius)` is one without a ground, and `.scrollable(spacing, style)` takes the style of a `scrollable` of iced and also scrolls like one.

Sizes and distances are in dots. A size that you do not give is the one of your program.

Menus differ most in what they do, so `look::Menu` has that, too:

| Call | What it does |
| --- | --- |
| `.on_press()` | An entry acts when the button goes down, not when it comes up |
| `.letters_held()` | The letters are underlined while Alt is held. Only for the menus of a menu bar |
| `.lit_stays()` | The entry under the pointer stays lit until the pointer is on another one |
| `.any_click_closes()` | Every click but one on an entry closes the menu, also one on a line or a disabled entry |
| `.right_click_stays()` | A right click beside the menu only closes it |
| `.ticked_stays()` | Choosing what is on already only closes the menu |
| `.at_ticked()` | The keyboard begins on the entry that is on, and Enter there only closes the menu |
| `.reasons_unseen()` | The reason of a disabled entry does not show, only a screen reader gets it |
| `.first_letters()` | A letter goes to the entry that begins with it, and chooses it if there is only one. A sign before the first letter or digit, as in `*docs`, does not count. |
| `.without_ticks()` | An entry that is on has the ground `on` and the words `on_text` of your `MenuStyle` in place of a tick, and there is no column for ticks. With `.at_ticked()` the keyboard begins on it, and Enter there sends. |

A ribbon has these, all off until you call them:

| Call | What it does |
| --- | --- |
| `.takes_alt()` | Alt with a letter that no tab has shows the letters of the tabs, too. Then no shortcut of your program can have Alt and a letter. |
| `.letters_always()` | The letters of a disabled command send its message, so that you can say why nothing happens. For one with a message and `.enabled(false)`. |
| `.labels_only()` | In the list a field shows only its label |
| `.cuts_tabs()` | Tabs without room end at the edge of their row. Without this a button opens a list of all. |
| `.fields_on_press()` | A field opens when the button goes down, on the whole height of its row, and looks the same under the pointer. One made with `.plain_field()` stays a button. |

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
| `look::Tick::tells_all` | An operation hears of the words with the place of the whole control, as from a checkbox of iced |
| `look::Combo::keeps` | What was typed and the row are still there when the list opens again. Only a choice empties the field. |
| `look::Combo::loose` | Blanks and signs do not count in a search: `candybasins` finds "Candy Basins" |
| `look::Drag::any_key`, `goes_on`, `line_alone` | See [Moving rows](Moving-rows.md) |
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
- Tooltips come and go with the pointer with `.delay(Duration::ZERO)`. With `.pointer_only()` nobody reads them with the keyboard.
- In the gallery, "As in rCommander" shows a whole look.
