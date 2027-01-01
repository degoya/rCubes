use super::addresses;

/// The addresses of `text`, as `what is marked -> its link`.
fn found(text: &str) -> Vec<(&str, String)> {
    let found = addresses(text).into_iter();
    found.map(|one| (&text[one.place], one.target)).collect()
}

fn one(text: &str, marked: &str, target: &str) {
    assert_eq!(found(text), [(marked, target.to_owned())], "{text}");
}

#[test]
fn every_kind_of_address_is_found() {
    for address in [
        "https://example.test/a?b=1&c=2#d",
        "http://example.test",
        "HTTPS://Example.Test/Pfad",
        "https://example.test:8080/x",
        "http://localhost/",
        "mailto:ada@example.test",
        "mailto:ada@example.test?subject=Hallo",
        "https://m\u{fc}nchen.example/stra\u{df}e",
    ] {
        one(&format!("siehe {address} bitte"), address, address);
    }
    one(
        "www.example.test",
        "www.example.test",
        "https://www.example.test",
    );
    one(
        "an ada.l+x@example.test.",
        "ada.l+x@example.test",
        "mailto:ada.l+x@example.test",
    );
    one(
        "info@m\u{fc}nchen.example",
        "info@m\u{fc}nchen.example",
        "mailto:info@m\u{fc}nchen.example",
    );
}

#[test]
fn punctuation_and_brackets_stay_with_the_sentence() {
    let url = "https://example.test/a";
    for text in [
        "(https://example.test/a)",
        "https://example.test/a.",
        "https://example.test/a, dann",
        "https://example.test/a?!",
        "<https://example.test/a>",
        "\"https://example.test/a\"",
        "\u{201e}https://example.test/a\u{201c}",
        "[https://example.test/a];",
        "Adresse:https://example.test/a",
        "(siehe https://example.test/a).",
    ] {
        one(text, url, url);
    }
    // Brackets of its own stay.
    let own = "https://example.test/wiki/A_(b)";
    one(&format!("({own})"), own, own);
    one(
        "(ada@example.test)",
        "ada@example.test",
        "mailto:ada@example.test",
    );
    one(
        "'ada@example.test'",
        "ada@example.test",
        "mailto:ada@example.test",
    );
}

#[test]
fn several_are_found_one_by_one() {
    let text = "a@bxyz.test,c@dxyz.test;www.e.example http://f.example";
    let marked: Vec<&str> = found(text).into_iter().map(|(marked, _)| marked).collect();
    assert_eq!(
        marked,
        [
            "a@bxyz.test",
            "c@dxyz.test",
            "www.e.example",
            "http://f.example"
        ]
    );
}

#[test]
fn what_only_looks_like_one_stays_text() {
    for text in [
        "",
        "xhttps://example.test",
        "xwww.example.test",
        "www.",
        "www.example",
        "https://",
        "http:// example.test",
        "example.test",
        "z.B. und 2.0",
        "@ada",
        "ada@",
        "ada@example",
        "ada@2.0",
        "ada.@example.test",
        "ada@example.test/x",
        "a@bxyz.test@cxyz.test",
        "javascript:alert(1)",
        "file:///etc/passwd",
        "ftp://example.test/x",
        "data:text/html,x",
        "mailto:",
        "mailto:niemand",
        "C:\\www\\x",
    ] {
        assert!(found(text).is_empty(), "{text}: {:?}", found(text));
    }
    let long = format!("https://example.test/{}", "a".repeat(super::MAX_ADDRESS));
    assert!(found(&long).is_empty());
}

#[test]
fn rubbish_never_panics_and_every_place_is_a_links() {
    let pieces = [
        "www.", "@", "\u{e4}", "(", ")", ".", "http://", "mailto:", " ", "a", ":", "/", "'",
    ];
    let mut seed = 7_u64;
    for _ in 0..20_000 {
        let mut text = String::new();
        for _ in 0..8 {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            text.push_str(pieces[usize::try_from(seed >> 40).expect("small") % pieces.len()]);
        }
        let mut last = 0;
        for one in addresses(&text) {
            assert!(
                one.place.start >= last && one.place.end > one.place.start,
                "{text}"
            );
            assert!(crate::rich::url::link(&one.target).is_some(), "{text}");
            last = one.place.end;
            let _ = &text[one.place];
        }
    }
}

/// Lists without a blank between the addresses are read whole, however many there are.
#[test]
fn long_lists_lose_no_address() {
    let list: Vec<String> = (0..100).map(|n| format!("p{n}@example.test")).collect();
    let text = vec![list.join(","); 100].join("\n");
    assert_eq!(found(&text).len(), 100 * 100);
}

/// A megabyte of beginnings that lead nowhere, each before a tail of brackets.
#[test]
fn a_text_of_beginnings_is_read_in_time() {
    let word = format!("{}{}", "a@bxyz.test,www.,".repeat(60), ")".repeat(900));
    let text = vec![word; 512].join(" ");
    let started = std::time::Instant::now();
    let _ = addresses(&text);
    assert!(started.elapsed() < std::time::Duration::from_secs(20));
}

#[test]
fn a_link_tells_its_address_in_plain_text() {
    use crate::rich::doc::{Block, Document, Format, Shape, text::to_linked_text};
    let link = |target: &str| Format {
        link: Some(target.into()),
        ..Format::default()
    };
    let mut block = Block::new(Shape::default());
    block.push("here", &link("https://a.test/x"));
    block.push(" or ", &Format::default());
    block.push("b.test", &link("https://b.test"));
    let text = to_linked_text(&Document::new(vec![block]));
    assert_eq!(text, "here <https://a.test/x> or b.test");
    // The same address, only that a sign in it is written out in the target.
    let words = "https://a.test/\u{2764}\u{fe0f}";
    let target = crate::rich::url::link(words).expect("a link");
    let mut block = Block::new(Shape::default());
    block.push(words, &link(&target));
    assert_eq!(to_linked_text(&Document::new(vec![block])), words);
}

#[test]
fn what_cannot_be_seen_in_an_address_is_written_out() {
    for c in [
        '\u{34f}',
        '\u{115f}',
        '\u{1160}',
        '\u{180b}',
        '\u{180d}',
        '\u{180f}',
        '\u{3164}',
        '\u{ffa0}',
        '\u{fe00}',
        '\u{fe0f}',
        '\u{e0001}',
        '\u{e0fff}',
        '\u{2800}',
        '\u{17b4}',
        '\u{17b5}',
        '\u{fff0}',
        '\u{1bca0}',
        '\u{1d173}',
        '\u{1d17a}',
        '\u{200b}',
    ] {
        let link = crate::rich::url::link(&format!("https://example.org/a{c}b")).expect("a link");
        assert!(link.is_ascii() && link.contains("/a%"), "{c:?}: {link}");
    }
    // Written out it is three times as long, and too long.
    let long = format!("https://example.org/{}", "\u{fe0f}".repeat(1000));
    let long = format!(
        "{long}{}",
        "a".repeat(crate::rich::url::MAX_TARGET_BYTES - long.len())
    );
    assert_eq!(crate::rich::url::link(&long), None);
}
