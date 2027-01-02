//! Made-up documents for the property tests: a small generator of its own (no crate for it is in
//! the tree), the same for a seed on every machine.

use std::sync::Arc;

use crate::rich::doc::Edges;

use super::doc::{
    Align, Block, Color, Document, Face, Format, Kind, List, MAX_LEVEL, MAX_QUOTE, Mark, Para,
    Picture, Script, Shape, Style,
    face::FACES,
    mark,
    table::{Grid, empty},
    text::flat,
};

/// Marsaglia's xorshift64.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    fn step(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// 0 to `end`, without it.
    pub fn below(&mut self, end: usize) -> usize {
        usize::try_from(self.step() >> 33).expect("31 bits") % end
    }

    pub fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }

    pub fn pick<'a, T>(&mut self, from: &'a [T]) -> &'a T {
        &from[self.below(from.len())]
    }
}

/// Pieces of text: blanks where HTML loses them, marks it reads, clusters of several
/// characters, two directions.
pub const PIECES: &[&str] = &[
    "a",
    "Wort",
    " ",
    "  ",
    "   ",
    "\u{a0}",
    "\u{a0}\u{a0}",
    "\n",
    "\n\n",
    "Gr\u{fc}\u{df}e",
    "e\u{301}",
    "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}",
    "\u{1f1e9}\u{1f1ea}",
    "&amp;",
    "<b>",
    "</div>",
    "\"",
    "'",
    "&",
    "1. ",
    "- ",
    "\u{5e9}\u{5dc}\u{5d5}\u{5dd}",
    "\u{4f60}\u{597d}",
    "x y",
    ".",
];

const LINKS: &[&str] = &[
    "https://example.test/a?b=1&c=%22x%22",
    "http://example.test/",
    "mailto:bob@example.test",
];

pub fn text(rng: &mut Rng) -> String {
    (0..rng.below(9)).map(|_| *rng.pick(PIECES)).collect()
}

pub fn format(rng: &mut Rng) -> Format {
    let color = |rng: &mut Rng| {
        // fixed-colour: any one, in a made-up document
        rng.one_in(4).then(|| Color {
            r: u8::try_from(rng.below(256)).expect("a byte"),
            g: u8::try_from(rng.below(256)).expect("a byte"),
            b: 7,
        })
    };
    Format {
        bold: rng.one_in(3),
        italic: rng.one_in(4),
        underline: rng.one_in(4),
        strike: rng.one_in(5),
        script: rng
            .one_in(5)
            .then(|| *rng.pick(&[Script::Super, Script::Sub])),
        color: color(rng),
        highlight: color(rng),
        face: rng
            .one_in(6)
            .then(|| Face::named(rng.pick(&FACES)).expect("one of them")),
        size: rng.one_in(4).then(|| *rng.pick(&[8, 11, 13, 24, 72])),
        link: rng.one_in(4).then(|| Arc::from(*rng.pick(LINKS))),
        picture: None,
    }
}

/// The own size of every made-up picture, for the reader of HTML.
pub fn known(id: &str) -> Option<(u32, u32)> {
    id.ends_with("@image").then_some((300, 200))
}

pub fn picture(rng: &mut Rng) -> Picture {
    let alt = *rng.pick(&["", "Logo", "a \"b\" <c> & d", "Gr\u{fc}\u{df}e"]);
    let id = *rng.pick(&["a@image", "b%c/d@image"]);
    let side = |rng: &mut Rng| u16::try_from(rng.below(900) + 1).expect("small");
    Picture::new(id.into(), alt, (side(rng), side(rng)))
}

pub fn shape(rng: &mut Rng) -> Shape {
    let mut shape = plain_shape(rng);
    if rng.one_in(2) {
        shape.para = para(rng, shape.kind);
    }
    shape
}

fn plain_shape(rng: &mut Rng) -> Shape {
    let list = *rng.pick(&[List::Bullets, List::Numbers]);
    let level = u8::try_from(rng.below(usize::from(MAX_LEVEL) + 1)).expect("small");
    let deep = u8::try_from(rng.below(usize::from(MAX_QUOTE) + 1)).expect("small");
    Shape {
        kind: if rng.one_in(2) {
            Kind::Item {
                list,
                level: if rng.one_in(3) { level } else { level.min(1) },
            }
        } else {
            Kind::Paragraph
        },
        quote: if rng.one_in(4) { deep } else { 0 },
        align: *rng.pick(&[
            Align::Left,
            Align::Left,
            Align::Center,
            Align::Right,
            Align::Justify,
        ]),
        para: Para::default(),
        mark: if rng.one_in(6) {
            marks()[rng.below(2)]
        } else {
            None
        },
    }
}

/// The marks that the tests offer: all the same ones, since only the first offer counts.
pub fn marks() -> [Option<Mark>; 2] {
    mark::offer(["sign-off", "answered"]);
    ["sign-off", "answered"].map(Mark::named)
}

/// What a paragraph of `kind` looks like as a whole.
pub fn para(rng: &mut Rng, kind: Kind) -> Para {
    let some = |rng: &mut Rng| rng.one_in(5);
    let edge = *rng.pick(&[Edges::TOP, Edges::RIGHT, Edges::BOTTOM, Edges::ALL]);
    Para {
        style: if kind == Kind::Paragraph && some(rng) {
            *rng.pick(&Style::ALL)
        } else {
            Style::Normal
        },
        line: some(rng).then(|| *rng.pick(&[115, 150, 200, 300])),
        before: some(rng),
        after: some(rng),
        fill: some(rng).then(|| format(rng).color).flatten(),
        edges: if some(rng) { edge } else { Edges::NONE },
    }
}

pub fn block(rng: &mut Rng) -> Block {
    if rng.one_in(8) {
        let link = rng.one_in(4).then(|| Arc::from(*rng.pick(LINKS)));
        return Block::of_picture(shape(rng), picture(rng), link);
    }
    let mut block = Block::new(shape(rng));
    for _ in 0..rng.below(5) {
        let format = format(rng);
        // Between the words too, and several side by side.
        if rng.one_in(8) {
            block.push_picture(picture(rng), format);
            continue;
        }
        block.append(&Block::of(Shape::default(), &text(rng), &format));
    }
    block
}

/// A table's cells.
fn table(rng: &mut Rng) -> Vec<Block> {
    let (rows, columns) = (rng.below(3) + 1, rng.below(4) + 1);
    let border = columns == 1 || rng.one_in(2);
    let quote = u8::from(rng.one_in(4));
    let cells: Vec<Block> = (0..rows * columns)
        .map(|_| {
            let mut cell = empty(1, 0, border, quote);
            if let Kind::Cell(look) = &mut cell.shape.kind
                && rng.one_in(3)
            {
                let edge = *rng.pick(&[Edges::TOP, Edges::RIGHT, Edges::BOTTOM, Edges::LEFT]);
                look.edges = look.edges.with(edge, rng.one_in(2) || columns == 1);
                look.fill = format(rng).color;
            }
            let text = block(rng);
            cell.shape.align = text.shape.align;
            cell.shape.para.line = text.shape.para.line;
            cell.append(&flat(&[text]));
            cell
        })
        .collect();
    // Cells merged anyhow: the grid makes rectangles of them.
    let mut places: Vec<usize> = (0..rows * columns).collect();
    for at in 1..places.len() {
        if rng.one_in(4) {
            places[at] = places[at - 1];
        } else if at >= columns && rng.one_in(4) {
            places[at] = places[at - columns];
        }
    }
    let wide = rng.one_in(3);
    // A column named narrower than its pictures is read as wide as they are.
    let pictures = cells.iter().any(Block::has_picture);
    let width = |_| match (wide, pictures) {
        (true, true) => 920,
        (true, false) => 40,
        (false, _) => 0,
    };
    let grid = Grid {
        columns,
        widths: (0..columns).map(width).collect(),
        places,
        cells,
    };
    grid.done()
}

pub fn document(rng: &mut Rng) -> Document {
    let mut last = Shape::default();
    let mut blocks: Vec<Block> = (0..=rng.below(12))
        .map(|_| {
            let mut block = block(rng);
            if rng.one_in(12) {
                return Block::rule(block.shape.quote);
            }
            // Often as the one before it: lists and quotes of several blocks.
            if rng.one_in(2) {
                block.shape = last;
            }
            last = block.shape;
            block
        })
        .collect();
    if rng.one_in(3) {
        let at = rng.below(blocks.len());
        blocks.splice(at..at, table(rng));
    }
    Document::new(blocks)
}

/// The font of a text that a test lays out without a window: with the first window of a test the
/// fonts of the machine go, and a paragraph laid out beside that would look for one of them.
pub fn font() -> iced_core::Font {
    let view = |(): &()| iced_widget::text("").into();
    let update = |(): &mut (), (): ()| iced_runtime::Task::none();
    drop(rcubes_test::Rig::new((), view, update, (1.0, 1.0)));
    iced_core::Font::DEFAULT
}
