use super::{next, next_word, previous, previous_word, snap, word_at};
use crate::rich::arbitrary::{self, Rng};

#[test]
fn a_cluster_is_one_step() {
    for cluster in [
        "\u{fc}",
        "e\u{301}",
        "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}",
        "\u{1f1e9}\u{1f1ea}",
        "\u{1f44d}\u{1f3fd}",
        "\u{915}\u{94d}\u{937}",
    ] {
        let text = format!("a{cluster}b");
        let end = 1 + cluster.len();
        assert_eq!(next(&text, 1), end, "{cluster:?}");
        assert_eq!(previous(&text, end), 1, "{cluster:?}");
        for inside in 2..end {
            assert_eq!(snap(&text, inside), end, "{cluster:?}");
        }
    }
    assert_eq!(next("a", 1), 1);
    assert_eq!(previous("a", 0), 0);
    assert_eq!(snap("ab", 9), 2);
}

#[test]
fn forth_and_back_meet_the_same_places() {
    for seed in 0..2_000 {
        let text = arbitrary::text(&mut Rng::new(seed));
        let mut forth = vec![0];
        while let Some(&at) = forth.last()
            && at < text.len()
        {
            let to = next(&text, at);
            assert!(to > at && text.is_char_boundary(to), "{text:?}");
            assert_eq!(snap(&text, to), to, "{text:?}");
            forth.push(to);
        }
        let mut back = vec![text.len()];
        while let Some(&at) = back.last()
            && at > 0
        {
            back.push(previous(&text, at));
        }
        back.reverse();
        assert_eq!(forth, back, "{text:?}");
    }
}

#[test]
fn words_end_at_blanks_and_marks() {
    let text = "Gr\u{fc}\u{df}e, Bob's  Haus";
    assert_eq!(next_word(text, 0), 7);
    assert_eq!(next_word(text, 7), 9);
    assert_eq!(next_word(text, 9), 16);
    assert_eq!(next_word(text, 16), text.len());
    assert_eq!(previous_word(text, text.len()), 16);
    assert_eq!(previous_word(text, 16), 9);
    assert_eq!(previous_word(text, 9), 7);
    assert_eq!(previous_word(text, 0), 0);
    assert_eq!(&text[word_at(text, 10)], "Bob's");
    assert_eq!(&text[word_at(text, 2)], "Gr\u{fc}\u{df}e");
    assert_eq!(&text[word_at(text, text.len())], "Haus");
    assert_eq!(word_at("", 0), 0..0);
}
