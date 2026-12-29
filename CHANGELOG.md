# Changelog

What changes for users, newest first.

## [Unreleased]

## [0.2.0] - 2026-12-29

### Added

- A finger scrolls a long menu or the list of a select, and then chooses nothing.
- A finger that rests on a thing for half a second opens its menu (`Menu::context`).
- `rcubes::look`: a program gives button, checkbox, switch, text field, select, menu, tooltip and popover its own style, distances and habits (`.look(…)`), and may keep the keyboard for itself. A box that is half on has a dash, or a sign of the program (`look::Tick::partly`).
- `list::List`: rows of any content, a hundred thousand as quick as ten, with several chosen rows, groups, keyboard, letters and finger. `Chosen` keeps what is chosen by the keys of the rows.
- `table::Table`: a list with columns to sort, widen, move and leave out, also with the keyboard.
- Rows can be moved, in their list and between lists, with the pointer, a resting finger and the keyboard (`List::sortable`, `gives`, `takes`; `list::Place`, `list::Hand`).
- `tree::Tree` for folders to open and to close, and `tiles::Tiles` for pictures beside each other.
- `tabs::Tabs`: tabs with icons, crosses and hints, to choose, close and move with the pointer, a finger and the keyboard. Without room for all of them there is a list of all, or further lines.
- `split::Split`: two parts beside or above each other. The border moves with the pointer, a finger and the keyboard, keeps the least size of each part and goes back to its usual place.
- `shortcut`: `Chord` reads, writes and shows a shortcut, on a Mac with its signs. `Shortcut` is a field that records one, `Record` does that round anything else.
- `input::knob`: a round knob with a scale, for mouse, wheel, finger and keyboard, with a field to type the value, and `input::knobs` to put many beside each other. It is behind the feature `knob`, because it needs the canvas of iced.
- `List::on_sight` tells which rows are built. `look::Drag::alone` and `look::Drag::below` for programs that move one row at a time or have room below their list.
- The line below a row is no part of it any more: a click there chooses nothing.
- `palette::Palette`: every command of a program, or one of many folders, found by typing, with groups, keys and what was used last.
- `float::Combo`: one of many values, found by typing.
- Icon `Unfold`.
- `look::Slider`, also upright, and `look::Progress`: the slider and the bar of iced in the style of the program.
- `Field::on_leave` and `Field::on_cancel`: a field that is there only while somebody types says when it is done.
- `Select::on_open` and `Select::on_close`.
- For the look of a program: buttons with their words at the left and an icon in a colour or a height of its own (`left`, `icon_color`, `whole_icon`), a field with its text in the middle (`centred`), a select with an icon for its arrow (`handle`), a tooltip that stays after a click and stands at the edge of the window (`stays`, `edge`), rows with an edge that takes no click or that are chosen when the button comes up (`edge`, `on_release`), and room around the rows that scrolls along (`look::List::around`). A list may also stay where it is when its cursor goes out of sight (`List::stays`), tells how far it is scrolled (`List::on_scroll`) and takes shared heights (`Heights::some_higher_shared`). The events of lists, columns and the palette may grow, so a `match` needs an arm for the rest. With `look::List::scrollable` the wheel with Shift no longer scrolls it, as in iced.
- Operations find a tooltip and what it explains (`float::TOOLTIP`, `float::EXPLAINED`).
- Texts that a window gives to a screen reader also say which row of how many, and how a column is sorted (`access::State`).
- `Shortened::points`: a text in an exact size.
- `Shortened::tells_shown`: operations hear what is left of a text, for a program whose tests measure its pages.
- `Rig::together` sends the events of one frame, such as those of two fingers.
- A `Glyph`, an icon of the program's own font, wherever a block takes an `Icon`.

### Changed

- Rust 1.98 is enough.
- `access::Role` has `Column`, `Splitter` and `Tabs`, and `access::State` has `position`, `level` and `ascending`. A `match` without `_` and a `State` without `..Default::default()` need them. Nothing else of 0.1 has to be written anew.
- A disabled entry of a menu has a dotted edge, so it can be told without its colour.
- `Rig` moves the pointer to where the last finger was, as iced does.

### Fixed

- A shortened text that has room no longer loses the edge of its last letter.
- `Rig::unroll` leaves alone what scrolls inside of a page.
- The words of a tooltip no longer show after a tap with a finger.
- Of two fingers only the one that took a slider or a colour moves it, and lifting the other one ends nothing.
- `lint::check` no longer takes `look::Button::new` for a button.

## [0.1.0] - 2026-12-28

The first version, for iced 0.14.

### Added

- Colours by role with four looks: light, dark and two of high contrast.
- `Rig`, a window without a screen for tests.
- The gallery shows every block, and the wiki explains each one with pictures and an example that is built and tested.
- Sizes of text that follow the size of the body, and the colour of explanations.
- Text that shortens itself at its end, middle or start or after some lines, and tells its whole words.
- Names that hide something, such as a turned ending, show it.
- An icon with its words.
- Every control can be reached with the keyboard: a ring, Tab, arrows, letters with Alt, dialogs that keep the focus and give it back (`focus`). Tests find controls by role and name (`access`).
- Buttons in four kinds and with an icon alone, a text field with label, help, error, unit and a button that empties it, checkboxes with a third state, radio buttons and switches (`input`). What is disabled has a dotted edge.
- A slider for mouse, wheel, touch and keyboard, which reports one end for each change, so a program has one step to undo.
- A field for numbers with limits and steps. It reads comma, point, thousands, minus sign and unit as the language of the program writes them.
- A colour picker: an area for saturation and brightness, a line for the hue, a field for the hex value and colours to choose from, for mouse, touch and keyboard. A grey keeps its hue. A button shows a colour with its name or value (`input::color_picker`, `input::color_button`).
- `rcubes-test` finds text that nobody can read, windows that draw at rest, changed pictures, and controls without the keyboard.
- What a program has to say (`notice`): a bar with the most important message first, toasts that wait for each other and stand still under the pointer or the focus, progress also without a known length, an empty view, counts and parts that fold.
- What opens above the rest (`float`): a tooltip, also for the keyboard and with the whole words of a shortened text; a popover for any content; menus with submenus, icons, keys and letters, at a button or with a right click; and a select.
- The focus also finds controls in an overlay of iced.
- Dialogs over the page (`layout`): the page keeps its scrolling, its caret and its focus, the buttons stay in sight in a low window, and where something can be lost the focus begins on the safe answer. The second click of a double click never answers a dialog that the first one opened.
- Rows of buttons in the order of Windows. The arrows go from one to the next, and where it is narrow they take more lines.
- Pages of settings as a list of entries, with groups, explanations, letters and a search that marks what it found.
- A field that gets the focus back after a dialog or a popover has its caret where it was.
