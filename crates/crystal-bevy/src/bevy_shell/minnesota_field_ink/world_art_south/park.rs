//! River Park's composed grounds: ashlar walks, a contiguous low rose border
//! and pale limestone coping following the actual park pool's water edge.
use super::{Art, BattleTransitionTile, Palette, Role, landscape};

const STONE: Palette = [
    [242, 231, 201],
    [217, 199, 166],
    [186, 169, 143],
    [132, 132, 119],
];
const SNOW_STONE: Palette = [
    [229, 241, 248],
    [209, 224, 234],
    [181, 204, 219],
    [133, 161, 186],
];
const BED: Palette = [
    [148, 208, 148],
    [217, 197, 157],
    [51, 108, 76],
    [194, 70, 98],
];
const SNOW_BED: Palette = [
    [237, 248, 253],
    [208, 224, 231],
    [196, 218, 226],
    [142, 158, 155],
];
pub(super) fn draw(
    a: &Art<'_>,
    x: i32,
    y: i32,
    b: u16,
    g: u8,
    animated: bool,
    t: &mut BattleTransitionTile,
) -> bool {
    if a.block(x, y).is_none() {
        return false;
    }
    let bx = x.div_euclid(4);
    let by = y.div_euclid(4);
    // The bronze compass medallions, path arrows and old wood crossings
    // remain their specific original drawings. The rest of the promenade
    // now uses one joined approach rather than individual diamond tiles.
    let landmark = b == 1
        && (matches!(
            (bx, by),
            (12..=16, 9) | (12 | 16, 5) | (2 | 11 | 17 | 25, 9)
        ));
    if landmark {
        return false;
    }
    if b == 6 && (bx, by) != (6, 14) && a.role(b, x, y) == Role::Wall {
        hedges(a, x, y, t);
        return true;
    }
    // A pool corner contains one dry paving glyph outside the coping.
    // The square is blocked by the pool, so the floor pass misses it.
    if g == 0
        && !animated
        && t.priority_from_row.is_none()
        && matches!(
            (b, x.rem_euclid(4), y.rem_euclid(4)),
            (8, 0, 0) | (9, 3, 0) | (0x0c, 0, 3) | (0x0d, 3, 3)
        )
        && a.role(b, x, y) == Role::Wall
        && a.glyph(x, y) == Some(g)
    {
        slabs(a, x, y, t);
        return true;
    }
    if g == 0x15
        && matches!(b, 8 | 9 | 0x0c | 0x0d | 0x41 | 0x42 | 0x44 | 0x45)
        && a.role(b, x, y) == Role::Wall
    {
        coping(a, x, y, t);
        return true;
    }
    if !animated
        && b == 0x14
        && bx == 2
        && (13..=14).contains(&by)
        && x < 10
        && a.role(b, x, y) == Role::Wall
        && g == if x == 8 { 5 } else { [0x1b, 0x43, 0x43, 0x53][y as usize % 4] }
    {
        rose_rail(a, x, y, t);
        return true;
    }
    // Both the public rose beds and the small raised beds use the
    // same blossoms. Carry the soil colour across the spaces between
    // them. Corner posts, bricks and walking lanes have separate art.
    let bed = matches!(b, 0x1c..=0x1e | 0x20..=0x22 | 0x24..=0x26)
        || ((0x6d..=0x72).contains(&b) && a.role(b, x, y) == Role::Wall);
    if bed && matches!(g, 1 | 3) && a.glyph(x, y) == Some(g) {
        formal_rose(a, x, y, g == 3, t);
        return true;
    }
    // The exact source benches have alternating 0/1 slats and 3 outline.
    // Keep their entire silhouette and the walkable backing. Only the
    // upper and seat slats catch snow; steel/timber legs stay legible.
    if a.snow && b==0x0e && y.rem_euclid(4)<3
        && g==0x07+(y.rem_euclid(4)*16+x.rem_euclid(4))as u8 {
        t.palette=a.light.illuminate(if y.rem_euclid(4)<2 {[[237,247,251],[199,216,223],[142,121,105],[75,68,70]]}
            else {[[235,246,251],[182,164,140],[138,112,90],[64,58,63]]});return true;
    }
    if a.snow && (0x6d..=0x72).contains(&b) && g==0x58 && a.role(b,x,y)==Role::Wall {
        t.palette=a.light.illuminate([[235,246,250],[219,231,236],[161,146,132],[76,73,75]]);return true;
    }
    if animated || t.priority_from_row.is_some() || a.role(b, x, y) != Role::Floor {
        return false;
    }
    // A bench, pool notice or sign uses only part of its drawing.
    // Continue the promenade across the uncovered paving, including
    // winter. Keep the sign and its legs in their original inks.
    if matches!(g, 0x00 | 0x06 | 0x16)
        && matches!(b, 1 | 0x0e | 0x0f | 0x15 | 0x2f | 0x40 | 0x43 | 0x6d..=0x72)
    {
        slabs(a, x, y, t);
        return true;
    }
    if (matches!(b, 2 | 4 | 5 | 0x19 | 0x67..=0x69 | 0x6c) && matches!(g, 1 | 2)) {
        lawn(a, x, y, t);
        return true;
    }
    false
}
// Four cast panels in the shaded west corner. Carry the upper rail
// continuously through the joints, with one gilded post per panel.
fn rose_rail(a: &Art<'_>, x: i32, y: i32, tile: &mut BattleTransitionTile) {
    const PANEL: [&[u8; 16]; 16] = [
        b"0000031230320000",
        b"0000031233320000",
        b"0000031231320000",
        b"0000031330320000",
        b"0000333333320000",
        b"0003111111132000",
        b"0003122222132000",
        b"0003121122132000",
        b"0000312221322000",
        b"0000333333322000",
        b"0000031233220000",
        b"0000031330320000",
        b"0000031231320000",
        b"0000031233320000",
        b"0000031230320000",
        b"0000031230320000",
    ];
    tile.palette = a.light.illuminate(if a.snow {
        [[211, 231, 240], [244, 250, 255], [127, 155, 176], [51, 73, 85]]
    } else {
        [[148, 208, 148], [255, 207, 114], [66, 138, 115], [37, 63, 67]]
    });
    let u = x.rem_euclid(2) as usize * 8;
    let v = y.rem_euclid(2) as usize * 8;
    tile.indices = std::array::from_fn(|i| PANEL[v + i / 8][u + i % 8] - b'0');
}

fn slabs(a: &Art<'_>, x: i32, y: i32, t: &mut BattleTransitionTile) {
    t.palette = a.light.illuminate(if a.snow { SNOW_STONE } else { STONE });
    for (i, p) in t.indices.iter_mut().enumerate() {
        let px = x * 8 + (i % 8) as i32;
        let py = y * 8 + (i / 8) as i32;
        let course = py.div_euclid(12);
        let joint = (px + if course % 2 == 0 { 0 } else { 9 }).rem_euclid(18);
        let row = py.rem_euclid(12);
        let main = y.div_euclid(4) == 9;
        // Paired narrow stone bands frame the promenade. No square tile
        // stickers: the lines run horizontally through each adjoining block.
        let border = main && matches!(py.rem_euclid(32), 4 | 27);
        let seam = if a.snow {
            row == 0 && px.rem_euclid(24) < 18
        } else {
            row == 0 || joint == 0
        };
        let n = landscape::variation(px.div_euclid(3), py.div_euclid(2));
        *p = if border {
            2
        } else if seam {
            1
        } else if !a.snow && (row == 11 || joint == 17) && n % 5 != 0 {
            2
        } else if n % 61 == 0 {
            1
        } else {
            0
        };
    }
}
fn lawn(a: &Art<'_>, x: i32, y: i32, t: &mut BattleTransitionTile) {
    let palette = if a.snow {
        [
            [235, 246, 252],
            [223, 239, 247],
            [201, 225, 232],
            [172, 200, 211],
        ]
    } else {
        [
            [148, 208, 148],
            [141, 201, 141],
            [131, 190, 132],
            [177, 220, 155],
        ]
    };
    t.palette = a.light.illuminate(palette);
    for (i, p) in t.indices.iter_mut().enumerate() {
        let px = x * 8 + (i % 8) as i32;
        let py = y * 8 + (i / 8) as i32;
        // Long gentle mower lanes run through a whole lawn.
        let lane = (px + py.div_euclid(48)).div_euclid(20).rem_euclid(2);
        let n = landscape::variation(px.div_euclid(2), py.div_euclid(2));
        *p = if n % 53 == 0 {
            if a.snow { 2 } else { 3 }
        } else {
            lane as u8
        };
    }
}
fn hedges(a: &Art<'_>, x: i32, y: i32, t: &mut BattleTransitionTile) {
    t.palette = a.light.illuminate(if a.snow { SNOW_BED } else { BED });
    let same = |dx: i32, dy: i32| a.block(x + dx * 4, y + dy * 4) == Some(6);
    let exposed = [!same(0, -1), !same(1, 0), !same(0, 1), !same(-1, 0)];
    for (i, p) in t.indices.iter_mut().enumerate() {
        let u = x.rem_euclid(4) * 8 + (i % 8) as i32;
        let v = y.rem_euclid(4) * 8 + (i / 8) as i32;
        let px = x * 8 + (i % 8) as i32;
        let py = y * 8 + (i / 8) as i32;
        let d = [v, 31 - u, 31 - v, u]
            .into_iter()
            .zip(exposed)
            .filter_map(|(d, e)| e.then_some(d))
            .min()
            .unwrap_or(16);
        let corners = [(u, v), (31 - u, v), (31 - u, 31 - v), (u, 31 - v)];
        let mut depth = d;
        for j in 0..4 {
            let (a, b) = corners[j];
            if exposed[j] && exposed[(j + 3) % 4] && a < 8 && b < 8 {
                let radius2 = (8 - a).pow(2) + (8 - b).pow(2);
                depth = depth.min(if radius2 > 64 {
                    0
                } else if radius2 > 36 {
                    3
                } else {
                    6
                });
            }
        }
        let bloom_x = px.rem_euclid(15) - 7;
        let bloom_y = (py + if px.div_euclid(15) % 2 == 0 { 0 } else { 7 }).rem_euclid(14) - 7;
        let round = bloom_x * bloom_x + bloom_y * bloom_y;
        let n = landscape::variation(px.div_euclid(3), py.div_euclid(2));
        *p = if depth < 2 {
            0
        } else if depth <= 4 {
            if depth == 4 { 2 } else { 1 }
        } else if round < 10 && !a.snow {
            if round < 2 { 1 } else { 3 }
        } else if a.snow {
            // A buried row of dormant shrubs is a light continuous drift.
            // Only sparse twig tips and shadow on the curb remain visible.
            let drift=super::super::snow_meadow::field(px,py,38,23,0x71ad0e62);
            if n%23==0 {3} else if drift<112{1}else{0}
        } else if n % 9 == 0 {
            0
        } else {
            2
        };
    }
}
fn formal_rose(a: &Art<'_>, x: i32, y: i32, bloom: bool, t: &mut BattleTransitionTile) {
    let palette = if a.snow {
        [
            [231, 243, 249],
            [209, 229, 237],
            [156, 178, 177],
            [138, 145, 132],
        ]
    } else {
        [
            [168, 198, 126],
            [218, 162, 108],
            [82, 142, 86],
            [192, 61, 96],
        ]
    };
    t.palette = a.light.illuminate(palette);
    let cx = 3 + (landscape::variation(x, y) % 2) as i32;
    if !bloom {
        t.indices.fill(0);
        let stem = 8 * (3 + landscape::variation(y, x) % 2) + cx as usize;
        let leaf = if a.snow { 1 } else { 2 };
        t.indices[stem] = leaf;
        t.indices[stem - 9] = leaf;
        t.indices[stem + 7] = leaf;
        return;
    }
    let cy = 3;
    for (i, p) in t.indices.iter_mut().enumerate() {
        let u = (i % 8) as i32 - cx;
        let v = (i / 8) as i32 - cy;
        let blossom = u * u + v * v;
        *p = if blossom <= 3 {
            if blossom == 0 { 1 } else { 3 }
        } else if blossom <= 6 {
            2
        } else if u == 0 && v > 0 || (u.abs() == 1 && v == 2) {
            2
        } else {
            0
        };
    }
}
fn coping(a: &Art<'_>, x: i32, y: i32, t: &mut BattleTransitionTile) {
    // The original bright cyan tile is all one block; the new limestone
    // coping uses the exact same wet/dry footprint but moves the highlight
    // and shadow to the water-facing side. Corners connect seamlessly.
    let iswater = |dx, dy| a.glyph(x + dx, y + dy) == Some(0x14);
    let mut wet = [iswater(0, -1), iswater(1, 0), iswater(0, 1), iswater(-1, 0)];
    if !wet.iter().any(|&w| w) {
        wet = [iswater(0, -2), iswater(2, 0), iswater(0, 2), iswater(-2, 0)];
    }
    t.palette = a.light.illuminate(if a.snow {
        [
            [234, 246, 251],
            [190, 213, 225],
            [127, 167, 185],
            [228, 245, 251],
        ]
    } else {
        [
            [232, 213, 174],
            [189, 174, 143],
            [103, 130, 134],
            [49, 145, 208],
        ]
    });
    for (i, p) in t.indices.iter_mut().enumerate() {
        let u = (i % 8) as i32;
        let v = (i / 8) as i32;
        let px = x * 8 + u;
        let py = y * 8 + v;
        let distances = [v, 7 - u, 7 - v, u];
        let edge = distances
            .into_iter()
            .zip(wet)
            .filter_map(|(d, w)| w.then_some(d))
            .min()
            .unwrap_or(7);
        let along = if wet[0] || wet[2] { px } else { py };
        *p = if edge == 0 {
            3
        } else if edge <= 2 {
            2
        } else if along.rem_euclid(16) == 0 {
            1
        } else if edge == 3 {
            1
        } else {
            0
        };
    }
}
