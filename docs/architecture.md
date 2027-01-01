# Architecture

What the parts are and why. Change this file together with the structure.

| Crate | What it does |
| --- | --- |
| `crates/rcubes` | the building blocks |
| `crates/rcubes-test` | tools for tests, also for the programs; knows iced but not `rcubes` |
| `crates/gallery` | shows every block in every state; the test pictures come from the same pages. It is no package on crates.io |

| Module of `rcubes` | Task |
| --- | --- |
| `theme` | colours by role, contrast, measures, density, the way to iced's theme and back |
| `icon` | the icons that every program needs |
| `text` | sizes, shortened text, names that hide something |
| `input` | buttons, alone, in groups and of two parts, segments, links, fields for text and numbers with their label, slider with one end or two, knob, checkbox, radio buttons, switch, colour picker |
| `date` | a day: a month to choose it in, a field to type it, a span of days in both, and the little that both need to know about dates |
| `time` | a time of day: a field to type it with a list to choose it from, reading and writing with 24 or 12 hours |
| `calendar` | events in the hours of days and weeks, in a month and a list: to look at, choose, drag and write |
| `pick` | a font out of the list that the program gives, and a path with a button to look for it. Neither reads the disk |
| `focus` | Tab, the ring, arrows, letters, several windows |
| `access` | label, role and state of every block |
| `reader` | what `access` collects, for the screen readers of Windows and Linux, and what they wish. A feature |
| `form` | which fields somebody has left, what is wrong with them, whether something has changed, and the way to the first fault |
| `pads` | a grid of keys to hold, on top of `input::hold` |
| `disc` | a large disc that a hand turns, with two zones |
| `wave` | a sound as a picture, running or as a whole, with beats, flags and a part that repeats |
| `meter` | how loud each channel is, for a program that gives new levels many times a second |
| `notice` | bar of messages, toasts, progress, a ring that fills or turns, a pane whose content is on its way, empty or not to be had, count, parts that fold |
| `float` | what opens above the rest: tooltip, popover, menu, select, choice with a search |
| `layout` | dialogs, rows of buttons, pages of settings, wizards and their steps |
| `list` | rows of any content: which are in sight, what is chosen, the scroll bar, wheel, finger, keys and letters |
| `kanban` | cards in columns, one list for each, and what becomes of a card that goes from one to another |
| `table` | a list with columns below a head |
| `properties` | what a thing is like: a table of names and values of several kinds, in groups |
| `rules` | conditions with "and" and "or", in groups: the data, what the program can compare, and a tree with their controls |
| `pairs` | names and values that somebody adds to, orders and switches off |
| `palette` | finds one of many things over the window |
| `tree` | a list whose rows stand in each other |
| `data` | JSON and the like: the data, what is open and typed, and a tree with two columns |
| `tiles` | a list with several rows beside each other |
| `signs` | emojis or symbols in groups to choose from, with a search that keeps the keyboard |
| `branch` | a field that chooses one or several of a tree, with a search, and with branches that load later |
| `brief` | a list whose rows go down and on in the next column |
| `person` | a round picture of a person, else the first letters of the name in a colour of its own; the program reads the file |
| `words` | feature `words`: what blocks ask for in four languages, for programs that take it. No block does |
| `path` | where one is: the steps from the root to what is open, and what reads them from a path |
| `tabs` | titles of pages in a row, with the list of all where they have no room |
| `menu_bar` | the menus of a program in a row at the top of the window |
| `ribbon` | tabs with groups of commands that give way in a narrow window |
| `toolbar` | tools in a line, across or upright, with a menu for those without room |
| `rail` | the places of a program below each other at the edge of its window |
| `status` | one state with its sign, and the line at the bottom of a window |
| `split` | two parts with a border between them that moves |
| `sections` | rows below headings that fold and move: the places of a side bar, and facts |
| `dock` | columns beside the main part of a window, which come, go and give way |
| `timeline` | tracks with blocks on an axis, the ruler, magnets, and what a drag would do |
| `chart` | numbers as lines, areas and bars, the axes with round numbers, and what is painted anew when values come in |
| `annotate` | the notes on a picture as data with their steps, which part may be cut out, and all of it as items of a board |
| `board` | items that lie freely, what is in sight of them, what a drag would do, what pulls on the way, and the overview |
| `print` | paper and margins in points, which pages are seen and how large as data, where lines end, the settings, and the pages as items of a board that is only looked at (`board/sheets.rs`). What is on a page is a list of texts, lines, areas and pictures (`print/page.rs`); the preview shows it, and `print/pdf.rs` writes a PDF from it, with each letter where the text engine of iced has put it |
| `chat` | messages of two sides below each other, each as high as it likes, and the field for the next one |
| `system` | what somebody has set in the system, as the program asks for it; only this module knows the package that reads it |
| `geometry` | size, place and maximized of a window for the next start: when to save, and what cannot be opened |
| `shortcut` | a shortcut as text, in words and in signs, and drawn as keys; recording one; which keys are possible next |
| `command` | what a program can do, said once: it makes the blocks of `input`, `toolbar`, `float`, `palette` and `ribbon`, and answers the keys |
| `undo` | the steps of a whole program with their names, and whether its data are saved. Plain logic |
| `look` | how a block looks and behaves where a program has a look of its own, one value for each block, with the style functions of iced. Without one nothing of it runs |

## Rules for every block

1. **The program keeps the state.** A block draws and reports. Only what nobody would save stays inside: focus, a drag that is going on, what the pointer is over.
2. **No texts in the library.** The program gives them in, in its languages. A block that needs words has a parameter for each. Only the feature `words` has some, off without a call for it, and no block takes them by itself.
3. **Everything works with the keyboard**, and the focus can be seen. Colour is never the only sign.
4. **Label, role and state** belong to every block from the start (`access`).
5. **Nothing global.** Colours come from the theme (`Colors::of`), measures from `Density`. Two windows can look different.
6. **Generic over the message and the renderer**, with the theme `iced::Theme`, so blocks and iced's own widgets can be mixed.
7. **Put together iced's widgets where it is enough.** Every own `impl Widget` has to be written again for the next iced.
8. **No `unsafe`, no C code, no feature of iced switched on but `advanced`.** The program alone chooses how it draws. What needs more of iced is a feature of `rcubes` that is off at first: `board`, `chart`, `disc`, `knob`, `ring`, `timeline` and `wave` bring the canvas. So is a large block that most programs do without, such as `ribbon` and `code`, and one that needs a package of its own: `compare` brings `similar`, which is pure Rust and needs nothing more, and `pdf` brings `krilla` and `open`, pure Rust with about twenty small packages. `reader` brings `accesskit`. `rcubes-test` is for tests and brings its own renderer and font.
9. **A resting window draws nothing.** A block asks for a new frame only when something changes.
10. **The shape of a view stays.** A wrapper that is there only sometimes costs scrolling, caret and focus.

## The keyboard

`focus::Window` goes round the content of each window, `focus::Area` round each dialog, `focus::Stop` round each control. The window looks at its stops with an operation of its own, so nothing reaches another window; an operation that a program starts reaches one window with `focus::within`. An area of a dialog lies over the rest in the view, not in an overlay of iced, and what is below stays in the view.

A stop is known by its `id`, and without one by its label. When either changes, it counts as another control and loses the focus, so nobody presses "Delete" with the second Space that was meant for "Save". A control whose words change while it stays the same, such as "Play" and "Pause", needs an `id`.

A toast stands beside the work: Tab and its letter reach it, but it never takes the focus, and when it goes with the focus, the window gives the focus back to where it came from (`Edge::Aside`). Its queue and its clock are the program's; the view only tells when the pointer or the focus is on it and when its time is over.

A column beside the main part of a window is aside, too (`Edge::Docked`). Escape leads out of it, and `Edge::Main` says where the focus goes when it was never in the main part. When nothing there takes it, nothing has the focus, and the keys are the program's. A place is remembered by its number without the stops in columns, so it stays when a column goes. While a column stands, the focus stays in it, also when the control that had it became another one; the next one there takes it. One that gave the focus up by itself does not get it back. A column knows from the window when an area that was opened from it has the focus (`walk::Holds`), because what lies in an overlay cannot say where it came from.

The arrows go between the buttons of one row (`layout::Buttons`). The window leads them before the content sees the key, because a button has no use for an arrow; every other control keeps its own.

A block with such a row of its own may stand in the row of another one: then it is a part of that row, and the arrows go through all. Segments are one stop and keep the arrows for themselves.

A bar of tools, of places or at the bottom of a window is one stop for Tab as a whole (`Edge::Tools`), as the bars of the ribbon are, and Home and End lead to its ends. In one that is higher than wide Up and Down go round.

A field of iced puts its caret at the end whenever it gets the focus. So the window notes the caret when a dialog or a popover takes the focus, and puts it back afterwards.

When a wizard shows another step, the window leads the focus into its page (`Edge::Wizard`). Only the window can do that: it knows whether an area lies above, and whether the focus is elsewhere and stays there. The heading of a page is a stop only where the page has no other one.

**The shortcuts of commands come last** (`command/answer.rs`). They stand round the content, also round `focus::Window`, so a key that anything has used is captured by then. Only two things are looked up when a key belongs to a command (`focus/cover.rs`): whether an area is open that lets keys pass, such as a popover, and whether a text field has the focus, which does not capture the keys that it has just no use for. A control that says nothing counts as a text field, so that those of iced and of programs are safe. So a block that takes the focus and no text tells an operation of itself with `focus::no_text` and never with `focusable` alone; a check walks through all pages of the gallery and finds one that does not.

## Screen readers

`reader` hands what `access` tells to `accesskit`, and that to AT-SPI on Linux (`accesskit_unix`) and to UI Automation on Windows (`accesskit_windows`). It is a feature.

- **A widget round the window does it** (`reader/live.rs`), not a subscription. It gets every picture, so it sees each change once, and it reaches what lies in the overlay of iced. A message for each picture would draw the next one for ever.
- **The threads of the system only note** what a reader wants (`reader/seat.rs`) and ring. The one task of `listen` hears that and has iced draw a picture, so the program gets no message of its own. Collecting and doing happen on the thread of the window.
- **What costs nothing:** nothing is made before `listen` runs, so no test of a program reaches the bus of the machine. Without a reader a picture looks at one number. With one the tree is made anew with each picture and handed over whole when it differs, because the system may have forgotten the last one.
- **What belongs to what** (`reader/collect.rs`) comes from the depth at which an operation meets it, and for what a widget tells right behind itself, from its place. A dialog begins and ends by the same marks as for the focus.
- **A text with formats** (`reader/text.rs`) tells its paragraphs, and the letters of each part as a run with its look. The field itself has no value then, so nothing is told twice. Of 10,000 words that is much, so the editor first compares itself with how it stood at the last picture (`rich/widget/told.rs`), and when nothing has changed, the nodes of the last picture stay.
- **A name that stays** (`reader/tree.rs`) is made of what a control belongs to, its role and its id or else its label, the rule of `focus::Stop`. Two that are the same in that go by their order. A `Status` has no label in its name, so other words at the same place are news of the same one.
- **What a reader wishes is done with the ways that are there** (`reader/act.rs`): a stop is led to and pressed as by its letter, anything else gets a click where it is seen, a field gets words as from an input method. One wish goes with one picture, because the layout is old after it. What has to scroll first is pressed with the next one, because a list builds its rows only then. Each event looks anew for what lies above, as in iced, because the one before may have closed it.
- **On Windows** the adapter puts itself before the procedure of the window, which has to happen before the window is seen. iced shows a window before any task of it runs, so `open` opens it hidden and shows it afterwards. All `unsafe` for that is in `accesskit_windows`.
- **No new runtime:** `accesskit_unix` runs its small executor on one thread of its own, and `zbus` waits with `async-io`. It does not matter which executor iced has.

## Fields

**A field of several lines is the editor of iced, as high as all of its text**, and `input/area/lines.rs` shows a part of it. The editor can scroll by itself, but it does not tell where it stands, keeps every turn of the wheel for itself and does not hear a finger. iced tells where the caret is only while nothing is marked. So the end that moves is measured then, counted from the last place that was known (`input/area/place.rs`). While somebody writes, the window asks once more where the caret is, because the page around a high field has to follow it, too.

With 10,000 lines a key takes 1 ms and a new width 6 ms. A program that draws with the processor needs 60 ms for each picture of such a text, because `tiny-skia` draws the lines that are out of sight, too; a graphics card does not get them.

**A field and its list are told as one part with the focus** (`focus::Live`). While a row of the list has the keyboard, the row is told as focused and the field is not. The field stays the stop, so typing goes on in it.

**A suggestion belongs to the text it was made for** (`float/suggest.rs`). All keys of a fast hand may come with one frame, when the list still shows the rows of the text before. So Enter is left to the field, and it takes a row only when that row was made for what stands in the field now. In a `float::Combo` such an Enter does nothing, and the next one takes what is seen by then.

**A list of names asks its field** (`float/mentions.rs`). The text belongs to the program and the caret to the field, and iced tells neither to what is around it. So the list sends an operation with its question through the field, which answers with what stands before the caret (`Here`), and another one with what to put there (`Wants::Put`). A name goes in with the next event, when the program has answered to all letters before it: Enter in one batch with letters waits for that and never takes a name for older ones. In the text editor a mention is a link whose target begins with `mention:`, because a `Format` with one more field would break programs that build one.

**A chat stands at a message and not at a height** (`chat/stand.rs`). Nobody knows how high a message is before it is laid out, and to lay out ten thousand of them takes too long. So the place is the message at the upper edge and how much of it is above, or simply the end. Nothing that comes above or below moves it. Only the scroll bar needs the height of all of them, and guesses those that nobody has seen.

**Chips and filters are one widget** (`chips/flow.rs`). It measures each text once and draws and tells only what is in sight, so ten thousand chips cost little. A chip with the keyboard is a stop of its own before the field, and the field really has no focus then.

**A shown password is known only to the field** (`input/beside.rs`). The program does not hear of it, so it cannot leave it open. What `access` gets says nothing of the text, and the system is told all the time that this is a secret field.

**Undo goes the way of a key** (`input/past.rs`). The program owns the text, so a step is made of the text before and the one that the view shows afterwards, and whatever the program made of a key belongs to it. In a field for one line the earlier text goes into the field of iced as from the keyboard for Chinese and others (`input/edits.rs`), so the field and the program get it at once. A field for several lines has only actions (`input/area/edits.rs`): the place of the step is looked up in a copy of the text that is broken into the same lines, and the actions are tried out there first. If they lead elsewhere, the whole text is replaced.

**Undo of a program keeps steps and not states** (`undo.rs`). What our programs take back are letters in folders, names of files and marks in them, so there is no state to put back, and a copy of all data for each step would be large. A step is of the program's own type and is lent out changeable, so it may also be the old data. Each state has a number that never comes again, so "saved" stays right when steps are dropped.

**The window tells its fields of their menu** with an operation, because fields stand inside of other blocks that know nothing of it. Without words nothing goes through the view.

## Dialogs and settings

- **`layout::over` puts the dialogs over the page**, inside of `focus::Window`. The page is always the first layer of a `stack`, so it keeps its state. The dimmed ground takes the pointer. The dialog takes every key that nothing in it used, so neither the page nor the program acts on it; only Tab goes on, to the window. For 0.4 seconds after it opens it takes no click: the second click of a double click on "Delete …" would answer a question that nobody has read. A test that clicks in a dialog has to wait for that long.
- **Escape** comes before the content, because a field of iced would only give up the focus. An open list or menu inside still gets it first.
- **A row of buttons knows the places**, the program only says what each button is for.
- **A page of a wizard is another one with each step.** It begins with nothing of the one before, not its scrolling and not its caret; what was typed is the program's. It scrolls by itself, so the steps and what is missing stay in sight. A part that has no room (`layout/placed.rs`) keeps its state but is not drawn, is told to nobody and gives up the focus.
- **A page of settings is a list** of entries made of the blocks of `input` and `float`. The page reads names, explanations and values from the list for the search and the letters. The program keeps the values and what was typed. What somebody typed into a setting is never looked through.
- **A list builds its rows when it is laid out**, and only those in sight, because only then it knows its room. It knows a row by a key of the program and never by its number, so what is chosen, what stands at the top and what a control in a row remembers stay with the row when others come or go. The program holds what is chosen (`Chosen`), the list holds where it is scrolled to. It looks through all keys only when something happened, never to draw.
- **A table is a list below a head**, both from one description of the columns and one calculation of the widths. So a title cannot stand beside its cells.
- **Properties and pairs are tables with cells.** What they add is one value of state (`sheet.rs`): the cursor and a text on its way. It makes a change for the program out of each event, and holds the text that the program has just got, so that `refuse` can put it back. A heading of properties is a row, so that the arrows reach it. The empty row of pairs becomes a row with the next key when somebody types in it, and the program gives that key in: so field and cursor stay while the row becomes a pair.
- **A list says where rows go, and the program moves them.** What is dragged within a list is known only to the list, like a thumb that is held. What goes from one list to another is kept by the program (`Hand`), because no list knows of another one. A place is named by the row beside it and never by a number, which would be wrong as soon as a filter hides something.
- **A tree and tiles are lists.** A tree gives each row an indent and a sign, tiles give each line several rows. So choice, scrolling, finger and letters are the same code. The program flattens its tree, because only it knows what is in a folder that is not loaded. Rows of a tree go into a row and before another one in it (`Spot`), both named by their keys. That is all a program needs, however it keeps them, and it is right also when others come or go meanwhile. A row that does not exist yet has a number in the list and no key, so whatever is about keys passes over it.
- **A task board is a list in each column.** So only cards in sight are built, and dragging, fingers and the clipboard are those of `list`, with one `Hand` that the `State` of the board holds. What the board adds is about all columns together (`kanban/desk.rs`): they go to the side while a card is at an edge and under a finger that swipes, and Left and Right lead to the next one.
- **Rules are a tree with controls in its rows.** The data are a tree of values with a key each, so that a line stays the same one while others come and go; the keys are no part of what is saved or compared. A change always makes a new condition out of the old one, and the state puts it in its place. The text of a half typed number stands in the state and never in the data.
- **A block can lead the keyboard into itself** (`led.rs`). Its state counts up and names a part; the widget looks for that part in its own content and nowhere else. So a program needs no task after a card was moved or a line was added.
- **Cells and columns with arrows are modes of the table.** `Table::cells` and `Table::tree` give the list below where the columns stand, and it does the rest: the pointer, the keys, the field over a cell and what a reader hears. So a table in groups, a tree with columns and an editable one are the same code.
- **Data stand one after the other, not in each other.** `data::Data` is one row of nodes with their depth and size, so reading, copying, changing and letting go of it never goes into itself, however deep it is. It reads JSON itself, because numbers have to stay as they were written.
- **Sections are a list, too.** Headings and rows are lines of one list, so arrows, letters, finger and scrolling are the same code. A heading is let go on another heading and not in a gap, because the rows between them are no place for it.
- **A calendar is a picture**, not a tree of widgets: each view is a plain function that gives shapes and what each one stands for. So a test asks the picture without a window, the pointer, a finger and `access` ask the same places, and a drag is only another picture. The program keeps the events, the days and what is chosen; the widget keeps only what nobody would save: the drag, the title that is typed, the scrolling. It knows no time zones and no clock, because the library has no crate for them.
- **Tabs are one widget**, not a row of buttons: only what measures all of them knows which have room, and a drag goes over all. A tab is known by its key. What does not fit is laid out and not drawn, so its state stays.
- **A path bar is one widget**, too, because only what measures all steps knows which have to go. Where `…` leads is known only then, so the hint and `access` ask the row for it. It knows no paths: a step is a name and a key, and `path::local` and the others make them from text.
- **A border is a share or a fixed size**, whatever the program gives in, and comes back in the same kind. A window that is too small moves it only on the screen. So nothing is lost, and the program hears only what a person did.
- **Which columns stand only the layout knows**, because it knows the width. So a dock decides there, a column without room loses its state and gets no event, and the program hears of it with the next frame. The message that ends a move is kept in the state, because the view after it may no longer have the column. The five parts of a dock keep their places, so nothing happens to the main part. The border of a column is a `Split` without parts that lies over it.
- **While a shortcut is recorded, all keys belong to the recording.** It tells the window so with the operation that finds the stops, because the window sees Alt with a letter and the arrows before its content does. A dialog and a popover ask the same way before they take Escape, also for a tab, a border, a column or a row that is held (`focus::Wants`). Who has which shortcut only the program knows.
- **Entries come and go**, by the search or because one depends on another. Each keeps its state by its group and its name.

## What opens above the rest

A dialog covers the window, so it lies in a `stack` of the view. A tooltip, a popover, a menu and a list stand at a control that may be deep inside of something that scrolls and clips. In the view they would be cut off there, or the program would have to know their place. So `float` uses the overlay of iced: it has the whole window, its own layer and the first look at every event.

- **The stops are found all the same.** iced gives its operations first to the view and then to the overlay. `focus::Window` does the same when it looks for stops, so a popover is a `focus::Area` like a dialog: the focus goes in, stays, and comes back. `focus::within` reaches it too.
- **A menu takes no focus.** It has all keys while it is open, and the focus stays on its control. Its entries report themselves to `access`.
- **The shape stays.** What is open is no child of the layout, open or closed. A popover has one more tree of state behind the one of its control.
- **A menu bar is a widget that opens the menus of `float`**, one at a time, in one overlay that covers the window. So the next title opens with the same event that closes the last one, and no frame shows none of them. The titles without room are the entries of one more menu. An open bar is an area for `focus::Window`, so a field gives its caret away and gets it back at the same place.
- **Alt belongs to one part of a window.** With the operation that finds the stops a ribbon tells which letters its tabs have, and the bar leaves those, Alt alone and F10 to it, wherever both stand in the view. Without a ribbon all of it is the bar's.
- **Keys that are possible next only look on.** Their list is an overlay that captures nothing. A key takes it away at once, before the program knows what the key means, and only another list brings it back.
- **Below it the pointer reaches nothing**, because the overlay also answers for what lies beside it. A right click beside a menu closes it and goes on, so another menu opens there.
- **What a popover opens stays inside of it.** iced asks only the topmost overlay for the pointer, and a tooltip says nowhere; then what lies below the popover had the pointer.
- **A choice with a search is a field with the list of a select.** The field keeps the focus and the letters, the list takes the arrows. Nobody would save what is typed, so the control keeps it. Only the rows in sight are measured, marked and reported. While the list is open each new view searches all options again, because they may be others: 7 ms with a hundred thousand.
- **A palette is no overlay** but lies over the page as a dialog does. The program keeps its `Finder`, because it says which commands there are and which were used last. The page tells the finder how many entries fit, so a low window shows fewer and cuts none.
- **Who keeps what is open:** the program for menus and popovers, because their content depends on it. A select keeps it itself, and so does a menu with its submenus: nobody would save that.
- **A menu in which typing searches has no field.** It takes the keys before the menu does and hands them on one by one (`float/seek.rs`), because the program keeps the text and picks the entries. Several keys may come before the program has answered, so each says what it does and not what the text is now, and Enter waits until the entries for the text are there. The entries change under the menu, so it keeps its width and its side.
- **A menu that asks a question** takes no click for 0.4 seconds, as a dialog. The program says so, because only it knows what is a question.
- **A click belongs to the entry that it went down on.** When the entries change, the rows scroll or a submenu changes in between, it does nothing.

## A colour while somebody picks it

Grey has no hue and black no saturation, and a half typed value is no colour. So the program keeps a `PickedColor` instead of a bare `Rgb`: the place in the area and on the line, and the text. All parts of the picker show this one value, so they cannot differ. What is saved is its `rgb`.

Slider, area and line of the hue are the same widget (`input/drag.rs`) with another face, so drag, keys and the one end for each change have one set of rules. iced has gradients of eight colours at most and the graphics card mixes them in a curve, so the area is put together of narrow columns with exact colours at short distances (`input/color/paint.rs`).

## Bars

`toolbar` and `rail` are one widget (`bar.rs`). What has room is known only when it is laid out, so it makes its parts then, as the ribbon does, and each keeps its state under its name. How many show is a function of lengths alone (`bar::room_for`), so every width can be tested without a window. The bar itself keeps which of its menus is open, because no program would save it; what the program has to hear goes through `Act::Say`. When the part with the keyboard loses its room, the bar gives the focus to the last button in the same step, before anybody can press a key.

A place of a `rail` takes what is in the `Hand` of a list as another list does: the program gives the hand to both. Whoever holds it lets go for all of them, so each looks with the next picture whether the program has emptied the hand, and says so if not. The bar tells which place it is over only when that place takes it.

## Links in a text

A text with links is one paragraph, so it breaks into lines as any other text. Over the words of each link lies a button that shows nothing, in a `Stop`, so mouse, finger, focus and `access` are those of every button (`input/link.rs`). A link can go over two lines, so the paragraph says which of them the pointer is on, and it draws line and ring itself. iced takes the colour of a piece when it lays out the text, and the theme is known only when it draws. So the paragraph is made once more when the colours change.

## Dates

Year, month and day, weekday, length of a month, number of the week and going on by days and months: that is all a month to choose from needs, about a hundred lines (`date/day.rs`). So there is no crate for dates. A program has one already, and another one in the interface of this library would bind both.

The names come as `Words`, a trait, because a month needs six of them and one for each day. The month is no feature: it needs nothing of iced beside `advanced`, so a program without one has only a few files more to build.

The month below a field has all keys, as a list of a select has. It is the panel of a popover (`float/popover.rs`) that closes itself, and no `Area`, so it also works without a `focus::Window`.

A time below a field is one of a list, so it is the list of a select (`float/open.rs`) and no panel. The field, its button and the keys are the same for both (`input/opens.rs`). The times are made when the list opens and not with each view: a page may have many fields, and with a step of a minute a list has 1440.

## The knob

An arc and a cap that is lit from above need the canvas of iced, and that brings a library for shapes. So the knob is the feature `knob`, and a program without it builds nothing of both. It is a widget of its own (`input/knob/turn.rs`) and not a `Canvas`, because a stop inside of it has its focus, label and state as every control does. Steps, wheel and the one end for each change are those of the slider; only the drag differs: it counts from where the hand went down, up and down alone, and stops at the ends, so it turns back at once.

The value below it is a field of its own (`input/knob/entry.rs`). It keeps what is being typed until Enter or until the focus goes, because half a number must not turn the knob.

## The waveform

It is painted in tiles of 256 points (`wave/widget.rs`), counted from the beginning of the sound. A running one only moves them, so a picture costs nothing but a few lines, and a column always stands for the same moment and does not flicker. `wave/peaks.rs` keeps the loudest points of longer and longer moments, so a column looks at four of them at most.

## The timeline

It is painted in layers (`timeline/widget.rs`): the tracks, the ground, the blocks, their names, the names of the tracks, the ruler, and at the front what moves all the time. Each but the front stays until something in it changes, and only the canvas of iced can keep what was painted. So the timeline is a feature. A layer paints its texts over its shapes, and nothing of it is seen outside of its part; that is why they are several. With a mark that runs through 5000 blocks in sight none of them is painted again.

Whether something has changed a number says that is made of all tracks and blocks when the view is built, so the program need not count changes itself. What a program paints on it has a stamp of the program.

A drag is a wish: so far along, to that track. `timeline/change.rs` makes a change of it with the magnets, the rule of the program makes of that what is allowed, and the timeline shows the blocks as they would lie then. Letting go sends the same change. So what is seen is what comes, and the program holds nothing for a drag that is dropped. The keys go the same way, without magnets.

The axis is a number without a meaning. What a program needs beyond blocks, such as lines of values or marks on the ruler, it paints and holds itself (`paint`, `owns`), with the places from the `Plan`.

## The ribbon

What a command looks like depends on the width, so the ribbon makes its parts while it is laid out (`ribbon/band.rs`), as `Responsive` of iced does. Each part keeps its state under the name of its command, wherever it stands: the focus and an open menu survive when a large command gets small. The calculation of what gives way (`ribbon/fit.rs`) gets only the widths of the words and gives only numbers, and the same numbers draw the band.

A command is put together of the blocks that are there: a button of iced in a `Stop`, a `Tooltip` and a `Menu` round it. The parts speak a message of their own (`ribbon/face.rs`), because one press may mean two messages of the program: close what is open, then run the command.

The keys of the letters go to a layer above everything (`ribbon/letters.rs`), or a field that has the keyboard would write them. The keys of a fast hand come in one go, all of them before the view shows what the first one did. So the layer remembers how far the letters have led (`Ear`), and keeps what is for a view that is not there yet until it is. It has no letters without a tab that has some, and none while a dialog or a popover above it has the keys: the window tells it so (`walk::Cover`), and for its own layers the program (`Ribbon::covered`). All commands are one stop for Tab (`Edge::Bar` in `focus`), or thirty of them would lie between the tabs and the page.

Nothing is open that cannot show: with the next frame the ribbon tells the program once what is gone, and only that closes, if it is still open when the program hears of it. When the part with the keyboard goes, the button gets it behind which its command is now. When the program does not have the command any more, or the other tab has none like it, the row of the tabs gets it, also in a folded ribbon and from a bar for quick access. It is never another command: that would run with an Enter that was meant for the one that is gone. When the tabs take no keyboard, nothing has it.

What a user made of the ribbon (`ribbon/arrange.rs`) is keys and names only, without a form for a file and without a crate for one: the program writes the public fields. What this version does not know stays at its place in the list, but counts nowhere else (`change`). Fixed tabs and groups are only the first and the last ones, so nothing that moves ever has to go round them.

Content of the program at a command goes to the `Ribbon` with the name of the command (`Ribbon::panel`), as a function that makes an element with messages of its own, asked only while it is open. So only `Ribbon` has the renderer as a parameter, and `Command` and `Group` can be copied. Such a message closes nothing (`Act::Keep`).

A command is known by its name and by where it stands (`Spot`): the band, the row of the tabs or a quick access bar, and which of several with that name there. The same command can stand in two of them, each with its own focus and menu. What is open is in the `State`, and all of it can be asked and set, because a program may keep a part of it elsewhere.

Whether a key means something for the ribbon is calculated from the ribbon as the program makes it, without a window (`ribbon/press.rs`). A program that hands out all keys itself asks there (`Ribbon::led`); else the widget does the same with the same table of letters.

Each bar and each form of the band is a file that adds its parts with their places: `top.rs`, `quick.rs`, `hidden.rs`, `classic.rs`, `one_row.rs`. `band.rs` alone is the widget.

## Tests

Behaviour is tested with `rcubes_test::Rig`: real events in, messages out. Every page of the gallery goes through all tools of `rcubes-test` (`crates/gallery/src/checks.rs`), a new page by itself. A program takes `rcubes-test` as a dev-dependency and does the same with its own windows:

| Tool | What it finds | What it does not see |
| --- | --- | --- |
| `rig.misfits(&theme)`, `rig.misfits_in(&theme, &windows)` | text that is squeezed, cut off, outside the window or below other text, also after scrolling; the second for several windows at 100, 150 and 200 percent. The program calls it for each language | a long value or placeholder in a field, text editors, text in pictures or covered by one, letters that no font has. Text below an opaque area is taken for covered on purpose, as by a menu |
| `rig.restless()` | a window that still asks for frames 2 seconds after the last event | what a subscription does |
| `pictures::compare(folder, &pictures)` | every dot that changed, a missing picture, one that no test draws | whether it was right before |
| `lint::check(folder, &rules)` | controls without the keyboard, fields without a label, fixed colours, with file and line | controls under other names or behind macros |

- Each tool returns lines of text, and the test asserts that there are none.
- A larger scale of the screen is a smaller window for the layout: 1280 dots at 200 percent are 640 points.
- `misfits` reads what the renderer was told to draw, with the real letters and lines. So a text that shortens itself is right without further words.
- The tests have no fonts of the machine, only Fira Sans. A program gives its own with `rcubes_test::load_font`.
- `RCUBES_PICTURES=renew cargo test --locked -p gallery` writes the pictures in `crates/gallery/pictures` anew. Look at them before the commit. Without it, the new picture and one with the changed dots in red lie in `pictures` in cargo's build folder.
- An exception for `lint` stands beside the code with its reason: `// no-keyboard: …`, `// no-label: …`, `// fixed-colour: …`. The names of the wrappers that count are given in `Rules`.

A test of colours goes over `Colors::ALL`.

## Versions

Semantic versions. iced is part of the interface of the library, so another iced is always a breaking version: before 1.0 the second number, after it the first. 1.0 comes after the first change of iced that went well.
