//! Limestone on the mixed terrace drawings. A narrow joint turns from a
//! full-height side into the thin upper lip, then back out beside the pines.

use super::{Art, BattleTransitionTile, Kind, cliff_palette, landscape, tint};

// Each row is one scanline of four-ink art. The inside elbow leads into
// the horizontal course. The outside elbow meets the vertical frost line.
type Chip = [&'static [u8; 8]; 8];
const INSIDE: Chip = [
    b"01122223",
    b"01112233",
    b"00122221",
    b"00011211",
    b"00000110",
    b"00000000",
    b"01000000",
    b"00000000",
];
// In the convex corners, ink zero belongs to the ground outside
// the curve. The face uses the three remaining tones.
const OUTSIDE: Chip = [
    b"33221000",
    b"22233200",
    b"11122320",
    b"11112230",
    b"11112223",
    b"11111223",
    b"11211223",
    b"11122223",
];
// The wider bluff steps outward over two rows. These two chips
// continue the same diagonal, mirrored at the opposite end.
const STEP: Chip = [
    b"30000000",
    b"33100000",
    b"23310000",
    b"22321000",
    b"11233100",
    b"12223310",
    b"22222320",
    b"32222233",
];
const FLANK: Chip = [
    b"00001123",
    b"00112222",
    b"00111222",
    b"00111122",
    b"01121111",
    b"01112222",
    b"01222233",
    b"01233212",
];
const TOE: Chip = [
    b"22112223",
    b"32112223",
    b"11222233",
    b"11122320",
    b"11123200",
    b"12232000",
    b"22230000",
    b"33300000",
];

// A single low course with a broken sunlit edge and a continuous
// shadow. It is half as deep as the impassable two-course walls.
const DROP: Chip = [
    b"00000000",
    b"11000111",
    b"22111222",
    b"12222211",
    b"11232101",
    b"21232212",
    b"32223322",
    b"33333333",
];

fn stamp(tile: &mut BattleTransitionTile, art: Chip, reflect: bool) {
    for (i, ink) in tile.indices.iter_mut().enumerate() {
        let x = if reflect { 7 - i % 8 } else { i % 8 };
        *ink = art[i / 8][x] - b'0';
    }
}

fn ground(art: &Art<'_>, x: i32, y: i32) -> [u8; 3] {
    match art.kind_at(x, y) {
        Kind::Trail => art.base_path,
        Kind::CliffTop => art.light.illuminate(cliff_palette(art.region, art.snow, false))[0],
        _ => art.base_lawn,
    }
}

/// Feather the exposed topsoil into the last few pixels of a walkable
/// shelf. Never alter the cliff face, the tread or any encounter glyph.
pub(super) fn margin(art: &Art<'_>, x: i32, y: i32, tile: &mut BattleTransitionTile) {
    let sides = [(x, y - 1), (x + 1, y), (x, y + 1), (x - 1, y)].map(|(a, b)| {
        match art.kind_at(a, b) {
            Kind::Lawn | Kind::Grass => 2,
            Kind::Trail => 3,
            _ => 0,
        }
    });
    let lawn = sides.contains(&2);
    let trail = sides.contains(&3);
    if !lawn && !trail {
        return;
    }
    let [stone, band, dark, _] = tile.palette;
    let soil = if trail { art.base_path } else { art.base_lawn };
    let mixed = lawn && trail;
    let verge = if mixed { art.base_lawn } else { tint(stone, soil, 8) };
    tile.palette = [stone, tint(band, dark, 4), verge, soil];

    for (i, ink) in tile.indices.iter_mut().enumerate() {
        let (u, v) = ((i % 8) as i32, (i / 8) as i32);
        let wx = (x + art.chart[0]) * 8 + u;
        let wy = (y + art.chart[1]) * 8 + v;
        let mut reach = -8;
        let mut cover = 0;
        for (side, d) in [v, 7 - u, 7 - v, u].into_iter().enumerate() {
            if sides[side] == 0 {
                continue;
            }
            // Keep bends continuous across the boundary of each chip.
            let along = if side % 2 == 0 { wx } else { wy };
            let phase = (along.div_euclid(2) + side as i32 * 5).rem_euclid(13) as usize;
            let arc = [2, 3, 4, 4, 3, 2, 2, 1, 1, 2, 3, 3, 2][phase];
            if arc - d > reach {
                reach = arc - d;
                cover = sides[side];
            }
        }
        let grit = landscape::variation(wx, wy) % 7;
        *ink = if mixed && reach >= 1 {
            cover
        } else if reach > 1 || (reach == 1 && grit > 1) {
            3
        } else if !mixed && (reach >= 0 || (reach == -1 && grit == 0)) {
            2
        } else {
            (*ink).min(1)
        };
    }
}

pub(super) fn draw(
    art: &Art<'_>,
    [x, y]: [i32; 2],
    glyph: u8,
    tile: &mut BattleTransitionTile,
) -> bool {
    // The outer corner of a broad turn shares a cap glyph with the
    // walking surface. Only the paired diagonals put it outside the rim.
    if glyph == 0x3c {
        if tile.priority_from_row.is_some() || y.rem_euclid(4) != 0 {
            return false;
        }
        let (edge, inward) = match x.rem_euclid(4) {
            0 => (0x2b, 1),
            3 => (0x2d, -1),
            _ => return false,
        };
        if art.glyph(x + inward, y) != Some(edge) || art.glyph(x, y + 1) != Some(edge) {
            return false;
        }
        tile.palette[0] = ground(art, x - inward, y);
        tile.indices.fill(0);
        return true;
    }
    let [cap, frost, _, _] = cliff_palette(art.region, art.snow, false);
    let face = cliff_palette(art.region, art.snow, true);
    let west = matches!(glyph, 0x2b | 0x3b | 0x4b);
    let outward = if west { -1 } else { 1 };
    let beside = art.glyph(x + outward, y);
    let pine = matches!(beside, Some(0x1e | 0x2e | 0x3e));
    let inside = matches!(glyph, 0x3b | 0x3d) && beside == Some(0x2c);
    // On a stepped turn the next column is still the corner chip.
    // Pick up the ground one column farther out, just as its mate does.
    let stepped = beside == Some(0x3c) && x.rem_euclid(4) == if west { 1 } else { 2 };
    let px = x + art.chart[0];
    let py = y + art.chart[1];

    if inside || matches!(glyph, 0x2b..=0x2d) {
        tile.palette = art.light.illuminate([cap, frost, face[2], face[3]]);
        if tile.priority_from_row.is_some() {
            return true;
        }
        if inside {
            stamp(tile, INSIDE, west);
        } else if glyph == 0x2c {
            // Stagger the dark bedding line in source space. Its worn
            // notches cross the eight-pixel boundaries of the drawing.
            for (i, ink) in tile.indices.iter_mut().enumerate() {
                let u = px * 8 + (i % 8) as i32;
                let v = i / 8;
                let grain = landscape::variation(u.div_euclid(3), py);
                let notch = (u + py * 7).rem_euclid(17);
                *ink = match v {
                    0 if grain % 3 != 0 => 3,
                    0 | 1 => 2,
                    2 | 3 if notch == 0 => 2,
                    2 => 1,
                    3 | 4 if grain % 4 == 0 => 1,
                    5 if notch == 1 => 1,
                    _ => 0,
                };
            }
        } else if pine || stepped {
            tile.palette[1] = tile.palette[0];
            let reach = if stepped { 2 } else { 1 };
            tile.palette[0] = ground(art, x + outward * reach, y);
            stamp(tile, OUTSIDE, west);
        } else if art.glyph(x - outward, y) == Some(glyph + 0x10) {
            tile.palette[0] = ground(art, x + outward, y);
            stamp(tile, STEP, west);
        }
        return true;
    }
    if tile.priority_from_row.is_some() {
        return false;
    }
    if glyph == 0x4c && matches!(art.block(x, y), Some(0x57 | 0x81)) {
        tile.palette = art.light.illuminate(face);
        stamp(tile, DROP, px % 2 == 0);
        return true;
    }
    let outer_column = if west { 0 } else { 3 };
    if matches!(glyph, 0x4b | 0x4d)
        && art.glyph(x, y - 1) == Some(glyph - 0x10)
        && art.glyph(x - outward, y) == Some(0x4c)
        && (pine || x.rem_euclid(4) == outer_column)
    {
        tile.palette = art.light.illuminate(face);
        tile.palette[0] = ground(art, x + outward, y);
        stamp(tile, TOE, west);
        return true;
    }
    if !matches!(glyph, 0x3b | 0x3d) {
        return false;
    }
    if beside == Some(glyph - 0x10) {
        tile.palette = art.light.illuminate(face);
        stamp(tile, FLANK, west);
        return true;
    }
    let paired = art.glyph(x ^ 1, y) == Some(glyph);
    let inner = art.glyph(x - outward, y);
    let wooded = pine && matches!(inner, Some(0x3c | 0x4c));
    let heel = inner == Some(glyph + 0x10) && art.glyph(x, y + 1) == Some(glyph + 0x10);
    if paired || wooded || heel {
        tile.palette = art.light.illuminate(face);
        terrace_face(tile, [px, py], paired, west, art.snow);
        return true;
    }
    false
}

// A single course crosses both glyphs. Measure from the cap
// so frost, the lip and the foot shadow follow either side of a bluff.
fn terrace_face(
    tile: &mut BattleTransitionTile,
    [x, y]: [i32; 2],
    paired: bool,
    west: bool,
    snow: bool,
) {
    let width = if paired { 16 } else { 8 };
    let origin = if paired { x & !1 } else { x };
    let shift = (x - origin) as usize * 8;
    for (i, ink) in tile.indices.iter_mut().enumerate() {
        let col = shift + i % 8;
        let u = if west { width - 1 - col } else { col };
        let v = 8 * y + (i / 8) as i32;
        let dip = [0, 0, 0, 1, 1, 1, 2, 2, 2, 2, 1, 1, 1, 0, 0, 0][u];
        let line = v + dip + [0, 1, 2, 1, 1, 0, 0][v.div_euclid(6).rem_euclid(7) as usize];
        let row = line.rem_euclid(10);
        let seed = landscape::variation(origin, line.div_euclid(10));
        let fleck = landscape::variation(x * 8 + (i % 8) as i32, v) % 13;
        let lip = 1 + landscape::variation(origin, v.div_euclid(5)) % 2;
        let split = width / 4 + seed % (width / 2) + usize::from(paired && row >= 6);
        let notch = u == split && (3..=7).contains(&row);
        let heel = u + 1 == width || (u + 2 == width && row > 3);
        let joint = row == 0 && u >= lip;
        *ink = if heel || joint || (notch && row > 5) {
            3
        } else if u < lip || (row == 1 && u <= split + 1 && fleck > 1) {
            if snow || fleck > 4 { 0 } else { 1 }
        } else if paired && u == split + 1 && (2..=5).contains(&row) {
            1
        } else if notch || u > split || row >= 8 {
            if fleck == 0 { 3 } else { 2 }
        } else if fleck == 1 {
            2
        } else {
            1
        };
    }
}
