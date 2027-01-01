#!/usr/bin/env python3
"""Make the icons of the window from crates/*/resources/icons.json.

The list there gives each meaning, such as `save`, one picture of Fluent UI System Icons for the window and
one of Lucide for web pages, so a meaning looks the same in every program. To add one, add a line and run
this script. It loads the font of the pinned state, checks it and writes the few pictures that are needed
into icons.ttf, and the names into names.rs. That needs the network and fontTools (pip install fonttools).

`star:filled` is the picture `star` without the lines inside of its outer one, so both cover the same place.

--check needs neither. It only looks whether the list, the font and the code belong together.
"""

import argparse
import hashlib
import io
import json
import re
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = "https://github.com/microsoft/fluentui-system-icons/raw"
FAMILY = "App Icons"
# The first place of the private area; the icons follow in the order of the list.
FIRST = 0xE000
NAME = re.compile(r"[a-z]+(-[a-z]+)*")


class Problem(Exception):
    pass


def the_one(pattern):
    found = list(ROOT.glob(pattern))
    if len(found) != 1:
        raise Problem(f"{pattern}: one file is expected, {len(found)} are there")
    return found[0]


def read(path):
    """(the whole list, its icons as [(meaning, fluent, lucide)])."""
    whole = json.loads(path.read_text(encoding="utf-8"))
    icons = [(meaning, *names) for meaning, names in whole["icons"].items()]
    meanings = [icon[0] for icon in icons]
    if meanings != sorted(meanings):
        raise Problem(f"{path.name}: the meanings are not in the order of the alphabet")
    for meaning, *names in icons:
        if not NAME.fullmatch(meaning) or len(names) != 2 or not all(names):
            raise Problem(f"{path.name}: {meaning} needs the names of two icons, for Fluent and for Lucide")
    for at, kind in ((1, "Fluent"), (2, "Lucide")):
        pictures = [icon[at] for icon in icons]
        twice = {name for name in pictures if pictures.count(name) > 1}
        if twice:
            raise Problem(f"{path.name}: {kind} has one picture for two meanings: {', '.join(sorted(twice))}")
    return whole, icons


def mark_of(whole, icons):
    """What the font was made from. The font carries it, so an old one is found without loading anything."""
    text = json.dumps([whole["fluent"], [icon[:2] for icon in icons]])
    return "icons.json " + hashlib.sha256(text.encode("utf-8")).hexdigest()


def code(icons):
    names = ["".join(word.capitalize() for word in icon[0].split("-")) for icon in icons]
    lines = "".join(f"    {name},\n" for name in names)
    return f"""//! What an icon can mean, the same in every program. Written by `scripts/icons.py`, do not edit.

/// Names a meaning, never a picture.
#[expect(missing_docs, reason = "the names say it")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {{
{lines}}}

/// How many there are.
pub const COUNT: u32 = {len(names)};

impl Icon {{
    /// Its place in the font `icons.ttf`.
    pub fn glyph(self) -> char {{
        char::from_u32(0x{FIRST:X} + self as u32).unwrap_or_default()
    }}
}}
"""


def load(whole, name):
    address = f"{SOURCE}/{whole['fluent']['commit']}/{name}"
    with urllib.request.urlopen(address, timeout=60) as answer:
        data = answer.read()
    if hashlib.sha256(data).hexdigest() != whole["fluent"]["sha256"][name]:
        raise Problem(f"{address} is not the file that icons.json expects")
    return data


def font(whole, icons):
    try:
        from copy import deepcopy

        from fontTools import subset
        from fontTools.ttLib import TTFont, newTable
        from fontTools.ttLib.tables._c_m_a_p import CmapSubtable
        from fontTools.ttLib.tables._g_l_y_f import GlyphCoordinates
    except ImportError:
        raise Problem("fontTools is missing: pip install fonttools") from None
    places = json.loads(load(whole, "fonts/FluentSystemIcons-Regular.json"))
    new = TTFont(io.BytesIO(load(whole, "fonts/FluentSystemIcons-Regular.ttf")), recalcTimestamp=False)
    glyphs, filled = [], {}
    for at, (meaning, name, _) in enumerate(icons):
        name, _, way = name.partition(":")
        if way not in ("", "filled"):
            raise Problem(f"{meaning}: a picture is as it is or filled, not {way}")
        place = places.get(f"ic_fluent_{name}_20_regular")
        if place is None:
            raise Problem(f"{meaning}: Fluent has no icon {name}")
        glyphs.append(new.getBestCmap()[place])
        if way:
            filled[at] = glyphs[-1]
    options = subset.Options(layout_features=[], name_IDs=[], notdef_outline=False)
    small = subset.Subsetter(options)
    small.populate(glyphs=glyphs)
    small.subset(new)
    for at, name in filled.items():
        glyph, glyphs[at] = deepcopy(new["glyf"][name]), f"{name}.filled"
        end = glyph.endPtsOfContours[0]
        glyph.endPtsOfContours, glyph.numberOfContours = [end], 1
        glyph.coordinates = GlyphCoordinates(glyph.coordinates[: end + 1])
        glyph.flags = glyph.flags[: end + 1]
        new["glyf"][glyphs[at]], new["hmtx"][glyphs[at]] = glyph, new["hmtx"][name]
    table = CmapSubtable.newSubtable(4)
    table.platformID, table.platEncID, table.language = 3, 1, 0
    table.cmap = {FIRST + at: glyph for at, glyph in enumerate(glyphs)}
    new["cmap"] = newTable("cmap")
    new["cmap"].tableVersion, new["cmap"].tables = 0, [table]
    # Names of its own, so that no installed font takes its place.
    for number, text in {0: "Copyright (c) 2020 Microsoft Corporation. MIT License.", 1: FAMILY, 2: "Regular",
                         4: FAMILY, 6: FAMILY.replace(" ", ""), 10: mark_of(whole, icons)}.items():
        new["name"].setName(text, number, 3, 1, 0x409)
    for name in new.getGlyphOrder():
        glyph = new["glyf"][name]
        glyph.recalcBounds(new["glyf"])
        if name in glyphs and not glyph.numberOfContours:
            raise Problem(f"{name} is an empty picture")
        # The source has 0 here for all of them, which moves each picture to the left.
        new["hmtx"][name] = (new["hmtx"][name][0], glyph.xMin)
    out = io.BytesIO()
    new.save(out)
    return out.getvalue()


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--check", action="store_true", help="change nothing, load nothing")
    args = parser.parse_args()
    try:
        path = the_one("crates/*/resources/icons.json")
        names = ROOT / "crates/rcubes/src/icon/names.rs"
        whole, icons = read(path)
        if args.check:
            if not names.is_file() or names.read_text(encoding="utf-8") != code(icons):
                raise Problem("names.rs is older than icons.json, run scripts/icons.py")
            target = path.with_name("icons.ttf")
            if not target.is_file() or mark_of(whole, icons).encode("utf-16-be") not in target.read_bytes():
                raise Problem("icons.ttf is older than icons.json, run scripts/icons.py")
        else:
            made, licence = font(whole, icons), load(whole, "LICENSE")
            path.with_name("icons.ttf").write_bytes(made)
            path.with_name("icons.LICENSE.txt").write_bytes(licence)
            names.write_bytes(code(icons).encode("utf-8"))
    except (Problem, OSError, ValueError, KeyError) as error:
        print(f"icons.py: {error}", file=sys.stderr)
        return 1
    print(f"{len(icons)} icons")
    return 0


if __name__ == "__main__":
    sys.exit(main())
