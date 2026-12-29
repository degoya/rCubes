use iced::widget::{column, container, space};
use iced::{Color, Element};
use rcubes::list::{Arrows, Chosen, Event, Keys};
use rcubes::text::shortened;
use rcubes::tiles::Tiles;

struct Pictures {
    names: Vec<String>,
    chosen: Chosen<usize>,
}

impl Pictures {
    fn keys(&self) -> Keys<'_, usize> {
        Keys::new(self.names.len(), |at| at)
    }

    fn view(&self) -> Element<'_, Event<usize>> {
        let tile = |at: usize, width: f32| {
            // Here is your picture, as high as it is wide.
            let picture = container(space()).width(width).height(width);
            let picture = picture.style(move |_| container::background(color(at)));
            column![picture, shortened(&*self.names[at])].into()
        };
        let name = |at: usize| self.names[at].clone();
        Tiles::new("Pictures", self.keys(), &self.chosen, name, tile)
            .on_event(|event| event)
            .into()
    }

    fn update(&mut self, event: &Event<usize>) {
        let mut chosen = self.chosen.clone();
        chosen.follow(event, Arrows::Choose, &self.keys());
        self.chosen = chosen;
    }
}

fn color(at: usize) -> Color {
    // fixed-colour: it stands for a photo
    Color::from_rgb8(90, 90 + (at * 37 % 110) as u8, 150)
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(size: (f32, f32)) -> Rig<Pictures, Event<usize>> {
    let names = (1..=8).map(|number| format!("Harbour {number}.png"));
    let pictures = Pictures {
        names: names.collect(),
        chosen: Chosen::one(1),
    };
    let update = |pictures: &mut Pictures, event| {
        pictures.update(&event);
        Task::none()
    };
    Rig::new(pictures, |pictures| framed(pictures.view()), update, size)
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("tiles", || {
        let mut rig = open((520.0, 370.0));
        rig.named(Named::Tab);
        rig
    });
    shoot.take("tiles-narrow", || open((220.0, 370.0)));
}

#[test]
fn the_arrows_lead_through_the_pictures() {
    let mut rig = open((520.0, 370.0));
    rig.named(Named::Tab);
    for key in [Named::ArrowDown, Named::ArrowRight, Named::ArrowDown] {
        rig.named(key);
    }
    // Three in a line: 1, 4, 5, and below that is nothing but the last one.
    assert_eq!(rig.app.chosen, Chosen::one(7));
}
