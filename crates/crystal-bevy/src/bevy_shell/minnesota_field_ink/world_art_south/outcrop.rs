//! The single four-by-four boulder at the edge of the northern lakes.
//! Each drawing uses three stone inks. The fourth belongs to the ground
//! that shows through the rounded corners of the silhouette.

use super::{Art, BattleTransitionTile, Color, Kind, Region, cliff_palette, landscape, tint};

pub(super) const DRAWING: [u8; 16] = [
    0x2b, 0x2c, 0x2c, 0x2d, 0x3b, 0x3c, 0x3c, 0x3d,
    0x3b, 0x3c, 0x3c, 0x3d, 0x4b, 0x4c, 0x4c, 0x4d,
];

const MASS: [&[u8; 24]; 21] = [
    b".........333333.........",
    b".......33111111333......",
    b"......3111111111223.....",
    b"....3311111211112223....",
    b"...31111211111232223....",
    b"..3111111111223222223...",
    b".311111111122232222223..",
    b".311111122222232122223..",
    b".311222222122223222223..",
    b"31222212222222332222323.",
    b"31222222222233222233223.",
    b"32222122223322112322223.",
    b"312222233322222232222223",
    b"312223322222223322222233",
    b".32222222222133222222333",
    b".3322212222333222223333.",
    b".3222222223222233333333.",
    b"..32222223323333333333..",
    b"..3322222333333333333...",
    b"....333333333333333.....",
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
    // One stone can touch open water on two sides. Continue its dry
    // ground through the entire drawing so no corner inherits lake sand.
    let x = x - x.rem_euclid(4);
    let y = y - y.rem_euclid(4);
    let mut path = 0;
    let mut turf = 0;
    let mut stone = 0;
    for (u, v) in [(x - 1, y + 1), (x + 1, y - 1), (x + 4, y + 2), (x + 2, y + 4)] {
        match art.kind_at(u, v) {
            Kind::Trail => path += 1,
            Kind::Grass | Kind::Lawn => turf += 1,
            Kind::CliffTop => stone += 1,
            _ => {}
        }
    }
    if stone > turf && stone >= path {
        art.light.illuminate(cliff_palette(art.region, art.snow, false))[0]
    } else if path > turf {
        art.base_path
    } else {
        art.base_lawn
    }
}

pub(super) fn paint(art: &Art<'_>, x: i32, y: i32, tile: &mut BattleTransitionTile) {
    let [light, _, mid, shade] = cliff_palette(art.region, art.snow, true);
    let inks = if art.snow {
        [[227, 240, 247], [144, 169, 188], [72, 94, 116], shade]
    } else if art.region == Region::Boreal {
        [[212, 193, 168], [144, 132, 133], [70, 71, 81], shade]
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
