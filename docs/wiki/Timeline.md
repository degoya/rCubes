# Timeline

A timeline shows blocks on tracks along an axis: the clips of a film, the tasks of a plan. Blocks are chosen, moved, put onto another track, and pulled at their ends. The axis counts in plain numbers, and your program gives the names on the ruler, so it can be milliseconds as well as days.

| Light | Dark |
| --- | --- |
| ![Three people with their tasks over twelve weeks, a task of Ben is chosen, a mark stands on today](pictures/timeline-light.png) | ![The same in dark colours](pictures/timeline-dark.png) |

It keeps what it has painted, and only the canvas of iced can do that. A program without a timeline need not build it, so it is a feature:

```toml
rcubes = { version = "0.13", features = ["timeline"] }
```

```rust
use rcubes::Element;
use rcubes::timeline::{Axis, Block, Change, Event, Track, View, timeline};

struct Task {
    id: u32,
    who: &'static str,
    /// Days since the work began. The last one is no part of it.
    from: f64,
    to: f64,
    name: &'static str,
}

struct Work {
    tasks: Vec<Task>,
    chosen: Vec<u32>,
    today: f64,
    view: View,
}

/// Twelve weeks. The closest zoom shows one.
const WEEKS: Axis = Axis::new(84.0).closest(7.0);

fn view(work: &Work) -> Element<'_, Event<&'static str, u32>> {
    let tracks = ["Ada", "Ben", "Cleo"].map(|who| Track::new(who, who));
    let blocks = work.tasks.iter().map(|task| {
        // The first key is that of the block, the second one that of its track.
        Block::new(task.id, task.who, task.from, task.to, task.name)
    });
    timeline("Plan", WEEKS, work.view, tracks.into(), blocks.collect())
        .chosen(work.chosen.iter().copied())
        .now(work.today)
        // A name for each week or for each fourth one, and a line for each day or each week.
        .steps([(7.0, 7), (28.0, 4)])
        .names(|day, _| format!("Week {}", day / 7.0 + 1.0))
        .words(|from, to| {
            if from == to {
                format!("Day {:.0}", from + 1.0)
            } else {
                format!("Day {} to {to}", from + 1.0)
            }
        })
        .rule(|change| has_room(work, &change).then_some(change))
        .on_event(|event| event)
        .into()
}

/// Nobody does two things at a time.
fn has_room(work: &Work, change: &Change<&'static str, u32>) -> bool {
    change.blocks.iter().all(|new| {
        let mut others = work.tasks.iter().filter(|task| task.id != new.block);
        !new.copy && others.all(|old| old.who != new.track || old.to <= new.from || new.to <= old.from)
    })
}

fn update(work: &mut Work, event: Event<&'static str, u32>) {
    match event {
        Event::View(view) => work.view = view,
        Event::Choose(chosen) => work.chosen = chosen,
        Event::Seek { at, .. } => work.today = at.floor(),
        // What was seen in the middle of the drag, once the hand lets go.
        Event::Change(change) => {
            for new in change.blocks {
                if let Some(task) = work.tasks.iter_mut().find(|task| task.id == new.block) {
                    (task.who, task.from, task.to) = (new.track, new.from, new.to);
                }
            }
        }
        // Double clicks, menus and tracks: not in this program.
        _ => {}
    }
}
```

The program keeps the tracks, the blocks, what is chosen, the mark for now and what is in sight, a `View`. The timeline tells with an `Event` what somebody wants.

While something is dragged the timeline shows what letting go would do. Nothing changes until then, and Escape drops it:

| Light | Dark |
| --- | --- |
| ![The windows are held over the track of Ada, a sign says day 42 to 48](pictures/timeline-held-light.png) | ![The same in dark colours](pictures/timeline-held-dark.png) |

The keys lead from block to block. A ring shows where they are:

| Light | Dark |
| --- | --- |
| ![A ring round the timeline and another one round the walls](pictures/timeline-keyboard-light.png) | ![The same in dark colours](pictures/timeline-keyboard-dark.png) |

In a window with little room only a letter of each name is left, and a digit at its end:

| Light | Dark |
| --- | --- |
| ![The names of the people are only A, B and C](pictures/timeline-narrow-light.png) | ![The same in dark colours](pictures/timeline-narrow-dark.png) |

| High contrast | High contrast, light |
| --- | --- |
| ![The timeline in black with yellow blocks](pictures/timeline-high-contrast.png) | ![The timeline in white with dark blue edges](pictures/timeline-high-contrast-light.png) |

## Settings

| Call | What it does |
| --- | --- |
| `timeline(label, Axis, View, tracks, blocks)` | A `Timeline` with these tracks from top to bottom |
| `.chosen(keys)` | The blocks that are chosen |
| `.now(place)` | The mark for now. Without one a click on the ruler does nothing. |
| `.end(place)` | Behind it everything is pale, and the mark goes no further |
| `.rule(rule)` | What is allowed: it gets each `Change` that somebody tries and gives back what is to come of it, or nothing |
| `.on_event(message)` | What is sent when somebody does something. Without it the timeline only shows. |
| `.snaps(snaps)`, `.snapping(on)` | Places that pull what is dragged, and whether anything pulls |
| `.steps(distances)`, `.names(names)` | The distances of the names on the ruler, with their parts, and the names |
| `.words(words)` | Words for where a block begins and ends, beside the hand and for a screen reader |
| `.corner(icon, name)` | A button above the names, such as one for a new track |
| `.foot(share, icon, name)` | A part below the tracks that your program paints |
| `.paint(stamp, paint)` | Paints more on the ground, on a block or over all, see `Part` |
| `.owns(owns)` | Which places your program holds itself |
| `.width(Length)`, `.height(Length)` | Its size, else all the room there is |
| `.id(Id)` | The name for `focus` of iced |
| `.look(look::Timeline)` | The colours and measures of your program, see [Look of your program](Look-of-your-program.md) |

| Part | What it says |
| --- | --- |
| `Axis::new(length)` | From 0 to this length. `.closest(span)` is how much the closest zoom shows, 10 without a call, and everything that is dragged comes to a multiple of `.step(size)`, 1 without a call. |
| `View` | Where the part in sight begins, how much it shows, and how far the tracks are scrolled. `View::whole(&axis)` shows everything. `shifted`, `zoomed` and `showing` are for buttons of your program and for a view that follows a mark that runs, `closeness` and `closer` for a slider. |
| `Track::new(key, name)` | A row. It has an `.icon(icon)`, a `.color(color)` for its blocks, a `.share(size)` of the height, and `Switch`es beside its name. `.quiet(on)` lets it step back, `.of(key)` hangs it on another one, `.chosen(on)` marks it. |
| `Switch::icon(name, icon, on)`, `Switch::letters(name, letters, on)` | A switch, with a picture or a letter as its `Sign`. One that `.warns()` is red while it is on. |
| `Block::new(key, track, from, to, name)` | A block. It has a `.color(color)` of its own if need be. `.tied(on)` draws a line for those that belong together, `.pictured(on)` puts the name on a ground of its own, because your program paints a picture there. |
| `Snap` | A place that pulls. Its `Pull` is `Strong` for a mark that somebody has set, `Usual`, or `Weak` for a grid. |
| `TIMES`, `clock(milliseconds, digits)` | Distances and names for an axis in milliseconds: `.steps(TIMES).names(...)` |

## What it tells

| `Event` | When it comes |
| --- | --- |
| `View` | Somebody scrolls or zooms. Keep it, or nothing moves. |
| `Choose` | Other blocks are to be chosen. What belongs together you can add here. |
| `Change` | A `Change` is to be made. Its `Deed` is a `Move` or a `Trim` of one `End`, and it names each block with its new track and ends as `Placed`. One that is a `copy` is new, and one that ends where it begins is gone. |
| `Try` | Letting go now would do this. Only for a program that shows it elsewhere, too. |
| `Seek` | The mark for now is to go there. `done` says that the hand has let go. |
| `Open`, `Menu` | A double click or Enter, a right click or the menu key, with the `Spot` that was meant and the place on the axis |
| `Track`, `Switch`, `Corner` | A name, a switch or the button above them was pressed. A drag over several switches sends one for each. |
| `Own` | A `Touch` of something that your program holds itself. Its `TouchKind` says what the pointer did, its `Plan` where everything lies. |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go into the timeline and on to the next control |
| Left, Right | the block before or behind on this track; before the first one come the switches and the name |
| Up, Down | the nearest block on the next track, above the first track the mark for now, above the names the button there |
| Shift and an arrow | chooses one more |
| Home, End | the first and the last block of the track |
| Space | chooses the block or not, turns the switch |
| Enter | opens the block, or a new one on an empty track |
| Alt and an arrow | moves what is chosen by a small mark of the ruler, or onto the next track |
| Alt+Shift and Left or Right | moves the end of the block |
| Ctrl+Shift and Left or Right, on a Mac Command+Shift | moves its beginning |
| Ctrl+A, on a Mac Command+A | chooses all |
| +, -, 0 | closer, further away, everything |
| Page up, Page down | the part before or behind |
| Menu key, Shift+F10 | the menu for where the keys are |
| Escape | drops what is held |
| On the mark for now: Left, Right, Home, End | to the next mark of the ruler, with Shift by one step of the axis, to the ends |

The wheel goes along the axis, over the names up and down. With Ctrl (Command on a Mac) it zooms, and what is below the pointer stays there. While a block is dragged, Ctrl moves a copy, and with Alt nothing pulls.

A finger moves the view. A tap chooses a block, and a finger on a chosen block moves it. Two fingers zoom.

## Take care

- The key of a track or a block has to stay the same while it is the same thing.
- `.paint(stamp, paint)` is only asked again when the stamp, the tracks, the blocks, the view or the colours have changed. Whatever else the picture depends on belongs into the stamp, or an old one stays. Only `Part::Over` is painted each time.
- The rule is asked for each move of the hand, so it has to be fast.
- In a narrow window the switches have no room. Offer them in the menu of the track, too.
- A block that is narrower than its name shows no name. Tell it elsewhere, for example for what is chosen.
- Blocks may lie over each other as long as no rule says no. The last one is on top.
