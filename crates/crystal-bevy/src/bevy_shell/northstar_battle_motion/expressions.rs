//! Mouth drawings for the three starter families. Both palettes use the
//! same teeth and jaw lines, with the tongue sampled from the portrait.

use super::choreography::Cel;

const INK: [u8; 4] = [0, 0, 0, 255];
const WHITE: [u8; 4] = [255; 4];

struct Mouth {
    origin: [usize; 2],
    accent: [usize; 2],
    outline: &'static [&'static str],
    parted: &'static [&'static str],
    open: &'static [&'static str],
}

// The outline records the resting black ink. In the two new drawings,
// dots retain the original pixels, w draws white ink and + draws the accent.
fn mouth(species: &str) -> Option<Mouth> {
    Some(match species {
        // The pouch starts open. Purse it just before the round call.
        "pouchid" => Mouth {
            origin: [23, 37],
            accent: [28, 37],
            outline: &[".####.", ".####.", ".####.", "..##..", "......"],
            parted: &[".++++.", ".####.", ".#++#.", "..##..", "......"],
            open: &[".####.", "######", "######", ".#++#.", "..##.."],
        },
        "slipperina" => Mouth {
            origin: [23, 23],
            accent: [27, 23],
            outline: &["#....", ".###.", "...#."],
            parted: &["..#..", "..+..", "....."],
            open: &[".###.", "..+#.", "..#.."],
        },
        "cyprielle" => Mouth {
            origin: [22, 21],
            accent: [31, 17],
            outline: &["....#", "##..#", "#####"],
            parted: &["..#..", "..+..", "....."],
            open: &[".###.", "..+#.", "....."],
        },
        // A milk tooth gives way to two longer fangs. The jaws open
        // toward the left, keeping the nose and the white ruff in place.
        "kindlit" => Mouth {
            origin: [12, 40],
            accent: [16, 40],
            outline: &[
                ".........",
                "#.##.....",
                "#.......#",
                "########.",
                ".##......",
            ],
            parted: &[
                ".....#...",
                ".####....",
                ".##+#....",
                ".www.....",
                ".........",
            ],
            open: &[
                ".....##..",
                "######...",
                "#w####...",
                ".##++#ww.",
                ".#####...",
            ],
        },
        "rimepelt" => Mouth {
            origin: [9, 35],
            accent: [16, 39],
            outline: &[
                "#........",
                "..#.....#",
                "#.....###",
                "#######.#",
                ".##.#...#",
            ],
            parted: &[
                ".....#...",
                ".####....",
                ".w#+##...",
                "..ww.....",
                ".........",
            ],
            open: &[
                "....###..",
                "#######..",
                "#w##w#...",
                ".#+++#...",
                ".####....",
            ],
        },
        "borealynx" => Mouth {
            origin: [7, 32],
            accent: [16, 36],
            outline: &[
                "....#....",
                "#.##....#",
                "#......##",
                "#######..",
                "..#...#..",
            ],
            parted: &[
                ".....#...",
                ".####....",
                ".w##+#...",
                "..ww.....",
                ".........",
            ],
            open: &[
                "...####..",
                "####ww#..",
                "#w##w##..",
                ".##+++#..",
                ".#####...",
            ],
        },
        // Keep both incisors fixed under the nose as the cheeks pull back.
        "birchit" => Mouth {
            origin: [14, 38],
            accent: [13, 33],
            outline: &[
                ".........",
                "....#....",
                "....#....",
                "###.#.#.#",
                "#.#####..",
            ],
            parted: &[
                "..#####..",
                "..#w#w#..",
                "..#w#w#..",
                ".........",
                ".........",
            ],
            open: &[
                ".#######.",
                ".##w#w##.",
                "..#w#w#..",
                "..#+++#..",
                "..#####..",
            ],
        },
        "portabeau" => Mouth {
            origin: [14, 25],
            accent: [14, 25],
            outline: &[
                "....#.....",
                "...###.#..",
                "..#.#.#...",
                "..#.#.#...",
                ".#########",
            ],
            parted: &[
                "........#.",
                "..######..",
                ".##w#w##..",
                "..#w#w#...",
                "..........",
            ],
            open: &[
                ".......##.",
                ".#######..",
                ".##w#w##..",
                "..#+++##..",
                "..######..",
            ],
        },
        "voyagear" => Mouth {
            origin: [18, 21],
            accent: [20, 21],
            outline: &[
                "...#......",
                ".#####....",
                ".#.#......",
                ".#.#......",
                "##.#......",
                "...###....",
            ],
            parted: &[
                ".......#..",
                ".....##...",
                ".#w#ww#...",
                ".#w#ww#...",
                "..####....",
                "..........",
            ],
            open: &[
                ".......##.",
                ".#######..",
                ".#w#ww##..",
                ".#w#ww##..",
                "..#+++##..",
                "..#####...",
            ],
        },
        _ => return None,
    })
}

/// Paint the call on the intact front drawing before moving the head.
pub(super) fn draw(species: &str, cel: Cel, pixels: &mut [[u8; 4]], width: usize) {
    let Some(mouth) = mouth(species) else {
        return;
    };
    let rows = match cel {
        Cel::Release | Cel::Follow | Cel::Drive | Cel::Trail => mouth.parted,
        Cel::Peak | Cel::Strike => mouth.open,
        _ => return,
    };
    if width != 56 || pixels.len() != width * width {
        return;
    }
    let [x, y] = mouth.accent;
    let accent = pixels[y * width + x];
    if accent[3] != 255 || accent == INK || accent == WHITE {
        return;
    }
    // A replacement drawing must match the whole muzzle before any marks
    // are applied. A transparent corner may sit just below the chin.
    let [left, top] = mouth.origin;
    for (y, row) in (top..).zip(mouth.outline) {
        for (x, mark) in (left..).zip(row.bytes()) {
            if (pixels[y * width + x] == INK) != (mark == b'#') {
                return;
            }
        }
    }
    for (y, row) in (top..).zip(rows) {
        for (x, mark) in (left..).zip(row.bytes()) {
            let pixel = &mut pixels[y * width + x];
            if pixel[3] == 0 {
                continue;
            }
            *pixel = match mark {
                b'#' => INK,
                b'w' => WHITE,
                b'+' => accent,
                _ => continue,
            };
        }
    }
}
