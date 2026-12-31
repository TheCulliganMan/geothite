//! Moorings sit alongside existing walkable docks. Fishing tackle points
//! away from the gangway and the mooring line follows the skiff's bow.
use super::landscape::variation;
use super::scenery::{Field, Pen, Point, Window};

const DARK: u32 = 0x293343;
const OAK: u32 = 0x93563e;
const HONEY: u32 = 0xf4b561;
const SUN: u32 = 0xffe6a0;
const FOAM: u32 = 0xcefff5;

pub(super) struct Dock {
    post: Point,
    float: Point,
    boat: Option<Point>,
    canoe: bool,
    accent: u32,
    seed: usize,
}

// The skiff's boarding side is a visual overlap only. Underneath the boat
// every square must remain open water for a swimmer or the player's canoe.
pub(super) fn docks(field: &Field<'_>, window: Window, put: &mut Pen<'_>) -> Vec<Dock> {
    let mut docks = Vec::new();
    let mut add = |[x, y]: Point, id, span, cast: Point, mooring: Option<Point>, accent| {
        if field.block(x, y) != Some(id)
            || field.cell(x, y) != Some("FLOOR")
            || field.cell(cast[0], cast[1]) != Some("WATER")
            || !window.sees([x * 16 - 102, y * 16 - 76], 208, 166)
        {
            return;
        }
        let post = [x * 16 + 8, y * 16 + 10];
        let float = cast.map(|v| v * 16 + 8);
        let boat = mooring.filter(|&[bx, by]| {
            (bx - 1..=bx + 1).all(|u| {
                (by - 1..=by + 1).all(|v| field.cell(u, v) == Some("WATER") && !field.reserved(u, v))
            })
        }).map(|p| p.map(|v| v * 16 + 8));
        // Add a damp stringer and brass nailheads along the fishing edge,
        // leaving the pack's own boarding planks and access faces visible.
        for n in 0..span {
            let u = x + n;
            if field.cell(u, y) != Some("FLOOR") || field.cell(u, y + 1) != Some("WATER") {
                break;
            }
            for i in 0..16 {
                let tx = u * 16 + i;
                let ty = (y + 1) * 16;
                put(tx, ty - 3, SUN, 224);
                put(tx, ty - 2, if i == 3 || i == 12 { DARK } else { OAK }, 241);
                put(tx, ty - 1, DARK, 240);
                put(tx, ty, 0x21476a, 139);
                if i > 4 && i < 12 {
                    put(tx, ty + 1, 0x21476a, 95);
                }
            }
        }
        // Low cleat with a three-strand coil, off the walking centerline.
        for (dy, width, color) in [(2, 10, DARK), (1, 8, OAK), (0, 8, DARK), (-1, 10, HONEY),
            (-2, 9, SUN), (-3, 7, DARK)] {
            for dx in 0..width {
                put(post[0] + dx - width / 2, post[1] + dy, color, 255);
            }
        }
        docks.push(Dock {
            post,
            float,
            boat,
            canoe: field.map.map_name == "MnBoundaryWaters",
            accent,
            seed: variation(x, y),
        });
    };
    match (field.map.map_name.as_str(), field.tileset.tileset_id.as_str()) {
        ("MnLeechLake", "mn_headwaters") => add([38, 21], 0x88, 4, [36, 24], Some([40, 23]), 0xe35735),
        ("MnMilleLacs", "mn_headwaters") => add([25, 23], 0x88, 5, [23, 26], Some([28, 25]), 0x289779),
        ("MnDetroitLakes", "mn_detroit_lakes_glacier_rail") => {
            add([18, 29], 0x8b, 10, [16, 31], Some([21, 31]), 0xe95c44)
        }
        ("MnBrainerd", "mn_outdoor_johto_stairs") => add([47, 14], 0x87, 0, [44, 15], Some([50, 14]), 0x4a80d4),
        ("MnR15C00R00", "mn_shiner_narrows") => add([35, 15], 0x8b, 7, [33, 18], Some([38, 17]), 0xd84842),
        ("MnBoundaryWaters", "mn_boundary_safari") => {
            add([15, 17], 0x86, 8, [12, 19], Some([18, 14]), 0xcd3c32);
            add([90, 13], 0x85, 11, [89, 16], Some([87, 14]), 0xcd3c32);
        }
        ("MnDuluth", "mn_duluth_expanded") => {
            // Cast from the same post into the eastern gap when the
            // North Bell is alongside. Keep the skiff off its bow.
            if field.block(33, 85) == Some(0x1a) {
                add([56, 76], 0x96, 0, [60, 76], Some([59, 74]), 0xf16d34);
            } else {
                add([56, 76], 0x96, 0, [55, 80], Some([59, 79]), 0xf16d34);
            }
            add([72, 82], 0x96, 0, [71, 86], Some([75, 85]), 0x388c8a);
        }
        _ => {}
    }
    docks
}

fn ripple([x, y]: Point, age: usize, radius: i32, put: &mut Pen<'_>) {
    let step = (age % 15) as i32;
    let a = (15 - step) as u8 * 13;
    let width = radius + step / 2;
    for u in -width..=width {
        let h = (width * width - u * u).isqrt() / 3;
        if (u + step) % 7 != 0 {
            put(x + u, y + h, FOAM, a);
        }
        if u.abs() > radius / 2 {
            put(x + u, y - h, 0x60ebed, a);
        }
    }
}

fn cord([x, y]: Point, [a, b]: Point, sag: i32, ink: u32, pen: &mut Pen<'_>) {
    let len = (a - x).abs().max((b - y).abs()).max(1);
    for i in 0..=len {
        let bend = 4 * sag * i * (len - i) / (len * len);
        pen(x + i * (a - x) / len, y + i * (b - y) / len + bend, ink, 218);
    }
}

impl Dock {
    pub(super) fn paint(&self, tick: usize, window: Window, put: &mut Pen<'_>) {
        let mut paint = |x, y, c, a| put(x, y, window.tint(c), a);
        let phase = tick + self.seed;
        let [x, y] = self.post;
        let [u, v] = self.float;
        let dir = (u - x).signum();
        let bob = [0, 1, 1, 0, 0, -1, -1, 0][phase / 2 % 8];
        let bite = match phase % 65 {
            0 | 5 | 8 => 2,
            1..=3 => 4,
            _ => 0,
        };
        let fx = u + [0, 1, 2, 2, 1, 0, -1, -1][phase / 5 % 8];
        let fy = v + bob + bite;
        if let Some([bx, by]) = self.boat {
            let bx = bx + [0, 1, 1, 1, 0, -1, -1, -1][phase / 4 % 8];
            let by = by + [1, 1, 0, 0, -1, -1, 0, 0][phase / 2 % 8];
            if self.canoe {
                let end = (x - bx).signum() * 18;
                ripple([bx, by + 3], phase, 18, &mut paint);
                cord([x, y], [bx + end, by - 3], 3, DARK, &mut paint);
                canoe([bx, by], self.accent, &mut paint);
            } else {
                ripple([bx, by + 3], phase, 13, &mut paint);
                cord([x, y], [bx - 15, by - 3], 4, DARK, &mut paint);
                skiff([bx, by], self.accent, &mut paint);
            }
        }
        let tip = [x + dir * 16, y - 12 + bite];
        cord([x, y], tip, -2, DARK, &mut paint);
        cord([x, y - 1], [tip[0], tip[1] - 1], -2, HONEY, &mut paint);
        cord(tip, [fx, fy], 4 - bite, 0xe2ffed, &mut paint);
        ripple([fx, fy], phase, 2, &mut paint);
        if phase % 65 < 15 {
            ripple([fx, fy], phase % 65, 5, &mut paint);
        }
        for (i, (w, c)) in [(1, DARK), (3, 0xfb4635), (5, 0xfb4635), (5, FOAM), (3, DARK)]
            .into_iter().enumerate()
        {
            if (i as i32) < 5 - bite {
                for du in -w / 2..=w / 2 {
                    paint(fx + du, fy - 4 + i as i32, c, 255);
                }
            }
        }
    }
}

// Two raised stems, ash rails, a woven seat and a beavertail paddle.
fn canoe([x, y]: Point, accent: u32, put: &mut Pen<'_>) {
    for dx in -19_i32..=19 {
        let u = dx.abs();
        let beam = 4 - (u * u + 32) / 94;
        let rise = (u / 13) + (u / 16) + 2 * (u / 18);
        let top = y - beam - 2 - rise;
        let rail = y + beam - 2 - rise;
        let keel = rail + if u < 17 { 4 } else { 3 };
        let column = x + dx;
        put(column, keel + 1, 0x153659, 146);
        put(column, keel, DARK, 255);
        for v in top..keel {
            let ink = if v == top || u == 19 {
                DARK
            } else if v == top + 1 || v == rail {
                SUN
            } else if v == rail + 1 || u > 14 {
                0x773036
            } else if v > rail {
                accent
            } else if u < 2 || dx == 9 {
                HONEY
            } else if dx.rem_euclid(4) == 0 {
                OAK
            } else {
                0x60332b
            };
            put(column, v, ink, 255);
        }
    }
    for dx in -9..=9 {
        let v = y - 6 + (dx + 9) / 3;
        put(x + dx, v, DARK, 255);
        put(x + dx, v - 1, SUN, 255);
        if dx > 3 {
            put(x + dx, v, HONEY, 255);
            put(x + dx, v + 1, OAK, 255);
        }
    }
}

fn skiff([x, y]: Point, accent: u32, put: &mut Pen<'_>) {
    // Slightly flared stern, lapstrake hull, two seats and a raised outboard.
    for (row, line) in [
        "         #####################    ",
        "     ####sssssssssssssssssssso#   ",
        "   ##sssobbbttbbbbbbbbttbbbbbo#   ",
        " ##ssobbbbbbttbbbbbbbbttbbbbbo####",
        "#ssoooooooootttoooooootttooooo#mm#",
        "#sssssssssssssssssssssssssssss#mm#",
        "#rrrrrrrrrrrrrrrrrrrrrrrrrrrrr####",
        " #rrrrrrrrrrrrrrrrrrrrrrrrrrrr#mm#",
        "  ##ssssssssssssssssssssssssss#mm#",
        "    ###rrrrrrrrrrrrrrrrrrrrrr#####",
        "       ######################  ## ",
        "          .................       ",
    ].iter().enumerate() {
        for (col, p) in line.bytes().enumerate() {
            let ink = match p {
                b'#' => DARK,
                b's' => SUN,
                b'r' => accent,
                b'o' => OAK,
                b't' => HONEY,
                b'b' => 0x663f38,
                b'm' => 0x8ea5af,
                b'.' => 0x1d5670,
                _ => continue,
            };
            put(x - 17 + col as i32, y - 7 + row as i32, ink, 255);
        }
    }
    for i in 0..18 {
        put(x - 8 + i, y - 6 + i / 2, DARK, 247);
        put(x - 8 + i, y - 7 + i / 2, SUN, 255);
    }
    for i in 0..6 {
        put(x + 8 + i, y + 1 + i / 2, HONEY, 255);
        put(x + 8 + i, y + 2 + i / 2, OAK, 255);
    }
}
