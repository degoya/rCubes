# Changelog

What changes for users, newest first.

## [Unreleased]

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
