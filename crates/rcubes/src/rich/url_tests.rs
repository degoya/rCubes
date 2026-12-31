use super::{MAX_TARGET_BYTES, link};

#[test]
fn web_and_mail_stay_links() {
    for href in [
        "https://shop.example.test/a?b#c",
        "HTTP://Shop.Example.Test:8080/x",
        "http://[2001:db8::1]/",
        "https://one@example.test\\x",
        "mailto:Help@Example.Test?subject=Hi",
        "mailto:",
    ] {
        assert_eq!(link(href).as_deref(), Some(href));
    }
    let broken = link(" https://exa\nmple.test/\t ");
    assert_eq!(broken.as_deref(), Some("https://example.test/"));
}

#[test]
fn every_other_scheme_and_disguise_is_refused() {
    for href in [
        "javascript:steal()",
        "JaVaScRiPt:steal()",
        "java\tscript:steal()",
        "java\nscript:steal()",
        "  javascript:steal()",
        "\u{0}javascript:steal()",
        "jav\u{0}ascript:steal()",
        "vbscript:msgbox(1)",
        "data:text/html;base64,PHNjcmlwdD4=",
        "file:///C:/Windows/win.ini",
        "ms-settings:privacy",
        "cid:part@example.test",
        "relative/page.html",
        "#top",
        "",
        "https://",
        "https:///",
        "https://:80/",
        "https://one@/",
    ] {
        assert_eq!(link(href), None, "{href:?}");
    }
    let long = format!("https://example.test/{}", "a".repeat(MAX_TARGET_BYTES));
    assert_eq!(link(&long), None);
}

/// What cannot be seen in an address, or what turns it round, is written out.
#[test]
fn nothing_in_an_address_is_unseen() {
    for (href, wanted) in [
        ("https://a.test/\u{202e}moc", "https://a.test/%E2%80%AEmoc"),
        ("https://a\u{200b}.test/", "https://a%E2%80%8B.test/"),
        (
            "https://a.test   .b.test/",
            "https://a.test%20%20%20.b.test/",
        ),
        ("https://a.test/\u{a0}x", "https://a.test/%C2%A0x"),
        (
            "mailto:a@b.test?subject=Hi there",
            "mailto:a@b.test?subject=Hi%20there",
        ),
        ("https://b\u{fc}cher.test/", "https://b\u{fc}cher.test/"),
    ] {
        assert_eq!(link(href).as_deref(), Some(wanted));
    }
}
