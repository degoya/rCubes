//! Made-up edits on made-up documents: whatever is done, the document holds together, the caret
//! stands between two graphemes, and undo goes all the way back.

use crate::rich::doc::Edges;

use super::{Case, Change, Editor, Move, Pos, Set, Switch, TableChange};
use crate::rich::{
    arbitrary::{self, Rng},
    doc::{Align, List, MAX_LEVEL, MAX_QUOTE, Style, picture::MARK, table::is_sound},
    graphemes,
};

fn holds_together(editor: &Editor, seed: u64) {
    let doc = editor.document();
    assert!(!doc.blocks().is_empty(), "seed {seed}");
    assert_eq!(editor.ids().len(), doc.blocks().len(), "seed {seed}");
    let mut ids = editor.ids().to_vec();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), doc.blocks().len(), "seed {seed}: one id each");
    assert_eq!(editor.size, doc.size(), "seed {seed}");
    for block in doc.blocks() {
        let mut end = 0;
        let mut last = None;
        for (run, format) in block.runs() {
            assert!(run.start == end && run.end > end, "seed {seed}");
            assert!(block.text().is_char_boundary(run.end), "seed {seed}");
            assert_ne!(last, Some(format), "seed {seed}");
            end = run.end;
            last = Some(format);
        }
        assert_eq!(end, block.len(), "seed {seed}");
        // Every mark has its picture, and no letter carries one.
        let marks: Vec<usize> = block.text().match_indices(MARK).map(|one| one.0).collect();
        let pictures: Vec<usize> = block.pictures().map(|one| one.0).collect();
        assert_eq!(marks, pictures, "seed {seed}");
        assert!(block.shape.quote <= MAX_QUOTE, "seed {seed}");
        if block.is_rule() {
            assert!(
                block.is_empty() && block.shape.align == Align::Left,
                "seed {seed}"
            );
        }
        if let super::Kind::Item { level, .. } = block.shape.kind {
            assert!(level <= MAX_LEVEL, "seed {seed}");
        }
    }
    assert!(is_sound(doc.blocks()), "seed {seed}: {}", doc.to_html());
    if let Some(chosen) = editor.chosen() {
        assert!(is_sound(chosen.blocks()), "seed {seed}");
    }
    for pos in [editor.selection().anchor, editor.selection().caret] {
        let text = doc.blocks()[pos.block].text();
        assert_eq!(graphemes::snap(text, pos.offset), pos.offset, "seed {seed}");
    }
}

fn step(editor: &mut Editor, rng: &mut Rng) {
    const MOVES: [Move; 6] = [
        Move::Left,
        Move::Right,
        Move::WordLeft,
        Move::WordRight,
        Move::Start,
        Move::End,
    ];
    let place = |rng: &mut Rng| Pos::new(rng.below(14), rng.below(40));
    match rng.below(26) {
        25 => _ = editor.insert_rule(),
        18 => editor.choose_column(rng.below(14)),
        19 => editor.reach_column(rng.below(5)),
        20 => {
            let piece = editor.chosen().unwrap_or_else(|| arbitrary::document(rng));
            _ = editor.paste_columns(&piece);
        }
        15 => _ = editor.insert_rule(),
        16 => _ = editor.insert_picture(arbitrary::picture(rng)),
        17 => _ = editor.set_picture("neu", (7, 9)),
        0 | 1 => _ = editor.insert(&arbitrary::text(rng)),
        2 => _ = editor.enter(),
        3 => editor.delete(*rng.pick(&MOVES)),
        4 => {
            let (anchor, caret) = (place(rng), place(rng));
            editor.select(anchor, caret);
        }
        5 => editor.go(*rng.pick(&MOVES), rng.one_in(2)),
        6 => _ = editor.paste(&arbitrary::document(rng)),
        7 => _ = editor.paste_text(&arbitrary::text(rng)),
        8 => _ = editor.set_link(&arbitrary::text(rng), "https://example.test/"),
        9 => editor.remove_link(),
        10 if rng.one_in(2) => _ = editor.undo(),
        10 => _ = editor.redo(),
        11 => _ = editor.insert_table(rng.below(3) + 1, rng.below(4) + 1),
        12 | 13 => {
            _ = editor.change_table(*rng.pick(&[
                TableChange::RowAbove,
                TableChange::RowBelow,
                TableChange::ColumnBefore,
                TableChange::ColumnAfter,
                TableChange::DeleteRow,
                TableChange::DeleteColumn,
                TableChange::Delete,
                TableChange::Borders,
                TableChange::SelectRow,
                TableChange::SelectColumn,
                TableChange::Select,
            ]));
        }
        22 => {
            const CASES: [Case; 5] = [
                Case::Sentence,
                Case::Lower,
                Case::Upper,
                Case::Words,
                Case::Toggle,
            ];
            _ = editor.change_case(*rng.pick(&CASES));
        }
        23 => _ = editor.next_case(),
        24 => editor.select_similar(),
        14 => _ = editor.next_cell(rng.one_in(2)),
        _ => editor.change(*rng.pick(&[
            Change::Switch(Switch::Bold),
            Change::Switch(Switch::Strike),
            Change::Switch(Switch::Super),
            Change::Switch(Switch::Sub),
            Change::Clear,
            Change::Grow,
            Change::Shrink,
            Change::List(List::Bullets),
            Change::List(List::Numbers),
            Change::Quote,
            Change::Indent,
            Change::Outdent,
            Change::Align(Align::Center),
            Change::Para(Set::Style(Style::Heading2)),
            Change::Para(Set::Style(Style::Normal)),
            Change::Para(Set::Line(Some(150))),
            Change::Para(Set::After(true)),
            Change::Para(Set::Edges(Edges::ALL, true)),
        ])),
    }
}

#[test]
fn any_edits_hold_together_and_are_undone_to_the_start() {
    for seed in 0..600 {
        let mut rng = Rng::new(seed);
        let first = arbitrary::document(&mut rng);
        let mut editor = Editor::new(first.clone());
        for _ in 0..60 {
            step(&mut editor, &mut rng);
            holds_together(&editor, seed);
        }
        while editor.redo() {}
        let last = editor.document().clone();
        while editor.undo() {
            holds_together(&editor, seed);
        }
        assert_eq!(editor.document(), &first, "seed {seed}");
        assert!(!editor.is_changed(), "seed {seed}");
        while editor.redo() {
            holds_together(&editor, seed);
        }
        assert_eq!(editor.document(), &last, "seed {seed}");
    }
}
