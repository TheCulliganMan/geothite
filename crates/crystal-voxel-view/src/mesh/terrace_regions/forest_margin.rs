//! Continue the measured grade beneath repeating tree borders. A connected
//! map can extend the height grid past a town and leave a zero-height slot
//! between the last row of trees and the surrounding forest.

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::math::{IVec2, Vec2};
use crystal_render_api::{VisualTerraceDatum, VisualTileSource};

use super::TerraceSourceRegion;
use crate::mesh::new_bark::meadow_noise;
use crate::profile::{JUMP_LEDGE_HEIGHT, SOURCE_TILE_HEIGHT};

const NATIVE_CROWN: [u16; 16] = [
    30, 31, 30, 31, 46, 47, 46, 47, 46, 47, 46, 47, 62, 63, 62, 63,
];

const MODERN_CROWN: [u16; 16] = [
    30, 31, 30, 31, 19, 21, 19, 21, 19, 21, 19, 21, 62, 63, 62, 63,
];

fn rectangle(region: &TerraceSourceRegion) -> Option<(IVec2, IVec2)> {
    let lo = region.cells.iter().map(|(p, _, _)| *p).reduce(IVec2::min)?;
    let hi = region.cells.iter().map(|(p, _, _)| *p).reduce(IVec2::max)? + IVec2::ONE;
    // Excludes the appended sparse water-only perimeter region.
    let size = hi - lo;
    (size.x > 0 && size.y > 0 && region.cells.len() as i64 == i64::from(size.x) * i64::from(size.y))
        .then_some((lo, hi))
}

pub(super) fn extend(
    native: &BTreeMap<(i32, i32), (usize, &VisualTileSource, bool)>,
    regions: &[TerraceSourceRegion],
    origin: IVec2,
    size: IVec2,
    owners: &[usize],
    wet: &[bool],
    levels: &mut [[f32; 4]],
) {
    let rects = regions.iter().map(rectangle).collect::<Vec<_>>();
    let index = |p: IVec2| {
        let p = p - origin;
        (p.x >= 0 && p.y >= 0 && p.x < size.x && p.y < size.y)
            .then(|| p.y as usize * size.x as usize + p.x as usize)
    };
    // Use the same whole-metatile center and tie-break as the exterior
    // renderer. Never borrow from a more distant map across a connection.
    let nearest = |p: IVec2, lo: IVec2| {
        let q = p - lo;
        let sample = IVec2::new(q.x.div_euclid(4), q.y.div_euclid(4)) * 4 + IVec2::splat(2) + lo;
        rects
            .iter()
            .enumerate()
            .filter_map(|(i, r)| {
                let (a, b) = (*r)?;
                let dist =
                    (a - sample).max(IVec2::ZERO) + (sample - (b - IVec2::ONE)).max(IVec2::ZERO);
                Some((dist.element_sum(), regions[i].map.as_str(), i))
            })
            .min()
            .map(|(_, _, i)| i)
    };
    for (owner, rect) in rects.iter().enumerate() {
        let Some((lo, hi)) = *rect else { continue };
        let map = regions[owner].map.as_str();
        let extent = hi - lo;
        let route_two = map == "MnR02C00R00" && extent == IVec2::new(120, 88);
        // A second connection can extend the height grid past an entire
        // route. Match the last dry crown to its own repeated forest even
        // when the map on the far side of the gap has a different grade.
        if !crate::minnesota::outdoors(map)
            || (crate::minnesota::route(map) && !route_two && !regions[owner].forest_border)
        {
            continue;
        }
        if extent.min_element() < 4 || extent.x % 4 != 0 || extent.y % 4 != 0 {
            continue;
        }
        for step in [IVec2::Y, IVec2::NEG_Y, IVec2::X, IVec2::NEG_X] {
            let horizontal = step.x == 0;
            let along = if horizontal { IVec2::X } else { IVec2::Y };
            let length = if horizontal { extent.x } else { extent.y };
            let back = if horizontal { extent.y } else { extent.x };
            let outside = step.max(IVec2::ZERO);
            for offset in (0..length).step_by(4) {
                // Only the eastern forest continues south of Route 2. Its
                // canal and other private border drawings keep their levels.
                if route_two && (step != IVec2::Y || offset < 72) {
                    continue;
                }
                let plot = lo + along * offset + outside * (back - 4);
                if !NATIVE_CROWN.iter().enumerate().all(|(k, &glyph)| {
                    let phase = IVec2::new(k as i32 % 4, k as i32 / 4);
                    let p = plot + phase;
                    native.get(&(p.y, p.x)).is_some_and(|&(id, s, land)| {
                        id == owner
                            && !land
                            && matches!(s.tileset_id.as_ref(), "johto" | "johto_modern")
                            && s.metatile_id == 5
                            && s.subtile_column == phase.x as u8
                            && s.subtile_row == phase.y as u8
                            && (s.tile_index == glyph
                                || (s.tileset_id.as_ref() == "johto_modern"
                                    && s.tile_index == MODERN_CROWN[k]))
                    })
                }) {
                    continue;
                }
                for j in 0..4 {
                    let mut p = plot + outside * 3 + along * j;
                    let Some(edge) = index(p).filter(|&i| !wet[i]) else { continue };
                    let [nw, sw, se, ne] = levels[edge];
                    let grade = match (step.x, step.y) {
                        (0, 1) => [sw, sw, se, se],
                        (0, _) => [nw, nw, ne, ne],
                        (1, _) => [ne, se, se, ne],
                        _ => [nw, sw, sw, nw],
                    };
                    p += step;
                    while let Some(i) = index(p) {
                        if owners[i] != usize::MAX || wet[i] || nearest(p, lo) != Some(owner) {
                            break;
                        }
                        levels[i] = grade;
                        p += step;
                    }
                }
            }
        }
    }
}

/// Give each closed clearing a different lee slope under its own tree
/// border. The last full course of trees is four cells deep. The trail,
/// pooled water, marked objects and return path stay at their old levels.
pub(super) fn hollow(
    regions: &[TerraceSourceRegion],
    datum: &mut Option<Arc<VisualTerraceDatum>>,
) {
    let [wood] = regions else { return };
    let (crest, bearing) = match wood.map.as_str() {
        "MnCedarHollow" => (8.6, Vec2::new(-0.64, -0.77)),
        "MnBlueClayHollow" => (6.8, Vec2::new(0.72, -0.69)),
        "MnRootHollow" => (4.1, Vec2::new(-0.95, 0.31)),
        "MnWillowInlet" => (5.9, Vec2::new(0.84, -0.54)),
        _ => return,
    };
    let Some(field) = datum else { return };
    let Some((lo, hi)) = rectangle(wood) else { return };
    let size = hi - lo;
    if !wood.forest_border || field.origin != lo || field.size.as_ivec2() != size
        || size.min_element() < 12 || wood.cells.iter().any(|(p, source, land)| {
            let edge = (*p - lo).min(hi - IVec2::ONE - *p).min_element();
            edge < 4 && (*land || source.metatile_id != 5)
        })
    {
        return;
    }

    // Carry the hill into the repeated forest, then roll it back down
    // before the distant ground. Never clamp a high point out to infinity.
    let pad = IVec2::splat(20);
    let extent = size + pad * 2;
    let half = size.as_vec2() * 0.5;
    let slope = |p: IVec2| {
        let v = p.as_vec2() - half;
        let reach = (v.abs() - half + Vec2::splat(4.)).max(Vec2::ZERO).length();
        if reach <= 0. || reach >= 24. {
            return 0.;
        }
        let fold = meadow_noise(v.x * 0.076 + 8., v.y * 0.063 - 17.);
        let rib = meadow_noise(v.x * 0.111 - 7., v.y * 0.126 + 8.);
        let light = v.normalize_or_zero().dot(bearing);
        let summit = 10. + 5.6 * fold + 1.7 * rib;
        let t = (reach / summit).min((24. - reach) / (24. - summit));
        let rise = crest * (0.81 + 0.28 * light + 0.27 * fold + 0.18 * rib);
        rise * t * t * (3. - 2. * t) * SOURCE_TILE_HEIGHT / JUMP_LEDGE_HEIGHT
    };
    let mut levels = Vec::with_capacity(extent.element_product() as usize);
    for y in 0..extent.y {
        for x in 0..extent.x {
            let p = IVec2::new(x, y) - pad;
            let mut level = if p.min_element() >= 0 && p.cmplt(size).all() {
                field.levels[(p.y * size.x + p.x) as usize]
            } else {
                [0.; 4]
            };
            for (h, delta) in level.iter_mut().zip([IVec2::ZERO, IVec2::Y, IVec2::ONE, IVec2::X]) {
                *h += slope(p + delta);
            }
            levels.push(level);
        }
    }
    let field = Arc::make_mut(field);
    field.origin = lo - pad;
    field.size = extent.as_uvec2();
    field.levels = levels.into();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_south_tree_floor_extends_only_unknown_nearest_padding() {
        // Actual route dimensions and authentic private-crown donor. Use an
        // offset map basis to prove this is not a camera-fixed row splice.
        let lo = IVec2::new(36, -20);
        let mut cells = Vec::new();
        for y in 0..88 {
            for x in 0..120 {
                let phase = (y % 4 * 4 + x % 4) as usize;
                let source = crate::mesh::tests::source_with_tile(
                    5,
                    (x % 4) as u8,
                    (y % 4) as u8,
                    NATIVE_CROWN[phase],
                );
                cells.push((lo + IVec2::new(x, y), source, false));
            }
        }
        // A damaged source phase must refuse the entire 4x4 plot.
        cells[84 * 120 + 76].1.tile_index = 0;
        let route = TerraceSourceRegion {
            map: "MnR02C00R00".into(),
            forest_border: false,
            edges: Vec::new(),
            cells,
        };
        let regions = vec![route];
        let native = regions[0]
            .cells
            .iter()
            .map(|(p, s, land)| ((p.y, p.x), (0, s, *land)))
            .collect::<BTreeMap<_, _>>();
        let size = IVec2::new(120, 96);
        let mut owners = vec![usize::MAX; 120 * 96];
        owners[..120 * 88].fill(0);
        let mut wet = vec![false; 120 * 96];
        // A real known or aquatic neighbor remains outside this treatment.
        owners[88 * 120 + 80] = 1;
        wet[88 * 120 + 82] = true;
        let mut levels = vec![[0.; 4]; 120 * 96];
        for x in 0..120 {
            levels[87 * 120 + x] = [2., 3. + x as f32 * 0.02, 3. + (x + 1) as f32 * 0.02, 2.];
        }
        levels[88 * 120 + 80] = [9.; 4];
        levels[88 * 120 + 82] = [5.; 4];
        let before = levels.clone();
        extend(&native, &regions, lo, size, &owners, &wet, &mut levels);
        assert_eq!(&levels[..88 * 120], &before[..88 * 120]);
        for y in 88..96 {
            for x in 0..120 {
                if (72..120).contains(&x) && !(76..80).contains(&x) && !matches!(x, 80 | 82) {
                    let e = before[87 * 120 + x];
                    assert_eq!(levels[y * 120 + x], [e[1], e[1], e[2], e[2]]);
                } else {
                    assert_eq!(levels[y * 120 + x], before[y * 120 + x]);
                }
            }
        }
    }
}
