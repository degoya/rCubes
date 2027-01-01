# Accessibility

What the blocks do for people who use no mouse, see little or need more time, and what they cannot do.

## What is there

- **Keyboard:** every control can be reached and used without a mouse, and a ring shows where you are. See [Keyboard and focus](Keyboard-and-focus.md).
- **Contrast:** in the four looks of the library every text has at least 4.5 to 1 and every edge of a control 3 to 1. In the two looks of high contrast a text has at least 7 to 1. Only disabled text is paler.
- **Not by colour alone:** a disabled control has a dotted edge, and an error has an icon and words. Let a dangerous button name its deed, the library cannot do that.
- **Size:** nothing to click is smaller than 24 by 24 points.
- **Large scales:** the pages of the gallery are tested at 100, 150 and 200 percent for text that is cut off or covered.
- **Rest:** no movement carries a meaning.

## What is not there

- **Screen readers read a window only with the feature `reader`**, and only on Linux and Windows, see [Screen readers](Screen-readers.md). It was tried on Linux by a test and on Windows only built. On a Mac they cannot read it.
- **No person has tested** the blocks with an aid for people with disabilities, and nobody has worked with them on Windows or macOS yet.
- **Touch** is only tested with simulated fingers.
- The library does not follow the system by itself. A program can ask for high contrast and less motion, see [Settings of the system](System-settings.md). The size of text is not among them.

## What the blocks know already

Each control reports its role, its name and its state. Tests use that, and [screen readers](Screen-readers.md) get it.

| Name | What it is |
| --- | --- |
| `Role` | of `rcubes::access`, not the one of the colours. What it is: `Button`, `Link`, `Group` for buttons that belong together, `Checkbox`, `Field`, `Dialog`, `Region` for a named part of a window, and others |
| `State` | on, open, disabled, wrong, its value in words, which one of how many, how a column is sorted, and in a text the quotes around it and its `looks` |
| `Looks` | bold, italic, underlined, struck, raised or lowered words of a [text with formats](Text-editor.md) |
| `Info` | the role, the label, a description and the state |
| `Node` | an `Info` with its place in the window and whether it has the focus |
| `tree()` | collects every `Node` of a window; [Testing](Testing.md) shows it |
| `report(…)` | tells of a widget of your own that is no `Stop` |

## Take care

- Give every icon button a name in words, and a [tooltip](Tooltip.md) with the same words.
- Give every field a label. An example inside of the field is no label, because it goes away while you type.
- Ask people who need it. A test finds a missing name, not a confusing one.
