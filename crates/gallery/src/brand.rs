//! The sign of the window.

use iced::window::{Icon, icon};

/// The icon of rCubes. Without it the window still opens, so a fault is no reason to stop.
pub fn window_icon() -> Option<Icon> {
    let picture = include_bytes!("../resources/brand/icon-128.png");
    let mut reader = png::Decoder::new(std::io::Cursor::new(picture))
        .read_info()
        .ok()?;
    let mut dots = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut dots).ok()?;
    icon::from_rgba(dots, frame.width, frame.height).ok()
}

#[test]
fn the_window_has_its_icon() {
    let (dots, size) = window_icon().expect("the picture is not RGBA").into_raw();
    assert_eq!((size.width, size.height), (128, 128));
    // The corner is empty, the middle is the dark ground or a cube.
    assert_eq!((dots[3], dots[4 * (64 * 128 + 64) + 3]), (0, 255));
}
