//! Inward geological slopes inside permanent native rock footprints.
use bevy::prelude::{Vec2, Vec4};
use crystal_render_api::{VisualSourceRegion, VisualTile, VisualTileSource};

use super::GridGeometry;
use super::{cave_cliff, outdoor_mountains};
use crate::minnesota::habitat::{self, Habitat};
use crate::minnesota;
use crate::profile::{CellShape, MOUNTAIN_CLIFF_HEIGHT, SOURCE_TILE_HEIGHT};

#[path="iron_shelves.rs"]
pub(in crate::mesh) mod iron_shelves;

pub(super) struct Field {
    // Inset in X and Z, signed curvature, and the height of the
    // eroded seam. One chart is shared by the wall and its cap.
    corners: Vec<Vec4>,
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

pub(super) fn regional_ridge(
    point: Vec2,
    origin: [i32; 2],
    regions: &[VisualSourceRegion],
) -> bool {
    source_location(point, origin, regions).1.is_some_and(|map| {
        minnesota::route(map) && !map.starts_with("MnR10C")
    })
}

/// Wear off the narrow peak where two flanks meet. A four-cell rock has
/// only three interior samples, so lift a shoulder on one side and leave
/// a wide, slightly tilted crown. Wide ridges keep their full elevation.
pub(super) fn crest_distance(
    point: Vec2,
    origin: [i32; 2],
    regions: &[VisualSourceRegion],
    distance: f32,
    [west, east, north, south]: [f32; 4],
) -> f32 {
    let across = west + east;
    let along = north + south;
    let width = across.min(along);
    if distance <= 0. {
        return distance;
    }
    let (local, Some(map)) = source_location(point, origin, regions) else { return distance };
    if !minnesota::route(map) || map.starts_with("MnR10C") {
        return distance;
    }
    let p = local + Vec2::from_array(habitat::origin(map));
    let weather = cave_cliff::slab(p.x * 0.41 + 17., p.y * 0.37 - 15.);
    let joint = cave_cliff::slab(p.x * 0.16 - 13., p.y * 0.22 + 23.);
    if width >= 7. {
        // Two exposed banks wear down the same promontory. A rectangular
        // distance field leaves a diagonal ridge from each corner to the
        // summit. Round that intersection while keeping each straight run
        // and every open edge of the observed map at its original height.
        let radius = 3.15 + 1.12 * joint + 0.68 * weather;
        let edges = Vec2::new(west.min(east), north.min(south));
        let arc = (Vec2::splat(radius) - edges).max(Vec2::ZERO);
        let rounded = (radius - arc.length()).max(0.);
        if arc.min_element() <= 0. {
            return distance;
        }
        let wear = ((width - 6.) * 0.35).min(1.) * 0.83;
        return distance - (distance - rounded).max(0.) * wear;
    }
    let lip = if across <= along { west - east } else { north - south };
    let radius = width * 0.5;
    let t = (distance / radius).clamp(0., 1.);
    // A two-cell spine has a single interior vertex. Keep its crown
    // lower than the neighboring shoulders even when it carries a foot.
    let neck = ((width - 2.) * 0.5).clamp(0., 1.);
    let crest = radius * (0.42 + 0.26 * neck + 0.21 * joint + 0.14 * weather);
    let mut rounded = crest * (1. - (1. - t).powi(2));
    rounded *= 1. + 0.37 * joint * lip / width;
    // Corners wear on both axes. Drop them a little further so the
    // isolated cap does not become a flat, square table.
    if across.max(along) <= 6. {
        let corner = (west - east).abs() / across * (north - south).abs() / along;
        rounded *= 1. - 0.72 * corner;
    }
    let amount = ((7. - width) / 3.).clamp(0., 1.);
    distance + (rounded - distance) * amount
}

// Centers of the two offset, four-metatile basalt polygons, in 8px cells.
pub(super) fn offshore_center(map: &str) -> Option<Vec2> {
    match map {
        "MnR11C01R01" => Some(Vec2::new(32., 88.)),
        "MnR11C01R03" => Some(Vec2::new(48., 24.)),
        _ => None,
    }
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
    // A detached erratic rests in a shallow basin. Ease its four
    // exposed corners down into the bank, particularly where the water
    // prevents us from rounding the footprint horizontally.
    if distance <= 0.
        && let Some((_, sites)) = map.and_then(mapped_erratics)
        && let Some(corner) = sites.iter().find_map(|&[x, z]| {
            let offset = (source - Vec2::new(x as f32 + 2., z as f32 + 2.)).abs();
            (offset.max_element() == 2.).then_some(offset.min_element() * 0.5)
        })
    {
        // A glacial boulder has a buried edge, including on the sand.
        // Only a thin, irregular lip should emerge outside the stone.
        let lip = 0.014 + 0.017 * bed + 0.011 * ridge;
        return (lip * (1. - 0.74 * corner * corner)).max(0.004) * tile;
    }
    let toe = 0.32 + bed * 0.12;
    if distance > 0.
        && let Some(center) = map.and_then(offshore_center)
    {
        let p = source - center;
        if p.abs().max_element() < 8. {
            // The overlapping lobes of Gull Rock share one walking shelf.
            // Continue its joints across the narrow waist. The southern
            // tooth has steeper bedding and a higher northeastern shoulder.
            let (grade, span, height) = if map == Some("MnR11C01R03") {
                (p.x * 0.093 - p.y * 0.066, 3.61, 4.25)
            } else {
                (p.x * 0.027 - p.y * 0.052, 3.03, 3.45)
            };
            let t = (distance / (span + 0.44 * bed)).clamp(0., 1.);
            let shoulder = t * (2. - t);
            let flake = cave_cliff::slab(p.x * 0.60 - p.y * 0.36, p.y * 0.42);
            let bedrock = height + grade + 0.22 * bed + 0.12 * ridge + 0.068 * flake;
            return tile * (toe * (1. - shoulder) + shoulder * bedrock);
        }
    }
    let rise = distance * (1.40 + bed * 0.65);
    // Shape the complete body. Keeping a native two/four-tile shaft beneath
    // this field made even a low summit read as a box with a pointed lid.
    let ceiling = 3.2 + ridge.abs() * 3.2 - toe;
    let body = (toe + rise.min(ceiling)) * tile;
    if let Some(id) = map.filter(|id| minnesota::route(id) && !id.starts_with("MnR10C")) {
        // Flatten gradually into the upper bed. The reach of the shoulder
        // changes along the outcrop so distant cliffs do not share a rim.
        let p = source + Vec2::from_array(habitat::origin(id));
        let fold = cave_cliff::slab(p.x * 0.29 + p.y * 0.16, p.y * 0.23 - 34.);
        let reach = 1.72 + 0.86 * fold;
        let bend = (reach - (rise - ceiling).abs()).max(0.);
        let dry = body - tile * bend * bend / (4. * reach);
        if id.starts_with("MnR11C") && distance > 0. {
            // Narrow cap strips beside a plunge already stand on the
            // high river bed. Wear down their spines into unequal rock
            // shoulders while retaining the same seated edge at d = 0.
            let wear = super::terrace_regions::north_shore::bedrock_wear(id, source.to_array());
            if wear > 0. {
                let apron = 1. - (-1.47 * distance).exp();
                let crown = toe + apron * (1.11 + 0.82 * fold + 0.47 * bed);
                return dry + (crown * tile - dry).min(0.) * wear;
            }
        }
        return dry;
    }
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
// column 76 in the relief. At the head, the river datum already raises
// the rock. Settle the first course into it so the two banks fall in
// broad steps, with a level side to the spillway instead of twin peaks.
fn waterfall_shelf([x, z]: [i32; 2]) -> Option<f32> {
    let row = usize::try_from(z - 13).ok()?;
    let west = [
        [0.45, 0.58, 0.42],
        [0.56, 0.76, 0.51],
        [0.71, 0.85, 0.68],
        [0.79, 1.08, 0.91],
        [0.86, 1.22, 1.06],
        [0.93, 1.11, 1.14],
        [0.64, 0.80, 0.95],
    ];
    let east = [
        [0.47, 0.48, 0.42],
        [0.54, 0.61, 0.55],
        [0.69, 0.82, 0.58],
        [0.86, 1.15, 0.76],
        [1.16, 1.29, 1.19],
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

// Short, free-standing beds. The coordinates are the NW corners in
// the owner map. Lower the bed and place the stone from the same list,
// even when the neighboring shore is outside the streamed region.
pub(super) fn mapped_erratics(map: &str) -> Option<(&'static str, &'static [[i32; 2]])> {
    match map {
        "MnGrandRapids" => Some(("johto_modern", &[
            [12, 12], [16, 12], [16, 16],
            [68, 16], [72, 16], [72, 20],
            [20, 60], [16, 64], [20, 64],
        ])),
        "MnStCloud" => Some(("johto_modern", &[
            [32, 44], [36, 44], [40, 44], [8, 48], [4, 52],
        ])),
        "MnDetroitLakes" => Some(("johto", &[[48, 48]])),
        "MnFieldMargin" => Some(("johto", &[[16, 12], [16, 20]])),
        // Birch Island has one stone by the cut tree and a pair on the
        // eastern neck. Keep the pair separate where their drawings meet.
        "MnR08C00R00" => Some(("johto", &[[16, 40], [120, 44], [120, 48]])),
        "MnBrainerd" => Some(("johto", &[[76, 20], [76, 24], [84, 36]])),
        "MnMilleLacs" => Some(("johto", &[[36, 32], [36, 36], [68, 56]])),
        "MnLakeItasca" => Some(("johto", &[[68, 20]])),
        "MnGrandMarais" => Some(("johto", &[[20, 36], [68, 44], [68, 60]])),
        "MnMinneapolis" => Some(("johto_modern", &[[28, 68]])),
        "MnDuluth" => Some(("johto_modern", &[
            [244, 40], [240, 80], [192, 92], [240, 92], [124, 96],
            [144, 100], [192, 104], [240, 104], [124, 112], [196, 120],
            [240, 120], [60, 124], [56, 132], [220, 132], [156, 136],
            [180, 136], [52, 140], [188, 140], [8, 152], [160, 152],
            [228, 152], [168, 156], [12, 164], [48, 168], [244, 168],
            [36, 172], [216, 172], [220, 176],
        ])),
        _ => None,
    }
}

pub(super) fn mapped_erratic(map: &str, sheet: &str, base: [i32; 2]) -> bool {
    mapped_erratics(map).is_some_and(|(family, lots)| sheet == family && lots.contains(&base))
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
        && matches!(cell.tileset_id.as_ref(), "johto_modern" | "johto")
        && matches!(base, [60 | 72, 12 | 16] | [76, 16])
    {
        return waterfall_shelf([p.x as i32, p.y as i32]);
    }
    if map == Some("MnMankato") && cell.tileset_id.as_ref() == "johto" {
        return mankato_shelf(base, [p.x as i32, p.y as i32]);
    }
    if !mapped_erratic(map?, &cell.tileset_id, base) {
        return None;
    }
    // Carry a continuous weathered bed through adjoining lots. Seat the
    // stone on a low knuckle of rock rather than a four-sided mound.
    let grain = cave_cliff::slab(p.x * 0.314, p.y * 0.278);
    let lip = cave_cliff::slab(p.x * 0.911, p.y * 0.834);
    // Recede into the soil diagonally as well as on the four sides.
    // The fragment seats follow this same rounded shoulder.
    let radius_squared = (col.abs_diff(2).pow(2) + row.abs_diff(2).pow(2)) as f32;
    Some((0.45 - 0.149 * radius_squared + 0.16 * grain + 0.09 * lip).max(0.049))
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
        let mut corners = vec![Vec4::ZERO; (g.width + 1) * (g.height + 1)];
        for z in 0..=g.height {
            for x in 0..=g.width {
                if ![[-1, -1], [0, -1], [-1, 0], [0, 0]]
                    .into_iter()
                    .any(|[dx, dz]| at(x as i32 + dx, z as i32 + dz) == Some(true))
                {
                    continue;
                }
                let p = Vec2::new(x as f32, z as f32);
                let (source, map) = source_location(p, origin, regions);
                let (width, curvature) = flank_profile(source, map);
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
                let cut = Vec2::new(cuts[0] - cuts[1], cuts[2] - cuts[3]);
                let (cut, seam) = super::wooded_terraces::shoulder(
                    map,
                    source,
                    cut,
                    p.as_ivec2(),
                    g,
                    |i| &cells[i].source,
                );
                corners[z * (g.width + 1) + x] = Vec4::new(cut.x, cut.y, curvature, seam);
            }
        }
        Self { corners }
    }

    pub(super) fn inset(&self, point: Vec2, g: &GridGeometry, fraction: f32) -> Vec2 {
        if point.x < 0. || point.y < 0. || point.x > g.width as f32 || point.y > g.height as f32 {
            return Vec2::ZERO;
        }
        let x = (point.x.floor() as usize).min(g.width - 1);
        let z = (point.y.floor() as usize).min(g.height - 1);
        let i = z * (g.width + 1) + x;
        let (u, v) = (point.x - x as f32, point.y - z as f32);
        let profile = self.corners[i].lerp(self.corners[i + 1], u).lerp(
            self.corners[i + g.width + 1].lerp(self.corners[i + g.width + 2], u),
            v,
        );
        let mut inset = slope(fraction, profile.z);
        if profile.w > 0. {
            // A softer bed erodes faster. Move the bend vertically along
            // the run, preserving both ends of every fitted column.
            let middle = profile.w.clamp(0.18, 0.82);
            let t = (0.5 + (fraction - middle) / 0.32).clamp(0., 1.);
            inset += (t * t * (3. - 2. * t) - inset) * 0.30;

            // Carry the round foot into the first exposed course as its
            // contact projection fades. Bias diagonal turns only. Both
            // the root and the crown stay on their fitted contours.
            let turn = (profile.x.abs().min(profile.y.abs()) * 1.52).min(1.);
            let roll = (fraction * 6.).clamp(0., 1.);
            inset += (roll - inset) * (0.51 * turn * turn);
        }
        Vec2::new(profile.x, profile.y) * inset
    }
}

// The shared chart runs through chunk edges. Keep the surveyed mine
// faces on their dedicated cleavage profile and the non-route slopes
// on their native chart.
fn flank_profile(source: Vec2, map: Option<&str>) -> (f32, f32) {
    // A buried bed meets the surrounding meadow at the shared vertex.
    // Recessing it here would expose a strip of bare cliff on every side.
    if on_erratic_bed(source, map) {
        return (0., 0.);
    }
    let Some(map) = map.filter(|id| minnesota::route(id) && !id.starts_with("MnR10C")) else {
        let bed = cave_cliff::slab(source.x * 0.17 + 17., source.y * 0.17 - 31.);
        return (0.32 + bed * 0.08, 0.);
    };
    let p = source + Vec2::from_array(habitat::origin(map));
    let fold = cave_cliff::slab(0.19 * p.x + 0.08 * p.y, 0.21 * p.y - 0.07 * p.x);
    let fracture = cave_cliff::slab(p.x * 0.47 - 31., p.y * 0.39 + 9.);
    let (width, bend) = match Habitat::at(map, source.to_array()) {
        Habitat::Bluffs | Habitat::Bottomland => (0.35, -0.26),
        Habitat::Superior => (0.22, 0.17),
        Habitat::Iron => (0.29, 0.28),
        _ => (0.39, -0.41),
    };
    // A full-width corner may lean inwards by less than half a cell.
    // Even two opposing faces on a narrow spur retain a top.
    (
        (width + 0.20 * fold + 0.14 * fracture).clamp(0.15, 0.46),
        (bend + 0.84 * fold - 0.55 * fracture).clamp(-0.78, 0.78),
    )
}

fn on_erratic_bed(source: Vec2, map: Option<&str>) -> bool {
    let Some((_, sites)) = map.and_then(mapped_erratics) else { return false };
    sites.iter().any(|&[x, z]| {
        let p = source - Vec2::new(x as f32, z as f32);
        p.min_element() >= 0. && p.max_element() <= 4.
    })
}

pub(super) fn buried_edge(
    point: Vec2,
    origin: [i32; 2],
    regions: &[VisualSourceRegion],
) -> bool {
    let (source, map) = source_location(point, origin, regions);
    on_erratic_bed(source, map)
        || map.is_some_and(|id| super::wooded_terraces::soil_contact(id, source.as_ivec2()))
}

fn slope(fraction: f32, curvature: f32) -> f32 {
    // A monotone arc pinned at both ends. Its derivative stays positive
    // for |curvature| < 1, so a setback never folds over the row above it.
    fraction + curvature * fraction * (1. - fraction)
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
        assert!((0.2..0.4).contains(&field.inset(Vec2::new(2., 6.), &g, 1.).x));
        assert!((-0.4..-0.2).contains(&field.inset(Vec2::new(10., 6.), &g, 1.).x));
        for curvature in [-0.78, 0., 0.78] {
            let rows = [0., 0.13, 0.25, 0.50, 0.75, 0.93, 1.].map(|f| slope(f, curvature));
            assert_eq!(rows[0], 0.);
            assert_eq!(rows[6], 1.);
            assert!(rows.windows(2).all(|pair| pair[0] < pair[1]));
        }
        for z in 0..48 {
            for x in 0..48 {
                let p = Vec2::new(2. + x as f32 / 6., 2. + z as f32 / 6.);
                let d = Vec2::splat(1. / 6.);
                let q = [p, p + Vec2::new(0., d.y), p + d, p + Vec2::new(d.x, 0.)]
                    .map(|p| p + field.inset(p, &g, 1.));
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
