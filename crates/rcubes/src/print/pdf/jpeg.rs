//! Which photos can go into a PDF packed as they are. Unpacked they are many times as large.

use krilla::image::Image;

/// The photo as it is packed, if a viewer of PDFs shows it as iced does. All others, also those that a
/// camera wants to have turned and those in the four colours of a printer, have to be unpacked.
pub(super) fn packed(file: Vec<u8>) -> Option<Image> {
    is_plain(&file)
        .filter(|plain| *plain)
        .and_then(|_| Image::from_jpeg(file.into(), false).ok())
}

/// Whether it is upright, grey or in the usual colours. Nothing if it is no JPEG, or a broken one.
fn is_plain(file: &[u8]) -> Option<bool> {
    let mut rest = file.strip_prefix(&[0xff, 0xd8])?;
    let (mut is_jfif, mut adobe, mut frame) = (false, None, None);
    loop {
        rest = rest.strip_prefix(&[0xff])?;
        let (kind, after) = rest.split_first()?;
        // More of these may stand before a part.
        if *kind == 0xff {
            continue;
        }
        let length = usize::from(u16::from_be_bytes([*after.first()?, *after.get(1)?]));
        let part = after.get(2..length)?;
        rest = &after[length..];
        match kind {
            0xe0 if part.starts_with(b"JFIF\0") => is_jfif = true,
            0xe1 if part.starts_with(b"Exif\0\0") => {
                if !is_upright(&part[6..])? {
                    return Some(false);
                }
            }
            0xee if part.starts_with(b"Adobe") => adobe = Some(*part.get(11)?),
            0xc0..=0xc2 => frame = Some(part),
            // Other ways to pack it, which a PDF does not know.
            0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf => return Some(false),
            // From here on it is the picture itself.
            0xda => break,
            _ => {}
        }
    }
    let frame = frame?;
    let first = |nth: usize| frame.get(6 + 3 * nth).copied();
    Some(match (frame.first()?, frame.get(5)?) {
        (8, 1) => true,
        (8, 3) => match adobe {
            Some(how) => how == 1,
            // Without a word about it, the names of the colours say that they are not red, green and blue.
            None => is_jfif || [first(0), first(1), first(2)] == [Some(1), Some(2), Some(3)],
        },
        _ => false,
    })
}

/// What a camera says about how it was held.
fn is_upright(said: &[u8]) -> Option<bool> {
    let is_little = match said.get(..4)? {
        b"II*\0" => true,
        b"MM\0*" => false,
        _ => return None,
    };
    let number = |at: usize, long: usize| {
        let bytes = said.get(at..)?.get(..long)?.iter();
        let add = |sum: usize, byte: &u8| sum << 8 | usize::from(*byte);
        Some(if is_little {
            bytes.rev().fold(0, add)
        } else {
            bytes.fold(0, add)
        })
    };
    let list = number(4, 4)?;
    for nth in 0..number(list, 2)? {
        let at = list + 2 + 12 * nth;
        if number(at, 2)? == 0x0112 {
            return Some((number(at + 2, 2)?, number(at + 4, 4)?, number(at + 8, 2)?) == (3, 1, 1));
        }
    }
    Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A red spot of 8 by 8 dots, made for this test.
    const RED: &str = "ffd8ffe000104a46494600010100000100010000ffdb004300100b0c0e0c0a100e0d0e1211101318281a18161618\
        3123251d283a333d3c3933383740485c4e404457453738506d51575f626768673e4d71797064785c656763ffdb00\
        43011112121815182f1a1a2f63423842636363636363636363636363636363636363636363636363636363636363\
        6363636363636363636363636363636363636363ffc00011080008000803012200021101031101ffc40015000101\
        00000000000000000000000000000005ffc40014100100000000000000000000000000000000ffc4001501010100\
        000000000000000000000000000406ffc40014110100000000000000000000000000000000ffda000c0301000211\
        0311003f008e002a87ffd9";

    fn red() -> Vec<u8> {
        let digit = |sign: u8| char::from(sign).to_digit(16).expect("a digit") as u8;
        let pairs = RED.as_bytes().chunks(2);
        pairs
            .map(|two| digit(two[0]) * 16 + digit(two[1]))
            .collect()
    }

    /// The parts of a JPEG up to its picture, with the names of the colours.
    fn made(before: &[(u8, &[u8])], frame: u8, colors: &[u8]) -> Vec<u8> {
        let mut shape = vec![8, 0, 8, 0, 8, colors.len() as u8];
        shape.extend(colors.iter().flat_map(|name| [*name, 0x11, 0]));
        let mut file = vec![0xff, 0xd8];
        for (kind, part) in before
            .iter()
            .copied()
            .chain([(frame, &shape[..]), (0xda, &[])])
        {
            file.extend([0xff, kind]);
            file.extend((part.len() as u16 + 2).to_be_bytes());
            file.extend(part);
        }
        file
    }

    #[test]
    fn a_usual_photo_stays_packed() {
        const JFIF: (u8, &[u8]) = (0xe0, b"JFIF\0\x01\x01");
        const YES: (u8, &[u8]) = (0xee, b"Adobe\0d\0\0\0\0\x01");
        const NO: (u8, &[u8]) = (0xee, b"Adobe\0d\0\0\0\0\0");
        for (before, frame, colors, wanted) in [
            (&[JFIF][..], 0xc0, &[1, 2, 3][..], true),
            (&[JFIF], 0xc2, &[1, 2, 3], true),
            (&[JFIF], 0xc0, &[0, 1, 2], true),
            (&[], 0xc0, &[1, 2, 3], true),
            (&[YES], 0xc0, &[0, 1, 2], true),
            (&[JFIF], 0xc0, &[1], true),
            // Red, green and blue as they are.
            (&[], 0xc0, b"RGB", false),
            (&[JFIF, NO], 0xc0, &[1, 2, 3], false),
            // The four colours of a printer.
            (&[JFIF], 0xc0, &[1, 2, 3, 4], false),
            (&[NO], 0xc0, &[1, 2, 3, 4], false),
            // Packed without loss, and in a way that hardly anybody uses.
            (&[JFIF], 0xc3, &[1, 2, 3], false),
            (&[JFIF], 0xc9, &[1, 2, 3], false),
        ] {
            let file = made(before, frame, colors);
            assert_eq!(
                is_plain(&file),
                Some(wanted),
                "{before:?} {frame:x} {colors:?}"
            );
        }
    }

    #[test]
    fn one_that_has_to_be_turned_does_not() {
        for (way, wanted) in [
            (1, Some(true)),
            (6, Some(false)),
            (3, Some(false)),
            (0, Some(false)),
        ] {
            let little = [
                b"Exif\0\0II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0",
                &[way, 0, 0, 0][..],
            ];
            let large = [
                b"Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01",
                &[0, way, 0, 0][..],
            ];
            for said in [little.concat(), large.concat()] {
                assert_eq!(
                    is_plain(&made(&[(0xe1, &said)], 0xc0, &[1, 2, 3])),
                    wanted,
                    "{way}"
                );
            }
        }
        // What cannot be read may mean anything.
        let wrong = b"Exif\0\0II*\0\xff\xff\xff\xff";
        assert_eq!(is_plain(&made(&[(0xe1, wrong)], 0xc0, &[1, 2, 3])), None);
    }

    #[test]
    fn no_part_of_a_file_stops_the_program() {
        let file = red();
        assert_eq!(is_plain(&file), Some(true));
        assert_eq!(packed(file.clone()).expect("a photo").size(), (8, 8));
        for end in 0..100 {
            assert_eq!(is_plain(&file[..end]), None);
        }
        assert!(packed(b"\x89PNG\r\n\x1a\n".to_vec()).is_none());
    }

    /// Its bytes are in the file as they came.
    #[test]
    fn the_file_has_the_photo_itself() {
        let photo = packed(red()).expect("a photo");
        let mut document = krilla::Document::new();
        let mut page = document.start_page();
        let mut surface = page.surface();
        let size = krilla::geom::Size::from_wh(8.0, 8.0).expect("a size");
        surface.draw_image(photo, size);
        surface.finish();
        page.finish();
        let file = document.finish().expect("a file");
        let red = red();
        assert!(file.windows(red.len()).any(|part| part == red));
    }
}
