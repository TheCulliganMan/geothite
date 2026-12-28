//! Closed woodland in Route 2's source halo has land, not a sea-level tear.
//!
//! The exact mounted dd083 source is a 120x88 glyph rectangle. South of
//! y=88, the east woodland (blocks x18..29) repeats a Kanto $0f forest.
//! The complete native $05 donor crown at all four phases is verified before
//! extending its south contact. The canal x14..17 is intentionally excluded.
//! Only already-existing *unknown* connected-datum slots are affected.
use super::*;

const ROUTE: &str = "MnR02C00R00";
const SIZE: IVec2 = IVec2::new(120, 88);
const NATIVE_CROWN: [u16; 16] = [
    30, 31, 30, 31, 46, 47, 46, 47, 46, 47, 46, 47, 62, 63, 62, 63,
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
    let Some((route, (lo, hi))) = regions.iter().enumerate().find_map(|(i, r)| {
        let bounds = rects[i]?;
        (r.map == ROUTE && bounds.1 - bounds.0 == SIZE).then_some((i, bounds))
    }) else {
        return;
    };
    let index = |p: IVec2| {
        let p = p - origin;
        (p.x >= 0 && p.y >= 0 && p.x < size.x && p.y < size.y)
            .then(|| p.y as usize * size.x as usize + p.x as usize)
    };
    // No camera dependence and no change to real native leases, wet planes,
    // or the known connected rectangle. Nearest rectangle uses the host's
    // whole-metatile border-owner rule (tie by map name).
    let nearest = |p: IVec2| {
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
    for x0 in (72..120).step_by(4) {
        // All 16 source cells, not just the bottom two visible projections,
        // must still describe the complete blocked woodland donor.
        if !(0..16).all(|i| {
            let p = lo + IVec2::new(x0 + i % 4, 84 + i / 4);
            native.get(&(p.y, p.x)).is_some_and(|&(owner, s, land)| {
                owner == route
                    && !land
                    && s.tileset_id.as_ref() == "johto"
                    && s.metatile_id == 5
                    && s.subtile_column == i as u8 % 4
                    && s.subtile_row == i as u8 / 4
                    && s.tile_index == NATIVE_CROWN[i as usize]
            })
        }) {
            continue;
        }
        for x in x0..x0 + 4 {
            let Some(edge) = index(lo + IVec2::new(x, 87)) else {
                continue;
            };
            if wet[edge] {
                continue;
            }
            let [_, left, right, _] = levels[edge];
            for y in hi.y..origin.y + size.y {
                let p = IVec2::new(lo.x + x, y);
                let Some(i) = index(p) else {
                    break;
                };
                if owners[i] != usize::MAX || wet[i] || nearest(p) != Some(route) {
                    break;
                }
                // Exact south corners of the native land close up against
                // the north corners of this repeating blocked tree floor.
                levels[i] = [left, left, right, right];
            }
        }
    }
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
            map: ROUTE.into(),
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
