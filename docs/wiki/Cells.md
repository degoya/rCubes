# Cells of a table

In a [table](Table.md) somebody can go from cell to cell instead of from row to row, copy several of them, and edit them where they stand.

| Light | Dark |
| --- | --- |
| ![A table of plants and their count. The counts in two rows are chosen, and round the second one is an edge](pictures/cells-light.png) | ![The same in dark colours](pictures/cells-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The same in high contrast](pictures/cells-high-contrast.png) | ![The same in light high contrast](pictures/cells-high-contrast-light.png) |

A text that cannot be taken stays, and says why:

| Light | Dark |
| --- | --- |
| ![In a cell stands "12x" with "A whole number, please" below it](pictures/cells-edit-light.png) | ![The same in dark colours](pictures/cells-edit-dark.png) |

```rust
use iced::widget::text;
use rcubes::Element;
use rcubes::list::Keys;
use rcubes::table::{CellChoice, CellEvent, CellTyping, Cells, Column, Edit, Table, Width};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Of {
    Plant,
    Count,
}

struct Garden {
    beds: Vec<(String, u32)>,
    choice: CellChoice<usize, Of>,
    /// The cell that is being edited, what is typed so far, and whether it began with a letter.
    edit: Option<(usize, Of, String, bool)>,
}

#[derive(Debug, Clone)]
enum Message {
    Cell(CellEvent<usize, Of>),
    Typing(CellTyping<usize, Of>),
}

impl Garden {
    fn words(&self, row: usize, of: Of) -> String {
        match of {
            Of::Plant => self.beds[row].0.clone(),
            Of::Count => self.beds[row].1.to_string(),
        }
    }

    /// Takes a text into a cell, or says why not.
    fn set(&mut self, row: usize, of: Of, typed: &str) -> Result<(), &'static str> {
        match of {
            Of::Plant => self.beds[row].0 = typed.to_owned(),
            Of::Count => self.beds[row].1 = count(typed)?,
        }
        Ok(())
    }

    fn view(&self) -> Element<'_, Message> {
        let edit = self.edit.as_ref().map(|(row, of, typed, by_letter)| {
            let wrong = (*of == Of::Count).then(|| count(typed).err()).flatten();
            Edit::new(*row, *of, "New text", typed, Message::Typing)
                .at_end(*by_letter)
                .error(wrong)
        });
        let cells = Cells::new(&self.choice, |row, of| self.words(row, *of), Message::Cell);
        Table::new(
            "Beds",
            Keys::new(self.beds.len(), |row| row),
            self.choice.rows(),
            vec![
                Column::new(Of::Plant, "Plant", Width::REST),
                Column::new(Of::Count, "Count", Width::fixed(80.0)).right(),
            ],
            |row| self.beds[row].0.clone(),
            |row, of| text(self.words(row, *of)).into(),
        )
        .cells(cells.edit(edit))
        .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Cell(event) => {
                self.choice.follow(&event);
                match event {
                    CellEvent::Edit { row, column, typed } => {
                        let by_letter = typed.is_some();
                        let text = typed.unwrap_or_else(|| self.words(row, column));
                        self.edit = Some((row, column, text, by_letter));
                    }
                    CellEvent::Clear { rows, columns } => {
                        for (row, of) in pairs(&rows, &columns) {
                            // A count cannot be empty, so it stays.
                            let _ = self.set(row, of, "");
                        }
                    }
                    CellEvent::Paste { cells, .. } => {
                        for (row, of, text) in cells {
                            let _ = self.set(row, of, &text);
                        }
                    }
                    _ => {}
                }
            }
            Message::Typing(CellTyping::Typed(text)) => {
                if let Some(edit) = &mut self.edit {
                    edit.2 = text;
                }
            }
            Message::Typing(CellTyping::Drop) => self.edit = None,
            Message::Typing(CellTyping::Take { next }) => {
                if self.take() {
                    self.choice = CellChoice::one(next.0, next.1);
                }
            }
            Message::Typing(CellTyping::Left) => {
                self.take();
            }
            // It is out of sight. What was typed is still here.
            Message::Typing(_) => {}
        }
    }

    /// Whether the text could be taken. Else the edit stays, and says why.
    fn take(&mut self) -> bool {
        let Some((row, of, typed, by_letter)) = self.edit.take() else {
            return false;
        };
        let is_taken = self.set(row, of, &typed).is_ok();
        if !is_taken {
            self.edit = Some((row, of, typed, by_letter));
        }
        is_taken
    }
}

fn count(typed: &str) -> Result<u32, &'static str> {
    typed.trim().parse().map_err(|_| "A whole number, please")
}

fn pairs<'a>(rows: &'a [usize], columns: &'a [Of]) -> impl Iterator<Item = (usize, Of)> + 'a {
    rows.iter().flat_map(|row| columns.iter().map(move |of| (*row, *of)))
}
```

The program keeps the texts, what is chosen and what is typed. The table says what somebody wants, and the program does it or does not.

## Settings

| Call | What it does |
| --- | --- |
| `Table::cells(Cells)` | Cells are chosen in place of rows. Give the table `choice.rows()` for what is chosen. |
| `Cells::new(&choice, text, on_event)` | `text` gives what is in a cell, for copying and for whoever cannot see it. For a password give something else. |
| `.edit(Option<Edit>)` | The cell that is being edited, as long as you give it |
| `.copies(text)` | Another text for the clipboard, such as the whole of what is only shown in part |
| `.look(look::Cells)` | How cells that are chosen look: `look::Cells::new` gets a `look::CellStatus` and gives a `look::CellStyle` with a ground and an edge |
| `CellChoice::one(row, column)` | This cell alone. `CellChoice::default()` is none. |
| `CellChoice::follow(&event)` | Does what an event asks for, where it is about the choice |
| `CellChoice::cursor()` | The row and the column where the keys are |

## What the table tells

| `CellEvent` | When |
| --- | --- |
| `Go` | the cursor goes to a cell |
| `All` | all cells are to be chosen |
| `Edit { row, column, typed }` | Enter, F2, a double click or a letter, which is in `typed`. Give the cell an `Edit`, turn its tick, or do nothing. |
| `Clear { rows, columns }` | these cells are to be empty |
| `Paste { cells, rest, whole }` | the new text of each cell, the lines that have no row any more, and all that was copied, as it is. One copied text alone fills all chosen cells. |

Copying is done by the table. It writes a tab between two cells and a line for each row, as programs for tables do, so that it works from there and to there.

## Editing

| Call | What it does |
| --- | --- |
| `Edit::new(row, column, label, text, message)` | A field with this text, all of it marked |
| `Edit::with(row, column, content, message)` | Another control, such as a [select](Select.md). Its own messages say what was chosen. |
| `.at_end(bool)` | Nothing is marked and typing goes on at the end, for an edit that began with a letter |
| `.error(Option<words>)` | What is wrong. The cursor stays in the cell as long as this stands there. |

| `CellTyping` | When |
| --- | --- |
| `Typed(text)` | after each change, with the whole text |
| `Take { next }` | Enter or Tab. `next` is the cell to go to then. |
| `Drop` | Escape |
| `Left` | a press elsewhere. Most programs take the text then. |
| `Gone` | the cell was scrolled out of sight, or its row is gone. The field comes back with the cell. |

## Keyboard

| Key | What happens |
| --- | --- |
| Arrows | go to the next cell |
| Home, End | go to the first and to the last cell of the row |
| Ctrl with an arrow, Home or End, on a Mac Cmd | goes to the edge of the table |
| Page up, Page down | go a page on |
| Shift with these | chooses all cells up to there |
| Enter, F2 | edit the cell |
| A letter, a number, Space | edits the cell and takes the place of what is in it |
| Delete, Backspace | empty the chosen cells |
| Ctrl+A, Ctrl+C, Ctrl+X, Ctrl+V, on a Mac Cmd | choose all, copy, cut, paste |
| Menu key, Shift+F10 | open the menu, if there is one |

While a cell is edited:

| Key | What happens |
| --- | --- |
| Enter, Shift+Enter | take the text and go down or up |
| Tab, Shift+Tab | take the text and go to the next or the previous cell, at the end of a row to the next one |
| Escape | leaves the cell as it was |

## Take care

- Without an `Edit` nothing is lost and nothing changes: a cell that cannot be edited needs no special care.
- For a tick, turn it on every `Edit`. Space and Enter come this way.
- What a narrow table leaves out is neither copied nor emptied nor written over.
- Rows cannot be dragged to another place while cells are chosen, because the pointer chooses several cells.
- Groups, sorting, widths and all else about the head work as in every [table](Table.md).
