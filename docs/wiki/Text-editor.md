# Text editor

Text with formats to write, such as a letter or a note: fonts, colours, lists, quotes, tables, pictures and links, with steps to undo. It reads and writes HTML.

| Light | Dark |
| --- | --- |
| ![A letter with a list and a link below a bar of formats, in light colours](pictures/rich-light.png) | ![The same in dark colours](pictures/rich-dark.png) |

It needs the feature `rich`, and `html` to read and to write HTML:

```toml
rcubes = { version = "0.15", features = ["rich", "html"] }
```

```rust
use iced::Task;
use iced::widget::column;
use iced::widget::operation::focus;
use rcubes::Element;
use rcubes::rich::doc::html_in::from_html;
use rcubes::rich::{Event, Rich, Words, editor, tools};
use rcubes::theme::space;
use rcubes::toolbar::toolbar;

struct State {
    text: Rich,
    /// Where the link goes that somebody wants to see.
    link: Option<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Text(Event),
    Tool(Event),
}

fn new(html: &str) -> State {
    // The second value says that it was too long and the end is missing.
    let (document, _) = from_html(html);
    State {
        text: Rich::new(document),
        link: None,
    }
}

fn view(state: &State) -> Element<'_, Message> {
    let tools = tools(&state.text, words(), |_| None, Message::Tool);
    column![
        toolbar("Formats", "More formats", tools),
        editor("Letter", &state.text)
            .on_event(Message::Text)
            .placeholder("Dear neighbours")
            .id("letter"),
    ]
    .spacing(space::SMALL)
    .into()
}

fn update(state: &mut State, message: Message) -> Task<Message> {
    let (event, next) = match message {
        Message::Text(event) => (event, Task::none()),
        // Whoever pressed a tool goes on writing.
        Message::Tool(event) => (event, focus("letter")),
    };
    match event {
        Event::Act(action) => _ = state.text.act(action),
        Event::Follow(link) => state.link = Some(link.target),
        // Event::Link, Event::Font and Event::Find ask for windows of the program.
        _ => {}
    }
    next
}

fn words() -> Words {
    Words {
        undo: "Undo".into(),
        redo: "Redo".into(),
        painter: "Copy format".into(),
        bold: "Bold".into(),
        italic: "Italic".into(),
        underline: "Underline".into(),
        strike: "Strikethrough".into(),
        superscript: "Superscript".into(),
        subscript: "Subscript".into(),
        clear: "Clear formats".into(),
        bullets: "Bullets".into(),
        numbers: "Numbers".into(),
        quote: "Quote".into(),
        outdent: "Indent less".into(),
        indent: "Indent more".into(),
        left: "Left".into(),
        center: "Centre".into(),
        right: "Right".into(),
        justify: "Justify".into(),
        link: "Link".into(),
    }
}
```

## The text

| Call | What it does |
| --- | --- |
| `Rich::new(document)`, `Rich::from_text(text)` | A `Rich`: the text with its caret and its steps. A `Document` comes from `from_html(html)` in `rich::doc::html_in`, or from plain text. |
| `.images(images)` | The pictures that it shows. An `Image` has pixels that your program read; nothing is ever fetched. |
| `.act(action)` | Does an `Action`, and says whether there was room for it |
| `.document()` | The text as it is now, with `.to_html()` and `.to_text()` |
| `.shown()` | The pictures that the text shows now, to save them with it |
| `.mark_kept()` | It is saved now. `.editor().is_changed()` says whether something is to be saved. |
| `.editor()` | The caret, what is selected and the formats there, for tools of your own |
| `.edit(run)` | Does several things at once, such as `find_next`, `replace_next` and `replace_all`, see [Find bar](Find-bar.md) |
| `Action::Widths { table, widths }` | Gives the columns of a table their widths. The editor sends it when somebody moves the line between two columns with the mouse. Escape lets the line go. |
| `Action::SetPicture { alt, size }` | Gives the picture here another text and size. The editor sends it when somebody pulls the corner of a chosen picture; the ratio of its sides stays. |
| `.edit(…)` with `sort(down, key)` or `sort_rows(down, head, key)` | Sorts the chosen paragraphs, or the rows of the table by the column of the caret. `key` says what your program reads in the words, such as a number or a date. A `Sorted` says what came of it. |
| `.copy(plain)` | What is selected, for the clipboard |
| `.renew(document)` | Another version of the text, for one that arrives bit by bit. What is selected stays so, and nothing can be undone. |
| `.without_links()` | An address stays text. Else it becomes a link behind the next space. |
| `Rich::from_plain(text)`, `.set_plain(on)` | Plain text, see [below](#plain-text) |
| `.changed()` | The blocks that changed since you asked last, see [Words with a wavy line](#words-with-a-wavy-line) |
| `.place(pos)`, `.lines(block)`, `.in_window(place)` | Where the text stands, see [Places in the window](#places-in-the-window) |
| `.seen()`, `.wrapped()`, `.at(point)` | The blocks in sight, a number for the lines, and the text under a point, see [Places in the window](#places-in-the-window) |
| `.act_held(key, action)`, `.edit_held(key, change)` | Do something at a place that was noted before, see [What comes later](#what-comes-later) |

## Settings

| Call | What it does |
| --- | --- |
| `editor(label, rich)` | An `Editor`. Nobody sees the label. |
| `.on_event(message)` | What is sent for each `Event`. Without it, the editor is disabled. |
| `.read_only(true)` | Nobody writes, but the caret goes and one can copy |
| `.placeholder(words)` | Shown while there is no text |
| `.zoom(percent)` | How large it is shown. The text itself stays the same. |
| `.pictures()` | Draws the pictures. This needs the feature `image` of iced; without it, a frame shows their words. |
| `.hint(lines)` | What stands beside a link, such as where it goes. A line can be a warning. It shows under the pointer, and at the caret while the editor has the keyboard. There it goes with the next letter and with Escape, so that it covers nothing that somebody writes. |
| `.waves(ranges)` | A wavy line under the words that you name, see [Words with a wavy line](#words-with-a-wavy-line) |
| `.width(Length)`, `.height(Length)` | All the room without a call |
| `.whole()` | As high as its text. It does not scroll then; what is around it does. |
| `.id(id)` | The name for `focus` |
| `.look(look::Rich)` | [Your own look](Look-of-your-program.md) |

`tools(rich, words, key, message)` gives the formats as tools for a [toolbar](Toolbar.md), each of them on where the caret is in text that has it. Leave out those you do not want, and add your own.

`table_tools(rich, words, message)` does the same for tables, with your `TableWords`: insert one, add and delete rows and columns, draw its lines. `select_column(rich, name, key, message)` is one more tool, to choose the column of the table here.

## What the program does

| Light | Dark |
| --- | --- |
| ![With `.hint` the address of a link stands below it, and a warning, because its text says another one, in light colours](pictures/rich-hint-light.png) | ![The same in dark colours](pictures/rich-hint-dark.png) |

| Event | What it asks for |
| --- | --- |
| `Event::Act(action)` | Give the action to the text |
| `Event::Link` | Ask for an address, and send `Action::Link` with a `Link` |
| `Event::Font` | Open a window for the font |
| `Event::Find` | Show a [find bar](Find-bar.md) |
| `Event::Menu(point)` | Open a [menu](Menu.md) there |
| `Event::Follow(link)` | Somebody wants to open a `Link` with a `text` and a `target`. The words may name another address, so show the target before you open it. A `mailto:` may ask for files to be attached: hand on only what you know. |
| `Event::Copied { document, text, plain }` | Somebody copied or cut something, and the text is on the clipboard already. Put more there if you can, such as `document.to_html()`, unless `plain`. |
| `Event::Zoom { larger }` | Change what you give to `.zoom(…)` |

What is pasted is an `Event::Act` with `Action::Paste` or `Action::PasteText`. When your program can read more from the clipboard, such as HTML or a picture, give the text `Action::Put` or `Action::Picture` instead.

## Plain text

`Rich::from_plain(text)` is a text without formats, and `.set_plain(true)` makes one of any text. Lists and quotes become their signs, the cells of a table stand between tabs, and the address of a link stands behind its words. No key, no tool and no `Action` makes a format then, and a tab stays a tab.

The change is one step. Undo brings back the formats, the tables and the pictures. What belongs to the text beside its words goes along: `.editor().way()` is a `Way` with `plain` and `carried`, a list of names. The pictures that the text showed are in it, so that a program can send them as files. `Editor::carry` adds a name and `Editor::let_go` takes one out.

A text with formats of your own is made of blocks: `doc::Block::of(shape, text, &format)` is one with a text, `block.append(&other)` puts another one behind it, and `Document::new(blocks)` takes them all.

`.edit(|editor| editor.rewrite(document, way, caret))` replaces the whole text in one step. What is the same before and after keeps its place.

## Marks

A program can know a block again, such as the lines of a signature. Say once which marks there are, with `doc::mark::offer(["acme-signature"])`, before you read the first text. Each `Block` has its `doc::Mark` in `shape.mark`. In HTML it is the `class` of the paragraph, the item, the table or the line. It shows nowhere, only a frame ends where the mark changes. What is copied or pasted has none.

Without more, a block keeps its mark when somebody writes in it, and so does the next one after Enter. `Editor::keep_marks` takes a function of the type `edit::KeepsMarks`. It gets the blocks before and after each change and decides which of the new ones keep theirs. Undo brings a mark back with its block.

## Words with a wavy line

`.waves(|block| ranges)` draws a wavy line under words, such as those that a spell check does not know. The library has no spell check. It asks for the ranges of bytes of each block in sight whenever it draws, so give it what you know already.

`.changed()` says what to check: each changed block with its place and its number. Check in the background and keep the answer with the number, since the place may be another one by then. `.editor().ids()` has the numbers in the order of the blocks.

To put a word right, give `Editor::correct` the `edit::Spot` with the word and the new one. `Editor::exchange` also takes a `Format`, such as for a name with a link.

## Places in the window

`.place(pos)` is the place of the caret at a `Pos` in the window, for a card of your own beside a word. `.lines(block)` gives each `Line` of a block as the window breaks it, and `line.place_of(&bytes)` where letters stand in it. These places are those of the text itself, `.in_window(place)` turns one into a place in the window. `.at(point)` is the other way round: the `Pos` under a point of the window, such as that of `Event::Menu`. The caret stays where it is. `.scrolled()` and `.zoomed()` say how far it is scrolled and how large it is shown.

`.seen()` are the blocks in sight, so you need not ask for the lines of all the others. Keep what you asked for until `.wrapped()` is another number: the lines stand elsewhere then. All of it is as the text was drawn last.

## What comes later

Something takes time, such as a picture that is made smaller first, and somebody goes on writing. `.edit(|editor| editor.hold())` notes the place and gives a key. `.act_held(key, action)` puts something there later, and `.edit_held(key, |editor| …)` does there what `.edit` does. The place moves with the text, and the caret stays with the writer. `Editor::let_place_go` forgets it. It is found again by the words around it. Where one step changes several places of its paragraph, or where the same letter stands several times side by side, it can be off within the paragraph.

`Editor::set_prefix(Some("[Ada] ".into()))` puts a name before what somebody writes in a quote, once in each block.

## Keyboard

| Key | What it does |
| --- | --- |
| Arrows, Home, End, Page Up, Page Down | As everywhere, with Ctrl by words and to the ends of the text, with Shift they select |
| Tab, Shift+Tab | In a list one level deeper or less deep, in a table the next cell or the one before |
| Escape, then Tab | Leads out of the editor. In one to read only, Tab does so at once. With `look::Focus::Program` your program hears this Escape as well, as it hears every key that no element uses. |
| Ctrl+B, Ctrl+I, Ctrl+U | Bold, italic, underlined |
| Ctrl+L, Ctrl+E, Ctrl+R, Ctrl+J | Left, centre, right, justified |
| Ctrl+Shift+L | A list with bullets |
| Ctrl+K, Alt+Enter | Asks for a link, opens the one at the caret |
| Alt+Shift+Left, Alt+Shift+Right | Makes the chosen picture, or the column of the table here, smaller or larger |
| Alt+Shift+Page Up, Alt+Shift+Page Down | Chooses the column of the table here. Shift and the arrows then add more. |
| Ctrl+D, Ctrl+F | Asks for the font, and for the find bar |
| Ctrl+Z, Ctrl+Y | Undo and redo |
| Ctrl+A, Ctrl+C, Ctrl+X, Ctrl+V | Select all, copy, cut, paste |
| Ctrl+Shift+C, Ctrl+Shift+V | Copy and paste without the formats |

On a Mac it is the command key, and Option for words. A picture or a column changes its size there with Cmd+Option and the arrows, and Option+Shift+Page Up or Page Down chooses a column.

## What is told of the text

`access::tree()` has the field first, with the beginning of its text as its value. Behind it comes every paragraph, and behind each paragraph its parts, line by line as the window breaks them. Each has its place in the window, also when it is scrolled out of sight. The paragraph with the caret has `focused` while the editor has the keyboard.

| In the text | What a `Node` says |
| --- | --- |
| A paragraph | `Role::Paragraph` with its words |
| A heading | `Role::Heading` with `state.level` from 1 to 3. The title of the text has no level. |
| An item of a list | `Role::ListItem` with `state.level`, and its number or dot in `state.value` |
| A table | `Role::Grid`, then a `Role::Row` for each row and a `Role::GridCell` for each cell, with `state.position` |
| A quote | `state.quoted` of everything in it: how many quotes are around it |
| A horizontal line | `Role::Separator` |
| Words in a line that look the same | `Role::Text` with `state.looks`, an `access::Looks`: `bold`, `italic`, `underline`, `strike`, `superscript`, `subscript` |
| A link | `Role::Link` with its words, its address in `state.value`, and the lines of `.hint` in `description`. One that goes over two lines is told in two parts. |
| A picture | `Role::Image` with its words. Without words the label is empty. When it is a link, its address is in `state.value`. |

Colours, fonts and sizes are not told. The text is worked out only when somebody asks for the tree, not for a picture or a key.

## Take care

- What was copied in the same program comes back with its formats. The clipboard of iced holds only text, so HTML and pictures of other programs have to come from your program, with `Action::Put` and `Action::Picture`.
- Where the machine has no italic font, italic text takes an oblique one, and without that it stands upright.
- HTML that is read loses everything that the editor cannot show, scripts among it.
