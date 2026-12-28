//! Packed pedestrian snow on genuine native trail art. The pale route is
//! still a route, never a new ice collision or invented footprint event.
use super::landscape::Light;
use super::snow_meadow::{Chart, Region, field, hash};
use super::winter_streets::{Material, coat};
use super::{BattleTransitionTile, Palette};
const TRAIL: [u8; 64] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0,
];
const ORDINARY: Palette = [
    [208, 225, 237],
    [177, 201, 222],
    [152, 181, 208],
    [79, 107, 138],
];
const INLAND: Palette = [
    [209, 226, 238],
    [177, 201, 222],
    [193, 216, 235],
    [236, 247, 254],
];
pub(super) const DONORS: [u8; 6] = [6, 0x39, 0x41, 1, 0xec, 0xf0];
pub(super) fn donor_map(layout: &[u8], palettes: &[u8]) -> [bool; 6] {
    DONORS.map(|g| {
        palettes.get(usize::from(g)).is_some_and(|p| p & 7 == 0)
            && layout.as_chunks::<16>().0.iter().any(|a| *a == [g; 16])
    })
}
pub(super) fn donor(g: u8, accepted: [bool; 6]) -> bool {
    DONORS
        .iter()
        .position(|&x| x == g)
        .is_some_and(|i| accepted[i])
}
pub(super) fn accepts(tile: &BattleTransitionTile, light: Light) -> bool {
    if tile.priority_from_row.is_some() {
        return false;
    }
    // The stock palette, or the precise existing source snow coat applied
    // after it. The private winter drawer shifts the same 6 original flecks
    // to ink2; any existing raised verge ink1/3 is deliberately unowned.
    for (shape, pal) in [(TRAIL, ORDINARY), (TRAIL.map(|i| i * 2), INLAND)] {
        if tile.indices != shape {
            continue;
        }
        let mut old = BattleTransitionTile {
            priority_from_row: None,
            indices: shape,
            palette: light.illuminate(pal),
        };
        if tile.palette == old.palette {
            return true;
        }
        coat(&mut old, light, Material::Stone);
        if tile.palette == old.palette {
            return true;
        }
    }
    false
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Axis {
    Horizontal,
    Vertical,
    Junction,
}
fn palette(region: Region) -> Palette {
    match region {
        Region::Meadow => [
            [213, 228, 239],
            [235, 244, 250],
            [196, 214, 229],
            [176, 198, 216],
        ],
        Region::Pine => [
            [213, 228, 239],
            [232, 244, 251],
            [193, 212, 230],
            [170, 191, 212],
        ],
        Region::Shore => [
            [210, 225, 235],
            [232, 242, 248],
            [184, 204, 219],
            [158, 179, 198],
        ],
        Region::Prairie => [
            [214, 226, 232],
            [236, 244, 247],
            [197, 211, 218],
            [174, 192, 201],
        ],
    }
}
fn ink(chart: Chart, x: i32, y: i32, axis: Axis, soft: [bool; 4]) -> u8 {
    let (along, cross) = match axis {
        Axis::Horizontal => (x, y),
        Axis::Vertical => (y, x),
        Axis::Junction => (x, y),
    };
    let grain = hash(x, y, chart.seed ^ 0x63d83595);
    let sweep = match axis {
        Axis::Junction => field(x, y, 44, 44, chart.seed ^ 0xb93a35d1),
        _ => field(along, cross, 83, 28, chart.seed ^ 0xb93a35d1),
    };
    let small = field(along + cross / 3, cross, 19, 13, chart.seed ^ 0x915d5317);
    let packed = (sweep * 3 + small) / 4;
    let local = [
        x.rem_euclid(16),
        15 - x.rem_euclid(16),
        y.rem_euclid(16),
        15 - y.rem_euclid(16),
    ];
    // A thin irregular dusting meets the actual neighboring softer meadow.
    // No fresh white horizontal lines or hard artificial square borders.
    if (0..4).any(|i| soft[i] && local[i] < 1 + small / 96) {
        return if grain < 202 { 1 } else { 0 };
    }
    // Worn compacted snow, small scuffs oriented down the lane rather than
    // the same six dots. Never turn the walked core into deep powder/ice.
    if packed < 82 && grain < 9 {
        3
    } else if packed < 62 && small < 100 && grain < 150 {
        2
    } else if packed < 110 && ((along + small / 17).rem_euclid(13) < 2 && grain < 105 || grain < 29) {
        2
    } else if packed > 176 && grain < 55 {
        1
    } else if grain < 13 {
        2
    } else {
        0
    }
}
pub(super) fn paint(
    tile: &mut BattleTransitionTile,
    light: Light,
    chart: Chart,
    [u, v]: [i32; 2],
    axis: Axis,
    soft: [bool; 4],
) {
    let x = (chart.origin[0] + u) * 8;
    let y = (chart.origin[1] + v) * 8;
    tile.palette = light.illuminate(palette(chart.region));
    tile.indices =
        std::array::from_fn(|i| ink(chart, x + i as i32 % 8, y + i as i32 / 8, axis, soft));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stock_trail_guard_preserves_existing_private_verge_and_varies_packed_axes() {
        let mut tile = BattleTransitionTile {
            priority_from_row: None,
            indices: TRAIL,
            palette: ORDINARY,
        };
        assert!(accepts(&tile, Light::Day));
        coat(&mut tile, Light::Day, Material::Stone);
        assert!(accepts(&tile, Light::Day));
        tile.indices[2] = 1;
        assert!(!accepts(&tile, Light::Day));
        tile.indices = TRAIL.map(|i| i * 2);
        tile.palette = INLAND;
        assert!(accepts(&tile, Light::Day));
        tile.indices[10] = 3;
        assert!(!accepts(&tile, Light::Day));
        let c = super::super::snow_meadow::chart("MnR03C00R00", 24, 24).unwrap();
        let mut horizontal = std::collections::BTreeSet::new();
        let mut vertical = std::collections::BTreeSet::new();
        for v in 0..32 {
            for u in 0..32 {
                paint(
                    &mut tile,
                    Light::Day,
                    c,
                    [u, v],
                    Axis::Horizontal,
                    [false; 4],
                );
                horizontal.insert(tile.indices);
                paint(&mut tile, Light::Day, c, [u, v], Axis::Vertical, [false; 4]);
                vertical.insert(tile.indices);
            }
        }
        assert!(horizontal.len() > 100 && vertical.len() > 100);
        assert_ne!(horizontal, vertical);
        assert_ne!(palette(Region::Prairie), palette(Region::Shore));
        let mut atlas = [0; 64];
        atlas[16..32].fill(6);
        let mut pals = [0; 256];
        assert_eq!(donor_map(&atlas, &pals), [true, false, false, false, false, false]);
        pals[6] = 2;
        assert!(!donor_map(&atlas, &pals)[0]);
    }
}
