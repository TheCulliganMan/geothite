//! Inward geological slopes inside permanent native rock footprints.
use bevy::prelude::Vec2;
use crystal_render_api::{VisualSourceRegion, VisualTile, VisualTileSource};

use super::GridGeometry;
use super::{cave_cliff, outdoor_mountains};
use crate::profile::{CellShape, MOUNTAIN_CLIFF_HEIGHT, SOURCE_TILE_HEIGHT};

#[path="iron_shelves.rs"]
pub(in crate::mesh) mod iron_shelves;

pub(super) struct Field {
    corners: Vec<Vec2>,
}

fn source_location(
    point: Vec2,
    origin: [i32; 2],
    regions: &[VisualSourceRegion],
) -> (Vec2, Option<&str>) {
    let p = point + Vec2::new(origin[0] as f32, origin[1] as f32);
    let owner = regions.iter().min_by(|a, b| {
        let distance = |r: &VisualSourceRegion| {
            let lo = r.origin.as_vec2();
            let hi = lo + r.size.as_vec2();
            p.distance_squared(p.clamp(lo, hi))
        };
        distance(a)
            .total_cmp(&distance(b))
            .then_with(|| a.map_id.cmp(&b.map_id))
    });
    (
        p - owner.map_or(Vec2::ZERO, |r| r.origin.as_vec2()),
        owner.map(|region| region.map_id.as_ref()),
    )
}

pub(super) fn height(
    point: Vec2,
    origin: [i32; 2],
    regions: &[VisualSourceRegion],
    distance: f32,
    tile: f32,
) -> f32 {
    let (source, map) = source_location(point, origin, regions);
    let bed = cave_cliff::slab(
        source.x * 0.15 + source.y * 0.035 + 17.,
        source.y * 0.17 - source.x * 0.04 - 31.,
    );
    let ridge = cave_cliff::slab(source.x * 0.095 - 43., source.y * 0.105 + 23.);
    let toe = 0.32 + bed * 0.12;
    let rise = distance * (1.40 + bed * 0.65);
    // Shape the complete body. Keeping a native two/four-tile shaft beneath
    // this field made even a low summit read as a box with a pointed lid.
    let body = (toe + rise.min(3.2 + ridge.abs() * 3.2 - toe)) * tile;
    if map == Some("Route36") {
        // The narrow ridge lost its native two-cell body in the shared
        // reshaping. Restore that rise inside the footprint, fading it into
        // the seated margin rather than lifting a vertical shaft or rim.
        let inward = (distance / 1.5).clamp(0., 1.);
        let retained_body = MOUNTAIN_CLIFF_HEIGHT / SOURCE_TILE_HEIGHT;
        body + retained_body * tile * inward * inward * (3. - 2. * inward)
    } else {
        body
    }
}

// The five rock blocks beside Minneapolis's waterfall form a straight
// west bank and an L-shaped east bank. Include the joins at row 16 and
// column 76 in the relief. The outer rim stays on the native mountain toe.
fn waterfall_shelf([x, z]: [i32; 2]) -> Option<f32> {
    let row = usize::try_from(z - 13).ok()?;
    let west = [
        [0.72, 1.02, 1.08],
        [0.98, 1.43, 1.58],
        [1.05, 1.54, 1.44],
        [0.91, 1.36, 1.29],
        [0.86, 1.31, 1.32],
        [0.95, 1.19, 1.24],
        [0.64, 0.80, 0.95],
    ];
    let east = [
        [1.00, 0.94, 0.76],
        [1.29, 1.14, 0.85],
        [1.22, 1.31, 0.93],
        [1.57, 1.41, 1.04],
        [1.58, 1.49, 1.28],
        [1.31, 1.35, 1.34],
        [0.91, 1.02, 0.85],
    ];
    let bend = [
        [0.90, 1.04, 0.97, 0.64],
        [1.21, 1.26, 1.08, 0.73],
        [0.78, 0.98, 0.89, 0.62],
    ];
    match x {
        61..=63 => Some(west.get(row)?[(x - 61) as usize]),
        73..=75 => Some(east.get(row)?[(x - 73) as usize]),
        76..=79 if row >= 4 => Some(bend.get(row - 4)?[(x - 76) as usize]),
        _ => None,
    }
}

// Actual installed 2603 MnMankato source, Johto WALL metatile $0a.
// Keep the broad north bluff and $71 adjoining cliff courses untouched. These
// disconnected smaller authored lots are one or two source blocks, and the
// two-block beds span their shared interior seam instead of two pyramids.
fn mankato_shelf(base: [i32; 2], point: [i32; 2]) -> Option<f32> {
    let (origin, extent, variant) = match base {
        [72 | 76, 8] => ([72, 8], [8, 4], 0),
        [84, 16 | 20] => ([84, 16], [4, 8], 1),
        [8, 12 | 16] => ([8, 12], [4, 8], 0),
        [8, 40 | 44] => ([8, 40], [4, 8], 1),
        [12 | 16, 60] => ([12, 60], [8, 4], 1),
        [80, 12] | [8, 32] | [12, 36] | [12, 52] | [80, 56] => {
            (base, [4, 4], ((base[0] + 2 * base[1]) / 4).rem_euclid(3))
        }
        _ => return None,
    };
    let [x, z] = [point[0] - origin[0], point[1] - origin[1]];
    // All outward perimeter vertices remain on the original continuous toe.
    if x <= 0 || z <= 0 || x >= extent[0] || z >= extent[1] {
        return None;
    }
    if extent == [4, 4] {
        let heights = match variant {
            0 => [[0.81, 1.14, 1.35], [0.95, 1.29, 1.12], [0.66, 0.92, 0.87]],
            1 => [[1.15, 0.88, 0.77], [1.31, 1.14, 0.98], [1.04, 0.79, 0.64]],
            _ => [[0.74, 1.08, 1.14], [0.91, 1.20, 1.38], [0.84, 0.94, 1.02]],
        };
        return Some(heights[(z - 1) as usize][(x - 1) as usize]);
    }
    // A moderately raised, weathered bed instead of a single central tip.
    // The midpoint at a native metatile boundary is an ordinary bed sample,
    // never an exposed rock edge. Each bed has a different asymmetric crest.
    let heights = [
        [0.68, 0.92, 1.22, 1.29, 1.15, 1.24, 0.83],
        [0.95, 1.36, 1.58, 1.48, 1.54, 1.31, 1.02],
        [0.64, 0.93, 1.09, 1.03, 1.21, 0.85, 0.72],
    ];
    let (along, across) = if extent[0] > extent[1] {
        (x - 1, z - 1)
    } else {
        (z - 1, x - 1)
    };
    let along = if variant == 1 { 6 - along } else { along };
    Some(heights[across as usize][along as usize])
}

// Isolated shore rocks are only four source cells wide. A
// distance-to-edge ridge there has just one peak. Set the
// nine interior corners of each rock to an uneven, weathered shelf and
// leave every perimeter vertex on the shared mountain toe.
pub(super) fn lakeside_outcrop(
    point: Vec2,
    origin: [i32; 2],
    regions: &[VisualSourceRegion],
    cell: &VisualTileSource,
) -> Option<f32> {
    if cell.metatile_id != 0x0a {
        return None;
    }
    let col = usize::from(cell.subtile_column);
    let row = usize::from(cell.subtile_row);
    let native = [
        [0x2b, 0x2c, 0x2c, 0x2d],
        [0x3b, 0x3c, 0x3c, 0x3d],
        [0x3b, 0x3c, 0x3c, 0x3d],
        [0x4b, 0x4c, 0x4c, 0x4d],
    ];
    if cell.tile_index != *native.get(row)?.get(col)? {
        return None;
    }
    let (p, map) = source_location(point, origin, regions);
    let base = [p.x as i32 - col as i32, p.y as i32 - row as i32];
    if map == Some("MnMinneapolis")
        && cell.tileset_id.as_ref() == "johto_modern"
        && matches!(base, [60 | 72, 12 | 16] | [76, 16])
    {
        return waterfall_shelf([p.x as i32, p.y as i32]);
    }
    if map == Some("MnMankato") && cell.tileset_id.as_ref() == "johto" {
        return mankato_shelf(base, [p.x as i32, p.y as i32]);
    }
    let col = col.checked_sub(1)?;
    let row = row.checked_sub(1)?;
    // First Light's single-block WALL drawings at the water. Match the
    // source address so inland blocks and contiguous ridges keep their
    // relief even when the neighboring rock is outside the streamed grid.
    let shape = match (map?, cell.tileset_id.as_ref(), base) {
        ("MnGrandMarais", "johto", [20, 36]) | ("MnLakeItasca", "johto", [68, 20]) => 0,
        ("MnGrandMarais", "johto", [68, 44]) | ("MnMilleLacs", "johto", [68, 56]) => 1,
        ("MnGrandMarais", "johto", [68, 60]) | ("MnMinneapolis", "johto_modern", [28, 68]) => 2,
        (
            "MnDuluth",
            "johto_modern",
            [244, 40]
            | [240, 80]
            | [192, 92]
            | [240, 92]
            | [124, 96]
            | [144, 100]
            | [192, 104]
            | [240, 104]
            | [124, 112]
            | [196, 120]
            | [240, 120]
            | [60, 124]
            | [56, 132]
            | [220, 132]
            | [156, 136]
            | [180, 136]
            | [52, 140]
            | [188, 140]
            | [8, 152]
            | [160, 152]
            | [228, 152]
            | [168, 156]
            | [12, 164]
            | [48, 168]
            | [244, 168]
            | [36, 172]
            | [216, 172]
            | [220, 176],
        ) => (base[0] + 2 * base[1]) / 4 % 3,
        _ => return None,
    };
    let heights = match shape {
        0 => [[0.84, 1.32, 1.25], [0.93, 1.27, 1.12], [0.72, 0.86, 0.62]],
        1 => [[0.70, 0.82, 0.97], [1.23, 1.14, 0.96], [1.17, 1.01, 0.65]],
        _ => [[1.28, 1.11, 0.76], [1.38, 1.26, 0.83], [0.88, 0.96, 0.73]],
    };
    Some(heights[row][col])
}

impl Field {
    pub(super) fn new(
        cells: &[&VisualTile],
        shapes: &[CellShape],
        g: &GridGeometry,
        origin: [i32; 2],
        regions: &[VisualSourceRegion],
    ) -> Self {
        let rock = cells
            .iter()
            .zip(shapes)
            .map(|(c, &s)| outdoor_mountains::permanent(&c.source, s))
            .collect::<Vec<_>>();
        let at = |x: i32, z: i32| -> Option<bool> {
            (x >= 0 && z >= 0 && x < g.width as i32 && z < g.height as i32)
                .then(|| rock[z as usize * g.width + x as usize])
        };
        let mut corners = vec![Vec2::ZERO; (g.width + 1) * (g.height + 1)];
        for z in 0..=g.height {
            for x in 0..=g.width {
                if ![[-1, -1], [0, -1], [-1, 0], [0, 0]]
                    .into_iter()
                    .any(|[dx, dz]| at(x as i32 + dx, z as i32 + dz) == Some(true))
                {
                    continue;
                }
                let p = Vec2::new(x as f32, z as f32);
                let (source, _) = source_location(p, origin, regions);
                // Broad linear mineral beds vary the slope along a run. The
                // field stays inside the rock; it never bulges onto the path.
                let width =
                    0.32 + cave_cliff::slab(source.x * 0.17 + 17., source.y * 0.17 - 31.) * 0.08;
                let mut cuts = [0.0_f32; 4];
                for cz in z as i32 - 4..=z as i32 + 4 {
                    for cx in x as i32 - 4..=x as i32 + 4 {
                        if at(cx, cz) != Some(true) {
                            continue;
                        }
                        for (side, dx, dz, a, b) in [
                            (
                                0,
                                -1,
                                0,
                                Vec2::new(cx as f32, cz as f32),
                                Vec2::new(cx as f32, cz as f32 + 1.),
                            ),
                            (
                                1,
                                1,
                                0,
                                Vec2::new(cx as f32 + 1., cz as f32),
                                Vec2::new(cx as f32 + 1., cz as f32 + 1.),
                            ),
                            (
                                2,
                                0,
                                -1,
                                Vec2::new(cx as f32, cz as f32),
                                Vec2::new(cx as f32 + 1., cz as f32),
                            ),
                            (
                                3,
                                0,
                                1,
                                Vec2::new(cx as f32, cz as f32 + 1.),
                                Vec2::new(cx as f32 + 1., cz as f32 + 1.),
                            ),
                        ] {
                            // A cropped source window is not a geological edge.
                            if at(cx + dx, cz + dz) != Some(false) {
                                continue;
                            }
                            let outward = Vec2::new(dx as f32, dz as f32);
                            if (p - a).dot(-outward) < -0.0001 {
                                continue;
                            }
                            let nearest = a
                                + (b - a)
                                    * ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
                            let t = (1. - p.distance(nearest) / 4.).clamp(0., 1.);
                            cuts[side] = cuts[side].max(width * t * t * (3. - 2. * t));
                        }
                    }
                }
                corners[z * (g.width + 1) + x] = Vec2::new(cuts[0] - cuts[1], cuts[2] - cuts[3]);
            }
        }
        Self { corners }
    }

    pub(super) fn inset(&self, point: Vec2, g: &GridGeometry) -> Vec2 {
        if point.x < 0. || point.y < 0. || point.x > g.width as f32 || point.y > g.height as f32 {
            return Vec2::ZERO;
        }
        let x = (point.x.floor() as usize).min(g.width - 1);
        let z = (point.y.floor() as usize).min(g.height - 1);
        let i = z * (g.width + 1) + x;
        let (u, v) = (point.x - x as f32, point.y - z as f32);
        self.corners[i].lerp(self.corners[i + 1], u).lerp(
            self.corners[i + g.width + 1].lerp(self.corners[i + g.width + 2], u),
            v,
        )
    }
}

pub(super) fn slope(fraction: f32) -> f32 {
    // One planar flank avoids universal horizontal bends at fixed fractions
    // of every cliff's height. The existing lower mineral weathering remains.
    fraction
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::shape_for_source;
    use bevy::prelude::{IVec2, UVec2};
    use crystal_render_api::VisualWorldFrame;

    fn fixture() -> (VisualWorldFrame, GridGeometry) {
        let mut source = super::super::tests::source_with_tile(0x0a, 1, 1, 0x3c);
        source.tileset_id = "johto".into();
        let flat = super::super::tests::source_with_tile(1, 0, 0, 5);
        let mut sources = vec![flat; 144];
        for z in 2..10 {
            for x in 2..10 {
                sources[z * 12 + x] = source.clone();
            }
        }
        (
            super::super::tests::frame(12, 12, sources),
            GridGeometry {
                width: 12,
                height: 12,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            },
        )
    }

    #[test]
    fn marais_outcrops_stay_low_on_their_own_native_inner_corners() {
        let shift = IVec2::new(14, -12);
        let mut region = VisualSourceRegion {
            map_id: "MnGrandMarais".into(),
            origin: shift,
            size: UVec2::new(80, 76),
        };
        let mut rock = super::super::tests::source_with_tile(0x0a, 1, 1, 0x3c);
        rock.tileset_id = "johto".into();
        let drawing = [
            [0x2b, 0x2c, 0x2c, 0x2d],
            [0x3b, 0x3c, 0x3c, 0x3d],
            [0x3b, 0x3c, 0x3c, 0x3d],
            [0x4b, 0x4c, 0x4c, 0x4d],
        ];
        for base in [IVec2::new(20, 36), IVec2::new(68, 44), IVec2::new(68, 60)] {
            let mut heights = Vec::new();
            for (row, glyphs) in drawing.iter().enumerate() {
                for (col, &glyph) in glyphs.iter().enumerate() {
                    rock.subtile_column = col as u8;
                    rock.subtile_row = row as u8;
                    rock.tile_index = glyph;
                    let point = Vec2::new(col as f32, row as f32);
                    let sample = lakeside_outcrop(
                        point,
                        (base + shift).to_array(),
                        std::slice::from_ref(&region),
                        &rock,
                    );
                    if col == 0 || row == 0 {
                        assert_eq!(sample, None);
                    } else {
                        heights.push(sample.expect("interior bedrock"));
                    }
                }
            }
            assert!(heights.iter().all(|h| (0.5..1.5).contains(h)));
            assert!(heights.iter().any(|&h| h > heights[4]));
        }
        let point = Vec2::splat(3.);
        let origin = (IVec2::new(68, 60) + shift).to_array();
        assert_eq!(
            lakeside_outcrop(point, [0, 0], std::slice::from_ref(&region), &rock),
            None
        );
        rock.tile_index = 0x14;
        assert_eq!(
            lakeside_outcrop(point, origin, std::slice::from_ref(&region), &rock),
            None
        );
        rock.tile_index = 0x4d;
        region.map_id = "MnDuluth".into();
        assert_eq!(lakeside_outcrop(point, origin, &[region], &rock), None);
    }

    #[test]
    fn mankato_small_native_rock_beds_keep_perimeter_and_shared_seams() {
        let regions = [VisualSourceRegion {
            map_id: "MnMankato".into(),
            origin: IVec2::new(-12, 24),
            size: UVec2::new(96, 72),
        }];
        let drawing = [
            [0x2b, 0x2c, 0x2c, 0x2d],
            [0x3b, 0x3c, 0x3c, 0x3d],
            [0x3b, 0x3c, 0x3c, 0x3d],
            [0x4b, 0x4c, 0x4c, 0x4d],
        ];
        let sample = |x: i32, z: i32, offset: IVec2, family: &str, block: u16, bad: bool| {
            let (col, row) = (x.rem_euclid(4) as usize, z.rem_euclid(4) as usize);
            let mut rock = super::super::tests::source_with_tile(
                block,
                col as u8,
                row as u8,
                if bad { 0x14 } else { drawing[row][col] },
            );
            rock.tileset_id = family.into();
            let point = (IVec2::new(x, z) + regions[0].origin - offset).as_vec2();
            lakeside_outcrop(point, offset.to_array(), &regions, &rock)
        };
        for ([x, z], [w, h]) in [
            ([72, 8], [8, 4]),
            ([84, 16], [4, 8]),
            ([8, 12], [4, 8]),
            ([8, 40], [4, 8]),
            ([12, 60], [8, 4]),
            ([80, 12], [4, 4]),
            ([8, 32], [4, 4]),
            ([12, 36], [4, 4]),
            ([12, 52], [4, 4]),
            ([80, 56], [4, 4]),
        ] {
            let mut heights = Vec::new();
            for dy in 0..h {
                for dx in 0..w {
                    let first = sample(x + dx, z + dy, IVec2::ZERO, "johto", 0x0a, false);
                    assert_eq!(
                        first,
                        sample(x + dx, z + dy, IVec2::new(13, -9), "johto", 0x0a, false),
                        "same retained rock under changed scroll origin"
                    );
                    if dx == 0 || dy == 0 {
                        assert_eq!(first, None);
                    } else {
                        heights.push(first.expect("native interior bed"));
                    }
                }
            }
            assert!(heights.iter().all(|h| (0.6..=1.6).contains(h)));
            assert!(heights.iter().any(|h| (h - heights[0]).abs() > 0.2));
        }
        assert!(sample(76, 10, IVec2::ZERO, "johto", 0x0a, false).is_some());
        assert!(sample(86, 20, IVec2::ZERO, "johto", 0x0a, false).is_some());
        assert_eq!(
            sample(13, 5, IVec2::ZERO, "johto", 0x0a, false),
            None,
            "broad north bluff retains mountain profile"
        );
        assert_eq!(sample(81, 13, IVec2::ZERO, "johto", 0x0a, true), None);
        assert_eq!(
            sample(81, 13, IVec2::ZERO, "johto_modern", 0x0a, false),
            None
        );
        assert_eq!(sample(81, 13, IVec2::ZERO, "johto", 0x71, false), None);
    }

    #[test]
    fn minneapolis_waterfall_has_two_coherent_banks_and_an_open_channel() {
        let regions = [VisualSourceRegion {
            map_id: "MnMinneapolis".into(),
            origin: IVec2::new(-16, 8),
            size: UVec2::new(160, 128),
        }];
        let mut rock = super::super::tests::source_with_tile(0x0a, 2, 0, 0x2c);
        rock.tileset_id = "johto_modern".into();
        let sample = |x, z, cell: &VisualTileSource| {
            let origin = IVec2::new(x, z) + regions[0].origin;
            lakeside_outcrop(Vec2::ZERO, origin.to_array(), &regions, cell)
        };
        for x in [62, 74] {
            let join = sample(x, 16, &rock).expect("shared north-south seam");
            assert!((1.0..1.6).contains(&join));
            assert_eq!(sample(x, 12, &rock), None);
        }
        assert_eq!(sample(66, 16, &rock), None);
        rock.subtile_column = 0;
        rock.subtile_row = 2;
        rock.tile_index = 0x3b;
        assert!(sample(76, 18, &rock).is_some());
        assert_eq!(sample(76, 14, &rock), None);
        rock.tile_index = 0x14;
        assert_eq!(sample(76, 18, &rock), None);
    }

    #[test]
    fn lakeside_outcrops_require_the_native_town_drawing_at_the_shore() {
        for (map, family, base) in [
            ("MnLakeItasca", "johto", [68, 20]),
            ("MnMilleLacs", "johto", [68, 56]),
            ("MnMinneapolis", "johto_modern", [28, 68]),
            ("MnDuluth", "johto_modern", [244, 40]),
            ("MnDuluth", "johto_modern", [220, 176]),
        ] {
            let regions = [VisualSourceRegion {
                map_id: map.into(),
                origin: IVec2::ZERO,
                size: UVec2::splat(256),
            }];
            let mut rock = super::super::tests::source_with_tile(0x0a, 2, 2, 0x3c);
            rock.tileset_id = family.into();
            let point = Vec2::splat(2.);
            let cap = lakeside_outcrop(point, base, &regions, &rock).expect("lake rock");
            assert!((0.5..1.5).contains(&cap));
            assert_eq!(lakeside_outcrop(point, [0, 0], &regions, &rock), None);
            rock.tileset_id = "kanto".into();
            assert_eq!(lakeside_outcrop(point, base, &regions, &rock), None);
        }
    }

    #[test]
    fn upper_slopes_recede_inside_the_body_without_crossing_or_collapsing_caps() {
        let (frame, g) = fixture();
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        let shapes = cells
            .iter()
            .map(|c| shape_for_source(&c.source))
            .collect::<Vec<_>>();
        let field = Field::new(&cells, &shapes, &g, [0, 0], &[]);
        assert!((0.2..0.4).contains(&field.inset(Vec2::new(2., 6.), &g).x));
        assert!((-0.4..-0.2).contains(&field.inset(Vec2::new(10., 6.), &g).x));
        assert_eq!(slope(0.), 0.);
        assert!((slope(1.) - 1.).abs() < 0.00001);
        for z in 0..48 {
            for x in 0..48 {
                let p = Vec2::new(2. + x as f32 / 6., 2. + z as f32 / 6.);
                let d = Vec2::splat(1. / 6.);
                let q = [p, p + Vec2::new(0., d.y), p + d, p + Vec2::new(d.x, 0.)]
                    .map(|p| p + field.inset(p, &g));
                assert!(
                    q.iter()
                        .all(|p| p.cmpge(Vec2::splat(2.)).all() && p.cmple(Vec2::splat(10.)).all())
                );
                assert!((q[1] - q[0]).perp_dot(q[2] - q[0]) < -0.00001);
                assert!((q[2] - q[0]).perp_dot(q[3] - q[0]) < -0.00001);
            }
        }
    }

    #[test]
    fn whole_bodies_rise_inward_with_unequal_beds_and_a_moderate_height_bound() {
        let mut low = f32::INFINITY;
        let mut high = f32::NEG_INFINITY;
        for x in 0..=96 {
            let point = Vec2::new(x as f32, 23.);
            let profile = [0., 1., 2., 4., 6.].map(|d| height(point, [0, 0], &[], d, 8.));
            assert!(profile[0] > 0. && profile[0] < 8. * 0.4);
            assert!(profile.windows(2).all(|p| p[1] >= p[0]));
            assert!(profile[2] > profile[0] + 8.);
            assert!(profile[4] <= 8. * 4.8 + 0.001);
            low = low.min(profile[1]);
            high = high.max(profile[1]);
        }
        assert!(
            high - low > 8. * 0.15,
            "one long course must not have a uniform geological shoulder"
        );
    }

    #[test]
    fn source_owned_slopes_survive_connected_map_handoffs_and_paint_bases() {
        let (frame, g) = fixture();
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        let shapes = cells
            .iter()
            .map(|c| shape_for_source(&c.source))
            .collect::<Vec<_>>();
        let field = Field::new(&cells, &shapes, &g, [0, 0], &[]);
        let shift = IVec2::new(-40, 8);
        let regions = [crystal_render_api::VisualSourceRegion {
            map_id: "Route44".into(),
            origin: shift,
            size: UVec2::splat(12),
        }];
        let connected = Field::new(&cells, &shapes, &g, shift.to_array(), &regions);
        assert_eq!(field.corners, connected.corners);
        for point in [Vec2::new(2., 6.), Vec2::new(6., 6.), Vec2::new(10., 8.)] {
            for distance in [0., 1., 2., 4., 6.] {
                assert_eq!(
                    height(point, [0, 0], &[], distance, 8.),
                    height(point, shift.to_array(), &regions, distance, 8.)
                );
            }
        }
    }

    #[test]
    fn route36_retains_a_rising_ridge_through_connected_views() {
        let shift = IVec2::new(-120, 0);
        let regions = [
            VisualSourceRegion {
                map_id: "Route36".into(),
                origin: shift,
                size: UVec2::new(120, 36),
            },
            VisualSourceRegion {
                map_id: "VioletCity".into(),
                origin: IVec2::ZERO,
                size: UVec2::new(80, 72),
            },
        ];
        let local_region = [crystal_render_api::VisualSourceRegion {
            origin: IVec2::ZERO,
            ..regions[0].clone()
        }];
        for tile in [8., 32.] {
            for x in 100..=116 {
                let point = Vec2::new(x as f32, 34.);
                let profile = [0., 0.5, 1., 2.]
                    .map(|distance| height(point, [0, 0], &local_region, distance, tile));
                assert!(profile[0] < tile * 0.4, "retain the low seated margin");
                assert!(profile.windows(2).all(|p| p[1] > p[0]));
                assert!(
                    profile[3] > tile * 4.,
                    "the narrow ridge needs mountain height"
                );
                for distance in [0., 0.5, 1., 2., 6.] {
                    assert_eq!(
                        height(point, [0, 0], &local_region, distance, tile),
                        height(point, shift.to_array(), &regions, distance, tile),
                        "Violet's connected view must retain Route 36's mountain"
                    );
                }
            }
            for distance in [0., 0.5, 1., 2., 6.] {
                let violet = Vec2::new(8., 34.);
                assert_eq!(
                    height(violet, [0, 0], &regions, distance, tile),
                    height(violet, [0, 0], &[], distance, tile),
                    "neighboring Violet scenery keeps its existing height"
                );
            }
        }
    }
}
