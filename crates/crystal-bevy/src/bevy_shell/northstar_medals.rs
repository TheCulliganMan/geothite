//! The eight Master Trials medals, drawn at the journal's native resolution.
//! Progress and the order of the stations come from the current checkpoint.

type Ink = [u8; 3];
const NAVY: Ink = [24, 39, 67];
const INK: Ink = [12, 21, 44];
const SLATE: Ink = [57, 78, 111];
const PAPER: Ink = [252, 244, 213];
const GOLD: Ink = [255, 195, 91];
const MINT: Ink = [121, 218, 191];
const STEEL: Ink = [146, 168, 192];

// Three enamel shades, from the shadow along the lower rim to the face.
const ENAMEL: [[Ink; 3]; 8] = [
    [[143, 35, 82], [229, 62, 99], [255, 137, 138]],
    [[181, 69, 28], [242, 143, 48], [255, 213, 95]],
    [[198, 89, 22], [255, 190, 11], [255, 242, 87]],
    [[95, 61, 155], [158, 127, 229], [210, 185, 255]],
    [[45, 98, 170], [79, 181, 239], [145, 238, 255]],
    [[22, 102, 157], [25, 176, 185], [111, 241, 212]],
    [[23, 104, 84], [33, 177, 111], [149, 231, 117]],
    [[73, 92, 213], [120, 179, 255], [188, 228, 255]],
];

// Double-size pixels for the silhouettes, single pixels for the relief.
const EMBLEMS: [[&[u8; 17]; 17]; 8] = [
    // Care
    [
        b".................",
        b".................",
        b"...+++.....+++...",
        b"..+**+o...+**+o..",
        b".+*++++o.+*++++o.",
        b".+*+++ooo+++oooo.",
        b".++++oo***ooooo#.",
        b".+++ooo***ooooo#.",
        b".+ooo*******oo##.",
        b"..ooo*******oo##.",
        b"...oooo***ooo##..",
        b"....ooo***oo##...",
        b".....oooooo##....",
        b"......oooo##.....",
        b".......oo##......",
        b"........##.......",
        b".................",
    ],
    // Prairie
    [
        b"........+........",
        b".......+*o.......",
        b".......+*o.......",
        b"...+...+oo...+...",
        b"...*+...#...+*...",
        b"...+*o..o..+*o...",
        b"....+oo.+.o+o....",
        b".....o#.+.#o.....",
        b"..++....+....++..",
        b"..+*+o..+..+*+o..",
        b"...o++o.+.o++o...",
        b"....ooo#+#ooo....",
        b".......#+#.......",
        b"....+...+...+....",
        b".....oo.+.oo.....",
        b".......o+#.......",
        b"........#........",
    ],
    // Current
    [
        b"..........+++....",
        b".........+*o#....",
        b"........+*o#.....",
        b"...+...+*oo#.....",
        b"..o*o.+*oo#......",
        b"...+.+*oo#..+....",
        b"....+*oo#..+*o...",
        b"...+*+++++++++#..",
        b"..+++++oooooo#...",
        b"..#####ooooo#....",
        b".......oooo#.....",
        b"....+..ooo#......",
        b"...o*o.oo#.......",
        b"....+.oo#........",
        b"......o#.........",
        b".....o#..........",
        b".....#...........",
    ],
    // Capitol
    [
        b"........*........",
        b"........+........",
        b".......+*o.......",
        b"......o###o......",
        b".....+**++oo.....",
        b"....+**+ooo##....",
        b"...+**++oooo##...",
        b"...++++ooooo##...",
        b"..+*********++o..",
        b"..ooooooooooo##..",
        b"...*o.+o.+o.o#...",
        b"...*o.+o.+o.o#...",
        b"...*o.+o.+o.o#...",
        b"...+o.+o.oo.o#...",
        b"..+++++++ooooo#..",
        b"..o###########o..",
        b".................",
    ],
    // Wind
    [
        b".................",
        b".................",
        b".........+++++*+.",
        b"......++****++o#.",
        b"....++**+++ooo#..",
        b"...+*+oooooo##...",
        b"..+*o#...........",
        b"..+o..++++++++...",
        b".+o#.+***+++o#...",
        b".+o.+*ooooo##....",
        b".+oo#####........",
        b".+o...++++++.....",
        b".+o++***+o#......",
        b"..oooooo##.......",
        b"...####..........",
        b".................",
        b".................",
    ],
    // Lake
    [
        b"........+........",
        b".......*+........",
        b"......**+........",
        b".....**++.+......",
        b"....***++.+o.....",
        b"...***+o+.+*o....",
        b"...**++o+.+**o...",
        b"..**++oo+.+***o..",
        b".++++ooo+.+oooo#.",
        b"........+........",
        b".*****+++++ooooo.",
        b"..++++oooooooo#..",
        b"...oooooooo###...",
        b".....###.###.....",
        b".+oo....*+o...+o.",
        b"....+**o...+**...",
        b".................",
    ],
    // Pine
    [
        b"........*........",
        b".......+*o.......",
        b"......+**oo......",
        b".....+**++o#.....",
        b"....+**++++o#....",
        b"......+*oo#......",
        b".....+*++++o.....",
        b"....+*++++oo#....",
        b"...+**++ooooo#...",
        b"..+++++oooooo##..",
        b".....++oooo#.....",
        b"....++oooooo#....",
        b"...+*+++ooooo#...",
        b"..++++ooooooo##..",
        b".ooo###########..",
        b".......+o#.......",
        b".......oo#.......",
    ],
    // Harbor
    [
        b"........*........",
        b".....+..*..+.....",
        b"..*..o+.*.+o..*..",
        b"...*..o+*+o..*...",
        b"....+..+*+..+....",
        b".+...+..*..+...+.",
        b"..o+..+***+..+o..",
        b"...o+.+*o*+.+o...",
        b"********o********",
        b"...o+.+*o*+.+o...",
        b"..o+..+***+..+o..",
        b".+...+..*..+...+.",
        b"....+..+*+..+....",
        b"...o..o+*+o..o...",
        b"..#..o+.*.+o..#..",
        b".....#..o..#.....",
        b"........#........",
    ],
];

struct Canvas(Vec<u8>);

/// Paint one opaque RGBA page for the zero-based gym. Station IDs in
/// `order` are one-based. The heading and each hint fit 25 native glyphs.
///
/// # Panics
/// Panics for a gym outside 0..8 or a progress count above three. Debug
/// builds also check that all text fits and uses the journal's ASCII font.
pub(super) fn render(
    gym: usize,
    progress: usize,
    order: [usize; 3],
    masters: [bool; 8],
    heading: &str,
    lines: [&str; 3],
) -> Vec<u8> {
    let mut lcd = Canvas(vec![0; 160 * 144 * 4]);
    lcd.rect(0, 0, 160, 144, NAVY);
    lcd.label(6, 4, "MASTER TRIALS", PAPER);
    for (index, won) in masters.into_iter().enumerate() {
        let x = 87 + index * 9;
        let color = if won { GOLD } else { STEEL };
        if index == gym {
            lcd.rect(x - 1, 2, 7, 11, if won { GOLD } else { MINT });
        }
        lcd.letter(
            x,
            4,
            b'1' + index as u8,
            if index == gym { INK } else { color },
        );
        if won {
            lcd.rect(x, 13, 5, 1, GOLD);
        }
    }

    lcd.rect(0, 15, 160, 1, GOLD);
    lcd.rect(0, 16, 160, 59, INK);
    lcd.medal(gym, progress == 3, masters[gym]);
    lcd.stations(&order[..progress]);

    lcd.rect(0, 76, 160, 52, PAPER);
    lcd.label(6, 80, heading, [146, 52, 39]);
    lcd.rect(6, 90, 148, 1, [215, 183, 137]);
    for (index, text) in lines.into_iter().enumerate() {
        lcd.label(6, 95 + 11 * index, text, NAVY);
    }
    lcd.label(6, 133, "< >", GOLD);
    lcd.label(30, 133, "PAGE", PAPER);
    lcd.label(61, 133, "^v", MINT);
    lcd.label(77, 133, "GYM", PAPER);
    lcd.label(116, 133, "B", GOLD);
    lcd.label(128, 133, "BACK", PAPER);
    lcd.0
}

impl Canvas {
    fn rect(&mut self, x: usize, y: usize, w: usize, h: usize, color: Ink) {
        let [r, g, b] = color;
        let (pixels, _) = self.0.as_chunks_mut::<4>();
        for row in y..y + h {
            let i = row * 160 + x;
            pixels[i..i + w].fill([r, g, b, 255]);
        }
    }

    fn letter(&mut self, x: usize, y: usize, c: u8, color: Ink) {
        for (dy, bits) in super::glyph(c).into_iter().enumerate() {
            for dx in 0..5 {
                if bits & (16 >> dx) != 0 {
                    self.rect(x + dx, y + dy, 1, 1, color);
                }
            }
        }
    }

    fn label(&mut self, x: usize, y: usize, text: &str, color: Ink) {
        debug_assert!(text.is_ascii() && x + text.len() * 6 <= 160, "{text}");
        for (index, byte) in text.bytes().enumerate() {
            self.letter(x + 6 * index, y, byte, color);
        }
    }

    fn medal(&mut self, gym: usize, solved: bool, master: bool) {
        let shades = if solved || master {
            ENAMEL[gym]
        } else {
            [[33, 53, 84], [58, 82, 109], [74, 98, 128]]
        };
        let gleam = if solved || master {
            PAPER
        } else {
            [96, 120, 146]
        };
        let [shadow, metal, light] = if master {
            [[174, 93, 46], GOLD, [255, 242, 161]]
        } else if solved {
            [[64, 95, 146], STEEL, [209, 235, 255]]
        } else {
            [NAVY, SLATE, [96, 120, 146]]
        };
        // The two rings have opposing bevels. The enamel sits inside them.
        for y in 0..54 {
            for x in 0..54 {
                let dx = 2 * x as i32 - 53;
                let dy = 2 * y as i32 - 53;
                let d = dx * dx + dy * dy;
                let color = match d {
                    ..=1764 => NAVY,
                    1765..=1936 if dx + dy > 0 => light,
                    1765..=1936 => shadow,
                    1937..=2116 => INK,
                    2117..=2500 => metal,
                    2501..=2704 if dx + dy < 0 => light,
                    2501..=2704 => shadow,
                    2705..=2916 => INK,
                    _ => continue,
                };
                self.rect(14 + x, 19 + y, 1, 1, color);
            }
        }
        for (row, pixels) in EMBLEMS[gym].iter().enumerate() {
            for (col, pixel) in pixels.iter().enumerate() {
                let color = match pixel {
                    b'*' => gleam,
                    b'+' => shades[2],
                    b'o' => shades[1],
                    b'#' => shades[0],
                    _ => continue,
                };
                let x = 24 + col * 2;
                let y = 29 + row * 2;
                self.rect(x, y + 2, 2, 1, INK);
                self.rect(x, y, 2, 2, color);
            }
        }
        // A pair of laurels only grows around a completed Master medal.
        if master {
            for (x, y) in [(9, 34), (7, 41), (8, 48), (10, 55), (14, 61)] {
                for step in 0..5 {
                    let x = x + step / 2;
                    let width = [1, 3, 4, 3, 2][step];
                    let ink = if step < 2 { light } else { metal };
                    self.rect(x, y + step, width, 1, ink);
                    self.rect(82 - x - width, y + step, width, 1, ink);
                }
            }
        }
        for (x, y) in [(12, 25), (67, 28), (58, 68)] {
            self.rect(x - 2, y, 5, 1, metal);
            self.rect(x, y - 2, 1, 5, light);
        }
    }

    fn stations(&mut self, lit: &[usize]) {
        // Each symbol stays in its own socket. A first visit never reveals
        // the solution and a lit socket also gains a check for colorblind readers.
        const SYMBOLS: [(&str, Ink, [u16; 11]); 3] = [
            (
                "SUN",
                GOLD,
                [32, 546, 136, 112, 248, 1273, 248, 112, 136, 546, 32],
            ),
            (
                "MOON",
                [179, 203, 255],
                [60, 120, 240, 480, 480, 480, 496, 504, 255, 126, 60],
            ),
            (
                "STAR",
                MINT,
                [32, 32, 112, 112, 2047, 1022, 508, 248, 476, 396, 260],
            ),
        ];
        for (index, (name, ink, symbol)) in SYMBOLS.into_iter().enumerate() {
            let y = 21 + 18 * index;
            let active = lit.contains(&(index + 1));
            let face = if active { ink } else { STEEL };
            self.rect(83, y - 2, 70, 15, NAVY);
            self.rect(83, y - 2, 2, 15, if active { ink } else { SLATE });
            for (row, bits) in symbol.into_iter().enumerate() {
                for col in 0..11 {
                    if bits & (1024 >> col) != 0 {
                        self.rect(89 + col, y + row, 1, 1, face);
                    }
                }
            }
            self.label(105, y + 2, name, if active { PAPER } else { STEEL });
            if active {
                for i in 0..4 {
                    self.rect(137 + i, y + 4 + i, 2, 2, ink);
                }
                for i in 0..7 {
                    self.rect(140 + i, y + 7 - i, 2, 2, ink);
                }
            } else {
                self.rect(139, y + 2, 7, 7, SLATE);
                self.rect(140, y + 3, 5, 5, INK);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ENAMEL, GOLD, render};

    #[test]
    fn sockets_light_in_visit_order_without_revealing_future_stations() {
        let page = |progress, order| render(0, progress, order, [false; 8], "", [""; 3]);
        let mut previous = page(0, [1, 2, 3]);
        assert!(previous == page(0, [2, 3, 1]));
        for (progress, station) in [(1, 2), (2, 3)] {
            let current = page(progress, [2, 3, 1]);
            assert!(current != previous);
            let top = 19 + 18 * (station - 1);
            let (before, _) = previous.as_chunks::<4>();
            let (after, _) = current.as_chunks::<4>();
            for (i, (a, b)) in before.iter().zip(after).enumerate() {
                if a != b {
                    assert!((83..153).contains(&(i % 160)));
                    assert!((top..top + 15).contains(&(i / 160)));
                }
            }
            previous = current;
        }
    }

    #[test]
    fn each_medal_has_a_unique_engraving_and_separate_enamel_and_gold_rewards() {
        let mut engravings = Vec::new();
        for (gym, enamel) in ENAMEL.iter().enumerate() {
            let medal = |progress, master| {
                let mut wins = [false; 8];
                wins[gym] = master;
                let page = render(gym, progress, [1, 2, 3], wins, "", [""; 3]);
                let (pixels, _) = page.as_chunks::<4>();
                let (rows, _) = pixels.as_chunks::<160>();
                rows[16..75]
                    .iter()
                    .flat_map(|row| row[..82].iter().map(|p| [p[0], p[1], p[2]]))
                    .collect::<Vec<_>>()
            };
            let locked = medal(0, false);
            let solved = medal(3, false);
            let mastered = medal(3, true);
            assert!(!engravings.contains(&locked));
            assert!(!locked.contains(&enamel[1]));
            assert!(solved.contains(&enamel[1]) && !solved.contains(&GOLD));
            assert!(mastered.contains(&enamel[1]) && mastered.contains(&GOLD));
            engravings.push(locked);
        }
    }
}
