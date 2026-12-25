//! Machinery and shoreline details on the blocked cells of the works.
//! Keep all switches, movable spans and actor sockets on the native floor.
use super::{BRASS, GOLD, ICE, INK, IRON, Plate, STEEL, Tile, WHITE};

const SHADE: u32 = 0x091327;
const SLATE: u32 = 0x24344e;
const RUST: u32 = 0x884637;
const OCHRE: u32 = 0xe2924e;
const COPPER: u32 = 0xffcc80;
const AQUA: u32 = 0x1992ab;
const DEEP: u32 = 0x105174;
const MOSS: u32 = 0x346a54;
const REED: u32 = 0x86b760;
const LEAF: u32 = 0xd6da77;

pub(super) fn landing() -> Vec<Tile> {
    let mut out = motor();
    // Flush brass lane markings where the service bridges meet the deck.
    for (x, y, heading) in [
        (18, 25, 0),
        (21, 23, 1),
        (26, 24, 2),
        (22, 12, 2),
        (35, 8, 1),
    ] {
        out.extend(pointer(x, y, heading));
    }
    // Chain hoists either side of the freight cage. The north end
    // of each chain disappears behind the winch.
    for (x, y, reverse) in [(16, 30, false), (24, 30, true), (12, 2, true)] {
        out.extend(hoist(x, y, reverse));
    }
    for (x, y) in [
        (19, 29),
        (22, 29),
        (34, 6),
        (36, 6),
        (2, 1),
        (4, 1),
        (20, 1),
        (22, 1),
        (38, 1),
        (40, 1),
    ] {
        out.extend(lamp(x, y));
    }
    for (x, y) in [
        (6, 4),
        (11, 4),
        (7, 11),
        (7, 13),
        (5, 22),
        (9, 19),
        (16, 17),
        (11, 23),
        (19, 21),
        (20, 17),
        (22, 18),
        (28, 17),
        (30, 20),
        (36, 23),
        (15, 28),
        (9, 31),
        (25, 15),
        (38, 11),
        (29, 25),
    ] {
        out.extend(ripples(x, y));
    }
    out
}

fn pointer(x: i32, y: i32, heading: u8) -> Vec<Tile> {
    let mut b = Plate::new(x * 32 + 8, y * 32 + 8, 2, 2);
    for n in 0..7 {
        for v in [1, 8] {
            for side in [7 - n, 8 + n] {
                let (x, y) = match heading {
                    0 => (v + n, side),
                    1 => (side, v + n),
                    _ => (14 - v - n, side),
                };
                b.fill(x, y, 2, 2, BRASS);
                b.dot(x, y, COPPER);
            }
        }
    }
    trim(b)
}
fn trim(b: Plate) -> Vec<Tile> {
    b.tiles
        .into_iter()
        .filter(|t| t.pixels.iter().any(|p| p[3] != 0))
        .collect()
}

fn disc(b: &mut Plate, x: usize, y: usize, r: i32, color: u32) {
    for v in -r..=r {
        let mut w = r;
        while w * w + v * v > r * r + r / 2 {
            w -= 1;
        }
        b.fill(
            x - w as usize,
            (y as i32 + v) as usize,
            (2 * w + 1) as usize,
            1,
            color,
        );
    }
}

// An iron volute, brass inspection ring and eight curved blades. The
// horizontal shafts couple to the paired banks on either side.
fn motor() -> Vec<Tile> {
    let mut b = Plate::new(34 * 32, 13 * 32, 24, 12);
    b.fill(0, 0, 192, 96, SHADE);
    for y in [1, 84] {
        b.fill(0, y, 192, 11, SLATE);
        b.fill(0, y + 1, 192, 3, STEEL);
        for x in (4..188).step_by(16) {
            b.fill(x, y + 5, 3, 3, INK);
            b.dot(x, y + 5, WHITE);
        }
    }
    for y in [15, 65] {
        b.fill(0, y, 192, 15, RUST);
        b.fill(0, y + 2, 192, 7, OCHRE);
        b.fill(0, y + 3, 192, 2, COPPER);
        for x in [4, 46, 138, 180] {
            b.fill(x, y - 3, 8, 21, IRON);
            b.fill(x + 1, y - 1, 3, 17, STEEL);
            b.fill(x + 1, y + 2, 3, 3, WHITE);
        }
    }
    b.fill(0, 31, 192, 34, SLATE);
    b.fill(0, 35, 192, 21, STEEL);
    b.fill(0, 37, 192, 5, WHITE);
    for x in [8, 134] {
        b.fill(x, 24, 50, 48, INK);
        for k in (x + 3..x + 48).step_by(6) {
            b.fill(k, 25, 5, 45, RUST);
            b.fill(k, 27, 3, 31, BRASS);
            b.fill(k, 30, 4, 10, GOLD);
            b.fill(k, 31, 3, 3, WHITE);
            b.fill(k, 62, 5, 3, OCHRE);
        }
        for k in [x, x + 42] {
            b.fill(k, 20, 8, 56, SLATE);
            b.fill(k + 1, 23, 5, 47, STEEL);
            b.fill(k + 2, 28, 3, 10, WHITE);
        }
    }
    for (r, color) in [
        (47, SHADE),
        (45, STEEL),
        (43, SLATE),
        (41, IRON),
        (38, INK),
        (36, BRASS),
        (34, COPPER),
        (32, INK),
        (30, DEEP),
    ] {
        disc(&mut b, 96, 47, r, color);
    }
    for v in -30i32..=30 {
        for u in -30i32..=30 {
            let d = u * u + v * v;
            if d > 900 {
                continue;
            }
            let (a, bx) = if u.abs() >= v.abs() {
                (u.abs(), v * u.signum())
            } else {
                (v.abs(), -u * v.signum())
            };
            let side = if bx < 0 { bx + a } else { bx };
            let bend = (side + (d / 55)).rem_euclid(a.max(1)) * 16 / a.max(1);
            let color = match bend {
                0..=1 => WHITE,
                2..=4 => ICE,
                5..=8 => AQUA,
                9..=11 => DEEP,
                _ => SHADE,
            };
            b.dot((96 + u) as usize, (47 + v) as usize, color);
        }
    }
    for (x, y) in [
        (96, 7),
        (116, 12),
        (131, 27),
        (136, 47),
        (131, 67),
        (116, 82),
        (96, 87),
        (76, 82),
        (61, 67),
        (56, 47),
        (61, 27),
        (76, 12),
    ] {
        disc(&mut b, x, y, 3, INK);
        disc(&mut b, x, y, 2, STEEL);
        b.fill(x - 1, y - 1, 2, 1, WHITE);
    }
    for (r, color) in [(11, INK), (9, COPPER), (7, BRASS), (5, RUST), (3, STEEL)] {
        disc(&mut b, 96, 47, r, color);
    }
    trim(b)
}

fn lamp(x: i32, y: i32) -> Vec<Tile> {
    let mut b = Plate::new(x * 32 + 8, y * 32, 2, 4);
    b.fill(0, 0, 16, 32, SHADE);
    b.fill(1, 1, 14, 28, IRON);
    b.fill(2, 2, 12, 3, STEEL);
    b.fill(3, 6, 10, 16, RUST);
    b.fill(4, 7, 8, 12, GOLD);
    b.fill(6, 8, 4, 9, WHITE);
    for v in [9, 15, 23, 27] {
        b.fill(1, v, 14, 1, INK);
    }
    trim(b)
}

fn hoist(x: i32, y: i32, reverse: bool) -> Vec<Tile> {
    let mut b = Plate::new(x * 32, y * 32, 12, 12);
    let pivot = if reverse { 78 } else { 16 };
    let chain = 94 - pivot;
    b.fill(pivot - 9, 5, 18, 90, INK);
    for x in [pivot - 7, pivot + 4] {
        b.fill(x, 5, 4, 85, BRASS);
        b.fill(x, 6, 1, 85, GOLD);
    }
    for n in 0..=60 {
        let u = if reverse { pivot - n } else { pivot + n };
        b.fill(u, 17 + (60 - n) * 2 / 3, 3, 7, RUST);
        b.fill(u, 18 + (60 - n) * 2 / 3, 2, 2, GOLD);
    }
    b.fill(4, 6, 88, 14, INK);
    b.fill(5, 7, 86, 2, GOLD);
    b.fill(5, 16, 86, 3, BRASS);
    for i in 0..7 {
        for n in 0..6 {
            b.fill(i * 12 + 5 + n, 10 + n, 2, 1, OCHRE);
            b.fill(i * 12 + 15 - n, 10 + n, 2, 1, OCHRE);
        }
    }
    for x in [pivot, chain] {
        disc(&mut b, x, 13, 10, SHADE);
        disc(&mut b, x, 13, 8, STEEL);
        disc(&mut b, x, 13, 5, IRON);
        disc(&mut b, x, 13, 3, BRASS);
    }
    for v in (23..53).step_by(5) {
        b.fill(chain - 2, v, 5, 5, INK);
        b.fill(chain - 1, v, 2, 4, STEEL);
        b.dot(chain, v, WHITE);
    }
    b.fill(chain - 13, 53, 26, 22, INK);
    b.fill(chain - 12, 54, 24, 18, RUST);
    for a in 0..3 {
        b.fill(chain - 11 + 8 * a, 55, 6, 15, OCHRE);
    }
    b.tread(chain - 12, 55, 24);
    b.fill(chain - 12, 66, 24, 3, SLATE);
    // The crane runs on a braced track rather than resting on the void.
    b.fill(0, 85, 96, 11, SHADE);
    b.fill(0, 86, 96, 4, IRON);
    b.fill(0, 86, 96, 1, STEEL);
    for n in (2..96).step_by(12) {
        b.fill(n, 86, 5, 10, SLATE);
        b.fill(n + 1, 86, 3, 2, STEEL);
    }
    for x in [pivot - 8, pivot + 8] {
        disc(&mut b, x, 89, 5, SHADE);
        disc(&mut b, x, 89, 3, STEEL);
    }
    b.fill(pivot - 13, 83, 26, 6, IRON);
    b.tread(pivot - 12, 84, 24);
    trim(b)
}

fn ripples(x: i32, y: i32) -> Vec<Tile> {
    let mut b = Plate::new(x * 32, y * 32, 4, 4);
    for (u, v, w) in [
        (2, 12, 8),
        (9, 11, 9),
        (18, 12, 4),
        (14, 22, 11),
        (23, 21, 5),
    ] {
        b.fill(u, v + 1, w, 1, DEEP);
        b.fill(u, v, w, 1, AQUA);
    }
    b.fill(7, 11, 4, 1, ICE);
    b.fill(19, 22, 4, 1, ICE);
    trim(b)
}

pub(super) fn crossing() -> Vec<Tile> {
    let mut out = wheelhouse();
    for (x, y, heading) in [(21, 30, 0), (24, 30, 1), (27, 30, 2)] {
        out.extend(pointer(x, y, heading));
    }
    let mut shaft = Plate::new(13 * 32, 19 * 32, 5, 4);
    shaft.fill(0, 4, 40, 16, INK);
    shaft.fill(0, 6, 40, 12, RUST);
    shaft.fill(0, 7, 40, 5, BRASS);
    shaft.fill(0, 7, 40, 1, GOLD);
    for u in [5, 27] {
        shaft.fill(u, 1, 6, 22, SLATE);
        shaft.fill(u + 1, 2, 3, 17, STEEL);
    }
    out.extend(trim(shaft));
    for (x, y, w) in [(6, 6, 3), (10, 6, 3), (22, 3, 5), (35, 3, 3), (42, 7, 4)] {
        out.extend(arch(x, y, w));
    }
    for (x, y) in [
        (6, 18),
        (10, 19),
        (11, 23),
        (14, 26),
        (4, 26),
        (7, 25),
        (6, 30),
        (9, 33),
        (14, 31),
        (20, 25),
        (20, 26),
        (28, 24),
        (29, 28),
        (33, 28),
        (37, 24),
        (38, 26),
        (37, 21),
        (41, 19),
        (46, 21),
        (44, 24),
        (39, 29),
        (36, 31),
        (29, 33),
        (28, 35),
        (20, 34),
        (5, 13),
        (9, 7),
        (17, 9),
        (29, 7),
        (34, 13),
        (41, 10),
        (38, 8),
        (44, 31),
        (34, 34),
        (15, 16),
    ] {
        out.extend(lilies(x, y));
    }
    for (x, y) in [
        (2, 16),
        (5, 11),
        (7, 19),
        (10, 22),
        (7, 28),
        (5, 33),
        (15, 31),
        (17, 28),
        (21, 24),
        (23, 26),
        (25, 23),
        (27, 28),
        (33, 32),
        (39, 31),
        (37, 23),
        (40, 17),
        (41, 7),
        (34, 15),
        (46, 12),
        (41, 26),
    ] {
        out.extend(ripples(x, y));
    }
    out
}

// Iron rails cut into the old granite spillway. Each head of water
// starts under a lintel, with hanging moss along the wet seams.
fn arch(x: i32, y: i32, w: usize) -> Vec<Tile> {
    let mut b = Plate::new(x * 32, y * 32 - 48, w * 4, 8);
    let span = w * 32;
    for step in 0..4 {
        let trim = 24 - step * 6;
        let v = step * 11;
        b.fill(trim, v, span - 2 * trim, 16, INK);
        for u in (trim + 2..span - trim - 3).step_by(16) {
            let n = 14.min(span - u - trim - 1);
            b.fill(u, v + 1, n, 10, IRON);
            b.fill(u, v + 1, n, 2, STEEL);
            b.fill(u, v + 4, n / 2, 4, SLATE);
        }
    }
    for i in 0..span {
        let distance = i.min(span - i - 1);
        let lower = if distance < 5 {
            64
        } else if distance < 14 {
            58
        } else if distance < 23 {
            52
        } else {
            47
        };
        b.fill(i, 44, 1, lower - 44, INK);
        if distance < 23 {
            b.fill(i, 45, 1, lower - 45, IRON);
        }
        if distance == 2 || distance == 10 {
            b.fill(i, 45, 1, lower - 45, STEEL);
        }
    }
    for v in 0..12 {
        let d = v.min(11 - v);
        b.fill(span / 2 - d * 2 - 2, 12 + 2 * v, d * 4 + 4, 2, SHADE);
        b.fill(
            span / 2 - d * 2 - 1,
            12 + 2 * v,
            d * 4 + 2,
            1,
            if v < 6 { GOLD } else { RUST },
        );
    }
    b.fill(span / 2 - 3, 21, 6, 5, ICE);
    for i in (6..span - 3).step_by(7) {
        let h = (i * 3 + w * 11) % 13 + 4;
        let rise = if i.min(span - i) < 24 { 34 } else { 8 };
        b.fill(i - 2, rise, 5, 5, MOSS);
        b.fill(i - 1, rise + 3, 2, h, MOSS);
        b.fill(i + 1, rise + 1, 3, 2, REED);
        b.fill(i - 2, rise + h - 1, 2, 2, REED);
    }
    trim(b)
}

fn lilies(x: i32, y: i32) -> Vec<Tile> {
    let mut b = Plate::new(x * 32, y * 32, 4, 4);
    for (cx, cy, r) in [(9i32, 10i32, 6i32), (22, 18, 7), (11, 24, 4)] {
        for v in -r..=r {
            let width = r - v.abs() / 2;
            let u = (cx - width) as usize;
            let j = (cy + v / 2) as usize;
            let n = (width * 2) as usize;
            b.fill(u, j + 2, n, 1, DEEP);
            b.fill(u, j, n, 1, if v < 0 { REED } else { MOSS });
            b.fill(cx as usize, j, 1, 1, if v <= 0 { MOSS } else { LEAF });
        }
    }
    if (x + y) % 3 == 0 {
        b.fill(17, 13, 9, 3, WHITE);
        b.fill(20, 10, 3, 6, WHITE);
        b.fill(19, 14, 5, 2, GOLD);
    }
    trim(b)
}

fn wheelhouse() -> Vec<Tile> {
    let mut b = Plate::new(14 * 32, 18 * 32, 12, 12);
    for u in [1, 83] {
        b.fill(u, 7, 12, 73, SHADE);
        b.fill(u + 2, 9, 8, 69, SLATE);
        b.fill(u + 3, 9, 1, 66, STEEL);
    }
    for dy in [9, 64] {
        b.fill(0, dy, 96, 10, INK);
        b.fill(1, dy + 1, 94, 6, IRON);
        b.fill(1, dy + 1, 94, 1, STEEL);
        for x in [5, 88] {
            b.fill(x, dy + 2, 3, 3, GOLD);
        }
    }
    for i in 0..32 {
        b.fill(i * 3, 28, 2, 46, DEEP);
        b.fill(i * 3, 28, 1, 14 + i % 4 * 6, AQUA);
    }
    b.fill(0, 71, 96, 10, SLATE);
    b.fill(0, 73, 96, 3, STEEL);
    for n in 0..12 {
        let dx = (n * 13) % 89;
        b.fill(dx, 81 + n % 6, 7, 2, AQUA);
        b.fill(dx + 1, 80 + n % 6, 4, 1, ICE);
    }
    for (r, color) in [
        (42, INK),
        (40, RUST),
        (37, OCHRE),
        (35, INK),
        (32, AQUA),
        (30, DEEP),
    ] {
        disc(&mut b, 47, 42, r, color);
    }
    for offset in -32i32..=32 {
        for (u, v) in [
            (offset, 0),
            (0, offset),
            (offset * 7 / 10, offset * 7 / 10),
            (-offset * 7 / 10, offset * 7 / 10),
        ] {
            let x = (47 + u) as usize;
            let y = (42 + v) as usize;
            b.fill(x - 3, y - 3, 7, 7, RUST);
        }
    }
    for offset in -32i32..=32 {
        for (u, v) in [
            (offset, 0),
            (0, offset),
            (offset * 7 / 10, offset * 7 / 10),
            (-offset * 7 / 10, offset * 7 / 10),
        ] {
            let x = (47 + u) as usize;
            let y = (42 + v) as usize;
            b.fill(x - 1, y - 2, 3, 3, OCHRE);
            b.dot(x, y - 2, COPPER);
        }
    }
    for (x, y) in [
        (47, 5),
        (73, 16),
        (84, 42),
        (73, 68),
        (47, 79),
        (21, 68),
        (10, 42),
        (21, 16),
    ] {
        disc(&mut b, x, y, 5, RUST);
        disc(&mut b, x, y, 3, GOLD);
        b.dot(x, y, WHITE);
    }
    for (r, color) in [(12, INK), (10, STEEL), (7, IRON), (5, BRASS), (3, GOLD)] {
        disc(&mut b, 47, 42, r, color);
    }
    trim(b)
}
