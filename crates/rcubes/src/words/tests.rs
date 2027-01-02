use std::collections::HashSet;

#[cfg(feature = "rich")]
use super::{AMERICAN, SWISS};
use super::{AUSTRIAN, KEYS, Language, MONTHS, WEEKDAYS, Word};
use crate::calendar::{self, Held};
use crate::date::{self, Day, Weekday};
use crate::focus::{Marked, assign};
use crate::input::{NumberError, Numbers};
use crate::shortcut::Chord;
use crate::time::Time;

fn day(year: i32, month: u32, day: u32) -> Day {
    Day::new(year, month, day).expect("a day")
}

/// All that blocks ask for, each with its name.
fn blocks(language: Language) -> Vec<(&'static str, String)> {
    vec![
        ("edit", format!("{:?}", language.edit_words())),
        ("color", format!("{:?}", language.color_words())),
        ("drag", format!("{:?}", language.drag_words())),
        ("title", format!("{:?}", language.title_words())),
        ("panel", format!("{:?}", language.panel_words())),
        ("data", format!("{:?}", language.data_words())),
        ("property", format!("{:?}", language.property_words())),
        ("pair", format!("{:?}", language.pair_words())),
        ("chooser", format!("{:?}", language.chooser_words())),
        #[cfg(any(feature = "code", feature = "rich"))]
        ("find", format!("{:?}", language.find_words())),
        #[cfg(feature = "rich")]
        ("rich", format!("{:?}", language.rich_words())),
        #[cfg(feature = "rich")]
        ("rich table", format!("{:?}", language.rich_table_words())),
        #[cfg(feature = "compare")]
        ("compare", format!("{:?}", language.compare_words())),
        #[cfg(feature = "print")]
        ("print", format!("{:?}", language.print_words())),
        #[cfg(feature = "ribbon")]
        ("ribbon", format!("{:?}", language.ribbon_words())),
        #[cfg(feature = "ribbon")]
        ("arranger", format!("{:?}", language.arranger_words())),
    ]
}

/// Every text in what a block asks for.
fn texts(written: &str) -> Vec<&str> {
    written.split('"').skip(1).step_by(2).collect()
}

#[test]
fn no_language_lacks_a_word() {
    let lacks = |text: &str| text.trim().is_empty() || text.trim() != text;
    for language in Language::ALL {
        for word in Word::ALL {
            assert!(!lacks(language.say(*word)), "{language}: {word:?}");
        }
        for (block, words) in blocks(language) {
            let texts = texts(&words);
            assert!(texts.len() > 2, "{block}: {words}");
            assert!(!texts.into_iter().any(lacks), "{language}: {words}");
        }
        for texts in MONTHS.iter().chain(&WEEKDAYS) {
            assert!(!lacks(language.pick(*texts)), "{language}: {texts:?}");
        }
        for (key, _) in KEYS {
            let name = language.key(key).unwrap_or_default();
            assert!(!lacks(&name), "{language}: {key}");
        }
    }
}

/// Where a program puts something in, it can do so in every language.
#[test]
fn a_gap_is_in_every_language() {
    let gaps = |language| {
        let blocks = blocks(language).into_iter();
        let gaps = blocks.map(|(block, words)| {
            let gaps: Vec<_> = texts(&words)
                .iter()
                .map(|text| text.matches("{}").count())
                .collect();
            (block, gaps)
        });
        gaps.collect::<Vec<_>>()
    };
    for language in Language::ALL {
        assert_eq!(gaps(language), gaps(Language::English), "{language}");
    }
}

#[test]
fn each_language_has_its_own_words() {
    let foreign = [Language::German, Language::French, Language::Spanish];
    for language in foreign {
        for ((block, words), (_, english)) in
            blocks(language).into_iter().zip(blocks(Language::English))
        {
            assert_ne!(words, english, "{language}: {block}");
        }
    }
}

/// What each language asks of its sentences.
#[test]
fn the_marks_are_those_of_the_language() {
    for language in Language::ALL {
        let words = Word::ALL.iter().map(|word| language.say(*word).to_owned());
        let blocks = blocks(language);
        let blocks = blocks.iter().flat_map(|(_, words)| texts(words));
        // As they are written out for a test, a space that does not break is a code.
        let blocks = blocks.map(|text| text.replace("\\u{a0}", "\u{a0}"));
        for text in words.chain(blocks) {
            assert!(!text.contains('\''), "{language}: {text}");
            assert!(
                language != Language::SwissGerman || !text.contains('ß'),
                "{text}"
            );
            assert!(!text.contains("..."), "{language}: {text}");
            match language {
                Language::French => {
                    for (at, _) in text.match_indices(['?', '!', ':', ';']) {
                        assert!(text[..at].ends_with('\u{a0}'), "{text}");
                    }
                }
                Language::Spanish | Language::MexicanSpanish => {
                    let count = |sign: char| text.matches(sign).count();
                    assert_eq!(count('?'), count('¿'), "{text}");
                    assert_eq!(count('!'), count('¡'), "{text}");
                }
                _ => assert!(!text.contains('\u{a0}'), "{text}"),
            }
        }
    }
}

#[test]
fn the_letters_of_the_menu_do_not_clash() {
    for language in Language::ALL {
        let words = language.edit_words();
        let all = [
            &words.undo,
            &words.redo,
            &words.cut,
            &words.copy,
            &words.paste,
            &words.delete,
            &words.select_all,
        ];
        let letters: HashSet<_> = all
            .iter()
            .filter_map(|text| Marked::parse(text).letter)
            .collect();
        assert_eq!(letters.len(), all.len(), "{language}: {all:?}");
    }
}

/// The usual words of a dialog can have a letter each, which the library gives them.
#[test]
fn the_words_of_a_dialog_get_letters() {
    for language in Language::ALL {
        for dialog in [
            &[Word::Ok, Word::Cancel, Word::Apply, Word::Help][..],
            &[Word::Save, Word::DontSave, Word::Cancel],
            &[Word::Back, Word::Next, Word::Finish, Word::Cancel],
        ] {
            let texts: Vec<_> = dialog.iter().map(|word| language.say(*word)).collect();
            let letters: HashSet<_> = assign(&texts)
                .into_iter()
                .filter_map(|marked| marked.letter)
                .collect();
            assert_eq!(letters.len(), texts.len(), "{language}: {texts:?}");
        }
    }
}

#[test]
fn a_tag_leads_to_its_language() {
    for language in Language::ALL {
        assert_eq!(Language::of(language.tag()), Some(language));
    }
    for (tag, wanted) in [
        ("de_DE.UTF-8", Some(Language::German)),
        ("de-BE", Some(Language::German)),
        ("de_AT.UTF-8", Some(Language::AustrianGerman)),
        ("DE-ch", Some(Language::SwissGerman)),
        ("de-Latn-LI", Some(Language::SwissGerman)),
        ("fr-CA", Some(Language::French)),
        ("fr-CH", Some(Language::French)),
        ("es-AR", Some(Language::Spanish)),
        ("es_419@latin", Some(Language::MexicanSpanish)),
        ("es-US", Some(Language::MexicanSpanish)),
        // A list as Linux has it, with the one that somebody likes best in front.
        ("de_AT:de:en", Some(Language::AustrianGerman)),
        ("it:nl_NL:fr:en", Some(Language::French)),
        ("it:nl", None),
        (":", None),
        ("en_US.UTF-8", Some(Language::AmericanEnglish)),
        ("en-Latn-US", Some(Language::AmericanEnglish)),
        ("en-AU", Some(Language::English)),
        ("it", None),
        ("deutsch", None),
        ("C", None),
        ("", None),
    ] {
        assert_eq!(Language::of(tag), wanted, "{tag}");
    }
}

#[test]
fn days_and_months_are_written_as_in_the_language() {
    let (first, other) = (day(2027, 3, 1), day(2027, 8, 24));
    let month = |language: Language| date::Words::month(&language, other);
    assert_eq!(
        Language::ALL.map(month),
        [
            "August 2027",
            "August 2027",
            "August 2027",
            "August 2027",
            "August 2027",
            "août 2027",
            "agosto de 2027",
            "agosto de 2027"
        ]
    );
    let long = |day| move |language: Language| date::Words::day(&language, day);
    assert_eq!(
        Language::ALL.map(long(other)),
        [
            "Tuesday, 24 August 2027",
            "Tuesday, August 24, 2027",
            "Dienstag, 24. August 2027",
            "Dienstag, 24. August 2027",
            "Dienstag, 24. August 2027",
            "mardi 24 août 2027",
            "martes, 24 de agosto de 2027",
            "martes, 24 de agosto de 2027",
        ]
    );
    assert_eq!(
        Language::ALL.map(long(first)),
        [
            "Monday, 1 March 2027",
            "Monday, March 1, 2027",
            "Montag, 1. März 2027",
            "Montag, 1. März 2027",
            "Montag, 1. März 2027",
            "lundi 1er mars 2027",
            "lunes, 1 de marzo de 2027",
            "lunes, 1 de marzo de 2027",
        ]
    );
    let begins = |language: Language| calendar::Words::first_of_month(&language, first);
    assert_eq!(
        Language::ALL.map(begins),
        [
            "1 March",
            "March 1",
            "1. März",
            "1. März",
            "1. März",
            "1er mars",
            "1 de marzo",
            "1 de marzo"
        ]
    );
}

/// Above the columns of a month nobody could tell two days with the same letters apart.
#[test]
fn short_weekdays_are_short_and_differ() {
    let week = [
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
        Weekday::Sunday,
    ];
    for language in Language::ALL {
        let two: HashSet<_> = week
            .iter()
            .map(|day| date::Words::weekday(&language, *day))
            .collect();
        assert_eq!(two.len(), 7, "{language}");
        assert!(two.iter().all(|name| name.chars().count() == 2));
        let more: HashSet<_> = week
            .iter()
            .map(|day| calendar::Words::weekday(&language, *day))
            .collect();
        assert_eq!(more.len(), 7, "{language}");
        assert!(more.iter().all(|name| name.chars().count() <= 4));
    }
}

/// What is written in a pattern can be read again, and stays the same day and the same minute.
#[test]
fn days_times_and_numbers_are_read_back() {
    let (day, time) = (day(2027, 3, 4), Time::new(21, 5).expect("a time"));
    let written = |language: Language| language.dates().write(day);
    assert_eq!(
        Language::ALL.map(written),
        [
            "04/03/2027",
            "03/04/2027",
            "04.03.2027",
            "04.03.2027",
            "04.03.2027",
            "04/03/2027",
            "04/03/2027",
            "04/03/2027"
        ]
    );
    let written = |language: Language| language.times().write(time);
    assert_eq!(
        Language::ALL.map(written),
        [
            "21:05",
            "9:05 PM",
            "21:05",
            "21:05",
            "21:05",
            "21:05",
            "21:05",
            "9:05 p.m."
        ]
    );
    for language in Language::ALL {
        let times = language.times();
        assert_eq!(times.read(&times.write(time)), Some(time), "{language}");
        let dates = language.dates();
        assert_eq!(dates.read(&dates.write(day), Day::MIN), Some(day));
    }
    let stars = |language: Language| language.out_of(3.5, 5);
    assert_eq!(
        Language::ALL.map(stars),
        [
            "3.5 of 5",
            "3.5 of 5",
            "3,5 von 5",
            "3,5 von 5",
            "3.5 von 5",
            "3,5 sur 5",
            "3,5 de 5",
            "3.5 de 5"
        ]
    );
    assert_eq!(Language::English.out_of(4.0, 5), "4 of 5");
    for (value, wanted) in [
        (11.0 / 3.0, "3.67 of 5"),
        (4.2999, "4.3 of 5"),
        (3.999, "4 of 5"),
        (-0.0, "0 of 5"),
        (-0.001, "0 of 5"),
    ] {
        assert_eq!(Language::English.out_of(value, 5), wanted);
    }
    assert_eq!(Language::French.step_of(2, 4), "Étape 2 sur 4");
    assert_eq!(
        Language::German.between(0.5, 10.0),
        "Eine Zahl von 0,5 bis 10 eingeben."
    );
}

#[test]
fn a_calendar_says_how_a_time_is_held() {
    for language in Language::ALL {
        let held = |held| calendar::Words::held(&language, held);
        // The usual one needs no word.
        assert_eq!(held(Held::Busy), "");
        for other in [Held::Free, Held::Tentative, Held::Away, Held::Elsewhere] {
            assert!(!held(other).is_empty());
        }
        let more = |count| calendar::Words::more(&language, count);
        assert!(more(1).starts_with("1 ") && more(12).starts_with("12 "));
    }
    let more = |count| calendar::Words::more(&Language::German, count);
    assert_eq!(
        (more(1), more(2)),
        ("1 weiterer".into(), "2 weitere".into())
    );
}

#[test]
fn keys_have_the_name_that_stands_on_them() {
    for (key, _) in KEYS {
        let is_held = ["Ctrl", "Shift", "Alt"].contains(&key);
        assert!(is_held || key.parse::<Chord>().is_ok(), "{key} is no key");
    }
    let chord: Chord = "Ctrl+Shift+Delete".parse().expect("a chord");
    let words = |language: Language| chord.words(|key| language.key(key));
    assert_eq!(
        Language::ALL.map(words),
        [
            "Ctrl+Shift+Delete",
            "Ctrl+Shift+Delete",
            "Strg+Umschalt+Entf",
            "Strg+Umschalt+Entf",
            "Strg+Umschalt+Entf",
            "Ctrl+Maj+Suppr",
            "Ctrl+Mayús+Supr",
            "Ctrl+Mayús+Supr",
        ]
    );
    assert_eq!(Language::German.key("F5"), None);
}

/// Another spelling here must not leave the American one behind.
#[cfg(feature = "rich")]
#[test]
fn every_american_word_replaces_one() {
    let mut words = blocks(Language::English)
        .into_iter()
        .map(|(_, words)| words)
        .collect::<String>();
    words += &calendar::Words::cancelled(&Language::English);
    for (british, _) in AMERICAN {
        assert!(words.contains(british), "{british}");
    }
    let american = blocks(Language::AmericanEnglish);
    assert!(american.iter().all(|(_, words)| !words.contains("olour")));
}

/// The same text in two countries may be another number, up to a thousand times as much.
#[test]
fn a_number_is_read_as_in_the_country() {
    let read = |tag: &str, text: &str| {
        let language = Language::of(tag).expect("a language");
        Numbers::new(language.separators()).read(text)
    };
    let unreadable = Err(NumberError::Unreadable);
    for (tag, wanted) in [
        ("de-DE", [Ok(1500.0), Ok(1.5), unreadable]),
        ("de-AT", [Ok(1500.0), Ok(1.5), unreadable]),
        ("de-CH", [Ok(1.5), unreadable, Ok(1500.0)]),
        ("de-LI", [Ok(1.5), unreadable, Ok(1500.0)]),
        ("es-ES", [Ok(1500.0), Ok(1.5), unreadable]),
        ("es-AR", [Ok(1500.0), Ok(1.5), unreadable]),
        ("es-MX", [Ok(1.5), Ok(1500.0), unreadable]),
        ("es-US", [Ok(1.5), Ok(1500.0), unreadable]),
        ("es-419", [Ok(1.5), Ok(1500.0), unreadable]),
    ] {
        let numbers = ["1.500", "1,500", "1'500"].map(|text| read(tag, text));
        assert_eq!(numbers, wanted, "{tag}");
    }
    // As CLDR has them.
    for country in [
        "BZ", "CU", "DO", "GT", "HN", "MX", "NI", "PA", "PE", "PR", "SV", "US",
    ] {
        assert_eq!(read(&format!("es-{country}"), "1.5"), Ok(1.5), "{country}");
    }
    for country in [
        "AR", "BO", "CL", "CO", "CR", "EC", "ES", "GQ", "PY", "UY", "VE",
    ] {
        assert_eq!(read(&format!("es-{country}"), "1,5"), Ok(1.5), "{country}");
    }
}

#[test]
fn a_week_begins_as_in_the_country() {
    use Weekday::{Monday, Sunday};
    assert_eq!(
        Language::ALL.map(Language::first_weekday),
        [
            Monday, Sunday, Monday, Monday, Monday, Monday, Monday, Sunday
        ]
    );
}

#[test]
fn austrians_have_a_month_of_their_own() {
    let name = |language: Language| language.month_name(day(2027, 1, 4));
    assert_eq!(name(Language::German), "Januar");
    assert_eq!(name(Language::SwissGerman), "Januar");
    assert_eq!(name(Language::AustrianGerman), "Jänner");
    let begins = calendar::Words::first_of_month(&Language::AustrianGerman, day(2027, 1, 1));
    assert_eq!(begins, "1. Jänner");
    // Each of the list is in use.
    for (usual, _) in AUSTRIAN {
        assert!(MONTHS.iter().any(|texts| texts[1] == usual), "{usual}");
    }
}

/// Every text with an ß has one for the Swiss, and nothing else differs.
#[cfg(feature = "rich")]
#[test]
fn the_swiss_have_no_sharp_s() {
    let all = |language: Language| {
        let words = Word::ALL.iter().map(|word| language.say(*word).to_owned());
        let blocks = blocks(language).into_iter().map(|(_, words)| words);
        let errors = [
            NumberError::Unfinished,
            NumberError::Unreadable,
            NumberError::TooSmall,
            NumberError::TooLarge,
        ];
        let errors = errors.map(|error| language.number_error(error).to_owned());
        words.chain(blocks).chain(errors).collect::<Vec<_>>()
    };
    let german = all(Language::German);
    let wanted: Vec<_> = german.iter().map(|text| text.replace('ß', "ss")).collect();
    assert_eq!(all(Language::SwissGerman), wanted);
    let german = german.join("\n");
    for (usual, swiss) in SWISS {
        assert!(german.contains(usual), "{usual}");
        assert_eq!(swiss, usual.replace('ß', "ss"));
    }
}

#[test]
fn some_words_are_as_people_say_them() {
    assert_eq!(Language::German.say(Word::Finish), "Fertigstellen");
    assert_eq!(Language::English.say(Word::KeepEditing), "Keep editing");
    let away = Language::ALL.map(|language| calendar::Words::held(&language, Held::Away));
    assert_eq!(away[5], "absent");
    #[cfg(feature = "ribbon")]
    {
        let nothing = |language: Language| language.arranger_words().nothing;
        assert_eq!(
            nothing(Language::English),
            "No command contains these words."
        );
        assert_eq!(
            nothing(Language::German),
            "Kein Befehl enthält diese Wörter."
        );
        assert_eq!(
            Language::English.arranger_words().unknown,
            "unknown to this version, but kept"
        );
    }
}
