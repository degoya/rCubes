# Text editor

Text with formats to write, such as a letter or a note: fonts, colours, lists, quotes, tables, pictures and links, with steps to undo. It reads and writes HTML.

| Light | Dark |
| --- | --- |
| ![A letter with a list and a link below a bar of formats, in light colours](pictures/rich-light.png) | ![The same in dark colours](pictures/rich-dark.png) |

It needs the feature `rich`, and `html` to read and to write HTML:

```toml
rcubes = { version = "0.7", features = ["rich", "html"] }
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
| `.without_links()` | An address stays text. Else it becomes a link behind the next space. |

## Settings

| Call | What it does |
| --- | --- |
| `editor(label, rich)` | An `Editor`. Nobody sees the label. |
| `.on_event(message)` | What is sent for each `Event`. Without it, the editor is disabled. |
| `.read_only(true)` | Nobody writes, but the caret goes and one can copy |
| `.placeholder(words)` | Shown while there is no text |
| `.zoom(percent)` | How large it is shown. The text itself stays the same. |
| `.pictures()` | Draws the pictures. This needs the feature `image` of iced; without it, a frame shows their words. |
| `.hint(lines)` | What stands beside a link under the pointer, such as where it goes. A line can be a warning. |
| `.width(Length)`, `.height(Length)` | All the room without a call |
| `.id(id)` | The name for `focus` |
| `.look(look::Rich)` | [Your own look](Look-of-your-program.md) |

`tools(rich, words, key, message)` gives the formats as tools for a [toolbar](Toolbar.md), each of them on where the caret is in text that has it. Leave out those you do not want, and add your own.

`table_tools(rich, words, message)` does the same for tables, with your `TableWords`: insert one, add and delete rows and columns, draw its lines.

## What the program does

| Event | What it asks for |
| --- | --- |
| `Event::Act(action)` | Give the action to the text |
| `Event::Link` | Ask for an address, and send `Action::Link` with a `Link` |
| `Event::Font` | Open a window for the font |
| `Event::Find` | Show a [find bar](Find-bar.md) |
| `Event::Menu(point)` | Open a [menu](Menu.md) there |
| `Event::Follow(link)` | Somebody wants to open a `Link` with a `text` and a `target`. The words may name another address, so show the target before you open it. A `mailto:` may ask for files to be attached: hand on only what you know. |
| `Event::Zoom { larger }` | Change what you give to `.zoom(…)` |

## Keyboard

| Key | What it does |
| --- | --- |
| Arrows, Home, End, Page Up, Page Down | As everywhere, with Ctrl by words and to the ends of the text, with Shift they select |
| Tab, Shift+Tab | In a list one level deeper or less deep, in a table the next cell or the one before |
| Escape, then Tab | Leads out of the editor. In one to read only, Tab does so at once. |
| Ctrl+B, Ctrl+I, Ctrl+U | Bold, italic, underlined |
| Ctrl+L, Ctrl+E, Ctrl+R, Ctrl+J | Left, centre, right, justified |
| Ctrl+Shift+L | A list with bullets |
| Ctrl+K, Alt+Enter | Asks for a link, opens the one at the caret |
| Alt+Shift+Left, Alt+Shift+Right | Makes the chosen picture, or the column of the table here, smaller or larger |
| Ctrl+D, Ctrl+F | Asks for the font, and for the find bar |
| Ctrl+Z, Ctrl+Y | Undo and redo |
| Ctrl+A, Ctrl+C, Ctrl+X, Ctrl+V | Select all, copy, cut, paste |
| Ctrl+Shift+C, Ctrl+Shift+V | Copy and paste without the formats |

On a Mac it is the command key, and Option for words. A picture or a column changes its size there with Cmd+Option and the arrows.

## Take care

- What was copied in the same program comes back with its formats. The clipboard of iced holds only text, so HTML and pictures of other programs have to come from your program, with `Action::Put` and `Action::Picture`.
- Where the machine has no italic font, italic text stands upright.
- HTML that is read loses everything that the editor cannot show, scripts among it.
