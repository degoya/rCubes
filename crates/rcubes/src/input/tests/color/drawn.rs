use super::*;

/// What is drawn is what is picked: no steps, no seams, and pure colours in the corners.
#[test]
fn the_area_shows_the_colours_that_it_picks() {
    for scale in [1.0, 1.25, 1.5, 2.0] {
        let mut rig = rig(App::default());
        rig.app.picked.set(rgb("#0080ff"));
        let area = node(&mut rig, AREA).bounds;
        let (size, dots) = rig.picture(&Theme::Light, scale);
        let dot = |x: f32, y: f32| {
            let (x, y) = ((x * scale) as usize, (y * scale) as usize);
            let at = (y * size.width as usize + x) * 4;
            [dots[at], dots[at + 1], dots[at + 2]].map(i32::from)
        };
        let inner = area.shrink(8);
        for down in 1..20 {
            for right in 0..=230 {
                // The knob is in the upper right corner.
                let (x, y) = (right as f32 / 230.0, 1.0 - down as f32 / 20.0);
                if x > 0.9 && y > 0.85 {
                    continue;
                }
                let at = Point::new(
                    inner.x + x * inner.width,
                    inner.y + (1.0 - y) * inner.height,
                );
                let shade = [x, y].map(|part| f64::from(part) * 100.0);
                let wanted = rig.app.picked.with_shade(shade).rgb().0.map(i32::from);
                let seen = dot(at.x, at.y);
                let far = seen
                    .iter()
                    .zip(wanted)
                    .map(|(seen, wanted)| (seen - wanted).abs());
                assert!(
                    far.max() <= Some(4),
                    "{seen:?} {wanted:?} at {x} {y}, {scale}"
                );
            }
        }
        assert_eq!(dot(area.x + 3.0, area.y + 3.0), [255; 3]);
        assert_eq!(dot(area.x + 3.0, area.y + area.height - 3.0), [0; 3]);
    }
}
