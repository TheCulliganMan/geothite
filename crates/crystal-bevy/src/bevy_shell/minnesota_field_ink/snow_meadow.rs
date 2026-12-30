//! Continuous snowfall on authenticated neutral native meadow squares only.
//! No encounter blades, tree crowns, road, item or warp art is regenerated.
use super::landscape::Light;
use super::{BattleTransitionTile, Palette};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Region {
    Meadow,
    Pine,
    Shore,
    Prairie,
}
#[derive(Clone, Copy)]
pub(super) struct Chart {
    pub(super) origin: [i32; 2],
    pub(super) region: Region,
    pub(super) seed: u32,
}
// Composed section offsets and dimensions from the outdoor Guide. The
// four woodland clearings use their authored 12 × 11 plots. Register the
// south step at (12, 19) against the parent trail's north opening so snow
// and shade continue through the passage. Offsets use half-steps.
#[rustfmt::skip]
const CHARTS:&[(&str,[u16;2],[i32;2],Region,u32)]=&[
    ("MnBemidji", [24,24], [0,0], Region::Pine, 0xb9df0e3b),
    ("MnBemidjiNorthwoods", [8,14], [0,0], Region::Pine, 0x642f80f9),
    ("MnBlueClayHollow", [12,11], [20,-30], Region::Pine, 0x68cbf365),
    ("MnBoundarySafariC00R00", [32,24], [0,0], Region::Pine, 0xb71f9f16),
    ("MnBoundarySafariC00R01", [32,24], [0,96], Region::Pine, 0xb71f9f16),
    ("MnBoundarySafariC00R02", [32,8], [0,192], Region::Pine, 0xb71f9f16),
    ("MnBoundarySafariC01R00", [32,24], [128,0], Region::Pine, 0xb71f9f16),
    ("MnBoundarySafariC01R01", [32,24], [128,96], Region::Pine, 0xb71f9f16),
    ("MnBoundarySafariC01R02", [32,8], [128,192], Region::Pine, 0xb71f9f16),
    ("MnBoundaryWaters", [64,24], [0,0], Region::Pine, 0x74d06d8e),
    ("MnBrainerd", [32,24], [0,0], Region::Pine, 0x63e3f6fc),
    ("MnCedarHollow", [12,11], [28,-34], Region::Pine, 0x68cbf365),
    ("MnDetroitLakes", [24,18], [0,0], Region::Prairie, 0x56698855),
    ("MnDetroitLakesApproach", [24,18], [0,0], Region::Prairie, 0x88702bb4),
    ("MnDevilsKettle", [20,18], [0,0], Region::Shore, 0x61f0633e),
    ("MnDuluth", [64,46], [0,0], Region::Shore, 0x680ecb59),
    ("MnEly", [20,18], [0,0], Region::Shore, 0x738873a7),
    ("MnElyShorePass", [39,38], [0,0], Region::Shore, 0xbec32973),
    ("MnFieldMargin", [14,16], [0,0], Region::Prairie, 0x7e6e0553),
    ("MnFormerShores", [18,14], [0,0], Region::Shore, 0x9ee56d39),
    ("MnGrandMarais", [20,19], [0,0], Region::Shore, 0xb2d27967),
    ("MnGrandRapids", [24,24], [0,0], Region::Pine, 0x49678243),
    ("MnInternationalFalls", [24,14], [0,0], Region::Pine, 0x59f2e4a4),
    ("MnLakeItasca", [24,24], [0,0], Region::Pine, 0x5797c9a4),
    ("MnLayeredFen", [20,13], [0,0], Region::Pine, 0x1da23da2),
    ("MnLeechLake", [32,24], [0,0], Region::Pine, 0xb2079d6a),
    ("MnMankato", [24,18], [0,0], Region::Prairie, 0xbbd4ea42),
    ("MnMaraisCedarApproach", [25,12], [0,0], Region::Shore, 0xf4c356d3),
    ("MnMilleLacs", [24,28], [0,0], Region::Prairie, 0xd5b38234),
    ("MnMinneapolis", [40,32], [0,0], Region::Meadow, 0x8c9f57b0),
    ("MnMississippiConfluenceC00R00", [6,8], [0,16], Region::Meadow, 0x2d97cdc9),
    ("MnMississippiConfluenceC01R00", [32,12], [24,0], Region::Meadow, 0x2d97cdc9),
    ("MnMississippiConfluenceC02R00", [32,12], [152,0], Region::Meadow, 0x2d97cdc9),
    ("MnMississippiConfluenceC03R00", [4,12], [280,0], Region::Meadow, 0x2d97cdc9),
    ("MnMississippiLowerWoodsC00R00", [32,24], [0,0], Region::Meadow, 0xa9a18191),
    ("MnMississippiLowerWoodsC00R01", [32,24], [0,96], Region::Meadow, 0xa9a18191),
    ("MnMississippiLowerWoodsC00R02", [32,20], [0,192], Region::Meadow, 0xa9a18191),
    ("MnMississippiLowerWoodsC01R00", [32,24], [128,0], Region::Meadow, 0xa9a18191),
    ("MnMississippiLowerWoodsC01R01", [32,24], [128,96], Region::Meadow, 0xa9a18191),
    ("MnMississippiLowerWoodsC01R02", [32,20], [128,192], Region::Meadow, 0xa9a18191),
    ("MnMississippiUpstreamWoodsC00R00", [32,24], [0,0], Region::Meadow, 0xd780e57f),
    ("MnMississippiUpstreamWoodsC00R01", [32,24], [0,96], Region::Meadow, 0xd780e57f),
    ("MnMississippiUpstreamWoodsC00R02", [32,20], [0,192], Region::Meadow, 0xd780e57f),
    ("MnMississippiUpstreamWoodsC01R00", [32,24], [128,0], Region::Meadow, 0xd780e57f),
    ("MnMississippiUpstreamWoodsC01R01", [32,24], [128,96], Region::Meadow, 0xd780e57f),
    ("MnMississippiUpstreamWoodsC01R02", [32,20], [128,192], Region::Meadow, 0xd780e57f),
    ("MnMississippiWinonaMouth", [16,4], [0,0], Region::Meadow, 0x8d646eb6),
    ("MnMoorhead", [16,20], [0,0], Region::Prairie, 0xfc4eb546),
    ("MnPreservePineEntry", [24,16], [0,0], Region::Pine, 0x5ac818b3),
    ("MnR01C00R00", [32,20], [0,0], Region::Meadow, 0x8b7d03e8),
    ("MnR02C00R00", [30,22], [0,0], Region::Prairie, 0x8e7d08a1),
    ("MnR03C00R00", [24,24], [0,0], Region::Meadow, 0x8d7d070e),
    ("MnR03C00R01", [21,8], [0,96], Region::Meadow, 0x8d7d070e),
    ("MnR04C00R00", [28,18], [0,0], Region::Meadow, 0x907d0bc7),
    ("MnR05C00R00", [32,24], [0,0], Region::Meadow, 0x8f7d0a34),
    ("MnR05C00R01", [32,24], [0,96], Region::Meadow, 0x8f7d0a34),
    ("MnR05C00R02", [32,8], [0,192], Region::Meadow, 0x8f7d0a34),
    ("MnR06C00R00", [32,24], [0,0], Region::Pine, 0x927d0eed),
    ("MnR06C00R01", [32,20], [0,96], Region::Pine, 0x927d0eed),
    ("MnR07C00R00", [32,24], [0,0], Region::Pine, 0x917d0d5a),
    ("MnR07C00R01", [32,24], [0,96], Region::Pine, 0x917d0d5a),
    ("MnR08C00R00", [32,24], [0,0], Region::Pine, 0x847cf8e3),
    ("MnR08C00R01", [32,24], [0,96], Region::Pine, 0x847cf8e3),
    ("MnR08C01R00", [8,24], [128,0], Region::Pine, 0x847cf8e3),
    ("MnR08C01R01", [8,24], [128,96], Region::Pine, 0x847cf8e3),
    ("MnR09C00R00", [32,24], [0,0], Region::Pine, 0x837cf750),
    ("MnR09C00R01", [32,12], [0,96], Region::Pine, 0x837cf750),
    ("MnR09C01R00", [32,24], [128,0], Region::Pine, 0x837cf750),
    ("MnR09C01R01", [32,12], [128,96], Region::Pine, 0x837cf750),
    ("MnR10C00R00", [32,20], [0,0], Region::Pine, 0x6dcd0d08),
    ("MnR10C01R00", [16,20], [128,0], Region::Pine, 0x6dcd0d08),
    ("MnR11C00R00", [32,24], [0,0], Region::Shore, 0x6ecd0e9b),
    ("MnR11C00R01", [32,24], [0,96], Region::Shore, 0x6ecd0e9b),
    ("MnR11C00R02", [32,24], [0,192], Region::Shore, 0x6ecd0e9b),
    ("MnR11C00R03", [32,24], [0,288], Region::Shore, 0x6ecd0e9b),
    ("MnR11C01R00", [4,24], [128,0], Region::Shore, 0x6ecd0e9b),
    ("MnR11C01R01", [24,24], [128,96], Region::Shore, 0x6ecd0e9b),
    ("MnR11C01R02", [24,24], [128,192], Region::Shore, 0x6ecd0e9b),
    ("MnR11C01R03", [24,24], [128,288], Region::Shore, 0x6ecd0e9b),
    ("MnR12C00R00", [32,24], [0,0], Region::Shore, 0x6fcd102e),
    ("MnR12C00R01", [32,8], [0,96], Region::Shore, 0x6fcd102e),
    ("MnR13C00R00", [64,24], [0,0], Region::Shore, 0x70cd11c1),
    ("MnR13C00R01", [64,24], [0,96], Region::Shore, 0x70cd11c1),
    ("MnR13C00R02", [64,16], [0,192], Region::Shore, 0x70cd11c1),
    ("MnR14C00R00", [32,24], [0,0], Region::Pine, 0x71cd1354),
    ("MnR14C00R01", [32,8], [0,96], Region::Pine, 0x71cd1354),
    ("MnR14C01R00", [16,24], [128,0], Region::Pine, 0x71cd1354),
    ("MnR14C01R01", [16,8], [128,96], Region::Pine, 0x71cd1354),
    ("MnR15C00R00", [32,18], [0,0], Region::Meadow, 0x72cd14e7),
    ("MnR16C00R00", [32,24], [0,0], Region::Prairie, 0x73cd167a),
    ("MnR16C01R00", [16,24], [128,0], Region::Prairie, 0x73cd167a),
    ("MnR17C00R00", [32,24], [0,0], Region::Pine, 0x74cd180d),
    ("MnR17C00R01", [32,24], [0,96], Region::Pine, 0x74cd180d),
    ("MnR17C00R02", [32,8], [0,192], Region::Pine, 0x74cd180d),
    ("MnR18C00R00", [32,44], [0,0], Region::Prairie, 0x65cd0070),
    ("MnR18C01R00", [8,44], [128,0], Region::Prairie, 0x65cd0070),
    ("MnR19C00R00", [32,24], [0,0], Region::Pine, 0x66cd0203),
    ("MnR19C00R01", [32,6], [0,96], Region::Pine, 0x66cd0203),
    ("MnR20C00R00", [32,24], [0,0], Region::Pine, 0xdfd47c43),
    ("MnR20C00R01", [32,8], [0,96], Region::Pine, 0xdfd47c43),
    ("MnR20C01R00", [32,24], [128,0], Region::Pine, 0xdfd47c43),
    ("MnR20C01R01", [32,8], [128,96], Region::Pine, 0xdfd47c43),
    ("MnRainyRiverIcefields", [32,24], [0,0], Region::Pine, 0x45e1436e),
    ("MnRochester", [20,16], [0,0], Region::Meadow, 0xc1996c74),
    ("MnRootHollow", [12,11], [44,-34], Region::Pine, 0x1da23da2),
    ("MnSoudan", [20,18], [-80,0], Region::Shore, 0x738873a7),
    ("MnStCloud", [24,18], [0,0], Region::Meadow, 0xce19f726),
    ("MnStPaul", [40,34], [0,0], Region::Meadow, 0x9980069b),
    ("MnStaplesRailJunction", [16,10], [0,0], Region::Meadow, 0x3d9e9eef),
    ("MnStateFairgrounds", [48,36], [0,0], Region::Meadow, 0x0756dadd),
    ("MnStillrootGrove", [16,17], [0,0], Region::Pine, 0xe50c0a9b),
    ("MnTallTaleTrail", [20,20], [0,0], Region::Pine, 0x68cbf365),
    ("MnWillowInlet", [12,11], [156,2], Region::Meadow, 0xa9a18191),
    ("MnWinona", [16,14], [0,0], Region::Meadow, 0x893a92ff),
];
pub(super) fn chart(name: &str, w: u16, h: u16) -> Option<Chart> {
    let i = CHARTS.binary_search_by_key(&name, |row| row.0).ok()?;
    let (_, size, origin, region, seed) = CHARTS[i];
    (size == [w, h]).then_some(Chart {
        origin,
        region,
        seed,
    })
}
// Actual original Johto native 2bpp glyph 05, with the original ordered
// meadow inks 37/24/3/0. No generic 3-color histogram can authorize paint.
const LEGACY: [u8; 64] = [
    1, 0, 1, 0, 1, 0, 0, 0, 0, 1, 2, 1, 0, 1, 0, 1, 1, 0, 1, 0, 2, 0, 1, 0, 0, 0, 0, 1, 0, 1, 0, 0,
    1, 0, 1, 0, 1, 0, 1, 0, 0, 1, 0, 1, 0, 1, 2, 1, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 1, 0, 1, 0, 0,
];
const LEGACY_POWDER: Palette = [
    [236, 247, 254],
    [226, 240, 251],
    [193, 218, 237],
    [82, 122, 148],
];
pub(super) fn hash(x: i32, y: i32, seed: u32) -> i32 {
    let n = (x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0x85ebca6b) ^ seed;
    let z = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    ((z ^ (z >> 15)) & 255) as i32
}
fn lerp(a: i32, b: i32, t: i32) -> i32 {
    a + (b - a) * t / 256
}
pub(super) fn field(x: i32, y: i32, sx: i32, sy: i32, seed: u32) -> i32 {
    let (gx, gy) = (x.div_euclid(sx), y.div_euclid(sy));
    let smooth = |p: i32| p * p * (768 - 2 * p) / 65536;
    let u = smooth(x.rem_euclid(sx) * 256 / sx);
    let v = smooth(y.rem_euclid(sy) * 256 / sy);
    lerp(
        lerp(hash(gx, gy, seed), hash(gx + 1, gy, seed), u),
        lerp(hash(gx, gy + 1, seed), hash(gx + 1, gy + 1, seed), u),
        v,
    )
}
fn palette(region: Region) -> Palette {
    match region {
        Region::Meadow => [
            [236, 247, 254],
            [249, 253, 255],
            [219, 234, 245],
            [199, 222, 239],
        ],
        Region::Pine => [
            [236, 247, 254],
            [248, 252, 255],
            [212, 232, 244],
            [184, 210, 231],
        ],
        Region::Shore => [
            [236, 247, 254],
            [245, 251, 254],
            [211, 230, 241],
            [177, 201, 221],
        ],
        Region::Prairie => [
            [236, 247, 254],
            [251, 253, 252],
            [220, 232, 237],
            [195, 210, 219],
        ],
    }
}
fn snow_at(chart: Chart, x: i32, y: i32, tree: [bool; 4], grass: [bool; 4]) -> u8 {
    let (sx, sy, wind) = match chart.region {
        Region::Meadow => (96, 68, 4),
        Region::Pine => (76, 60, 6),
        Region::Shore => (144, 42, 2),
        Region::Prairie => (166, 38, 3),
    };
    let broad = field(x + y.div_euclid(wind), y, sx, sy, chart.seed);
    let low = field(x - y.div_euclid(7), y, 31, 23, chart.seed ^ 0x91e10da5);
    let drift = (broad * 4 + low) / 5;
    let glint = hash(x.rem_euclid(32), y.rem_euclid(32), 0x85ebca6b);
    // Undulating exposed powder and broad wind-shaped shaded troughs.
    // Subtle granular flecks sit in coherent large lobes, not on a tile grid.
    let phase = (y + x.div_euclid(wind * 2) + low.div_euclid(30)).rem_euclid(21);
    let windswept = matches!(chart.region, Region::Shore | Region::Prairie);
    let mut ink = if drift > 190 && low > 112 {
        1
    } else if drift > 158 && low > 162 && windswept && phase < 4 {
        1
    } else if drift < 66 {
        if windswept && drift < 47 && low < 93 && phase == 0 && glint < 30 {
            3
        } else {
            2
        }
    } else if drift < 87 && (low < 125 || drift < 75) {
        2
    } else if drift < 104 && low < 66 && glint < 55 {
        2
    } else if drift > 152 && glint < 13 {
        1
    } else if glint < 8 {
        2
    } else {
        0
    };
    // Gentle drifts collect at actual pine-foot boundaries. The adjacent
    // encounter meadow beneath tall grass remains untouched and readable.
    let u = x.rem_euclid(16);
    let v = y.rem_euclid(16);
    let distance = [u, 15 - u, v, 15 - v];
    for i in 0..4 {
        if tree[i] {
            let cap = 1 + low.div_euclid(68);
            if distance[i] < cap {
                ink = if distance[i] == 0 || phase < 7 { 3 } else { 2 };
            } else if distance[i] == cap && glint < 92 {
                ink = 2;
            }
        }
    }
    if (0..4).any(|i| grass[i] && distance[i] <= 1) {
        ink = 0;
    }
    ink
}
// Actual native inland winter glyph aliases and their canonical 16-part
// meadow recipe, authenticated in all nineteen original outdoor banks.
const PRIVATE_MEADOW: [u8; 16] = [
    0xe0, 0xe1, 0xe0, 0xe0, 0xe1, 0xe0, 0xe1, 0xe1, 0xe0, 0xe1, 0xe1, 0xe1, 0xe2, 0xe1, 0xe1, 0xe0,
];
const PRIVATE_POWDER: Palette = [
    [236, 247, 254],
    [255, 255, 255],
    [215, 233, 247],
    [181, 210, 233],
];
pub(super) fn private_bank(bank: &str, layout: &[u8], palettes: &[u8]) -> bool {
    let blocks: &[usize] = match bank {
        "mn_headwaters_thaw" | "mn_iron_descent_thaw" | "mn_itasca_thaw" | "mn_tamarack_thaw" => {
            &[0x87]
        }
        "mn_outdoor_winter_stairs" | "mn_winter_north_shore" => &[0x83],
        "mn_winter_bemidji"
        | "mn_winter_bemidji_northwoods"
        | "mn_winter_grand_rapids"
        | "mn_winter_headwaters"
        | "mn_winter_headwaters_stairs"
        | "mn_winter_iron_descent"
        | "mn_winter_iron_range"
        | "mn_winter_itasca_trail"
        | "mn_winter_tamarack" => &[2],
        "mn_winter_border_pines" => &[1, 0x3c],
        "mn_winter_border_pines_south" => &[1],
        "mn_winter_gunflint" | "mn_winter_outdoor" => &[0x3c],
        _ => return false,
    };
    palettes.get(224..227) == Some(&[11, 11, 11])
        && blocks
            .iter()
            .any(|&b| layout.get(b * 16..b * 16 + 16) == Some(PRIVATE_MEADOW.as_slice()))
}
pub(super) fn accepts_private(tile: &BattleTransitionTile, light: Light) -> bool {
    // Ink3 is the existing distinctive deep pine-foot contour. Retain
    // that original artist, and replace only ordinary flat powder and
    // identical small drift stamps with the continuous geographic phase.
    tile.priority_from_row.is_none()
        && tile.palette == light.illuminate(PRIVATE_POWDER)
        && tile.indices.iter().all(|&i| i < 3)
}

pub(super) fn accepts(tile: &BattleTransitionTile, light: Light) -> bool {
    tile.priority_from_row.is_none()
        && tile.indices == LEGACY
        && tile.palette == light.illuminate(LEGACY_POWDER)
}
pub(super) fn paint(
    tile: &mut BattleTransitionTile,
    light: Light,
    chart: Chart,
    [u, v]: [i32; 2],
    tree: [bool; 4],
    grass: [bool; 4],
) {
    let x = (chart.origin[0] + u) * 8;
    let y = (chart.origin[1] + v) * 8;
    tile.palette = light.illuminate(palette(chart.region));
    tile.indices =
        std::array::from_fn(|i| snow_at(chart, x + i as i32 % 8, y + i as i32 / 8, tree, grass));
}
// Private winter terrain is settled deep powder, not the gray-blue
// compression of a thawing meadow. Retain the common geographic phase but
// soften its troughs so a lobe cannot read as a new pond or slippery ice.
fn inland_palette(region: Region) -> Palette {
    let mut p = palette(region);
    for i in [2_usize, 3] {
        for c in 0..3 {
            p[i][c] = ((u16::from(p[i][c]) + u16::from(p[0][c])) / 2) as u8;
        }
    }
    p
}
pub(super) fn paint_inland(
    tile: &mut BattleTransitionTile,
    light: Light,
    chart: Chart,
    [u, v]: [i32; 2],
    tree: [bool; 4],
    soft: [bool; 4],
) {
    let x = (chart.origin[0] + u) * 8;
    let y = (chart.origin[1] + v) * 8;
    tile.palette = light.illuminate(inland_palette(chart.region));
    tile.indices = std::array::from_fn(|i| {
        let gx = x + i as i32 % 8;
        let gy = y + i as i32 / 8;
        let ink = snow_at(chart, gx, gy, tree, soft);
        let local = [
            gx.rem_euclid(16),
            15 - gx.rem_euclid(16),
            gy.rem_euclid(16),
            15 - gy.rem_euclid(16),
        ];
        let grain = hash(gx.rem_euclid(32), gy.rem_euclid(32), 0x91e10da5);
        // Soften the boundary beside real encounter/actor/event donor
        // squares. Reserved cells themselves remain unchanged.
        if (0..4).any(|k| soft[k] && (local[k] <= 2 || local[k] == 3 && grain < 124)) {
            0
        } else if ink == 2 && grain < 18 {
            0
        } else {
            ink
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn powder_varies_by_real_material_and_keeps_connected_section_phase() {
        assert!(CHARTS.windows(2).all(|p| p[0].0 < p[1].0));
        let a = chart("MnR03C00R00", 24, 24).unwrap();
        let b = chart("MnR03C00R01", 21, 8).unwrap();
        assert_eq!(a.region, b.region);
        assert_eq!(a.seed, b.seed);
        assert_eq!(a.origin[1] + 96, b.origin[1]);
        let tile = BattleTransitionTile {
            priority_from_row: None,
            indices: LEGACY,
            palette: LEGACY_POWDER,
        };
        assert!(accepts(&tile, Light::Day));
        let mut fake = tile.clone();
        fake.indices[0] = 3;
        assert!(!accepts(&fake, Light::Day));
        for (map, w, h) in [
            ("MnR03C00R00", 24, 24),
            ("MnR11C00R00", 32, 24),
            ("MnR16C00R00", 32, 24),
            ("MnR07C00R00", 32, 24),
        ] {
            let c = chart(map, w, h).expect("authenticated chart");
            let mut patterns = std::collections::BTreeSet::new();
            for v in 0..48 {
                for u in 0..48 {
                    let mut t = tile.clone();
                    paint(&mut t, Light::Day, c, [u, v], [false; 4], [false; 4]);
                    patterns.insert(t.indices);
                }
            }
            assert!(
                patterns.len() > 100,
                "broad snow ground became a repeated tile {map}"
            );
        }
        assert_ne!(palette(Region::Prairie), palette(Region::Pine));
        assert_ne!(palette(Region::Shore), palette(Region::Meadow));
        assert!(chart("MnR03C00R00", 25, 24).is_none());
        assert!(chart("missing", 24, 24).is_none());
        for y in 0..96 {
            assert_eq!(
                snow_at(
                    a,
                    0,
                    y,
                    [true, false, false, false],
                    [true, false, false, false]
                ),
                0
            );
        }
    }
}

#[cfg(test)]
mod private_tests {
    use super::*;
    #[test]
    fn inland_private_snow_aliases_authenticate_canonical_meadow_and_retain_deep_edges() {
        let banks = [
            ("mn_headwaters_thaw", 0x87),
            ("mn_iron_descent_thaw", 0x87),
            ("mn_itasca_thaw", 0x87),
            ("mn_tamarack_thaw", 0x87),
            ("mn_outdoor_winter_stairs", 0x83),
            ("mn_winter_north_shore", 0x83),
            ("mn_winter_bemidji", 2),
            ("mn_winter_bemidji_northwoods", 2),
            ("mn_winter_grand_rapids", 2),
            ("mn_winter_headwaters", 2),
            ("mn_winter_headwaters_stairs", 2),
            ("mn_winter_iron_descent", 2),
            ("mn_winter_iron_range", 2),
            ("mn_winter_itasca_trail", 2),
            ("mn_winter_tamarack", 2),
            ("mn_winter_border_pines", 1),
            ("mn_winter_border_pines_south", 1),
            ("mn_winter_gunflint", 0x3c),
            ("mn_winter_outdoor", 0x3c),
        ];
        let mut pal = vec![0; 256];
        pal[224..227].fill(11);
        for (bank, b) in banks {
            let mut layout = vec![0; 16 * 256];
            layout[b * 16..b * 16 + 16].copy_from_slice(&PRIVATE_MEADOW);
            assert!(private_bank(bank, &layout, &pal));
            layout[b * 16] = 5;
            assert!(!private_bank(bank, &layout, &pal));
        }
        let mut tile = BattleTransitionTile {
            priority_from_row: None,
            indices: [0; 64],
            palette: PRIVATE_POWDER,
        };
        tile.indices[10] = 2;
        assert!(accepts_private(&tile, Light::Day));
        tile.indices[4] = 3;
        assert!(!accepts_private(&tile, Light::Day));
        tile.indices[4] = 0;
        tile.palette[1] = [240, 240, 245];
        assert!(!accepts_private(&tile, Light::Day));
    }
}
