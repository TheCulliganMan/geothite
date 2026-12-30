//! The single four-by-four boulder at the edge of the northern lakes.
//! Each drawing uses three stone inks. The fourth belongs to the ground
//! that shows through the rounded corners of the silhouette.

use super::{Art, BattleTransitionTile, Color, Kind, Region, Role, cliff_palette, landscape, tint};

pub(super) const DRAWING: [u8; 16] = [
    0x2b, 0x2c, 0x2c, 0x2d, 0x3b, 0x3c, 0x3c, 0x3d,
    0x3b, 0x3c, 0x3c, 0x3d, 0x4b, 0x4c, 0x4c, 0x4d,
];

const MASS: [&[u8; 24]; 21] = [
    b".........3333333........",
    b".......33111111133......",
    b"......31111111111233....",
    b"....3311111111111223....",
    b"...311111211111222223...",
    b"..3111111111122222223...",
    b".311111111222221222223..",
    b".311111222222222222223..",
    b".311222222222222222323..",
    b"31222222221222222233223.",
    b"31222122222222222332223.",
    b"32222222222222233322223.",
    b"312222222222333222222223",
    b"312222223333222222222233",
    b".32223332222222222222333",
    b".3322222122222222223333.",
    b".3222222222223222333333.",
    b"..32222222223333333333..",
    b"..3322222233333333333...",
    b"....333233333333333.....",
    b".......33333333.........",
];

const SLAB: [&[u8; 24]; 17] = [
    b"..........33333333......",
    b"........331111111133....",
    b".....3331111111111123...",
    b"....311111211111111123..",
    b"..33111111111111111223..",
    b".3111111111111122222223.",
    b"311111111122222221222223",
    b"311111222222222222222223",
    b"312222222222222222223323",
    b"312222222222222222332223",
    b"322211222222223333222223",
    b"312222222333332222222233",
    b".3233333322222222222233.",
    b".3222222212222222223333.",
    b"..32222222222222333333..",
    b"...332222233333333333...",
    b".....333333333333.......",
];

const CHIP: [&[u8; 12]; 10] = [
    b"....3333....",
    b"...3111133..",
    b"..311111123.",
    b".3111111223.",
    b"311122222223",
    b"312222222223",
    b"322222222233",
    b"312222223333",
    b".3222333333.",
    b"..3333333...",
];

fn rock<const WIDTH: usize>(art: &[&[u8; WIDTH]], u: i32, v: i32) -> Option<u8> {
    let ink = *art.get(usize::try_from(v).ok()?)?.get(usize::try_from(u).ok()?)?;
    (ink != b'.').then(|| ink - b'0')
}

fn footing(art: &Art<'_>, x: i32, y: i32) -> Color {
    let ground = |u, v| match art.kind_at(u, v) {
        Kind::Trail => Some(art.base_path),
        Kind::Lawn | Kind::Grass => Some(art.base_lawn),
        Kind::CliffTop => Some(art.light.illuminate(cliff_palette(art.region, art.snow, false))[0]),
        _ if art.block(u, v).is_some_and(|b| art.role(b, u, v) == Role::Water) => {
            let grey = art.light.illuminate(cliff_palette(art.region, art.snow, true))[1];
            Some(tint(art.base_path, grey, 11))
        }
        _ => None,
    };
    let (col, row) = (x.rem_euclid(4), y.rem_euclid(4));
    let dx = if col < 2 { -1 - col } else { 4 - col };
    let dy = if row < 2 { -1 - row } else { 4 - row };
    ground(x + dx, y).or_else(|| ground(x, y + dy)).unwrap_or(art.base_lawn)
}

pub(super) fn paint(art: &Art<'_>, x: i32, y: i32, tile: &mut BattleTransitionTile) {
    let [light, _, mid, shade] = cliff_palette(art.region, art.snow, true);
    let inks = if art.snow {
        [[227, 240, 247], [144, 169, 188], [72, 94, 116], shade]
    } else if art.region == Region::Boreal {
        [[214, 191, 161], [154, 128, 113], [86, 76, 78], shade]
    } else {
        [light, tint(light, mid, 11), shade, shade]
    };
    let [sun, body, dark, _] = art.light.illuminate(inks);
    tile.palette = [footing(art, x, y), sun, body, dark];
    let key = landscape::variation(
        (x + art.chart[0]).div_euclid(4),
        (y + art.chart[1]).div_euclid(4),
    );
    for (i, ink) in tile.indices.iter_mut().enumerate() {
        let u = x.rem_euclid(4) * 8 + (i % 8) as i32;
        let v = y.rem_euclid(4) * 8 + (i / 8) as i32;
        // Offset the split faces without reversing the light from the NW.
        let bed = match key % 3 {
            0 => rock(&CHIP, u - 1, v - 19)
                .or_else(|| rock(&MASS, u - 6, v - 5)),
            1 => rock(&CHIP, u - 19, v - 18)
                .or_else(|| rock(&SLAB, u - 1, v - 10))
                .or_else(|| rock(&SLAB, u - 6, v - 3)),
            _ => rock(&CHIP, u - 16, v - 20)
                .or_else(|| rock(&MASS, u - 2, v - 4))
                .or_else(|| rock(&CHIP, u - 19, v - 12)),
        };
        *ink = bed.unwrap_or(0);
    }
}
