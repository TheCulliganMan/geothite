//! The number plate sits in the narrow gap between the HUD and the
//! battlers. All movement comes from the existing scenery phase.
mod equipment;

use crystal_render_api::{SoudanStation, VisualSoudan};

use super::{HEIGHT, Ink, Scene, Shore, WIDTH};

const VOID: Ink = 0x171c30;
const IRON: Ink = 0x34354b;
const STEEL: Ink = 0x7996a4;
const ORE: Ink = 0x9c5143;
const RUST: Ink = 0xdb7c50;
const LAMP: Ink = 0xffdc8a;
const HOT: Ink = 0xfff6ce;

fn lamp(s: &mut Scene, x: i32, y: i32) {
    let pulse = (s.1 + x).rem_euclid(19);
    s.post(x, 0, 1, y, VOID);
    s.oval(x, y, 6, 5, 0x694240);
    s.oval(x, y, 4, 3, 0xb4623c);
    s.post(x - 2, y - 3, 5, 7, IRON);
    s.post(x - 1, y - 2, 3, 4, if pulse == 1 { RUST } else { LAMP });
    s.post(x, y - 2, 1, 3, HOT);
    s.span(x - 3, y - 4, 7, STEEL);
}

fn plate(s: &mut Scene, level: u8) {
    const DIGITS: [[u8; 5]; 10] = [
        [7, 5, 5, 5, 7], [2, 6, 2, 2, 7], [7, 1, 7, 4, 7], [7, 1, 7, 1, 7],
        [5, 5, 7, 1, 1], [7, 4, 7, 1, 7], [7, 4, 7, 5, 7], [7, 1, 2, 2, 2],
        [7, 5, 7, 5, 7], [7, 5, 7, 1, 7],
    ];
    s.post(74, 33, 17, 11, VOID);
    s.post(75, 34, 15, 9, if level == 27 { LAMP } else { STEEL });
    s.post(76, 35, 13, 7, VOID);
    s.post(78, 37, 1, 3, RUST);
    s.span(77, 39, 3, RUST);
    s.span(78, 40, 1, LAMP);
    for (x, number) in [(81, level / 10), (85, level % 10)] {
        for (y, row) in DIGITS[usize::from(number)].into_iter().enumerate() {
            for col in 0..3 {
                if row & (4 >> col) != 0 {
                    s.span(x + col, 36 + y as i32, 1, HOT);
                }
            }
        }
    }
}

fn rails(s: &mut Scene) {
    for y in 47..HEIGHT {
        let distance = y - 47;
        let center = 73 + distance / 2 + distance * distance / 109;
        let width = 6 + distance / 3;
        if matches!(distance, 1 | 4 | 8 | 13 | 19 | 27 | 37 | 49 | 64 | 82) {
            s.post(center - width - 5, y, 2 * width + 11, 2 + distance / 24, 0x55383b);
            s.span(center - width - 5, y, 2 * width + 11, 0xab6549);
        }
        for x in [center - width, center + width] {
            s.span(x - 1, y, 3 + distance / 24, VOID);
            s.span(x, y, 1 + distance / 24, STEEL);
            s.span(x, y, 1, 0xc8ded3);
        }
    }
}

pub(super) fn paint(s: &mut Scene, venue: VisualSoudan) {
    let level = venue.level.clamp(1, 27);
    let stope = venue.station == SoudanStation::MontanaStope;
    let (rock, face, gleam) = match level {
        1..=8 => (0x293e4d, 0x3b5b64, 0x557a79),
        9..=17 => (0x282e46, 0x3b4255, 0x546276),
        18..=26 => (0x302636, 0x513745, 0x755054),
        _ => (0x192534, 0x314652, 0x4c6870),
    };
    s.band(0, 48, rock);
    s.band(48, HEIGHT - 48, face);
    for x in 0..WIDTH {
        let fold = ((x + i32::from(level) * 2) % 47 - 23).abs();
        let seam = 8 + fold / 2 + ((x + 4) % 9) / 3;
        s.post(x, seam, 1, 22, face);
        s.post(x, seam + 9, 1, 5, IRON);
        s.post(x, seam + 10, 1, 1 + fold / 12, ORE);
        s.post(x, seam + 13, 1, 1, if x % 7 < 4 { RUST } else { ORE });
        s.post(x, seam + 21, 1, 3, gleam);
        s.post(x, 0, 1, seam / 2 + x % 4, VOID);
    }
    for n in 0..146 {
        let ink = if n % 4 == 0 { rock } else { gleam };
        s.span(n * 67 % WIDTH, 48 + n * 19 % 96, 1 + n % 6, ink);
    }
    // A wider opening and an ore train on the last siding.
    let left = if stope { 18 } else { 54 };
    s.post(left, 11, 94 - left, 37, VOID);
    for x in (left..94).step_by(7) {
        s.post(x, 12, 1, 33, IRON);
    }
    for x in [left, 91] {
        s.post(x - 2, 8, 6, 41, VOID);
        s.post(x, 10, 3, 38, ORE);
        s.post(x, 11, 1, 36, RUST);
        for y in [15, 29, 42] {
            s.post(x - 1, y, 5, 3, IRON);
            s.span(x - 1, y, 5, STEEL);
        }
    }
    s.post(left - 4, 7, 104 - left, 6, VOID);
    s.post(left - 3, 8, 102 - left, 3, ORE);
    s.span(left - 3, 8, 102 - left, RUST);
    if !stope {
        s.post(61, 19, 23, 27, IRON);
        for x in (62..83).step_by(4) {
            s.post(x, 20, 2, 24, STEEL);
        }
        s.post(61, 28, 22, 3, VOID);
        s.span(61, 29, 22, ORE);
    }
    equipment::paint(s, venue.station);
    lamp(s, 84, 20);
    lamp(s, 12, 41);
    lamp(s, 149, 33);
    rails(s);
    let colors = [VOID, IRON, if stope { 0xac7251 } else { gleam }, 0xc2b299];
    s.bank(124, 54, 36, Shore::Rock, colors);
    s.bank(40, 93, 54, Shore::Rock, colors);
    plate(s, level);
}
