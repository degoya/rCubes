use iced::{Point, Rectangle, Size};
use rcubes::Element;
use rcubes::board::{Event, Item, Shape, View, board};
use rcubes::theme::Rgb;

struct Bed {
    name: &'static str,
    place: Rectangle,
    color: Rgb,
    shape: Shape,
}

#[derive(Debug, Clone)]
enum Message {
    Board(Event<usize>),
    ShowAll,
}

struct Garden {
    beds: Vec<Bed>,
    chosen: Vec<usize>,
    view: View,
}

impl Garden {
    fn new() -> Self {
        // fixed-colour: they belong to the plants, not to the look
        let [green, blue, red] = [[58, 140, 70], [50, 120, 190], [190, 70, 60]].map(Rgb);
        let bed = |name, (x, y): (f32, f32), (width, height): (f32, f32), color, shape| Bed {
            name,
            place: Rectangle::new(Point::new(x, y), Size::new(width, height)),
            color,
            shape,
        };
        Self {
            beds: vec![
                bed("Vegetable patch", (0.0, 0.0), (160.0, 100.0), green, Shape::Box),
                bed("Pond", (200.0, 20.0), (140.0, 100.0), blue, Shape::Round),
                bed("Roses", (40.0, 140.0), (120.0, 80.0), red, Shape::Box),
                bed("Bee house", (380.0, 10.0), (140.0, 140.0), green, Shape::Diamond),
                bed("Compost", (820.0, 340.0), (120.0, 80.0), red, Shape::Box),
            ],
            chosen: vec![2],
            view: View::At {
                middle: Point::new(264.0, 134.0),
                zoom: 1.0,
            },
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let beds = self.beds.iter().enumerate();
        let beds = beds.map(|(key, bed)| {
            Item::new(key, bed.name, bed.place)
                .color(bed.color)
                .shape(bed.shape)
        });
        board("Garden", self.view, beds)
            .chosen(self.chosen.iter().copied())
            .grid(20.0, true)
            .overview("The whole garden")
            // Nothing goes beyond the fence on the left.
            .rule(|change| {
                let is_inside = change.items.iter().all(|bed| bed.place.x >= -100.0);
                is_inside.then_some(change)
            })
            .on_event(Message::Board)
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Board(Event::View(view)) => self.view = view,
            Message::Board(Event::Choose(chosen)) => self.chosen = chosen,
            Message::Board(Event::Change(change)) => {
                for bed in change.items {
                    self.beds[bed.item].place = bed.place;
                }
            }
            // A double click, or a menu. This program has none.
            Message::Board(_) => {}
            // For a button. The board answers with what came of it.
            Message::ShowAll => {
                let all = rcubes::board::around(self.beds.iter().map(|bed| bed.place));
                self.view = all.map_or(View::START, View::Fit);
            }
        }
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::mouse::Button;
use rcubes_test::Rig;

use super::{Shoot, framed};

type Tested = Rig<Garden, Message>;

const SIZE: (f32, f32) = (640.0, 380.0);

fn open() -> Tested {
    let update = |garden: &mut Garden, message| {
        garden.update(message);
        Task::none()
    };
    // no-label: a function
    let mut rig = Rig::new(Garden::new(), |garden| framed(garden.view()), update, SIZE);
    rig.frame();
    rig
}

fn roses(rig: &mut Tested) -> Point {
    let nodes = rig.result(rcubes::access::tree()).unwrap_or_default();
    let mut nodes = nodes.into_iter();
    let found = nodes.find(|node| node.info.label == "Roses");
    found.expect("the roses").bounds.center()
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("board", open);
    shoot.take("board-drag", || {
        let mut rig = open();
        let from = roses(&mut rig);
        rig.hold(from, Button::Left);
        rig.point(from + iced::Vector::new(40.0, 10.0));
        rig.point(from + iced::Vector::new(163.0, 24.0));
        rig
    });
}

#[test]
fn a_bed_goes_with_the_mouse_but_not_through_the_fence() {
    let mut rig = open();
    let from = roses(&mut rig);
    for (by, to) in [(40.0, 80.0), (-600.0, 80.0)] {
        rig.hold(from, Button::Left);
        rig.point(from + iced::Vector::new(by / 2.0, 0.0));
        rig.point(from + iced::Vector::new(by, 0.0));
        rig.let_go(Button::Left);
        let there = rig.app.beds[2].place.x;
        assert!((there - to).abs() < 25.0, "{there}");
    }
}

#[test]
fn a_button_shows_the_whole_garden() {
    let mut rig = open();
    rig.carry_out(vec![Message::ShowAll]);
    rig.frame();
    assert!(rig.app.view.zoom().is_some_and(|zoom| zoom < 0.7));
}
