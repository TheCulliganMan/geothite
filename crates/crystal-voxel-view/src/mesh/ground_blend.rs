//! Blend only verified, matching path/lawn edges. Source occupancy stays exact.

use super::{
    GridGeometry, GroundMaterial, Palette, cell_at, ground_color_with_path_palette, meadow_noise,
};
use crate::minnesota;

#[path = "ground_blend/connections.rs"]
mod connections;
#[path = "ground_blend/shoulder.rs"]
mod shoulder;

// Adjacent pieces of one route already paint in the same continuous
// coordinates. Keep city limits and connections to other routes distinct.
fn same_ground(a: &str, b: &str) -> bool {
    a == b
        || (minnesota::route(a)
            && minnesota::chunk(a).is_some_and(|area| minnesota::chunk(b) == Some(area)))
}

#[derive(Default, Clone)]
pub(super) struct GroundBlend {
    connections: Vec<connections::Connection>,
    edges: Vec<Edge>,
    cells: Vec<Vec<usize>>,
    materials: Vec<Option<GroundMaterial>>,
}
#[derive(Clone)]
struct Edge {
    axis: usize,
    line: f32,
    from: f32,
    to: f32,
    path_positive: bool,
    // Turns at the north/south ends of an east-facing edge. A single
    // segment owns each bend, including when viewed from the other side.
    turns: [i8; 2],
    regional: bool,
    level: bool,
}
impl GroundBlend {
    pub(super) fn material_at(&self, p: [f32; 3], g: &GridGeometry) -> Option<GroundMaterial> {
        cell_at(g, p[0], p[2]).and_then(|i| self.materials.get(i).copied().flatten())
    }
    /// Keep a wooded shore green until a path actually reaches its rim.
    /// The ground below a tree is in this field even when the source
    /// drawing itself has no grass pixels. Never borrow across the inlet.
    pub(super) fn wooded_bank(&self, x: isize, z: isize, g: &GridGeometry) -> GroundMaterial {
        let mut path = false;
        for row in [z - 1, z] {
            for col in [x - 1, x] {
                if row < 0 || col < 0 || row >= g.height as isize || col >= g.width as isize {
                    continue;
                }
                let i = row as usize * g.width + col as usize;
                match self.materials.get(i) {
                    Some(Some(GroundMaterial::Lawn)) => return GroundMaterial::Lawn,
                    Some(Some(GroundMaterial::Path)) => path = true,
                    _ => {}
                }
            }
        }
        if path { GroundMaterial::Path } else { GroundMaterial::Lawn }
    }

    /// Return the path's west, east, north and south level lawn boundaries.
    pub(super) fn lawn_sides(&self, bounds: [f32; 4], g: &GridGeometry) -> [bool; 4] {
        self.sides(bounds, g, false)
    }

    /// Physical plants and snow may straddle only an entire level pair.
    pub(super) fn trail_sides(&self, bounds: [f32; 4], g: &GridGeometry) -> [bool; 4] {
        self.sides(bounds, g, true)
    }

    fn sides(&self, [w, e, n, s]: [f32; 4], g: &GridGeometry, level: bool) -> [bool; 4] {
        let mut sides = [false; 4];
        let Some(i) = cell_at(g, (w + e) * 0.5, (n + s) * 0.5) else {
            return sides;
        };
        if !matches!(
            self.materials.get(i),
            Some(Some(GroundMaterial::Path | GroundMaterial::Pavers))
        ) {
            return sides;
        }
        for &index in &self.cells[i] {
            let edge = &self.edges[index];
            if level && !(edge.regional && edge.level) {
                continue;
            }
            let side = edge.axis + usize::from(!edge.path_positive);
            let from = if edge.axis == 0 { n } else { w };
            if (edge.line - [w, e, n, s][side]).abs() < 0.001 && (edge.from - from).abs() < 0.001 {
                sides[side] = true;
            }
        }
        sides
    }
    #[cfg(test)]
    pub(super) fn new(materials: &[Option<GroundMaterial>], g: &GridGeometry) -> Self {
        Self::at_corners(materials, &vec![[0.; 4]; materials.len()], g)
    }
    #[cfg(test)]
    pub(super) fn at_heights(
        materials: &[Option<GroundMaterial>],
        heights: &[f32],
        g: &GridGeometry,
    ) -> Self {
        let corners: Vec<_> = heights.iter().map(|&h| [h; 4]).collect();
        Self::at_corners(materials, &corners, g)
    }
    #[cfg(test)]
    pub(super) fn at_corners(
        materials: &[Option<GroundMaterial>],
        heights: &[[f32; 4]],
        g: &GridGeometry,
    ) -> Self {
        Self::at_owned_corners(materials, heights, g, |_, _| "")
    }

    pub(super) fn at_owned_corners<'a>(
        materials: &[Option<GroundMaterial>],
        heights: &[[f32; 4]],
        g: &GridGeometry,
        owner: impl Fn(usize, usize) -> &'a str,
    ) -> Self {
        use GroundMaterial::{Lawn, Path, Pavers};
        let mut result = Self {
            connections: Vec::new(),
            edges: Vec::new(),
            cells: vec![Vec::new(); materials.len()],
            materials: materials.to_vec(),
        };
        for row in 0..g.height {
            for col in 0..g.width {
                let i = row * g.width + col;
                for (axis, other) in [
                    (0, (col + 1 < g.width).then_some(i + 1)),
                    (2, (row + 1 < g.height).then_some(i + g.width)),
                ] {
                    let Some(other) = other else {
                        continue;
                    };
                    let (street, path_positive) = match (materials[i], materials[other]) {
                        (Some(Lawn), Some(road @ (Path | Pavers))) => (road, true),
                        (Some(road @ (Path | Pavers)), Some(Lawn)) => (road, false),
                        _ => continue,
                    };
                    let pairs = if axis == 0 {
                        [(3, 0), (2, 1)]
                    } else {
                        [(1, 0), (2, 3)]
                    };
                    if pairs
                        .iter()
                        .any(|&(a, b)| (heights[i][a] - heights[other][b]).abs() > 0.001)
                    {
                        continue;
                    }
                    let map = owner(col, row);
                    let neighbor = owner(other % g.width, other / g.width);
                    let regional = minnesota::outdoors(map);
                    if !same_ground(map, neighbor) && (regional || minnesota::outdoors(neighbor)) {
                        continue;
                    }
                    // Only the Minnesota stone finisher accepts square pavers.
                    // Its street face must be level and on the original datum.
                    if street == Pavers {
                        let road = if path_positive { other } else { i };
                        if !regional
                            || Palette::for_map(map).is_none_or(Palette::gravel)
                            || heights[road].iter().any(|y| y.abs() > 0.001)
                        {
                            continue;
                        }
                    }
                    let (w, e, n, s) = g.bounds(col, row);
                    let (line, from, to) = if axis == 0 { (e, n, s) } else { (s, w, e) };
                    // A turn needs three matching quadrants and one odd
                    // one, all meeting on the same tier. Leave diagonal
                    // crossings, cliff breaks and square paving untouched.
                    let turns = if axis == 0 && street == Path && regional {
                        let end = |z: usize, here: usize, there: usize| {
                            let j = z * g.width + col;
                            if materials[j] != materials[j + 1]
                                || !same_ground(map, owner(col, z))
                                || !same_ground(map, owner(col + 1, z))
                                || (heights[i][here] - heights[j][there]).abs() > 0.001
                                || (heights[i][here] - heights[j + 1][3 - there]).abs() > 0.001
                            {
                                return 0;
                            }
                            match materials[j] {
                                Some(Lawn) => 1,
                                Some(Path) => -1,
                                _ => 0,
                            }
                        };
                        [
                            if row > 0 { end(row - 1, 3, 2) } else { 0 },
                            if row + 1 < g.height { end(row + 1, 2, 3) } else { 0 },
                        ]
                    } else {
                        [0, 0]
                    };
                    let index = result.edges.len();
                    result.edges.push(Edge {
                        axis,
                        line,
                        from,
                        to,
                        path_positive,
                        turns,
                        regional,
                        level: heights[i]
                            .iter()
                            .chain(&heights[other])
                            .all(|h| (*h - heights[i][0]).abs() < 0.001),
                    });
                    // A band narrower than a cell reaches the facing pair
                    // and the four cells touching its ends. Keep the old
                    // subdivision footprint outside Minnesota.
                    let z0 = if regional && axis == 2 {
                        row
                    } else {
                        row.saturating_sub(1)
                    };
                    let x0 = if regional && axis == 0 {
                        col
                    } else {
                        col.saturating_sub(1)
                    };
                    for z in z0..=(row + 1).min(g.height - 1) {
                        for x in x0..=(col + 1).min(g.width - 1) {
                            let cell = z * g.width + x;
                            if regional && cell != i && cell != other {
                                if !matches!(materials[cell], Some(Lawn | Path | Pavers))
                                    || !same_ground(map, owner(x, z))
                                {
                                    continue;
                                }
                                // A diagonal may be on the far side of a
                                // cliff even though both edge endpoints match.
                                let (cx, cz) = if axis == 0 {
                                    (col + 1, row.max(z))
                                } else {
                                    (col.max(x), row + 1)
                                };
                                // Corners are stored NW, SW, SE, NE.
                                let corner = [[0, 1], [3, 2]];
                                let a = heights[i][corner[cx - col][cz - row]];
                                let b = heights[cell][corner[cx - x][cz - z]];
                                if (a - b).abs() > 0.001 {
                                    continue;
                                }
                            }
                            result.cells[cell].push(index);
                        }
                    }
                }
            }
        }
        result
    }
    pub(super) fn near(&self, p: [f32; 3], g: &GridGeometry) -> bool {
        cell_at(g, p[0], p[2])
            .and_then(|i| self.cells.get(i))
            .is_some_and(|v| !v.is_empty())
    }

    /// Signed displacement, in source cells, from the straight path edge
    /// toward its lawn. The shoulder paint and the plants share this line.
    pub(super) fn wear([x, z]: [f32; 2]) -> [f32; 3] {
        let patch = meadow_noise(x * 0.76 - 8., z * 0.76 + 11.);
        let grit = meadow_noise(x * 2.58 + 23., z * 2.58 - 51.);
        [0.09 + 0.73 * patch + 0.29 * grit, patch, grit]
    }
    #[cfg(test)]
    pub(super) fn color(
        &self,
        p: [f32; 3],
        g: &GridGeometry,
        origin: [i32; 2],
    ) -> Option<[f32; 4]> {
        self.color_with_path_palette(p, g, origin, None)
    }
    pub(super) fn color_with_path_palette(
        &self,
        p: [f32; 3],
        g: &GridGeometry,
        origin: [i32; 2],
        path_palette: Option<Palette>,
    ) -> Option<[f32; 4]> {
        let cell = cell_at(g, p[0], p[2])?;
        let material = self.materials.get(cell).copied().flatten()?;
        let candidates = self.cells.get(cell)?;
        let first = &self.edges[*candidates.first()?];
        let map_p = [
            p[0] - g.origin_x + origin[0] as f32 * g.tile_width,
            p[1],
            p[2] - g.origin_z + origin[1] as f32 * g.tile_height,
        ];
        if first.regional
            && let Some(palette) = path_palette
        {
            return shoulder::color(self, candidates, material, p, map_p, g, palette);
        }
        if !matches!(material, GroundMaterial::Lawn | GroundMaterial::Path) {
            return None;
        }
        let width = g.tile_width.min(g.tile_height) * 0.65;
        let mut nearest = f32::INFINITY;
        let mut path_weight = 0.;
        let mut total_weight = 0.;
        for &index in candidates {
            let edge = &self.edges[index];
            let other = 2 - edge.axis;
            let distance =
                (p[edge.axis] - edge.line).hypot(p[other] - p[other].clamp(edge.from, edge.to));
            if distance >= width {
                continue;
            }
            nearest = nearest.min(distance);
            // A continuous world-space edge wiggle avoids a repeated stencil.
            let along = map_p[other] / g.tile_width;
            let across = (edge.line
                - if edge.axis == 0 {
                    g.origin_x
                } else {
                    g.origin_z
                })
                / g.tile_width
                + origin[edge.axis / 2] as f32;
            let wobble = (meadow_noise(along * 1.7, across * 0.37 + 71.0)
                + meadow_noise(along * 4.3, across * 0.61 - 19.0) * 0.35)
                * g.tile_width
                * 0.45;
            let signed = (p[edge.axis] - edge.line) * if edge.path_positive { 1. } else { -1. };
            let t = ((signed + wobble) / width * 0.5 + 0.5).clamp(0., 1.);
            let t = t * t * (3. - 2. * t);
            // Nearest-edge selection jumped between different wobble fields
            // at corners. Combine them with weights that vanish at their ends.
            let weight = (1. - distance / width).powi(2);
            path_weight += t * weight;
            total_weight += weight;
        }
        if total_weight <= 1e-12 {
            return None;
        }
        let t = path_weight / total_weight;
        let lawn = ground_color_with_path_palette(GroundMaterial::Lawn, map_p, g, path_palette);
        let path = ground_color_with_path_palette(GroundMaterial::Path, map_p, g, path_palette);
        let base = if material == GroundMaterial::Path {
            path
        } else {
            lawn
        };
        // Wobble can retain mixed color at the geometric cutoff. Feather the
        // outer half back to the owned material before leaving the blend band.
        let fade = (nearest / width * 2. - 1.).clamp(0., 1.);
        let amount = 1. - fade * fade * (3. - 2. * fade);
        Some(std::array::from_fn(|i| {
            let mixed = lawn[i] + (path[i] - lawn[i]) * t;
            base[i] + (mixed - base[i]) * amount
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wobbled_band_rejoins_unblended_ground_without_a_color_step() {
        let g = GridGeometry {
            width: 2,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let materials = [Some(GroundMaterial::Lawn), Some(GroundMaterial::Path)];
        let blend = GroundBlend::new(&materials, &g);
        let width = g.tile_width * 0.65;
        for palette in [
            None,
            Palette::for_map("NewBarkTown"),
            Palette::for_map("MnR08C00R01"),
        ] {
            for origin in [[0, 0], [-31, -7], [17, 43], [64, -32]] {
                for (sign, material) in [(-1., GroundMaterial::Lawn), (1., GroundMaterial::Path)] {
                    let at = |distance| [8. + sign * distance, 0., 4.];
                    let sample = |p: [f32; 3]| {
                        blend
                            .color_with_path_palette(p, &g, origin, palette)
                            .unwrap_or_else(|| {
                                ground_color_with_path_palette(
                                    material,
                                    [
                                        p[0] + origin[0] as f32 * 8.,
                                        p[1],
                                        p[2] + origin[1] as f32 * 8.,
                                    ],
                                    &g,
                                    palette,
                                )
                            })
                    };
                    let inside = sample(at(width - 0.001));
                    let outside = sample(at(width + 0.001));
                    assert!(
                        inside
                            .iter()
                            .zip(outside)
                            .all(|(a, b)| (a - b).abs() < 0.0001),
                        "the outer blend boundary must be continuous at source phase {origin:?}"
                    );
                }
            }
        }
    }
    #[test]
    fn adjoining_edges_blend_continuously_across_the_corner_bisector() {
        let g = GridGeometry {
            width: 3,
            height: 3,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut materials = [Some(GroundMaterial::Lawn); 9];
        for i in [0, 1, 3] {
            materials[i] = Some(GroundMaterial::Path);
        }
        let blend = GroundBlend::new(&materials, &g);
        for origin in [[0, 0], [-31, -7], [17, 43], [64, -32]] {
            for distance in [0.5, 1., 2., 3.] {
                let a = blend
                    .color(
                        [8. + distance - 0.001, 0., 8. + distance + 0.001],
                        &g,
                        origin,
                    )
                    .unwrap();
                let b = blend
                    .color(
                        [8. + distance + 0.001, 0., 8. + distance - 0.001],
                        &g,
                        origin,
                    )
                    .unwrap();
                assert!(
                    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.001),
                    "overlapping edges must not switch pigment at their bisector"
                );
            }
        }
    }
    #[test]
    fn sloping_ledge_toe_blends_but_its_front_drop_remains_distinct() {
        let g = GridGeometry {
            width: 1,
            height: 3,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let materials = [
            Some(GroundMaterial::Path),
            Some(GroundMaterial::Lawn),
            Some(GroundMaterial::Path),
        ];
        let blend = GroundBlend::at_corners(&materials, &[[0.; 4], [0., 6., 6., 0.], [0.; 4]], &g);
        assert_eq!(blend.edges.len(), 1);
        assert_eq!(blend.edges[0].line, 8.);
        let a = blend.color([4., 0., 7.999], &g, [0, 0]).unwrap();
        let b = blend.color([4., 0., 8.001], &g, [0, 0]).unwrap();
        assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.001));
        assert!(blend.color([4., 6., 16.], &g, [0, 0]).is_none());
        let side = GridGeometry {
            width: 2,
            height: 1,
            ..g
        };
        assert!(
            GroundBlend::at_corners(&materials[..2], &[[0.; 4], [0., 6., 6., 0.]], &side)
                .edges
                .is_empty(),
            "one matching corner cannot blend a mismatched side edge"
        );
    }

    #[test]
    fn cap_transitions_blend_within_a_tier_and_stop_at_a_jump_step() {
        let g = GridGeometry {
            width: 2,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let materials = [Some(GroundMaterial::Lawn), Some(GroundMaterial::Path)];
        assert_eq!(
            GroundBlend::at_heights(&materials, &[3., 3.], &g)
                .edges
                .len(),
            1
        );
        assert!(
            GroundBlend::at_heights(&materials, &[0., 3.], &g)
                .edges
                .is_empty()
        );
    }

    #[test]
    fn only_verified_lawn_path_edges_blend_and_the_band_is_continuous() {
        let g = GridGeometry {
            width: 2,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let blend = GroundBlend::new(
            &[Some(GroundMaterial::Lawn), Some(GroundMaterial::Path)],
            &g,
        );
        assert_eq!(blend.edges.len(), 1);
        let left = blend.color([7.999, 0., 4.], &g, [0, 0]).unwrap();
        let right = blend.color([8.001, 0., 4.], &g, [0, 0]).unwrap();
        assert!(left.iter().zip(right).all(|(a, b)| (*a - b).abs() < 0.001));
        assert!(blend.color([1., 0., 4.], &g, [0, 0]).is_none());
        assert!(
            GroundBlend::new(
                &[Some(GroundMaterial::Water), Some(GroundMaterial::Path)],
                &g
            )
            .edges
            .is_empty()
        );
        assert!(
            GroundBlend::new(&[None, Some(GroundMaterial::Path)], &g)
                .edges
                .is_empty()
        );
        let shifted_g = GridGeometry { origin_x: -8., ..g };
        let shifted = GroundBlend::new(
            &[Some(GroundMaterial::Lawn), Some(GroundMaterial::Path)],
            &shifted_g,
        );
        let scrolled = shifted.color([-0.001, 0., 4.], &shifted_g, [0, 0]).unwrap();
        assert!(
            left.iter()
                .zip(scrolled)
                .all(|(a, b)| (*a - b).abs() < 0.000001)
        );
    }
}
