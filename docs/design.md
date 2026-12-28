# Design

Rules for how the blocks look. Change them here first, then in the code.

- **Colours:** ten roles (`theme::Role`). What a control does under the pointer, the text on the accent and the edge of a field are calculated. 4.5 to 1 for every text that is not disabled, 3 to 1 for edges and the ring, 7 to 1 for text in high contrast.
- **Distances:** `theme::space`: 4, 8, 12, 16, 24.
- **Heights:** `theme::Density`: 24, 28 or 32. Nothing to click is smaller than 24 by 24.
- **Corners:** 4 for controls, 8 for cards, dialogs and menus.
- **Focus:** a ring of 2 in the colour of the text, 2 away from the control. It shows for the keyboard, not for a click.
- **Fields** show the focus with an edge of 2 in the accent, also after a click. The label stands above, the error right below with an icon.
- **Sliders:** the label and the value in words stand above the line. The line is 4 high, its knob 16, and the whole height of a control can be hit. Under the pointer the knob gets an edge of 2 in the colour of the text.
- **Number fields** have the buttons for one step, up before down, inside at the right. They are no stops of their own, because the arrows of the keyboard do the same.
- **Colours to pick:** the colours reach half a knob beyond its last place, so the pure ones are easy to hit. The knob has a ring in black and white, which is seen on every colour. The area has square corners. A swatch is 24, 8 from the next one, and the chosen one has a tick.
- **Disabled:** no fill, pale words and a dotted edge in the colour of the edge of a field.
- **Danger** is said by the words of the button, red alone says nothing.
- **Sizes of text** follow from the size that the program chose for its body.
- **What opens above the rest:** the colour of the surface, the edge of a field and a shadow, 4 away from its control and from the edge of the window. Below its control, above where there is more room; a submenu right, else left.
- **In a menu** the marked entry has the colour of the selection, for the keyboard also a ring of 2 inside of the row and the letters underlined. Keys and headings have the colour of explanations, disabled entries the same but paler.
- **Tooltips** show after half a second, in the size of a note and at most 340 wide.
- **Motion:** none that carries a meaning.
- **Icons:** an icon stands for a meaning, never for a picture, and has words beside it or in its hint.
- **Dialogs:** at most 480 wide unless the program says otherwise, 24 away from the edge of the window, the page behind them dimmed by half. Title at the top with the cross beside it, buttons at the bottom; between them the content scrolls.
- **Order of buttons**, as in Windows: at the right the deed, the other answers, Cancel, Apply; at the left what is no answer, such as Help. Without room for one line the answers stay at the right and the others get a line of their own below.
- **Where something can be lost** the focus begins on Cancel, and the button of the deed is red and names it.
- **Settings:** the name above its control, a switch before its words, the explanation below in the size of a note. Fields and lists are at most 360 wide. What a search found has the colour of the selection and an edge in the accent.
- One main button per group.
