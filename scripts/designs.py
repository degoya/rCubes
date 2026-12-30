#!/usr/bin/env python3
"""Make the designs of the library from crates/rcubes/resources/designs.json.

The list there is the only source of their colours, also for programs that do not use Rust. Change a colour there
and run this script. It checks the list and writes crates/rcubes/src/theme/designs.rs. Without a network.

--check writes nothing. It only looks whether the list keeps its rules and the code belongs to it.
"""

import json
import re
import sys
from pathlib import Path

CRATE = Path(__file__).resolve().parents[1] / "crates/rcubes"
LIST = CRATE / "resources/designs.json"
CODE = CRATE / "src/theme/designs.rs"
# In the order of `Role::ALL`.
ROLES = ("background", "surface", "text", "text-muted", "border", "accent", "selection", "success", "warning", "danger")
MORE = ("accent-text", "info")
# The library has two of its own, `Colors::HIGH_CONTRAST` and `Colors::HIGH_CONTRAST_LIGHT`.
NOT_IN_THE_LIBRARY = ("high-contrast",)
NAME = re.compile(r"[a-z0-9]+(-[a-z0-9]+)*")
COLOUR = re.compile(r"#[0-9a-f]{6}")
# WCAG AA asks for this contrast between text and its ground.
TEXT = 4.5


def parts(colour):
    return [int(colour[at:at + 2], 16) for at in (1, 3, 5)]


def contrast(one, other):
    def luminance(colour):
        shares = [part / 255 for part in colour]
        red, green, blue = (s / 12.92 if s <= 0.04045 else ((s + 0.055) / 1.055) ** 2.4 for s in shares)
        return 0.2126 * red + 0.7152 * green + 0.0722 * blue
    low, high = sorted((luminance(one), luminance(other)))
    return (high + 0.05) / (low + 0.05)


def weak(colors):
    """The texts that are hard to read, and where."""
    colors = {role: parts(colour) for role, colour in colors.items()}
    grounds = {role: colors[role] for role in ("background", "surface")}
    found = []
    for role in ("text", "text-muted", "accent-text", "success", "warning", "danger", "info"):
        if role not in colors:
            continue
        own = dict(grounds)
        if role.startswith("text"):
            own["selection"] = colors["selection"]
        else:
            # A badge: the words on a tenth of their own colour.
            for name, ground in grounds.items():
                own[f"a tenth of itself on {name}"] = [
                    int(below + (above - below) / 10 + 0.5) for below, above in zip(ground, colors[role])
                ]
        found += [f"{role} on {name}: {contrast(colors[role], ground):.2f}"
                  for name, ground in own.items() if contrast(colors[role], ground) < TEXT]
    return found


def faults(whole):
    """What is wrong with the list."""
    wrong = []
    if (whole.get("format"), whole.get("version")) != ("rcubes-designs", 1):
        wrong.append("not a list of designs of version 1")
    ids = [design["id"] for design in whole["designs"]]
    wrong += [f"{name}: twice" for name in sorted({name for name in ids if ids.count(name) > 1})]
    for design in whole["designs"]:
        name, colors = design["id"], design["colors"]
        if not NAME.fullmatch(name) or name != f"{design['family']}-{'dark' if design['dark'] else 'light'}":
            wrong.append(f"{name}: the id is the family and light or dark")
        if design.get("source", next(iter(whole["sources"]))) not in whole["sources"]:
            wrong.append(f"{name}: its source is missing")
        missing = [role for role in ROLES if role not in colors]
        colours = [*colors.values(), *design.get("neutral", {}).values()]
        odd = [colour for colour in colours if not COLOUR.fullmatch(colour)]
        wrong += [f"{name}: {role} is missing" for role in missing]
        wrong += [f"{name}: {colour} is no colour like #1c1e22" for colour in odd]
        if not missing and not odd:
            wrong += [f"{name}: hard to read, {what}" for what in weak(colors)]
    return wrong


def code(whole):
    designs = [design for design in whole["designs"] if design["family"] not in NOT_IN_THE_LIBRARY]
    lines = [
        "//! The designs of the library. Written by `scripts/designs.py`, do not edit.",
        "//!",
        "//! fixed-colour: this is where a theme gets its colours from",
        "",
        "use super::Design;",
        "",
        f"pub(super) const ALL: [Design; {len(designs)}] = [",
    ]
    for design in designs:
        numbers = [f"0x{colour[1:3]}_{colour[3:]}," for colour in (design["colors"][role] for role in ROLES)]
        lines += [
            "    Design::new(",
            f'        "{design["id"]}",',
            f'        "{design["name"]}",',
            f"        {str(design['dark']).lower()},",
            "        [",
            f"            {' '.join(numbers[:8])}",
            f"            {' '.join(numbers[8:])}",
            "        ],",
            "    ),",
        ]
    return "\n".join([*lines, "];", ""])


def main():
    whole = json.loads(LIST.read_text(encoding="utf-8"))
    wrong = faults(whole)
    if not wrong:
        new = code(whole)
        if sys.argv[1:] == ["--check"]:
            if not CODE.is_file() or CODE.read_text(encoding="utf-8") != new:
                wrong.append(f"{CODE.name} does not belong to {LIST.name}: run scripts/designs.py")
        elif sys.argv[1:]:
            sys.exit("designs.py [--check]")
        else:
            CODE.write_text(new, encoding="utf-8", newline="\n")
    if wrong:
        sys.exit("\n".join(wrong))
    print(f"{len(whole['designs'])} designs, each one can be read")


if __name__ == "__main__":
    main()
