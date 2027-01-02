# Changelog

What changes for users, newest first.

## [Unreleased]

## [0.15.0] - 2027-01-02

### Added

- `calendar::View::Plan`: one day from left to right, with a row for each calendar. `Calendar::people` puts a row for each `calendar::Person` below them, such as for the guests of an event.
- `Rich::edit_held` does what `edit` does at a place that was held with `Editor::hold`.
- `Rich::seen` are the blocks in sight, `Rich::wrapped` is another number each time the lines may stand elsewhere, and `Rich::at` is the text under a point of the window.
- `rich::doc::Block::of` makes a block with a text in one format.
- `focus::Window::drags` shows the sign for what the program drags with code of its own, and `carry::There` says what letting go does there, also in words of the program with a picture, or why it does not go.
- `focus::Window::leads` with `false` leaves the keyboard and the focus to the program. The sign and the menu of the fields go on.
- `look::Menu::pictures` is the size of the pictures in a menu. Ticks and icons keep theirs.

### Changed

- `calendar::View` has one more case. Who matches on all of them adds `View::Plan`.
- `theme::Colors::of` takes a colour that lets the ground through as it is seen there. Before, a marked ground of 16 in 100 of the accent counted as the whole accent.
- Why something cannot be let go somewhere has two lines in the sign before it is shortened.
- With calendars beside each other, a copy that is dragged into another calendar shows there.

## [0.14.0] - 2027-01-02

### Added

- `float::Combo::at`: the choice with a search opens at an element that the program draws, such as a tile.
- `input::Field::on_paste`: a message of its own for what is pasted, with the keys or from the menu.
- `look::Pane` for `notice::Pane`, and `notice::Bar::at_action` for a list that opens at the button of a message.
- `ribbon::Event::opens` says which command opens in which part. `Command::menu_lit`, `Command::menu_on_lit` and `Ribbon::led_list` leave the keyboard of the menus and of the list to the program.
- `Calendar` for a program that has the keyboard itself: `writing` shows the title that the program writes, and `Event::Title`, `Event::Field` and `Event::Leave` say what a click means for it.
- `Calendar::hang` opens a card or a menu of the program at an event, at hours or at a day, `calendar::reveal` scrolls to a day or an hour, and `on_scroll` and `scroll_id` tell and name the scrolling.
- `Calendar::carried` with `Event::Over` and `Event::Away` for something that the program drags over the days, and `Calendar::listed` for a list over any days.
- `wave::Wave::beats_color` and `cursor_color` for the lines of the beats and the line where it plays.
- `rich`: plain text with `Rich::from_plain` and `Rich::set_plain`. No key and no tool makes a format then, a tab stays a tab, and the change is one step to undo, together with names that the program keeps with the text (`edit::Way`).
- `rich::doc::mark`: marks of the program on blocks, such as on a signature. They stand in HTML as a class. `Editor::keep_marks` decides at each change which stay.
- `rich::Editor::waves` draws a wavy line under words that the program names, and `Rich::changed` says which blocks to look through again.
- `Rich::place`, `lines`, `in_window`, `scrolled` and `zoomed`: where the text stands in the window.
- `rich::edit::Editor::hold` with `Rich::act_held`: something comes later to the place where it was asked for.
- `rich::Event::Copied` with what was copied, `edit::Editor::rewrite` and `exchange`, and `set_prefix` for what somebody writes in a quote.

### Changed

- `rich::doc::Shape` has one more field, `mark`. Who builds one writes `..Shape::default()`.
- With `look::Focus::Program` the first Escape in a text editor goes on to the program. Before, the editor kept it.
- `calendar::calendar` has one more type, the renderer. Who writes its types out adds a `_`.
- With `look::Focus::Program` a calendar scrolls to what the program chooses. Before, it stayed where it was.

## [0.13.0] - 2027-01-02

### Added

- The feature `themes`, which needs the package `serde_json`. `theme::Saved` reads and writes a theme as a file that several programs share, and keeps the colours that a program does not know.
- `theme::Slot` and `theme::Missing` say what a colour is that a theme does not set, and `theme::Filled::weak` which colours are hard to read.
- `themes::Themes`: a list of the themes with duplicate, edit, delete, import and export, and an editor in which each change shows at once.

## [0.12.0] - 2027-01-02

### Added

- `float::Combo`: `groups`, `details` and `pictures` for its list, which asks only for the pictures in sight.
- `layout::Entry` alone is one line with its name at the left and its control at the right. `Entry::combo` takes a choice with a search, and `Entry::waits` shows that a line waits for something from outside.
- `layout::Settings::lines` and `Settings::cards`, `Group::icon`, `layout::columns` and `layout::lines`.
- `layout::Card`: `icon`, `sign` and `folds`, and `look::Card::edge`.
- `look::Tabs::areas` for the areas in the header of a window.
- `input::Tick::bare` shows only the mark, where its words stand beside it.
- `notice::note`, a hint that stays in the page.

### Changed

- In an open `float::Combo` and `float::Several` the keys Home and End go to the first and the last value while nothing is typed.

## [0.11.0] - 2027-01-01

### Added

- `carry`: whoever drags something sees what it is, what letting go does and where it goes. A sign at the pointer says so above everything in the window, also between two blocks, and the pointer changes with it. Shift moves, Ctrl copies, both make a link, and the sign changes at once. Lists, tables, trees, titles of a table, the task board, rules, tabs, the grid, chips, the navigation bar, the calendar and every `goal` take part. A screen reader gets the same words.
- `Hand::icon`, `Hand::count` and `Hand::effects`: what is dragged and what may be done with it. `Goal::name`, `Goal::effects` and `Goal::refuses`: what takes it, or why not.
- `focus::Window::drag_words`, `on_effect` and `drag_sign`: the words of the sign, what the program hears of it, and a window without it. `Language::drag_words` has the words ready.
- `Calendar`: Alt with an arrow moves the chosen event, and with Shift it gets longer or shorter. Before, these keys went on to the program.
- `Icon::Move` and `Icon::Forbidden`. A program that keeps a list of `icon::COUNT` icons has two more in it.

### Changed

- While something is dragged, the sign of the window stands at the pointer instead of the card of the list, also outside of the list. `look::Drag::no_words` still leaves it out.
- `focus::Window` is an element only with a renderer whose font is `iced::Font`, as all of iced are.
- The pointer says over a tab, in a grid, on a timeline and over a locked event of the calendar that nothing can go there.
- A list whose program is told of scrolling lays its rows out once for each notch of the wheel, not twice.
- A menu of a fixed width, `look::Menu::width` with the same number twice, measures only the rows in sight. A long list of fonts opens without loading every one of them.

## [0.10.0] - 2027-01-01

### Added

- `kanban`: a task board. `Kanban` shows cards in columns that are moved with the mouse, a finger or the keyboard, within a column and to another one. The program keeps the order, says which column takes which card, and does the move, `Move::bring` helps. A column can have a limit that shows, be folded and have a hundred thousand cards.
- `rules`: conditions that somebody puts together with "and" and "or", also in groups. The program gives the fields, their comparisons and the kind of value of each, and gets plain data that it saves. `Group::holds` puts its answers together. What is missing is said when somebody leaves a condition, or with `State::check`.
- `branch`: a field that chooses a folder or a subcategory, one or several. The closed field shows the way to the chosen one. It opens a tree with a search that shows what was found with all it stands in. What is in a branch can be loaded when somebody opens it.
- `float::Mentions`: names that a text field, a text area or the text editor proposes after a sign such as `@`. Enter or Tab takes the one that is lit, Escape closes only the list. In the editor a mention stays one piece that knows its key: `Document::mentions` finds them, `html_in::with_mentions` reads them.
- `chat::Chat`: messages of two sides that stay at the end while more arrives, and at the same line for whoever reads further up. `chat::Entry` is the field below it, in which Enter sends. `chat::reading` shows a text with formats in a message.
- `Rich::renew`: another version of a text that arrives bit by bit; what is marked stays so. `rich::Editor::whole`: as high as its text.
- `TextArea::enter_submits`: Enter submits, and Shift+Enter begins a new line.
- `reader`, a feature: screen readers of Linux and Windows read a window and use it, also the text editor with its formats and its caret. `reader::Window` goes round the content, `reader::start` or `reader::listen` waits for readers, `reader::settings` and `reader::open` open windows that they can find. On Windows it is built and not yet tried, on a Mac it does nothing.
- `rail::Place::menu_lit` and `menu_on_lit`: the program has the keyboard of the menu of a place in the navigation bar, too.
- `rail::Rail::leads_more`: the program opens the menu of the last button, and hears with `rail::More` which places are in it, when somebody opens or closes it and where the pointer is.
- `Wave::ground`: the colour behind the sound. `Wave::steps`: how far the keys go in a whole one. `Peaks::put`: points at any place, for a file that is read from the middle.
- `Pad::tip`: words in a hint at the pointer.

### Changed

- A waveform and a disc no longer cost a graphics card turns of their own over the whole window: all shapes of a page take one together. A line in a waveform ends at the edge of a pin and no longer runs on below it, so a few dots at the slanted edges differ.
- `Pad::on(false)` tells a screen reader that the pad can be on and is off.
- A disc with the keyboard and without `on_turn` leaves the arrows to the program.

## [0.9.0] - 2027-01-01

### Added

- `Menu::lit`: the program has the keyboard of a menu and says which entry it is on, also in submenus. The menu lights it, scrolls it into sight and tells it to a screen reader. `Menu::on_lit` says where the pointer goes, `Menu::lit_in_middle` brings an entry that was out of sight into the middle.
- `Menu::as_wide`: a menu at least as wide as its control. `Menu::foot` and `Menu::foot_icon`: a line that stays below the entries when they scroll.
- `look::Menu::heading_height`, `look::Menu::foot` and `look::Menu::hovered`: the height of headings, the foot, and another ground for the entry under the pointer than for the one with the keyboard.
- `Dialog::fills_height`: as high as the window, and no wider than it says.
- `rail::Place::lit`, `rail::Place::aimed` and `rail::Place::on_hover`: the program has the keyboard of the navigation bar, says what something is held over, and hears when the pointer comes and goes. `look::Rail::ring` is the ring for it.
- `input::stars`: whole or half stars to rate something, with the mouse, a finger, the arrows and the digits. A press on the last full one takes all back. With `read_only` they only show, also a value such as 4.3.
- `Icon::Star`, `Icon::StarHalf` and `Icon::StarFull`. A program that keeps a list of `icon::COUNT` icons has three more in it. The code of an icon belongs to one version of the library and is not for storing.
- `person`: a round picture of a person, or the first letters of the name on a colour that belongs to it and can be read in every look. The same characters give the same colour on every system, so a program with names from several sources brings them into one form first. `person::photo` makes a round picture of the dots that a program has read.
- The feature `words`: `words::Language` has the words that blocks ask for in English, German, French and Spanish, also as in the United States, Austria, Switzerland and Mexico: months and weekdays, the menu of the text fields, the names of keys, the tools of the text editor, the ribbon and more. `words::Word` has the usual words of buttons and fields. It is off by default, and no block has words of its own.
- `Separators::SWISS`: numbers such as 1'234.5. Where thousands have an apostrophe, a number field reads the straight and the curly one.
- `command::Command`: name, icon, shortcut, whether it can be used and whether it is on, said once. It makes the button, the tool, the entry of a menu, of a palette and of a ribbon. `command::Shortcuts` goes round a window and answers the keys of all commands; they rest while a text field needs them and while a dialog, a popover, a menu or a palette is open.
- `undo::History`: undo for a whole program. Steps have names, those that belong together become one, and it knows whether the data are as they were saved, also after undo, redo and when the saved ones cannot be reached any more. The number of steps and their bytes have a limit.
- `Button::keys`: the keys that do the same, for whoever cannot see the button.
- `palette::Finder::found_places` and `chosen_at`: which of the entries of the program were found, also when they are disabled, and which one is chosen.
- `Table::wide`: all columns keep their width, the first ones stay, and the others scroll to the side, with a bar, the wheel with Shift, a touchpad, a finger and the keys. What the keyboard goes to comes into sight.
- `Keys::found_by`: the program finds the row of a key itself, and a list with very many rows no longer looks through all of them when others come or go, for the menu, for the arrows or for what is chosen.
- `List::swipes`, also for a table and a tree: a finger swipes a row to the left or to the right, and a strip says what that does. `Event::Swiped` tells it, `look::List::swipe` and `look::Swipe` are its look.
- `List::opens_with_keys`, also for a table, a tree and tiles: `Event::OpenWith` for a double click and Enter while Ctrl or Shift is held.
- `on_event_maybe` for lists, tables, trees and tiles: an event may give no message.
- `signs`: emojis or symbols to choose from, in groups and with a search, in a page or in a popover. The program brings the signs with their names, `Picker::recent` puts those used last first, and `Sign::variants` shows them in another way, such as another tone of the skin. The field keeps the keyboard while the arrows lead through the signs.
- `Tiles::groups`: tiles in groups, each on lines of its own below a heading. The arrows go from one group into the next.

### Fixed

- With Num Lock on Linux the keypad only writes. Its comma no longer deletes the chosen appointment, clears a cell, closes a tab or takes out a chip, and its digits no longer move what is chosen or a slider, in any block. `shortcut::Chord::of` tells them as what they write, too.
- `look::Tabs::steady`: a title is no longer cut off when the font of the other tabs is wider than that of the chosen one, also over several lines, and none is painted beyond the end of the row.
- A link in the text editor writes out more signs that nobody can see, such as fillers and tags, so it shows where it leads. Blanks and such signs count as written out, so a link that is longer than 8 KiB with them is none.
- The text editor no longer stops a program that is built for debugging when a paragraph ends just where the telling of a long text to a screen reader ends.

## [0.8.1] - 2026-12-31

### Added

- `Entry::on_right_click`: what the right mouse button does with an entry of a menu. The menu stays open and nothing is chosen.

### Fixed

- No warning about code that is never used when a program builds the library without the feature `knob`.

## [0.8.0] - 2026-12-31

### Added

- The text editor tells `access` what is in its text: `Role::Paragraph`, `Role::Heading` with its level, list items with their number, table cells with their place, links with their address, pictures with their words, and `access::Looks` for bold, italic, underlined, struck, raised and lowered words, each with its place in the window. `State::quoted` counts the quotes around it.
- Undo in `input::field` and `input::text_area`: Ctrl+Z takes back what was written, word by word, Ctrl+Y and Ctrl+Shift+Z do it again, on a Mac with Cmd. It works in each field, also in a search, a dialog, a combo, behind chips, below a knob and in a ribbon. `Field::undo`, `TextArea::undo` and `focus::Window::field_undo` turn it off.
- `input::EditMenu` with `input::EditWords`: a menu with undo, redo, cut, copy, paste, delete and select all for the right mouse button, the menu key and Shift+F10. `focus::Window::field_menu` gives it to all fields, those of a combo, of chips, of a knob and of a ribbon among them, `Field::menu` and `TextArea::menu` to one. Without the words there is no menu.
- Alt+Shift+Page Up and Alt+Shift+Page Down in the text editor choose the column of the table that the caret is in, on a Mac with Option. `rich::select_column` is a tool for it.
- The feature `system`: `system::now` and `system::changes` say what somebody has set in the system: less motion, high contrast and the accent colour, each only if the program asks for it. `Settings::colors` hands it on to the theme.
- `Colors::with_accent`: the same colours with another accent, moved until it can be seen.
- `Progress::still`: a row of dots in place of the part that runs to and fro.
- `geometry`: a window opens again as large as it was closed, where it was, and maximized. `Geometry` is one line of text to save, `Keeper` says when. A place that is no longer on the screen gives way to its middle.
- `notice::Pane`: what a pane shows while its content is not there. Grey placeholders that stand still, or a spinner, while it loads, and nothing for the first 0.3 seconds; one sentence when it is empty; a sign, the reason and "Try again" when it failed. `notice::blank` makes placeholders of your own.
- `form::Form`: a form that says what is wrong when somebody leaves a field or sends it, and not with the first letter. The rules are one function of the program's data, also over several fields. Sending leads to the first fault, also when it is scrolled out of sight. The form knows whether something has changed, and waits for a slow check such as whether a name is taken.
- `print::pdf`, with the new feature `pdf`: `Document::print` writes the pages as a PDF with text that can be searched, and opens it in the viewer of the system. The feature brings `krilla` and `open` and is off by default.
- `print::Shown::draw` with `print::Page`, `Style` and `Line`: a page is said once, as texts, lines, areas and pictures, for the preview and for the PDF. `print::mm` makes points of millimetres.
- `Menu::on_type` with `float::Typed`: typing searches in a menu. Letters choose nothing but come to the program, which leaves out what does not fit; the keyboard is on the first entry then. Escape clears the text first and closes only then.
- `Menu::asks`: a menu that asks a question takes no click for 0.4 seconds, as a dialog does, and again with another `page`.
- `Menu::without_ticks` and `look::Menu::without_ticks`: the entry that is on has a ground of its own in place of a tick and its column, and Enter on it sends. `MenuStyle` has `on` and `on_text` for it.
- `Entry::detail_right`: the detail stands at the right edge and stays whole; the label is shortened first.
- `look::Toasts` and `look::MessageBar`, for `Toasts::look` and `notice::Bar::look`: the ground, the edge, the sizes, the distances, the greatest width and the buttons of a program. With `Focus::Program` their buttons leave the keyboard to it.
- `Toasts::replace`: a toast takes the place of the one that shows and does not wait for it, so "Undo" is always about what was done last.
- `Notice::icon`: another icon than that of its kind.

### Changed

- A text field with the focus keeps Ctrl+Z, Ctrl+Y and Ctrl+Shift+Z for itself. A program whose own undo is to answer there turns that of the fields off.
- The hint of the text editor beside a link, `Editor::hint`, also shows while the caret is in the link and the editor has the keyboard, until somebody writes or presses Escape. `access` has its lines as the description of the link.
- With `look::Menu::first_letters` the first letter or digit of the words counts, and a sign before it is passed over: D leads to `*docs`.
- `MenuStyle` has two more colours. A program that names all of them ends with `..MenuStyle::of(theme)` now.

### Fixed

- `access::tree()` has the place where a tile is seen, also with `Tiles::like_scrollable` in a scrolled list. It was off by the distance it was scrolled.
- `Field::on_leave` also comes when a letter with Alt leads elsewhere. Before, the field stayed open without the keyboard.
- `rich`: a pasted text with more links than there is room for loses only those links. Its words lost bold, italic and all other formats, too.
- `rich`: a text with very many addresses is pasted as quickly when the links of as many were taken back before.
- `rich` and `print`: italic words are oblique where the machine has oblique fonts only. They stood upright.

## [0.7.1] - 2026-12-31

### Added

- `List::top`: the row that stands first belongs to the program, also in a table and with tiles. The list goes by whole rows and only tells which row is to be the first. `List::on_room` tells how many rows there is room for, and `list::Room` says what to give for a row to be in sight.
- `Tree::sortable`: rows of a tree are dragged into each other and before or behind a row, also with a finger or Alt and the arrows. `Event::Nest` says what goes where, and `tree::Spot::bring` does it. `look::Drag::into_row`, `no_edge` and `no_words` say how much of a row means into it and what is shown.
- `Tree::draft` with `tree::Draft`: a field for a row that does not exist yet, such as a new folder.
- `Rename::error`: why a name cannot be taken, in words below the field.
- `Tree::stays`, `Tree::on_scroll`, `Tree::heights` and `Tree::row_edge`, as a list has them.
- `StatusBar::one_line` keeps the bar on one line at every width: the words are shortened down to their sign and the ellipsis, and then the last parts are left out. `look::Sign::no_kerning` sets the words as iced does by default.
- `Split::before` and `Split::behind` put a part of fixed size beside the border, such as an upright bar of buttons. It moves with the border and does not count for the share. `Split::shares` limits the border to a share of the room, such as `0.1..=0.9`.
- `brief::Brief`: a list whose rows go down and on in the next column. It goes on by whole columns, and nothing is cut off.
- `List::chosen_by`, `List::keeps_choice` and `List::tells_beside`: the program says of each row in sight whether it is chosen, a right click chooses nothing first, and a click beside the rows is told.
- `List::keeps_in_sight`, `look::List::only_whole_rows` and `look::List::pointer`: a cursor stays in sight when the list gets lower, no row is cut off below, and another pointer over the rows.
- `Table::stays`, `Table::on_scroll` and `Table::tells_more`: as with a list, and the head tells when a width is let go and of a right click beside the titles. `look::Head::keyless` leaves the keys to the program.
- `Table::fixed_order`, `Column::fixed_width`, `Column::tip` and `look::Tiles::fixed`: columns that keep their order, one whose width nobody drags, a hint over a title, and tiles that are always as wide as the program says.
- `TitleBar::double_click`: what a double click on the title bar does.
- `Entry::detail`, `Entry::inward` and `Entry::on_key`: an entry of a menu with paler words behind its label, moved in as in a tree, and with keys of its own, such as Delete to take it away while the menu stays open.
- `look::Dialog`, `Dialog::head`, `Dialog::fixed` and `Dialog::fills`: a program draws its own card, distances, cross and buttons, puts something of its own in the place of the title, and has a content that does not scroll or fills the window. With `Focus::Program` the dialog leaves every key to the program.
- `icon::Pictures`: pictures of the program, such as the icons of other programs, where an icon would stand. `Button::picture` and `Entry::picture` have the number of one, and `Toolbar::pictures`, `Menu::pictures` and `Button::pictured` show it.
- `look::MenuBar::letters`: the letters of the titles are always underlined.
- `Wave::on_hand` and `Disc::on_hand` say whose hand it is with an `input::Grip`, so two fingers can hold two of them. With `Wave::key` and `Disc::key` a hand lets go when another one comes to the same place, and `input::Hand::lets_go` tells it when one has left the view.
- `Wave::parts`, `Wave::pins`, `Wave::also_at`, `Wave::mixed`, `Wave::span_color` and `Wave::beats_from`: parts with a bar of their own, more places with a triangle, a second place, one colour mixed from three, another colour for the part that repeats, and beats that the program works out for what is in view.
- `Disc::no_rim` and `look::Disc::outline`: a disc without its rim, and with a line of its own round it.
- `Radio::apart` and `look::Radio::snug`: options that a program puts where it wants, still one group for the keyboard, and options only as wide as their words.
- `look::Tick::whole_words` and `look::Tick::one_line`: words that are never broken, or stay on one line.
- `Meter::colors` and `Meter::no_lamp`: own colours for a meter, and none of its lamp.
- `Pads::shift_holds`, `look::Pads::font` and `look::Pads::spacing`.
- `Field::untold`: a text that can be seen and is not told to a screen reader, for a password that a program shows.
- `rcubes_test::Rig::stretch`: another size as a system gives it while somebody drags the edge of the window.

### Changed

- `Field::placeholder` takes a `String`, too.

### Fixed

- The words of `input::link` and `input::linked_text` have the font of the program and not always the usual one of the system.

## [0.7.0] - 2026-12-31

### Added

- `dock::Grid`: a window divided into areas with tabs. A tab is dragged to an edge, between other tabs or into the middle of an area, the borders move, one area can take the whole window, and `dock::Areas` is all of it as data that a program stores. The keyboard does the same. `look::Grid` draws it as a program does.
- `panels::Panels`: small panels with tools or facts that float over the content. They are moved by their head, folded, closed and, where the program wants it, changed in size, with the mouse, a finger or the keyboard. `panels::Places` is where they are, as data that a program stores. `look::Panels` draws them as a program does.
- `board`: items that lie freely on a large surface that one moves and brings closer. They are dragged alone or together, get another size, and snap to a grid and to their neighbours. A small overview leads anywhere. Everything goes with the mouse, with fingers and with the keys, and the program says what is allowed. Items can be lines and arrows, too, a pen draws new ones, and rulers show where one is. It is behind the feature `board`. `look::Board` draws it as a program does.
- `annotate`: a picture on which somebody marks places with boxes, circles, lines, arrows and a pen, writes, numbers and covers, and from which a part is cut out, also with a fixed ratio. `annotate::Notes` is all of it as data in dots of the picture, with undo and redo. A covered place is covered only on the screen, the program paints over it in the file. It is behind the feature `annotate`.
- `print`: how a document looks on paper: one page, two or all of them, as a whole, as wide as there is room or at any zoom, with the settings for paper, orientation, margins, pages and copies beside it. The program paints each page in points of the paper, and `print::lines` breaks a text at the same words at each zoom. It only shows: the program gets "Print" with the settings and prints itself. It is behind the feature `print`.
- `board::View::Top`: an area from its upper edge on, as wide as there is room.
- `chart`: numbers as lines, areas and bars, beside each other or stacked, and as a small line for a row. The axes have round numbers, a value that is missing is a gap, and the pointer or the arrows go from value to value. Eight series differ in colour, sign and hatching. A running chart paints only what is new. It is behind the feature `chart`. `look::Chart` draws it as a program does.
- `title::title_bar` and `title::window_frame`: a title bar that the program draws, with room for tabs or a search, and edges for a window without the frame of the system. `look::TitleBar` and `look::WindowFrame` draw them as a program does.
- `look::Field::in_bar`: a low field without its label above, for a bar.
- Icons `Maximize` and `Restore`.
- Three designs: Midnight and OLED have a light form now, and Sand a dark one.

### Changed

- The design "OLED black" is called "OLED", because it has a white form, too. Its id stays `oled-dark`.

## [0.6.0] - 2026-12-31

### Added

- `code::editor`: an editor for source code with numbers beside the lines, colours from any highlighter of iced, steps to undo, brackets that belong together, and lines that go in and out. A hundred thousand lines are as quick as ten. `code::Code` is the text, which a program can also change without the editor. It is behind the feature `code`. `look::Code` draws it as a program does.
- `rich::editor`: an editor for text with formats: fonts, sizes, colours, lists, quotes, tables, pictures, links and horizontal lines, with steps to undo, a format painter and a zoom. The lines between columns and the corner of a picture are pulled with the mouse. Paragraphs and the rows of a table are sorted by what your program reads in them. `rich::Rich` is the text, which a program can also change without the editor. `rich::tools` and `rich::table_tools` give the tools for a toolbar. It is behind the feature `rich`. `look::Rich` draws it as a program does.
- `rich::doc`: such a text as a document that is read from Markdown and plain text and written as both. With the feature `html` also from HTML, of which only a safe part is taken: nothing in it runs or is fetched. That feature needs the small package `html5gum`.
- 29 icons for formats and tables.
- `find::find_bar`: a bar to find and replace, with `find::Find` for what is looked for.
- `compare::compare`: two versions of a text beside each other or in one column, with the lines and the words that differ. It goes from difference to difference, can ignore spaces, case and line endings, and writes the differences as `diff -u` does. It is behind the feature `compare`, because it needs the small package `similar`. `look::Compare` draws it as a program does.
- `Table::on_sight`: which rows are in sight, as a list says it.
- `Meter::steps`: a bar as a line of lamps.
- `Wave::bands`, `Wave::curve`, `Wave::pin` and `Wave::flags_below`: own colours for low, middle and high, another height for each loudness, one place with a triangle, and flags at the lower edge. `Wave::height` takes a `Length`.
- `Tabs::goals`: tabs take rows that are dragged out of a list.
- `Button::name` and `Segments::names`: what a screen reader says where the words that show are the same twice or only a sign.
- `look::Pads`, `look::Disc` and `look::Radio`: own looks for pads, discs and radio buttons.
- `Radio::bare` and `Radio::beside`: without the label, and the options beside each other.

## [0.5.0] - 2026-12-30

### Added

- `Table::cells`: somebody goes from cell to cell, chooses several, copies, cuts and pastes them as other programs for tables do, and edits them where they stand, with a field or another control.
- `Table::tree`: the rows of a table stand in each other, with arrows in the first column, such as folders with their size and date.
- `data::DataTree`: objects, lists and values such as those of JSON as a tree, to search, to copy in parts and to change. `data::Data` reads and writes JSON, keeps numbers as they were written and takes data of any depth.
- `properties::Properties`: names and values in groups that fold. A value is a text, a number, a tick, one of several or a colour. What was changed is marked and can be reset, and the chosen property is explained below.
- `pairs::Pairs`: names and values that somebody adds to, switches off, moves and removes. The empty last row becomes a new pair, and several come from the clipboard. The program can refuse or mark a name, and nothing typed is lost.
- `search::Query`: the search of the blocks for a program's own texts. `text::Shortened::found` marks what was found.
- `timeline::timeline`: tracks with blocks on an axis that counts in moments or days. Blocks are chosen, moved, copied, put onto another track and pulled at their ends, with mouse, finger and keyboard; magnets hold them, and the program says what is allowed. The view scrolls and zooms, and a mark for now runs without painting the rest again. It is behind the feature `timeline`, because it needs the canvas of iced. `look::Timeline` draws it as a program does.
- `calendar::calendar`: events in one or more days, a week of work, a week, a month and a list, with bars over days, several calendars side by side, further time zones, hours of work and a line for now. Events are chosen, dragged, made longer and copied with the mouse, a finger or keys, and a title is typed where it belongs. `look::Calendar` draws it as a program does.
- `Slider::upright`, `reversed`, `zero`, `marks`, `page`, `thick`, `tint` and `bare`: a slider that stands, has a middle, marks beside it and room for a finger. It needs no look of the program for that.
- `input::hold`: a button that says at once when it goes down, and when it comes up.
- `pads::pads`: a grid of large keys that act at once when they go down, with a second thing to do with each.
- `Segments::equal`: options of the same width for a narrow place.
- `disc::disc`: a large disc with a face and a rim to take hold of and turn. It is behind the feature `disc`, because it needs the canvas of iced.
- `wave::running` and `wave::whole`: a sound as a picture that runs below a line or shows all of it, with beats, flags and a part that repeats. It is behind the feature `wave`, because it needs the canvas of iced.
- `meter::meter`: how loud something is, with a bar for each channel, a line for the last peak, a lamp for too much and marks.
- `list::goal`: any part of the window takes rows that are dragged out of a list, shows it with an edge and says so.

### Changed

- With most themes of iced, the colour of what is chosen comes nearer to the background, so that text on it can be read. Solarized and Tokyo Night Light also get slightly stronger text. The colours and designs of rCubes stay as they are.

## [0.4.0] - 2026-12-30

### Added

- A logo and an icon: in the README, the wiki and the documentation, and at the window of the gallery.
- `input::Button::on`: a button that stays pressed.
- `input::split_button`: one part acts at once, the arrow opens the rest, also with Alt and an arrow.
- `input::button_group`: buttons in one frame.
- `input::segments`: two to four options beside each other, of which one holds.
- `input::link` and `input::linked_text`: links alone and in the middle of a text.
- `input::back_forward`: the way back and the way on.
- `toolbar::toolbar`: tools across or upright, flat or framed, with icons from 16 to 48, lines, menus and split buttons. What has no room stands in the menu of a last button with its name, state and submenu, and the keyboard goes there with it. `toolbar::room_for` says how many show.
- `toolbar::Tool::context`: a menu about one tool, with a right click, a resting finger or the menu key.
- `rail::rail`: the places of a program, with names in hints or below the icons, dots and menus of their own. What is dragged out of a list can be put onto a place that takes it, with the mouse, a finger or the keyboard.
- `status::status_bar`: words that shorten, parts in the middle and at the right that never do. `status::state`: an icon or a dot with words.
- A toolbar, a rail and a status bar are one stop for Tab each, with the arrows, Home and End.
- `look::Segments`, `look::SplitButton`, `look::Toolbar`, `look::Rail`, `look::StatusBar` and `look::Sign` draw these as a program does.
- `float::Tooltip::beside`: a hint beside its control.
- `access::Role` has `Link` and `Group`.
- `input::text_area`: a field for several lines with its label, help and error. It grows with its text or has a fixed height, shows a scroll bar, takes a finger, and leaves with Tab. Ctrl+Enter can tell the program.
- `input::search`: a field with a magnifier and a cross, which Escape empties.
- `Field::reveal`: a password with a button that shows it until somebody leaves the field. `Field::icon`: a sign before the text.
- `float::Suggest`: a field with suggestions below it, in which a text of one's own counts too. Enter takes only a suggestion that somebody went to or that is surely meant, and never one for an older text.
- `float::Several`: any number of many values, found by typing, each with a tick.
- `chips::Chips`: entries as chips in a field, with all keys, a cross for each, and one chip for each part of what is pasted.
- `Chips::moves`: a chip goes to another field, with the mouse, a finger or the keyboard. What is dragged out of a list can be put there, too.
- `chips::line`: chips in one line that are only to look at, with a number such as `+3` for those without room. `Chip::color`: a small square before the words.
- `filter::Filters`: the filters that are set as chips, to be taken away one by one or together.
- `look::Chips`, `look::Combo::arrow` for the size, place and colour of the arrow, `look::Field::icon` and `look::Field::without_bar`.
- `access::State::multiline`.
- `list::List::foot`: what stands below the rows and scrolls with them. `List::row_edge` for single rows. `List::tells_let_go`: a list that only sorts tells when a dragged row goes nowhere.
- `look::Drag::any_key`, `goes_on` and `line_alone`: a row is dragged also with Ctrl or Shift, stays in the hand while another window is in front, and shows its line in a list without rows.
- `tiles::Tiles::on_scroll` and `starts_at`: where the tiles are, and where they begin. `Tiles::like_scrollable`: they keep their place in dots, and an operation hears how far they are moved.
- `look::Combo::keeps` and `loose`: the typed text and the row stay after closing, and blanks and signs do not count in a search.
- `text::Shortened::notes_short` tells the program whether a text is short, `as_is` leaves hidden characters as they are.
- `look::Tick::tells_all`: an operation hears of the words with the place of the whole control.
- In `rcubes-test`, `Rig::input_method` says where somebody writes, and `Rig::copy` and `Rig::copied` are the clipboard.
- `menu_bar::MenuBar`: the menus of a program in a row at the top of the window. A click opens one, then it follows the pointer; Alt, F10, arrows and letters lead through it, and the keyboard is back where it was afterwards. Titles without room go behind a button. It gets along with a ribbon in the same window: the ribbon has its letters first. `look::MenuBar` draws it as a program does. `MenuBar::in_place` opens submenus below their entry in the same menu, and `MenuBar::led_by` chooses which keys lead into the bar. `look::Menu` has `folds`, `letters_held`, `lit_stays` and `any_click_closes` for it. The wiki tells how a program hands its menus to a Mac itself.
- `layout::card` and `layout::fields`: a part of a page on a ground of its own, with a title, something at its right and actions below, and a frame round fields that belong together. `layout::Divider` is a line between parts, also upright, with a word if somebody wants one. `look::Card` and `look::Divider` draw them as a program does.
- `table::column_items` and `table::choose_columns`: which columns a table shows, in a menu that stays open or in a dialog, where they also get another order. `table::Chooser` keeps what somebody changes until OK. `look::Chooser` draws it as a program does.
- `list::Rename` for `List::rename`, `Tree::rename` and `Table::rename`: a field where the name of a row stands. It has the keyboard until Enter, Escape or a press elsewhere, tells each of them once, and says when its row is out of sight. `list::stem` marks the name without its ending. `slow_clicks` on all three sends `list::Event::Rename` after two slow clicks.
- `look::List::begins` lets the colour of a row begin behind a box or an icon, and `look::RowStatus::naming` tells of the row whose name is being typed.
- `float::Entry::chosen`: a dot instead of a tick, for the one of several that holds.
- `shortcut::Keys`: words with shortcuts in them that are drawn as keys. `float::Tooltip::drawn_keys` and `float::Menu::drawn_keys` draw them, too, and without that call both look as before.
- `shortcut::NextKeys`: a list of the keys that are possible after the first ones, at the lower edge of the window. It takes no key and no focus and goes with the next key.
- `input::range`: a slider with two ends, for mouse, finger and keyboard. Each end moves alone, and both move together. The ends can have a direction and pass each other, and a dot can show the value of now. `look::Range` is its look.
- `date::span`: a first and a last day, typed in two fields or chosen in a month. `date::Month::span` takes both days in a month alone, with two clicks or a drag, and `date::Dates::span` reads two typed days.
- `look::Month::between` for the days between both ends, and `look::DayStatus::within`.
- `pick::font`: a choice of fonts with a search, each written in itself, with a sample and a field for the size. A font that is not installed stays to be read.
- `look::Fonts`: the choice of fonts in the style of a program, also as a list without a search and with the sample as a bare text. `pick::FontPicker::beside` puts a checkbox behind the name, `note` a line below it.
- `look::Field::apart`: the distance between a field and its unit or button.
- `pick::path`: a field for a path with a button to look for it. The program opens the window of the system and says whether the path is good.
- `theme::Design`: 25 known colour schemes to choose from, such as Nord, Solarized and Gruvbox, light and dark, with an id to save. Every text in them can be read. The same colours are in `resources/designs.json` for other programs, and `NOTICE` has the licences of their authors.
- `layout::wizard`: a task in steps, on a page or in a dialog, with the steps above or at the left, a page for each and the buttons Back, Next, Finish and Cancel. While something is missing, Next is disabled and the wizard says why. After each step the keyboard is in the new page. `look::Wizard` draws it as the program does.
- `layout::steps`: which steps of a task are done, which one shows, what is to come and where a fault is. In a narrow window only "Step 2 of 4" stands there.
- `notice::ring` and `notice::spinner`: a small ring beside words that fills with what is done, or turns while something runs. It can stand still for people who want no motion. It is behind the feature `ring`, and `look::Spinner` gives it other colours.
- `image::viewer`: a picture that fits into its room, or is enlarged and moved, with the wheel, two fingers, the hand or the keyboard. What is below the pointer stays there. `image::View` has the steps and the turns. It is behind the feature `image`, and `look::Viewer` draws it as a program does.
- `input::zoom`: minus, how large something is shown, plus, and a button for fitting. It may stand in a status bar. `look::Zoom` draws it as a program does.
- `drop::area` and `drop::over`: a place for files that are dragged out of another program, as a frame with a button or on a whole page. All of one drag come together, and what does not fit comes with a reason. `look::Drop` draws it as a program does.
- `Icon::Fit`, `Icon::Less`, `Icon::Picture` and `Icon::Turn`. A program that keeps a list of `icon::COUNT` icons has four more in it.
- `access::Role::Image`.
- `access::Role::Steps` and `access::Role::Step`.

### Changed

- With a theme of iced, such as Nord or Solarized, secondary text is dark or light enough to be read on the background and on surfaces: headings, explanations, keys, hints in empty fields and what is disabled. The themes of `rcubes` stay as they are. Whoever wants the old colour in a look takes `theme.extended_palette().secondary.base.color`.
- `input::field`, `input::number`, `input::search`, `date::field` and `time::field` take `impl Into<Cow<str>>`, so also a `String` made just now. Where a program lent a smart pointer such as `&Arc<str>`, it writes `&**text` now.
- With `look::Tooltip::delay(Duration::ZERO)` a tooltip comes and goes with the pointer and not only with the next picture.
- While a row of the list of a `float::Combo` has the keyboard, `access` tells only that row as focused and no longer the field, too.

### Fixed

- A second finger that comes up elsewhere no longer takes back the press of the first one on a button, a checkbox or a radio button.
- A finger can press and drag the scroll bar of a `list::List`, as the mouse does.
- The icon of a button without words stays in the middle where the button is narrower than the icon.
- A shortened text no longer loses the edge of its first letter.
- A `float::Combo` took a value that was found for an older text when Enter came in the same moment as a letter, also in 0.2.0 and 0.3.0. Now that Enter does nothing, and the next one takes what is seen.

## [0.3.0] - 2026-12-29

### Added

- `ribbon::Ribbon`: tabs with groups of large and small commands that give way step by step in a narrow window, with menus, commands of two parts, a list of what has no room, folding, letters after Alt, and names for a screen reader. The commands can stand in one row (`Ribbon::one_row`, its height from `look::Ribbon::one_row`), in bars for quick access above, below and in the row of the tabs, before and behind the tabs, and alone outside of a ribbon, in lists of any length that show three rows and scroll (`Group::gallery`), as fields to type in and with panels of the program. Tabs without room stand closer in steps, and those that somebody named are cut. The ribbon can be away in a window that fills the screen, with a thin line that brings it back, and a program can lead its keys and ask how it fits. It is behind the feature `ribbon`.
- `ribbon::arrange`: a user can arrange the ribbon. `Arrangement` keeps which tabs and groups show, in which order and with which names, own tabs and groups with their commands, and the bar for quick access, and makes from it what the ribbon shows. The program only saves and loads it, in a form of its own; whatever a file holds is taken, and what another version of the program knows stays in it. How much somebody can make, what is fixed and which commands there are to choose from is up to the program. `ribbon::State::replace` shows another tab when the chosen one is gone. When a command goes that has the keyboard, the row of the tabs gets it, never another command. `ribbon::arranger::Arranger` is the ready page for it, for the settings of a program or a dialog: a list of the tabs and groups to show, hide, move and rename, own ones to make and to fill from a list with a search, the bar for quick access, a reset that says what goes, and a picture of the ribbon above. All words come from the program; `look::Arranger` draws it as the program does.
- `float::Entry::stays`: an entry after which the menu stays open.
- `float::Entry::acts`: something to do among values, such as "Other colour...", with its words where theirs begin.
- `float::Entry::expanded`: the program opens and closes a submenu and hears when somebody else does.
- `float::Entry::swatch`, `font`, `sign` and `reason`: a colour spot, words in another font, a sign at the right edge, and why an entry is disabled. `Menu::page` begins a menu anew when other entries came.
- `float::Popover::led`: a panel that leaves the keyboard to the program. `float::Popover::as_wide`: one at least as wide as its control.
- `look::Menu::at_ticked`, `reasons_unseen`, `keys_column`, `underline`, `heading_down`, `thumb_gap` and `signs`.
- `look::Popover::right`: a popover with the same right edge as its button. `look::Popover::bottom` keeps clear of the lower edge of the window.
- `look::Tabs::mark_apart` and `look::Tabs::mark_as_words` for the bar below the chosen tab.
- `sections::Sections`: the places of a side bar, or facts about something, below headings that fold. The sections of a side bar can be put in another order with the pointer, a finger and the keyboard. `look::Sections` draws them as a program does.
- `layout::beneath` puts facts below what they are about, as high as they need to be and never more than a third. `layout::beneath_line` is the same with a line in the colour of the program.
- `Rig::interaction` tells what the pointer looks like, and `Rig::weight` how bold a text is.
- `date::field` and `date::month`: a day, typed in the order of a region or chosen in a month, with mouse, finger and keyboard, numbers of the weeks, a least and a greatest day and days that cannot be chosen. `date::Day` and `date::Dates` calculate, read and write days without a crate for dates. The names and the clock are the program's.
- `time::field`: a time of day, typed short or in full, with 24 or 12 hours, or chosen from a list below the field. The step, the first and the last time are free, also over midnight. `time::Time` and `time::Times` calculate, read and write times without a crate for them. `look::Offers` is the list in the style of a program.
- `look::Month` for the month in the style of a program, and `look::Field::line` for the height of the line in a field.
- `dock::Dock`: columns at the left and at the right of the main part of a window, to switch on and off. In a narrow window they give way and come back with more room; their width can be fixed or moved. The keyboard finds its way back to the main part. `look::Dock` is their look.
- `theme::row_height`: the height of a row for the size of its text. What the user wants on top of it is added.
- `look::List::opens_held`: a double click opens a row also while Ctrl or Shift is held.
- `path::PathBar`: the folders from the root to the open one as buttons, for pointer, finger and keyboard. Without room `…` stands for the first ones and leads to the nearest of them. A click behind them lets somebody type a path, and a line below says what is in the folder.
- `path::local`, `path::remote` and `path::archive` read the steps of a path.
- `look::Field::label_font`: the label of a field in a font of its own.
- `Tick::name` for a checkbox or a switch without words, and `Tick::width` for one as wide as its row, where a click counts everywhere.

### Changed

- Menus with thousands of entries react several times faster; the underlined letters stay the same.
- `look::RowStatus` has `held` and `goal`. A test that makes one needs `..Default::default()`, and code that takes one apart needs `..`.
- `access::Role` has `Path`, `Region`, `Grid` and `GridCell`, and may grow, so a `match` over it needs an arm for the rest. New roles break nothing any more.
- `access::State` has `keys` and `letters`. It, `access::Info` and `access::Node` may grow, so a program makes no literal of them any more: `State::default()` and `Info::new` begin one, and its fields are set. New fields break nothing any more.

### Fixed

- The page around a list comes along when the arrow keys lead to a row that is out of sight, also when the list scrolls itself. It moves only up and down.
- A list as high as its rows, with heights such as 18.9, showed a full scroll bar and took the wheel although nothing was to scroll, and Page down missed the last row.
- A key that closed the list of a `Select`, a `Combo`, a menu or a `Popover` does nothing more while it is held. Escape and Enter reached the program behind it, and the letter that ran an entry of a menu was written into the field that got the focus. This holds as well for a key that was held in an open `Popover` when a click closed it.
- Enter, Space or a letter that is still held does nothing to what gets the focus meanwhile, until it is pressed again: a dialog, a `Popover`, a menu or a field. Enter held on an entry of a menu also answered the dialog that the entry opened, and Enter that opened a menu chose its first entry. For a dialog that nobody expected such a key is no rest: it takes keys only after all have been let go for a moment.
- A field no longer ends the program when its text gets shorter while a word in it is still being marked with the pointer. That comes from the text field of iced 0.14, which alone still does it. The marking ends when the text changes.
- A panel whose scroll bar shows only because the room below its button is small gets wider for it. The bar lay over the content, also over the last days of a month below a field.
- In the list of a `Select` that Alt with an arrow opened, nothing moves while both are still held. Enter took another value than the one that was chosen.
- When something beside the work is gone, such as a toast, and a click or an operation had given it the focus, the focus goes back to the work, too. It also goes back there when a dialog had opened meanwhile, and when an operation of iced such as `unfocus` takes it from the toast. What has the focus in an open dialog or `Popover` keeps it when iced's `focus_previous` is called while a toast is there. Before, nothing had it then.
- After a resting finger has taken a row of a list that can be sorted, a click of the mouse from before no longer takes a second one. It happened when a page around the list had kept the end of that click, and the next right click did nothing.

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
