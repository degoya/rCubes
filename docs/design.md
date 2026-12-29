# Design

Rules for how the blocks look. Change them here first, then in the code.

- **Colours:** ten roles (`theme::Role`). What a control does under the pointer, the text on the accent and the edge of a field are calculated. 4.5 to 1 for every text that is not disabled, 3 to 1 for edges and the ring, 7 to 1 for text in high contrast.
- **Distances:** `theme::space`: 4, 8, 12, 16, 24.
- **Heights:** `theme::Density`: 24, 28 or 32. Nothing to click is smaller than 24 by 24.
- **Corners:** 4 for controls, 8 for cards, dialogs and menus.
- **Focus:** a ring of 2 in the colour of the text, 2 away from the control. It shows for the keyboard, not for a click.
- **Fields** show the focus with an edge of 2 in the accent, also after a click. The label stands above, the error right below with an icon.
- **Sliders:** the label and the value in words stand above the line. The line is 4 high, its knob 16, and the whole height of a control can be hit. Under the pointer the knob gets an edge of 2 in the colour of the text.
- **Knobs:** the label stands above, the value in words below, both in the middle. The scale goes over 270 degrees and is open below. The cap is dark in every look and lit from above; where the ground is dark, too, it has a thin edge. The value is said by the pointer and the arc, never by the colour alone. A disabled one has a ring of dots in place of the cap.
- **Number fields** have the buttons for one step, up before down, inside at the right. They are no stops of their own, because the arrows of the keyboard do the same.
- **Colours to pick:** the colours reach half a knob beyond its last place, so the pure ones are easy to hit. The knob has a ring in black and white, which is seen on every colour. The area has square corners. A swatch is 24, 8 from the next one, and the chosen one has a tick.
- **Disabled:** no fill, pale words and a dotted edge in the colour of the edge of a field.
- **Danger** is said by the words of the button, red alone says nothing.
- **Sizes of text** follow from the size that the program chose for its body.
- **What opens above the rest:** the colour of the surface, the edge of a field and a shadow, 4 away from its control and from the edge of the window. Below its control, above where there is more room; a submenu right, else left.
- **In a menu** the marked entry has the colour of the selection, for the keyboard also a ring of 2 inside of the row and the letters underlined. Keys and headings have the colour of explanations, disabled entries the same but paler, with a dotted edge.
- **Tooltips** show after half a second, in the size of a note and at most 340 wide.
- **Motion:** none that carries a meaning.
- **Icons:** an icon stands for a meaning, never for a picture, and has words beside it or in its hint.
- **Dialogs:** at most 480 wide unless the program says otherwise, 24 away from the edge of the window, the page behind them dimmed by half. Title at the top with the cross beside it, buttons at the bottom; between them the content scrolls.
- **Order of buttons**, as in Windows: at the right the deed, the other answers, Cancel, Apply; at the left what is no answer, such as Help. Without room for one line the answers stay at the right and the others get a line of their own below.
- **Where something can be lost** the focus begins on Cancel, and the button of the deed is red and names it.
- **Settings:** the name above its control, a switch before its words, the explanation below in the size of a note. Fields and lists are at most 360 wide. What a search found has the colour of the selection and an edge in the accent.
- **Finding by typing:** the letters that were found have the ground of the selection and an edge in the accent, in a palette, in a choice with a search and in settings. In a palette the group and the keys have the colour of explanations.
- **Lists and tables:** a chosen row has the colour of the selection and an upright mark at its left, so it is not told by its colour alone. The row of the cursor has a ring while the list has the keyboard. The bar takes its own room and never covers a row. In a head only an arrow says how it is sorted, and thin lines show where a width can be dragged.
- One main button per group.
- **Tabs:** the chosen one has the colour of the text and a bar of 2 in the accent below it, the others are pale, with a ground under the pointer. A line of 1 goes below all of them. The ring lies inside of the chosen tab. A title is at most 200 wide. A bar of 2 in the accent shows where a dragged tab would go.
- **Borders between two parts:** a line of 1 in a gap of 8, all of which can be dragged; under the pointer and while it is held it has the accent. The ring lies inside of the gap.
- **Shortcuts** look like a text field that cannot be written in. While one is recorded the field has the edge of the focus and says so in words.
