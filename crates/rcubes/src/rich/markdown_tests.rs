//! Markdown as it is copied from a page, an editor or an assistant.

use super::from_markdown;
use crate::rich::{
    arbitrary::{self, Rng},
    doc::{Document, html_in::from_html, table::is_sound},
};

fn read(text: &str) -> Document {
    let (doc, cut) = from_markdown(text);
    assert!(!cut);
    let written = doc.to_html();
    assert_eq!(from_html(&written).0, doc, "what is stored comes back");
    doc
}

/// The document's text with `*bold*`, `/italic/`, `-struck-`, `'code'`, `(address)`, the size.
fn marked(text: &str) -> String {
    let mut doc = read(text);
    let blocks = doc.blocks.iter().map(|block| {
        let mut out = super::Block::new(block.shape);
        for (run, format) in block.runs() {
            let mut text = block.text()[run].to_owned();
            for (on, mark) in [
                (format.bold, "*"),
                (format.italic, "/"),
                (format.strike, "-"),
                (format.face.is_some(), "'"),
            ] {
                if on {
                    text = format!("{mark}{text}{mark}");
                }
            }
            if let Some(link) = &format.link {
                text = format!("{text}({link})");
            }
            if let Some(size) = format.size {
                text = format!("{size}{text}");
            }
            out.push(&text, &super::Format::default());
        }
        out
    });
    doc.blocks = blocks.collect();
    doc.to_text()
}

#[test]
fn what_is_marked_is_formatted() {
    for (text, wanted) in [
        ("# Plan\n## Teil\n#### Klein", "27*Plan*\n21*Teil*\n*Klein*"),
        ("#kein Titel", "#kein Titel"),
        (
            "a **fett** und *schr\u{e4}g* __b__ _i_",
            "a *fett* und /schr\u{e4}g/ *b* /i/",
        ),
        ("***beides*** ~~weg~~ `x*y`", "/*beides*/ -weg- 'x*y'"),
        (
            "snake_case_name 2 * 3 * 4 **offen",
            "snake_case_name 2 * 3 * 4 **offen",
        ),
        ("\\*kein\\* C:\\Temp", "*kein* C:\\Temp"),
        (
            "[Seite](https://example.test/a_(b) \"Titel\") <mailto:a@example.test>",
            "Seite(https://example.test/a_(b)) mailto:a@example.test(mailto:a@example.test)",
        ),
        (
            "[x](javascript:steal()) [y][1] [z]",
            "[x](javascript:steal()) [y][1] [z]",
        ),
        (
            "![Logo](https://cdn.example.test/logo.png)",
            "Logo(https://cdn.example.test/logo.png)",
        ),
        (
            "<b>HTML</b> <script>x()</script>",
            "<b>HTML</b> <script>x()</script>",
        ),
        (
            "eine Zeile\nweiter  \nneu\\\nende",
            "eine Zeile weiter\nneu\nende",
        ),
        ("Absatz\n\n\nzwei", "Absatz\n\nzwei"),
        (
            "- a\n- b\n  - c\n    - d\n- e",
            "- a\n- b\n  - c\n    - d\n- e",
        ),
        (
            "1. a\n\n2) b\n   weiter\n\nText",
            "1. a\n2. b weiter\n\nText",
        ),
        (
            "- [ ] offen\n- [x] fertig",
            "- \u{2610} offen\n- \u{2611} fertig",
        ),
        (
            "> Zitat\n> weiter\n>> tiefer\n\nText",
            "> Zitat weiter\n> > tiefer\n\nText",
        ),
        (
            "```rust\nlet a = *b;\n\n  c\n```\nText",
            "'let a = *b;\n\n  c'\nText",
        ),
        (
            "a\n\n---\n\nb",
            "a\n\n----------------------------------------\n\nb",
        ),
        (
            "| A | B |\n|---|:-:|\n| 1 | **2** |\n| 3 |\nText",
            "*A* | *B*\n1 | *2*\n3 | \nText",
        ),
        ("a | b\nc | d", "a | b c | d"),
    ] {
        assert_eq!(marked(text), wanted, "{text}");
    }
}

/// Whatever is pasted: no panic, whole tables, the safe set, and a moment, not a minute.
#[test]
fn anything_at_all_is_a_sound_document() {
    let pieces = [
        "**",
        "*",
        "_",
        "`",
        "```",
        "\n",
        "\n\n",
        "> ",
        "- ",
        "1. ",
        "|",
        "|-|",
        "\n|-|-|\n",
        "[",
        "](",
        ")",
        "\\",
        "~~",
        "# ",
        "<",
        ">",
        "    ",
        "![",
        "https://example.test/",
    ];
    for seed in 0..600 {
        let mut rng = Rng::new(seed);
        let text: String = (0..rng.below(40))
            .map(|_| {
                if rng.one_in(3) {
                    arbitrary::text(&mut rng)
                } else {
                    (*rng.pick(&pieces)).to_owned()
                }
            })
            .collect();
        let (doc, _) = from_markdown(&text);
        assert!(is_sound(doc.blocks()), "{text:?}");
        let written = doc.to_html();
        // HTML keeps blanks beside a hard one as hard ones.
        let plain = |doc: &Document| doc.to_text().replace('\u{a0}', " ");
        assert_eq!(plain(&from_html(&written).0), plain(&doc), "{text:?}");
    }
    for piece in ["*a ", "[", "`", "**a", "_a ", "> ", "[a](", "|-", "- \n"] {
        let (doc, _) = from_markdown(&piece.repeat(40_000));
        assert!(is_sound(doc.blocks()));
    }
}

#[test]
fn what_is_read_is_written_the_same() {
    for text in [
        "# Plan\n\n## Part\n\n### Small",
        "One **bold *both*** and ~~gone~~ `code`",
        "- one\n    - two\n    - three\n- four",
        "1. one\n    - two\n2. three",
        "- [ ] open\n- [x] done",
        "> quoted\n>\n> > twice\n>\n> once",
        "first\\\nsecond",
        "| A | B |\n| --- | --- |\n| 1 | x\\|y |\n| 2 |  |",
        "above\n\n---\n\nbelow",
        "```\nlet a = 1;\n\n# no heading\n```",
        "[the plan](https://example.test/plan) and <https://example.test/>",
        "[a \\] b](https://example.test/a%28b%29)",
        "# C#",
    ] {
        assert_eq!(read(text).to_markdown().trim_end(), text);
    }
}

#[test]
fn words_that_look_like_marks_stay_words() {
    for text in [
        "# no heading",
        "- no item",
        "+ no item",
        "1. no item",
        "12) no item",
        "> no quote",
        "---",
        "===",
        "*no* **mark** _here_ `x` ~~y~~ a_b",
        "[no](https://example.test/) <https://example.test/>",
        "![no](https://example.test/)",
        "a \\* b \\",
        "|a|b|",
        "&amp; &lt; A&B",
        "[ ] no task",
        "```",
        "C:\\temp\\",
    ] {
        let (doc, _) = Document::from_text(text);
        let written = doc.to_markdown();
        assert_eq!(read(&written), doc, "{text:?} as {written:?}");
    }
}

#[test]
fn a_mark_stands_beside_a_letter() {
    let html = "<div>a<b> b </b>c <i>d<b> e</b></i></div>";
    let written = from_html(html).0.to_markdown();
    assert_eq!(written, "a **b** c *d **e***\n");
}

/// Of any document the words come back, however often it is written and read.
#[test]
fn any_document_comes_back_from_markdown() {
    for seed in 0..600 {
        let doc = arbitrary::document(&mut Rng::new(seed));
        let written = doc.to_markdown();
        let (read, cut) = from_markdown(&written);
        assert!(!cut);
        assert!(is_sound(read.blocks()), "{written:?}");
        let words = |doc: &Document| -> Vec<String> {
            let blocks = doc.blocks().iter();
            let words = blocks.map(|block| block.in_words(&super::super::Picture::words));
            let words = words.flat_map(|block| {
                let words = block.text().split_whitespace().map(str::to_owned);
                words.collect::<Vec<_>>()
            });
            words.collect()
        };
        assert_eq!(words(&read), words(&doc), "{seed}: {written}");
        // Where stars would meet stars a mark is left out, so it settles with the second time.
        let again = from_markdown(&read.to_markdown()).0;
        assert_eq!(
            words(&again),
            words(&doc),
            "{seed}: {written}\nTHEN {}",
            read.to_markdown()
        );
        let settled = again.to_markdown();
        assert_eq!(from_markdown(&settled).0.to_markdown(), settled, "{seed}");
    }
}

#[test]
fn a_table_ends_where_the_document_does() {
    let mut lines = vec!["a|b|c", "-|-|-"];
    lines.resize(super::MAX_BLOCKS + 2, "|");
    let mut reader = super::Reader::default();
    reader.table(&lines).expect("a table");
    assert!(reader.blocks.len() <= super::MAX_BLOCKS + 6);
    assert!(from_markdown(&lines.join("\n")).1);
}
