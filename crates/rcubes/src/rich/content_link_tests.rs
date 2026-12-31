use crate::rich::{
    Action, Rich,
    doc::{Document, links},
    edit::{Move, Pos},
};

/// `rich`'s links as `words -> target`, block by block.
fn found(rich: &Rich) -> Vec<(String, String)> {
    let blocks = rich.document().blocks().iter();
    blocks
        .flat_map(|block| {
            let links = links(block).into_iter();
            links.map(|one| (block.text()[one.place].to_owned(), one.target.to_string()))
        })
        .collect()
}

fn one(words: &str, target: &str) -> Vec<(String, String)> {
    vec![(words.to_owned(), target.to_owned())]
}

/// `text` typed letter by letter into an empty text.
fn typed(text: &str) -> Rich {
    let mut rich = Rich::default();
    for c in text.chars() {
        let action = match c {
            '\n' => Action::Enter,
            c => Action::Insert(c.to_string()),
        };
        assert!(rich.act(action));
    }
    rich
}

#[test]
fn a_finished_word_that_is_an_address_becomes_a_link() {
    let url = "https://example.test/a";
    assert!(found(&typed(url)).is_empty(), "it is still being typed");
    for text in [
        "https://example.test/a ",
        "(https://example.test/a) ",
        "siehe https://example.test/a.\n",
    ] {
        assert_eq!(found(&typed(text)), one(url, url), "{text}");
    }
    assert_eq!(
        found(&typed("www.example.test ")),
        one("www.example.test", "https://www.example.test")
    );
    assert_eq!(
        found(&typed("an ada@example.test, ")),
        one("ada@example.test", "mailto:ada@example.test")
    );
    for text in [
        "z.B. ",
        "Datei.txt ",
        "xhttps://example.test ",
        "javascript:alert(1) ",
    ] {
        assert!(found(&typed(text)).is_empty(), "{text}");
    }
    // What follows is no part of it, and the text reads as it was typed.
    let rich = typed("https://example.test/a b");
    assert_eq!(found(&rich), one(url, url));
    assert_eq!(rich.document().to_text(), "https://example.test/a b");
    // Shift+Enter, and Tab out of a cell.
    let mut rich = typed(url);
    rich.act(Action::Break);
    assert_eq!(found(&rich), one(url, url));
    let mut rich = Rich::default();
    rich.act(Action::InsertTable {
        rows: 1,
        columns: 2,
    });
    rich.act(Action::Insert(url.to_owned()));
    rich.act(Action::Tab { back: false });
    assert_eq!(found(&rich), one(url, url));
}

#[test]
fn undo_takes_back_only_the_link_and_it_does_not_come_again() {
    let url = "https://example.test/a";
    let mut rich = typed("siehe https://example.test/a ");
    let text = rich.document().to_text();
    rich.act(Action::Undo);
    assert!(found(&rich).is_empty());
    assert_eq!(rich.document().to_text(), text);
    assert_eq!(rich.editor().selection().caret, Pos::new(0, text.len()));
    // Neither with the next word nor with the same blank typed again.
    rich.act(Action::Insert("da ".to_owned()));
    for _ in 0..4 {
        rich.act(Action::Delete(Move::Left));
    }
    rich.act(Action::Insert(" ".to_owned()));
    assert!(found(&rich).is_empty());
    // Another address is one again; redo brings the first back.
    let mut rich = typed("https://example.test/a ");
    rich.act(Action::Undo);
    rich.act(Action::Redo);
    assert_eq!(found(&rich), one(url, url));
    rich.act(Action::Undo);
    for c in "www.example.test ".chars() {
        rich.act(Action::Insert(c.to_string()));
    }
    assert_eq!(
        found(&rich),
        one("www.example.test", "https://www.example.test")
    );
}

#[test]
fn pasted_addresses_become_links_in_a_step_of_their_own() {
    let mut rich = typed("vorher ");
    let text = "a https://example.test/a,\nbob@example.test und\nnichts";
    assert!(rich.act(Action::PasteText(text.to_owned())));
    assert_eq!(found(&rich).len(), 2);
    rich.act(Action::Undo);
    assert!(found(&rich).is_empty());
    assert!(rich.document().to_text().ends_with("nichts"));
    rich.act(Action::Undo);
    assert_eq!(rich.document().to_text(), "vorher ");
    // Another program's document: its own links stay what they are.
    let html = "<p>www.example.test <a href='https://other.test/'>https://example.test</a></p>";
    let (piece, _) =
        crate::rich::doc::paste::from_clipboard(html, crate::rich::doc::paste::Keep::Formats);
    rich.act(Action::Put(Box::new(piece)));
    let targets: Vec<String> = found(&rich).into_iter().map(|(_, target)| target).collect();
    assert_eq!(targets, ["https://www.example.test", "https://other.test/"]);
    // Only what was pasted: what stood there before stays text.
    let mut rich = Rich::new(Document::from_text("www.example.test ").0);
    rich.act(Action::Go {
        step: Move::End,
        extend: false,
    });
    rich.act(Action::PasteText("x".to_owned()));
    assert!(found(&rich).is_empty());
}

#[test]
fn what_is_quoted_is_left_alone() {
    let (doc, _) = crate::rich::doc::html_in::from_html(
        "<blockquote><div>www.example.test</div></blockquote>",
    );
    let mut rich = Rich::new(doc);
    rich.act(Action::Go {
        step: Move::End,
        extend: false,
    });
    rich.act(Action::Insert(" ".to_owned()));
    assert!(found(&rich).is_empty());
}
