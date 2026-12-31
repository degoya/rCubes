//! Text from outside that is made to take all the time or all the memory.

use std::time::{Duration, Instant};

use super::doc::html_in::{from_html, with_pictures};
use super::doc::markdown::from_markdown;
use super::doc::{MAX_BLOCK, MAX_TEXT};
use super::{Action, Rich};

/// Runs `work`, which takes a moment, also on a slow computer.
fn quick<T>(work: impl FnOnce() -> T) -> T {
    let started = Instant::now();
    let done = work();
    let took = started.elapsed();
    assert!(took < Duration::from_secs(4), "{took:?}");
    done
}

#[test]
fn a_cell_with_a_picture_is_measured_once() {
    let cell = format!("<img src=cid:a>{}", "<b>x</b><br>".repeat(1_500));
    let rows = "<tr>".repeat(2_000);
    let html = format!("<table border=1><tr><td rowspan=65534>{cell}{rows}</table>");
    quick(|| with_pictures(&html, &|_| Some((10, 10))));
}

#[test]
fn a_link_counts_for_each_paragraph_it_goes_over() {
    let target = format!("https://x.test/{}", "a".repeat(8_000));
    let html = format!("<a href='{target}'>{}", "<div>a</div>".repeat(2_000));
    let (doc, cut) = from_html(&html);
    assert!(cut);
    assert_eq!(doc.blocks().len(), 2_000, "the words stay");
    let long = doc.to_html().len();
    assert!(long < 2 * 1024 * 1024, "{long}");
}

#[test]
fn one_long_text_is_cut_and_says_so() {
    for html in [
        "x ".repeat(MAX_TEXT),
        format!("<table border=1><tr><td>{}</table>", "x ".repeat(MAX_TEXT)),
        format!("<pre>{}", "\t".repeat(MAX_TEXT)),
    ] {
        let (doc, cut) = from_html(&html);
        assert!(cut && doc.size() <= MAX_TEXT + MAX_BLOCK, "{}", doc.size());
    }
}

#[test]
fn many_addresses_become_links_at_once() {
    let mut rich = Rich::default();
    quick(|| rich.act(Action::PasteText("a@b.test ".repeat(50_000))));
    let links = |rich: &Rich| -> usize {
        let blocks = rich.document().blocks().iter();
        blocks.map(|block| super::doc::links(block).len()).sum()
    };
    assert_eq!(links(&rich), 50_000);
    quick(|| rich.act(Action::Undo));
    assert_eq!(links(&rich), 0);
}

#[test]
fn links_that_were_taken_back_are_found_again_at_once() {
    let links = |rich: &Rich| -> usize {
        let blocks = rich.document().blocks().iter();
        blocks.map(|block| super::doc::links(block).len()).sum()
    };
    let mut rich = Rich::default();
    let mut text = String::new();
    for round in ["a", "b", "c"] {
        text = (0..30_000)
            .map(|at| format!("{round}{at:05}@b.test "))
            .collect();
        rich.act(Action::PasteText(text.clone()));
        assert_eq!(links(&rich), 30_000, "{round}");
        rich.act(Action::Undo);
        assert_eq!(links(&rich), 0, "{round}");
        // Now the text, or there is no room for the next one.
        rich.act(Action::Undo);
        assert_eq!(rich.document().size(), 0, "{round}");
    }
    let size = text.len();
    quick(|| rich.act(Action::PasteText(text)));
    assert!(rich.document().size() + 100 > size, "it is there");
    assert_eq!(links(&rich), 0, "they stay text");
}

#[test]
fn without_room_for_links_the_words_keep_their_other_formats() {
    let target = format!("https://x.test/{}", "a".repeat(8_000));
    let link = |words: &str| format!("<p><a href='{target}'>{words}</a></p>");
    let first = link("a").repeat(140);
    // More letters than a document has runs.
    let words = "word ".repeat(12_000);
    let html = format!(
        "{first}{}<p><i>end</i></p>",
        link(&format!("<b>{words}</b>"))
    );
    let (doc, cut) = from_html(&html);
    assert!(cut);
    let runs = || doc.blocks().iter().flat_map(super::doc::Block::runs);
    let linked = runs().filter(|(_, format)| format.link.is_some()).count();
    assert!((100..140).contains(&linked), "{linked}");
    let bold = || runs().filter(|(_, format)| format.bold);
    assert!(bold().all(|(_, format)| format.link.is_none()));
    let bold: usize = bold().map(|(place, _)| place.len()).sum();
    assert!(bold >= words.trim_end().len() - 10, "{bold}");
    let (_, last) = runs().last().expect("the end");
    assert!(last.italic);
}

#[test]
fn a_mark_without_an_end_is_not_looked_for_again_and_again() {
    quick(|| from_markdown(&"<".repeat(500_000)));
}
