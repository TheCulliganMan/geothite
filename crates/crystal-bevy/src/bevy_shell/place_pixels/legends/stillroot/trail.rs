//! The three marks along the grove trail.

use super::Art;

const INK: u32 = 0x172f49;
const FROST: u32 = 0xeaffff;
const ICE: u32 = 0x9cc6dc;

pub(super) fn clues(art: &mut Art) {
    use crystal_render_api::minnesota_places::stillroot::{Clue, STONES};

    for (x, y, clue) in STONES {
        rock(art, x, y);
        match clue {
            Clue::Timber => birch(art),
            Clue::Cast => footprint(art),
            Clue::Moss => moss(art),
        }
    }
}

fn rock(art: &mut Art, x: i32, y: i32) {
    art.oval(x + 16, y + 25, 15, 5, 0x254360);
    for (dx, dy, w, h) in [
        (1, 13, 27, 12),
        (5, 7, 23, 20),
        (9, 4, 14, 17),
        (18, 15, 13, 9),
    ] {
        art.rect(x + dx, y + dy, w, h, INK);
        art.rect(x + dx + 1, y + dy + 1, w - 2, h - 2, 0x3e5676);
    }
    art.rect(x + 6, y + 8, 19, 11, 0x647d9c);
    art.rect(x + 3, y + 13, 10, 8, 0x7996af);
    art.rect(x + 12, y + 15, 5, 8, 0x526488);
    art.rect(x + 18, y + 19, 3, 6, 0x33465d);
    art.line(x + 27, y + 17, x + 23, y + 21, 0x87a3bf);
    for (dx, dy, rx, ry) in [(10, 9, 6, 4), (16, 7, 7, 4), (21, 10, 6, 3), (6, 13, 4, 2)] {
        art.oval(x + dx, y + dy + 2, rx, ry, ICE);
        art.oval(x + dx, y + dy, rx, ry, FROST);
    }
}

fn birch(art: &mut Art) {
    // A snapped spur and black lenticels break up the diagonal white bark.
    art.line(174, 269, 179, 261, INK);
    art.line(175, 269, 180, 261, FROST);
    art.line(176, 269, 181, 261, INK);
    for (dy, color) in [
        (-5, INK),
        (-4, ICE),
        (-3, FROST),
        (-2, FROST),
        (-1, FROST),
        (0, FROST),
        (1, 0xd1e2db),
        (2, 0xd1e2db),
        (3, ICE),
        (4, 0x7897a7),
        (5, INK),
    ] {
        art.line(164, 266 + dy, 184, 280 + dy, color);
    }
    art.rect(163, 261, 1, 11, INK);
    for (x, y) in [(166, 265), (168, 271), (172, 269), (176, 277), (179, 274)] {
        art.line(x, y, x + 2, y - 2, INK);
        art.dot(x, y - 1, 0x557489);
    }
    for (radius, color) in [
        (6, INK),
        (5, 0xd99652),
        (4, 0xffdd94),
        (3, 0xb2643a),
        (2, 0xffc271),
        (1, 0x8b4837),
    ] {
        art.oval(184, 280, radius, radius, color);
    }
    art.line(187, 277, 189, 275, INK);
    art.rect(181, 275, 4, 1, FROST);
}

fn footprint(art: &mut Art) {
    art.oval(239, 337, 11, 6, ICE);
    art.oval(238, 335, 11, 6, FROST);
    art.oval(245, 342, 10, 8, ICE);
    art.oval(245, 341, 10, 8, FROST);
    art.oval(247, 342, 8, 7, 0x88c7d9);
    art.oval(248, 344, 5, 4, INK);
    art.oval(248, 344, 4, 3, 0x268b9c);
    art.oval(248, 345, 3, 2, 0x6ef6d7);
    art.rect(247, 346, 3, 1, FROST);
    for (x, y) in [(241, 342), (244, 338), (248, 336), (252, 338), (254, 342)] {
        art.oval(x, y, 1, 2, INK);
        art.rect(x, y, 1, 2, 0x80ffe2);
    }
}

fn moss(art: &mut Art) {
    for (x, y, length) in [(323, 236, 8), (328, 237, 14), (333, 235, 11), (338, 234, 7)] {
        art.rect(x - 2, y, 5, length, INK);
        art.oval(x, y + length, 1, 2, INK);
        art.rect(x - 1, y, 3, length, 0x077c7a);
        art.rect(x, y + 1, 1, length, 0x42efd1);
        for i in (2..length - 1).step_by(4) {
            art.line(x - 2, y + i - 1, x, y + i + 1, 0x63f4b0);
            art.line(x + 2, y + i, x, y + i + 2, 0x2db99c);
        }
        art.oval(x, y, 3, 3, 0x0b626a);
        art.oval(x, y - 1, 3, 2, 0x20bd9b);
        art.rect(x - 1, y - 2, 3, 1, 0x98ffb6);
        art.dot(x, y + length, FROST);
    }
}
