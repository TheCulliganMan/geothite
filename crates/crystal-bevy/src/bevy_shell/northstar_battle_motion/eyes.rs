//! Eyelids follow the actual face in the native picture, including the few
//! rear poses that look over a shoulder. An unlisted drawing keeps its eyes.

#[derive(Clone, Copy, Default, Eq, Hash, PartialEq)]
pub(super) enum Lid {
    #[default]
    Open,
    Lowered,
    Closed,
}

// Origin, extent, a nearby cheek/eyelid ink, and number of black pixels in
// the open eye. Check the installed drawing before covering a single pixel.
pub(super) struct Eye([usize; 2], [usize; 2], [usize; 2], usize);

pub(super) fn placement(species: &str, back: bool) -> &'static [Eye] {
    if back {
        return match species {
            "tapduck" => &[Eye([35, 20], [4, 6], [34, 22], 7)],
            "loobit" => &[Eye([28, 11], [4, 5], [27, 11], 11)],
            "yodeloon" => &[Eye([29, 7], [4, 4], [27, 7], 7)],
            "reverloon" => &[Eye([29, 15], [3, 4], [28, 16], 4)],
            _ => &[],
        };
    }
    match species {
        "pouchid" => &[
            Eye([24, 34], [2, 3], [27, 34], 4),
            Eye([30, 34], [2, 3], [29, 35], 5),
        ],
        "slipperina" => &[Eye([25, 20], [2, 3], [24, 21], 5)],
        "cyprielle" => &[
            Eye([21, 18], [2, 3], [23, 20], 1),
            Eye([26, 19], [2, 3], [25, 19], 3),
        ],
        "kindlit" => &[Eye([17, 35], [6, 4], [16, 38], 12)],
        "rimepelt" => &[Eye([13, 29], [6, 4], [14, 32], 12)],
        "borealynx" => &[Eye([11, 26], [3, 4], [10, 28], 3)],
        "birchit" => &[
            Eye([14, 33], [3, 4], [17, 35], 5),
            Eye([21, 33], [5, 4], [20, 34], 8),
        ],
        "portabeau" => &[
            Eye([13, 19], [3, 5], [16, 19], 6),
            Eye([22, 19], [5, 5], [21, 22], 8),
        ],
        "voyagear" => &[Eye([21, 12], [5, 3], [21, 14], 4)],
        "nibbin" => &[Eye([20, 32], [4, 4], [19, 34], 6)],
        "cacheek" => &[Eye([17, 30], [4, 4], [16, 30], 7)],
        "furrowbank" => &[Eye([14, 25], [5, 4], [13, 25], 11)],
        "tapduck" => &[Eye([27, 27], [5, 5], [26, 28], 9)],
        "dartduck" => &[Eye([21, 15], [5, 5], [20, 15], 9)],
        "greytag" => &[Eye([12, 23], [4, 5], [15, 25], 7)],
        "tussnip" => &[Eye([20, 33], [6, 6], [19, 35], 20)],
        "dakotaskip" => &[Eye([13, 28], [5, 5], [12, 29], 16)],
        "rustlebee" => &[
            Eye([14, 34], [3, 5], [17, 34], 7),
            Eye([19, 33], [6, 7], [18, 34], 21),
        ],
        "patchebee" => &[Eye([19, 26], [5, 6], [18, 26], 6)],
        "rivetqueen" => &[Eye([21, 18], [4, 5], [20, 18], 5)],
        "pinit" => &[
            Eye([18, 39], [3, 4], [22, 40], 3),
            Eye([24, 39], [5, 5], [23, 42], 10),
        ],
        "crispip" => &[
            Eye([18, 36], [3, 5], [21, 38], 7),
            Eye([26, 36], [3, 5], [25, 38], 7),
        ],
        "bristub" => &[
            Eye([11, 41], [3, 5], [14, 42], 10),
            Eye([19, 41], [6, 6], [18, 43], 19),
        ],
        "latchquill" => &[Eye([13, 37], [5, 6], [12, 38], 16)],
        "chorip" => &[
            Eye([18, 22], [4, 5], [22, 27], 6),
            Eye([28, 24], [8, 8], [33, 23], 28),
        ],
        "choirbog" => &[
            Eye([12, 21], [6, 5], [14, 20], 10),
            Eye([26, 21], [9, 6], [30, 20], 20),
        ],
        "loobit" => &[Eye([23, 24], [5, 5], [27, 23], 7)],
        "yodeloon" => &[Eye([17, 15], [3, 4], [15, 15], 4)],
        "reverloon" => &[Eye([14, 12], [5, 3], [18, 11], 4)],
        "velvawn" => &[Eye([27, 26], [5, 6], [26, 28], 13)],
        "tugget" => &[Eye([25, 32], [5, 5], [24, 33], 8)],
        "lakernaut" => &[Eye([19, 25], [4, 3], [18, 25], 3)],
        "trailpup" => &[Eye([18, 36], [4, 4], [17, 37], 9)],
        _ => &[],
    }
}

impl Eye {
    pub(super) fn close(&self, pixels: &mut [[u8; 4]], width: usize, lid: Lid) {
        const INK: [u8; 4] = [0, 0, 0, 255];
        let Self([x, y], [w, h], [sx, sy], expected) = *self;
        let skin = pixels[sy * width + sx];
        if skin[3] != 255 || skin == INK {
            return;
        }
        let mut black = 0;
        for row in y..y + h {
            let start = row * width + x;
            for &pixel in &pixels[start..start + w] {
                if pixel[3] != 255 {
                    return;
                }
                black += usize::from(pixel == INK);
            }
        }
        if black != expected {
            return;
        }
        for col in 0..w {
            let edge = col.min(w - col - 1);
            let arc = usize::from(w >= 4 && edge == 0);
            let line = if lid == Lid::Closed { h * 2 / 3 } else { h / 3 };
            let line = line.saturating_sub(arc);
            let cover = if lid == Lid::Closed { h } else { line + 1 };
            for row in 0..cover {
                pixels[(y + row) * width + x + col] = if row == line { INK } else { skin };
            }
        }
    }
}
