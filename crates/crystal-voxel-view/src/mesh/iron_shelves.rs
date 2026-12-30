//! Actual Iron Range Descent ledge parcels, not generic mountains. The
//! source's 16px authored plateau has a real walkable top and a steep wall;
//! the blanket distance-to-edge field had collapsed its rim into a low toe
//! and inflated the interior into tall triangular slabs. Match only three
//! installed ledge groups visible in the paired native R10 proof. The
//! private painted bank aliases below were checked against all indexed art
//! and four collision roles; portals, river/Superior and loose rocks excluded.
use super::super::{GridGeometry, outdoor_mountains};
use crate::profile::{CellShape, MOUNTAIN_LEDGE_HEIGHT, SOURCE_TILE_HEIGHT};
use bevy::prelude::Vec2;
use crystal_render_api::{VisualSourceRegion, VisualTileSource};

const WEST: &[(i32, i32, u16)] = &[
    (11, 12, 0x6a),
    (12, 12, 0x70),
    (13, 12, 0x70),
    (14, 12, 0x6b),
    (21, 12, 0x6a),
    (22, 12, 0x70),
    (23, 12, 0x6b),
    (11, 13, 0x68),
    (12, 13, 0x71),
    (15, 13, 0x70),
    (16, 13, 0x70),
    (17, 13, 0x6b),
    (21, 13, 0x68),
    (22, 13, 0x71),
    (23, 13, 0x69),
    (11, 14, 0x68),
    (12, 14, 0x71),
    (13, 14, 0x71),
    (14, 14, 0x71),
    (15, 14, 0x71),
    (16, 14, 0x71),
    (17, 14, 0x69),
    (21, 14, 0x68),
    (22, 14, 0x6f),
    (23, 14, 0x6d),
    (11, 15, 0x6c),
    (12, 15, 0x72),
    (13, 15, 0x72),
    (14, 15, 0x72),
    (15, 15, 0x72),
    (16, 15, 0x72),
    (17, 15, 0x6d),
    (21, 15, 0x6c),
    (22, 15, 0x6d),
];
// Original mine approach, certified against the same private bank as WEST.
// Raw $96..$a0 lend Johto $68..$72 after their entire indexed drawings match.
// The 23 plots below contain WALL quadrants, unlike the walking cap $71
// and upper walkable edge $70. Portal $73, stairs, cut/hop, plants and
// water remain outside this independent surface-only registry.
const MINE_WALLS: &[(i32, i32, u16)] = &[
    (11, 3, 0x6a),
    (20, 3, 0x6b),
    (9, 4, 0x6b),
    (9, 6, 0x69),
    (11, 6, 0x6c),
    (17, 6, 0x6e),
    (20, 6, 0x69),
    (14, 7, 0x6f),
    (15, 7, 0x72),
    (16, 7, 0x72),
    (17, 7, 0x68),
    (20, 7, 0x69),
    (9, 8, 0x72),
    (10, 8, 0x72),
    (11, 8, 0x6e),
    (14, 8, 0x69),
    (17, 8, 0x6c),
    (19, 8, 0x72),
    (20, 8, 0x6d),
    (11, 9, 0x68),
    (14, 9, 0x69),
    (11, 10, 0x6c),
    (14, 10, 0x6d),
];
const EAST: &[(i32, i32, u16)] = &[
    (0, 7, 0x70),
    (1, 7, 0x70),
    (2, 7, 0x6b),
    (0, 8, 0x71),
    (1, 8, 0x71),
    (2, 8, 0x69),
    (0, 9, 0x71),
    (1, 9, 0x71),
    (2, 9, 0x71),
    (3, 9, 0x6b),
    (0, 10, 0x71),
    (1, 10, 0x71),
    (2, 10, 0x71),
    (3, 10, 0x69),
    (0, 11, 0x72),
    (1, 11, 0x72),
    (2, 11, 0x72),
    (3, 11, 0x6d),
];
const ART: [[u16; 16]; 11] = [
    [
        59, 59, 60, 60, 59, 59, 60, 60, 59, 59, 60, 60, 59, 59, 60, 60,
    ],
    [
        60, 60, 61, 61, 60, 60, 61, 61, 60, 60, 61, 61, 60, 60, 61, 61,
    ],
    [
        60, 43, 44, 44, 43, 59, 60, 60, 59, 59, 60, 60, 59, 59, 60, 60,
    ],
    [
        44, 44, 45, 60, 60, 60, 61, 45, 60, 60, 61, 61, 60, 60, 61, 61,
    ],
    [
        59, 59, 60, 60, 59, 59, 60, 60, 59, 75, 76, 76, 75, 76, 76, 76,
    ],
    [
        60, 60, 61, 61, 60, 60, 61, 61, 76, 76, 77, 61, 76, 76, 76, 77,
    ],
    [
        60, 60, 60, 60, 60, 60, 60, 60, 76, 76, 60, 60, 76, 59, 60, 60,
    ],
    [
        60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 76, 76, 60, 60, 61, 76,
    ],
    [
        44, 44, 44, 44, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60,
    ],
    [60; 16],
    [
        60, 60, 60, 60, 60, 60, 60, 60, 76, 76, 76, 76, 76, 76, 76, 76,
    ],
];
pub(in crate::mesh) fn site(map: &str, p: [i32; 2], s: &VisualTileSource) -> bool {
    let list = match map {
        "MnR10C00R00" => WEST,
        "MnR10C01R00" => EAST,
        _ => return false,
    };
    let c = p[0].rem_euclid(4) as u8;
    let r = p[1].rem_euclid(4) as u8;
    let b = s.metatile_id;
    // Only this inside corner uses two donors within the same 4x4 plot.
    // Grade it with the neighboring western shelf instead of dropping
    // the three walkable quadrants to the valley floor.
    if map == "MnR10C00R00" && (56..60).contains(&p[0]) && (52..56).contains(&p[1]) {
        let (block, glyph) = if c >= 2 && r < 2 { (0x69, 0x3d) } else { (0x71, 0x3c) };
        return s.tileset_id.as_ref() == "johto"
            && s.subtile_column == c
            && s.subtile_row == r
            && b == block
            && s.tile_index == glyph;
    }
    (s.tileset_id.as_ref() == "johto"
        || (s.tileset_id.as_ref() == "johto_modern" && !matches!(b, 0x6a | 0x6b)))
        && (0x68..=0x72).contains(&b)
        && list.contains(&(p[0].div_euclid(4), p[1].div_euclid(4), b))
        && s.subtile_column == c
        && s.subtile_row == r
        && s.tile_index == ART[(b - 0x68) as usize][r as usize * 4 + c as usize]
}
// Actual original four collision quadrants, in NW,NE,SW,SE order.
// Only WALL participates. FLOOR and UP_WALL are expressly excluded:
// $71 is entirely walkable and $70 is its accessible upper ledge.
pub(in crate::mesh) fn blocked_wall(source: &VisualTileSource) -> bool {
    let mask = match source.metatile_id {
        0x68 | 0x6a => 0b0101,
        0x69 | 0x6b => 0b1010,
        0x6c => 0b1101,
        0x6d => 0b1110,
        0x6e => 0b0100,
        0x6f => 0b1000,
        0x72 => 0b1100,
        _ => return false,
    };
    let bit = 2 * (source.subtile_row / 2) + source.subtile_column / 2;
    mask & (1 << bit) != 0
}

/// Only the original mine's authenticated blocked WALL subtiles receive
/// sediment and shallow inward cleavage. Never use this registry for a
/// plateau corner or walking support (the old shelf registry stays exact).
pub(in crate::mesh) fn mine_wall_site(map: &str, p: [i32; 2], s: &VisualTileSource) -> bool {
    if map != "MnR10C00R00"
        || s.tileset_id.as_ref() != "johto"
        || !(0x68..=0x72).contains(&s.metatile_id)
        || !(36..84).contains(&p[0])
        || !(12..44).contains(&p[1])
    {
        return false;
    }
    let c = p[0].rem_euclid(4) as u8;
    let r = p[1].rem_euclid(4) as u8;
    MINE_WALLS.contains(&(p[0].div_euclid(4), p[1].div_euclid(4), s.metatile_id))
        && s.subtile_column == c
        && s.subtile_row == r
        && s.tile_index == ART[(s.metatile_id - 0x68) as usize][r as usize * 4 + c as usize]
        && blocked_wall(s)
}

// The mine's private mixed mineral/grass drawings have no complete stock
// donor. Their blocked wall phases bear the same indexed stone ink as the
// authenticated ledges above. The grass and stair/floor quadrants are not
// wall owners, and no part joins the physical plateau registry.
pub(in crate::mesh) fn mixed_mine_wall_site(map: &str, p: [i32; 2], s: &VisualTileSource) -> bool {
    if map != "MnR10C00R00" {
        return false;
    }
    let (bx, bz) = (p[0].div_euclid(4), p[1].div_euclid(4));
    let c = p[0].rem_euclid(4) as u8;
    let r = p[1].rem_euclid(4) as u8;
    let (b, g) = match (bx, bz) {
        (20, 4 | 5) if c >= 2 => (0xa5, 242), // encounter grass left, wall right
        (11, 4 | 5) if c < 2 => (0xa7, 240), // wall left, encounter grass right
        (12..=15, 6) if r >= 2 => (0xa8, 244), // upper grass, lower wall
        (16, 6) if r >= 2 && c < 2 => (0xa6, 244), // lower-left wall, lower-right stair
        (9, 7) if r < 2 && c >= 2 => (0xa9, 242), // upper-right wall, other floor
        _ => return false,
    };
    // Incoming ridge_steps authenticates the complete $a6 source drawing
    // (top FLOOR/FLOOR, lower WALL/FLOOR) before its four lower-left
    // phases project to Johto $72/$4c. Preserve that exact mine material
    // after projection, while upper caps and the right-hand tread stay
    // entirely under the new stair treatment. The other $a6 at (5,10)
    // is not part of this mine finish, nor is any D7/HOP_DOWN block.
    let exact = s.tileset_id.as_ref() == "mn_iron_descent_thaw"
        && s.metatile_id == b && s.tile_index == g;
    let projected_stair_wall = b == 0xa6 && s.tileset_id.as_ref() == "johto"
        && s.metatile_id == 0x72 && s.tile_index == 0x4c;
    (exact || projected_stair_wall) && s.subtile_column == c && s.subtile_row == r
}

/// Authenticate a shared exposed blocked wall column, not a cap, cave or
/// unrelated donor. All incident real surface cells must be present in the
/// window; a cropped grid margin is not an exposed wall.
pub(in crate::mesh) fn wall_chart<'a>(
    point: Vec2,
    g: &GridGeometry,
    origin: [i32; 2],
    regions: &[VisualSourceRegion],
    source: &impl Fn(usize) -> (&'a VisualTileSource, CellShape),
) -> Option<Vec2> {
    wall_chart_for(point, g, origin, regions, source, site)
}
/// The mine-specific face registry intentionally does not change the old
/// plateau chart. Only the existing exposed mid-wall rings may recess.
pub(in crate::mesh) fn mine_wall_chart<'a>(
    point: Vec2,
    g: &GridGeometry,
    origin: [i32; 2],
    regions: &[VisualSourceRegion],
    source: &impl Fn(usize) -> (&'a VisualTileSource, CellShape),
) -> Option<Vec2> {
    // The extra matcher is irrelevant to the other cliffs of Iron Descent.
    // Reject those columns before visiting the four neighbouring source cells.
    let absolute = point + Vec2::new(origin[0] as f32, origin[1] as f32);
    if !regions.iter().any(|region| {
        let local = absolute - region.origin.as_vec2();
        region.map_id.as_ref() == "MnR10C00R00"
            && (36.0..=84.0).contains(&local.x)
            && (12.0..=44.0).contains(&local.y)
    }) {
        return None;
    }
    wall_chart_for(point, g, origin, regions, source, mine_wall_site)
}
fn wall_chart_for<'a>(
    point: Vec2,
    g: &GridGeometry,
    origin: [i32; 2],
    regions: &[VisualSourceRegion],
    source: &impl Fn(usize) -> (&'a VisualTileSource, CellShape),
    exact_site: impl Fn(&str, [i32; 2], &VisualTileSource) -> bool,
) -> Option<Vec2> {
    let mut chart = None;
    let mut exterior = false;
    for delta in [
        Vec2::new(-0.001, -0.001),
        Vec2::new(0.001, -0.001),
        Vec2::new(-0.001, 0.001),
        Vec2::new(0.001, 0.001),
    ] {
        let x = (point.x + delta.x).floor() as i32;
        let z = (point.y + delta.y).floor() as i32;
        if x < 0 || z < 0 || x >= g.width as i32 || z >= g.height as i32 {
            return None;
        }
        let (s, shape) = source(z as usize * g.width + x as usize);
        if !outdoor_mountains::permanent(s, shape) {
            exterior = true;
            continue;
        }
        let world = [x + origin[0], z + origin[1]];
        let owner = regions.iter().find(|r| {
            world[0] >= r.origin.x
                && world[1] >= r.origin.y
                && world[0] < r.origin.x + r.size.x as i32
                && world[1] < r.origin.y + r.size.y as i32
        })?;
        if !exact_site(
            &owner.map_id,
            [world[0] - owner.origin.x, world[1] - owner.origin.y],
            s,
        ) || !blocked_wall(s)
        {
            return None;
        }
        chart = Some(
            point + Vec2::new(origin[0] as f32, origin[1] as f32) - owner.origin.as_vec2()
                + Vec2::new(
                    if owner.map_id.as_ref() == "MnR10C01R00" {
                        128.
                    } else {
                        0.
                    },
                    0.,
                ),
        );
    }
    if !exterior {
        return None;
    }
    chart
}

/// Small coherent recess of existing middle mineral rings along the same
/// source column. Zero at both cap and toe; no outward bulge into the path.
/// Linking by source chart instead of triangle hides no seams or vertices.
pub(in crate::mesh) fn wall_cleavage(chart: Vec2, inward: Vec2, fraction: f32) -> Vec2 {
    if !(0.10..0.90).contains(&fraction) {
        return Vec2::ZERO;
    }
    let f = (fraction - 0.10) / 0.80;
    let envelope = (std::f32::consts::PI * f).sin().powi(2);
    // Broad oblique strata, not one independent dent per triangle.
    let bed = (fraction * std::f32::consts::TAU * 1.7 + chart.x * 0.19 + chart.y * 0.13).sin();
    let broad = (chart.x * 0.39 - chart.y * 0.31).sin();
    let amount = (0.105 + 0.045 * bed + 0.025 * broad) * envelope;
    inward.normalize_or_zero() * amount
}

fn rise(world: Vec2, tile: f32) -> f32 {
    // Subtle unequal bed weathering on the native high shelf. Adjacent
    // samples differ only a small fraction of a tile and never form a hill.
    let erode = 0.027
        + 0.020 * (world.x * 0.29 + world.y * 0.17).sin() * (world.y * 0.24 - world.x * 0.12).cos();
    (MOUNTAIN_LEDGE_HEIGHT / SOURCE_TILE_HEIGHT - erode) * tile
}
/// A single shared integer corner feeds both the visible mineral mesh and
/// within-cell walking support. Check all source-side incident cells, so
/// adjacent courses use the same real corner even at a connected boundary.
pub(in crate::mesh) fn corner<'a>(
    point: Vec2,
    g: &GridGeometry,
    origin: [i32; 2],
    regions: &[VisualSourceRegion],
    source: &impl Fn(usize) -> (&'a VisualTileSource, CellShape),
) -> Option<f32> {
    if point.x.fract() != 0. || point.y.fract() != 0. {
        return None;
    }
    let world = point + Vec2::new(origin[0] as f32, origin[1] as f32);
    for [dx, dz] in [[-1, -1], [0, -1], [-1, 0], [0, 0]] {
        let x = point.x as i32 + dx;
        let z = point.y as i32 + dz;
        if x < 0 || z < 0 || x >= g.width as i32 || z >= g.height as i32 {
            continue;
        }
        let (s, shape) = source(z as usize * g.width + x as usize);
        if !outdoor_mountains::permanent(s, shape) {
            continue;
        }
        let [wx, wz] = [x + origin[0], z + origin[1]];
        let owner = regions.iter().find(|r| {
            wx >= r.origin.x
                && wz >= r.origin.y
                && wx < r.origin.x + r.size.x as i32
                && wz < r.origin.y + r.size.y as i32
        });
        let Some(owner) = owner else {
            continue;
        };
        if site(
            owner.map_id.as_ref(),
            [wx - owner.origin.x, wz - owner.origin.y],
            s,
        ) {
            // Both connected map roots sample one stable chart.
            let chart = world - owner.origin.as_vec2()
                + Vec2::new(
                    if owner.map_id.as_ref() == "MnR10C01R00" {
                        128.
                    } else {
                        0.
                    },
                    0.,
                );
            return Some(rise(chart, g.tile_height));
        }
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::source_with_tile;
    #[test]
    fn native_mine_wall_phases_only_and_no_new_plateau_owner() {
        use bevy::prelude::{IVec2, UVec2};
        let mut count = 0;
        for &(bx, by, b) in MINE_WALLS {
            for row in 0..4 {
                for col in 0..4 {
                    let p = [bx * 4 + col, by * 4 + row];
                    let s = source_with_tile(
                        b,
                        col as u8,
                        row as u8,
                        ART[(b - 0x68) as usize][(row * 4 + col) as usize],
                    );
                    assert_eq!(mine_wall_site("MnR10C00R00", p, &s), blocked_wall(&s));
                    assert!(
                        !site("MnR10C00R00", p, &s),
                        "never add mine support corners"
                    );
                    assert!(!mine_wall_site("MnR10C01R00", p, &s));
                    let mut wrong = s.clone();
                    wrong.tile_index = 0xff;
                    assert!(!mine_wall_site("MnR10C00R00", p, &wrong));
                    count += usize::from(mine_wall_site("MnR10C00R00", p, &s));
                }
            }
        }
        assert_eq!(count, 192);
        assert!(!mine_wall_site(
            "MnR10C00R00",
            [72, 34],
            &source_with_tile(0x73, 0, 2, 0x46)
        ));
        assert!(!mine_wall_site(
            "MnR10C00R00",
            [72, 24],
            &source_with_tile(0x71, 0, 0, 60)
        ));
        assert!(!mine_wall_site(
            "MnR10C00R00",
            [48, 17],
            &source_with_tile(0x71, 0, 1, 60)
        ));
        let wall = [
            source_with_tile(0x72, 0, 3, 76),
            source_with_tile(0x72, 1, 3, 76),
            source_with_tile(0x01, 0, 0, 6),
            source_with_tile(0x01, 1, 0, 6),
        ];
        let get = |i: usize| (&wall[i], crate::profile::shape_for_source(&wall[i]));
        let g = GridGeometry {
            width: 2,
            height: 2,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let r = [VisualSourceRegion {
            map_id: "MnR10C00R00".into(),
            origin: IVec2::ZERO,
            size: UVec2::new(128, 80),
        }];
        let edge = Vec2::new(0.5, 1.);
        let chart =
            mine_wall_chart(edge, &g, [76, 35], &r, &get).expect("actual source front wall");
        assert_eq!(chart, Vec2::new(76.5, 36.));
        assert!(wall_chart(edge, &g, [76, 35], &r, &get).is_none());
        assert!(
            mine_wall_chart(Vec2::new(0., 1.), &g, [76, 35], &r, &get).is_none(),
            "clipped edge"
        );
        assert!(corner(Vec2::new(1., 1.), &g, [76, 35], &r, &get).is_none());
        let into = Vec2::NEG_Y;
        assert_eq!(wall_cleavage(chart, into, 0.), Vec2::ZERO);
        assert_eq!(wall_cleavage(chart, into, 1.), Vec2::ZERO);
        let recess = wall_cleavage(chart, into, 0.5);
        assert!(recess.y < 0. && recess.length() <= 0.176);
    }

    #[test]
    fn native_blocked_wall_cleavage_preserves_cap_toe_and_connected_owner() {
        use bevy::prelude::{IVec2, UVec2};
        let wall = source_with_tile(0x72, 0, 3, 76);
        let floor = source_with_tile(0x71, 0, 0, 60);
        let outside = source_with_tile(0x01, 0, 0, 6);
        assert!(blocked_wall(&wall));
        assert!(!blocked_wall(&floor));
        assert!(!blocked_wall(&source_with_tile(0x70, 0, 0, 59)));
        assert!(!blocked_wall(&source_with_tile(0x6a, 2, 0, 44)));
        let g = GridGeometry {
            width: 2,
            height: 2,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut region = VisualSourceRegion {
            map_id: "MnR10C01R00".into(),
            origin: IVec2::ZERO,
            size: UVec2::new(64, 80),
        };
        let cells = [wall.clone(), wall.clone(), outside.clone(), outside.clone()];
        let source = |i: usize| (&cells[i], crate::profile::shape_for_source(&cells[i]));
        let edge = Vec2::new(0.5, 1.);
        let chart = wall_chart(edge, &g, [4, 47], std::slice::from_ref(&region), &source).unwrap();
        assert_eq!(chart, Vec2::new(132.5, 48.));
        region.origin = IVec2::new(128, 0);
        assert_eq!(
            wall_chart(edge, &g, [132, 47], std::slice::from_ref(&region), &source),
            Some(chart)
        );
        assert!(
            wall_chart(
                Vec2::new(0., 1.),
                &g,
                [132, 47],
                std::slice::from_ref(&region),
                &source
            )
            .is_none()
        );
        let interior = Vec2::new(0.5, 0.5);
        assert!(
            wall_chart(
                interior,
                &g,
                [132, 47],
                std::slice::from_ref(&region),
                &source
            )
            .is_none()
        );
        let wrong = [
            floor.clone(),
            wall.clone(),
            outside.clone(),
            outside.clone(),
        ];
        assert!(
            wall_chart(edge, &g, [132, 47], std::slice::from_ref(&region), &|i| (
                &wrong[i],
                crate::profile::shape_for_source(&wrong[i])
            ))
            .is_none()
        );
        let inward = Vec2::new(0., -0.3);
        for f in [0., 0.10, 0.90, 1.] {
            assert_eq!(wall_cleavage(chart, inward, f), Vec2::ZERO);
        }
        for k in 0..100 {
            let f = k as f32 / 100.;
            let chip = wall_cleavage(chart, inward, f);
            let adjacent = wall_cleavage(chart + Vec2::X, inward, f);
            assert!(chip.x.abs() < 1e-6 && chip.y <= 0. && chip.length() <= 0.176);
            assert!((chip - adjacent).length() < 0.022);
        }
        assert!(wall_cleavage(chart, inward, 0.5).length() > 0.03);
    }

    #[test]
    fn exact_fifty_two_native_ledge_parcels_and_no_foreign_roles() {
        let mut count = 0;
        for (map, list) in [("MnR10C00R00", WEST), ("MnR10C01R00", EAST)] {
            for &(x, y, b) in list {
                for r in 0..4 {
                    for c in 0..4 {
                        let mut s = source_with_tile(
                            b,
                            c,
                            r,
                            ART[(b - 0x68) as usize][r as usize * 4 + c as usize],
                        );
                        let p = [x * 4 + c as i32, y * 4 + r as i32];
                        assert!(site(map, p, &s));
                        count += 1;
                        assert!(!site("MnR11C00R00", p, &s));
                        s.tile_index = 0;
                        assert!(!site(map, p, &s));
                    }
                }
            }
        }
        assert_eq!(count, 52 * 16);
        for z in 0..80 {
            for x in 0..128 {
                let p = Vec2::new(x as f32, z as f32);
                let h = rise(p, 8.);
                assert!(h > 15.5 && h < 16.);
                assert!((h - rise(p + Vec2::X, 8.)).abs() < 0.05);
            }
        }
    }
    #[test]
    fn exact_east_shelf_corner_stays_attached_across_connected_origin() {
        use bevy::prelude::{IVec2, UVec2};
        let s = source_with_tile(0x71, 0, 0, 60);
        let shape = crate::profile::shape_for_source(&s);
        let g = GridGeometry {
            width: 1,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let source = |_| (&s, shape);
        let mut region = VisualSourceRegion {
            map_id: "MnR10C01R00".into(),
            origin: IVec2::ZERO,
            size: UVec2::new(64, 80),
        };
        let a = corner(
            Vec2::ZERO,
            &g,
            [4, 36],
            std::slice::from_ref(&region),
            &source,
        )
        .unwrap();
        region.origin = IVec2::new(128, 0);
        let b = corner(
            Vec2::ZERO,
            &g,
            [132, 36],
            std::slice::from_ref(&region),
            &source,
        )
        .unwrap();
        assert_eq!(a, b);
        assert!(
            corner(
                Vec2::ZERO,
                &g,
                [132, 36],
                std::slice::from_ref(&region),
                &|_| (&s, CellShape::Water)
            )
            .is_none()
        );
        region.map_id = "MnR11C00R00".into();
        assert!(
            corner(
                Vec2::ZERO,
                &g,
                [132, 36],
                std::slice::from_ref(&region),
                &source
            )
            .is_none()
        );
    }
}
