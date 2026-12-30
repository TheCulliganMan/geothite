//! Minnesota verges, evaluated on the ground mesh's existing vertices.

use super::{
    GridGeometry, GroundBlend, GroundMaterial, Palette, ground_color_with_path_palette,
};

fn smooth(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) fn color(
    blend: &GroundBlend,
    candidates: &[usize],
    material: GroundMaterial,
    point: [f32; 3],
    map: [f32; 3],
    grid: &GridGeometry,
    palette: Palette,
) -> Option<[f32; 4]> {
    use GroundMaterial::{Lawn, Path, Pavers};

    let gravel = palette.gravel() || point[1].abs() > 0.001;
    if !(matches!(material, Lawn | Path) || material == Pavers && !gravel) {
        return None;
    }
    let unit = grid.tile_width.min(grid.tile_height);
    let radius: f32 = if gravel { 0.94 } else { 0.55 };
    let mut nearest = radius * radius;
    let mut signed = 0.;
    let mut total = 0.;
    let mut curve = 0.;
    let mut influence = 0.;
    for &index in candidates {
        let edge = &blend.edges[index];
        let along = point[2 - edge.axis];
        let end = along - along.clamp(edge.from, edge.to);
        let delta = point[edge.axis] - edge.line;
        let squared = (end * end + delta * delta) / (unit * unit);
        if squared >= radius * radius {
            continue;
        }
        nearest = nearest.min(squared);
        // Blend signed projections at corners. Weight reaches zero
        // smoothly where the segment drops out of the neighborhood.
        let weight = (radius * radius - squared).powi(2);
        let across = if edge.path_positive { delta } else { -delta };
        signed += across * weight;
        total += weight;
        if gravel && edge.turns != [0, 0] {
            // Signed distance to the round inside of a turn. Grass and
            // gravel take opposite sides on the two banks of a winding
            // trail. Lose the bend before leaving the shared neighborhood.
            let runs = [along - edge.from, edge.to - along];
            for (turn, run) in edge.turns.into_iter().zip(runs) {
                if turn == 0 {
                    continue;
                }
                let side = f32::from(turn);
                let x = across * side / unit;
                let z = run / unit;
                let d = (x * x + z * z).sqrt();
                if d >= radius {
                    continue;
                }
                let w = 1. - smooth((d - 0.32) / (radius - 0.32));
                let u = (radius - x).max(0.);
                let v = (radius - z).max(0.);
                curve += side * (radius - (u * u + v * v).sqrt()) * w;
                influence += w;
            }
        }
    }
    if total <= 1e-12 {
        return None;
    }
    // Sample the local grain once per vertex, independent of how many
    // lengths of curb meet there. The camera never enters the noise field.
    let local = [map[0] / grid.tile_width, map[2] / grid.tile_height];
    let [recess, patch, grit] = GroundBlend::wear(palette.coordinates(local));
    let distance = nearest.sqrt();
    let (mix, gain, coverage) = if gravel {
        // Shoes wear a scalloped strip into the grass. A darker shoulder
        // and small pale grains straddle the moving line of exposed dirt.
        let arc = influence.min(1.);
        let center = signed / (unit * total) * (1. - arc) + curve / influence.max(1.);
        let offset = center + recess * (1. - 0.56 * arc);
        let mix = smooth(0.5 + offset * (1.21 + grit * 0.47));
        let wear = smooth(1. - (offset + 0.09).abs() / 0.42);
        let chips = smooth((grit - 0.16) * 4.4);
        let snow = palette.snow_cover(local);
        let hollow = 1. - wear * (0.16 - 0.28 * chips);
        // The lee side catches sky light above a blue-grey trough.
        let deposit = smooth(1. - (offset + 0.33).abs() / 0.39);
        let gain = hollow + snow * (0.085 * deposit - 0.061 * wear);
        (mix, gain, 1. - smooth((distance - 0.49) / (radius - 0.49)))
    } else {
        // Match the flush outer course of minnesota_verge. Only the grass
        // recedes unevenly here. The paving keeps a straight dressed edge.
        let width = 0.37 + 0.22 * patch + 0.12 * grit;
        let coverage = 1. - smooth(distance / width);
        (0.47, 1. - 0.23 * smooth(distance / 0.16), coverage)
    };
    if coverage <= 0. {
        return None;
    }
    let lawn = ground_color_with_path_palette(Lawn, map, grid, Some(palette));
    let path = ground_color_with_path_palette(Path, map, grid, Some(palette));
    let base = if material == Lawn { lawn } else { path };
    let mut color = base;
    for i in 0..3 {
        let mixed = lawn[i] + (path[i] - lawn[i]) * mix;
        color[i] = (base[i] + (mixed * gain - base[i]) * coverage).clamp(0., 1.);
    }
    Some(color)
}

#[cfg(test)]
mod tests {
    use super::{GridGeometry, GroundBlend, GroundMaterial, Palette};
    use crate::mesh::SurfaceMeshData;
    use GroundMaterial::{Lawn, Path, Pavers, Water};

    const GRID: GridGeometry = GridGeometry {
        width: 3,
        height: 3,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: -8.,
        origin_z: -8.,
    };

    #[test]
    fn masonry_verges_frame_the_square_pavers_and_keep_the_entire_walking_plane() {
        let mut materials = [Some(Lawn); 9];
        materials[4] = Some(Pavers);
        let grid = GRID;
        let cell = [[0., 0., 0.], [0., 0., 8.], [8., 0., 8.], [8., 0., 0.]];
        for town in [
            "MnWinona",
            "MnStCloud",
            "MnRochester",
            "MnDuluth",
            "MnStaplesRailJunction",
        ] {
            let blend =
                GroundBlend::at_owned_corners(&materials, &[[0.; 4]; 9], &grid, |_, _| town);
            assert_eq!(
                blend.lawn_sides([0., 8., 0., 8.], &grid),
                [true; 4],
                "{town}"
            );
            let palette = Palette::for_map(town).expect("Minnesota street");
            let mut mesh = SurfaceMeshData::default();
            assert!(palette.pave(&mut mesh, cell, &grid, [11, 5], Pavers, &blend));
            assert!(mesh.positions.iter().all(|p| p[1] == 0.));
            let mut area = 0.;
            for &[a, b, c] in mesh.indices.as_chunks::<3>().0 {
                let [p, q, r] = [a, b, c].map(|i| mesh.positions[i as usize]);
                let cross = (q[2] - p[2]) * (r[0] - p[0]) - (q[0] - p[0]) * (r[2] - p[2]);
                assert!(cross > 0.);
                area += cross * 0.5;
            }
            assert!((area - 64.).abs() < 0.001, "{town}: {area}");
            assert!(
                blend
                    .color_with_path_palette([-1., 0., 4.], &grid, [0, 0], Some(palette))
                    .is_some()
            );
            assert!(
                blend
                    .color_with_path_palette([-5., 0., 4.], &grid, [0, 0], Some(palette))
                    .is_none()
            );
        }
        for town in ["MnMankato", "NewBarkTown", "GoldenrodCity"] {
            let blend =
                GroundBlend::at_owned_corners(&materials, &[[0.; 4]; 9], &grid, |_, _| town);
            assert!(blend.edges.is_empty(), "{town} has no Minnesota masonry");
        }
    }

    #[test]
    fn gravel_is_irregular_continuous_and_anchored_in_the_owned_map() {
        let grid = GridGeometry {
            width: 4,
            height: 12,
            ..GRID
        };
        let shifted = GridGeometry {
            origin_x: 32.,
            origin_z: -24.,
            ..grid
        };
        let materials: [_; 48] = std::array::from_fn(|i| Some(if i % 4 < 2 { Lawn } else { Path }));
        for town in ["MnMankato", "MnBrainerd", "MnLeechLake", "MnR06C00R01"] {
            let build =
                |g| GroundBlend::at_owned_corners(&materials, &[[0.; 4]; 48], g, |_, _| town);
            let blend = build(&grid);
            let moved = build(&shifted);
            // Only the facing rows require the expensive dense mesh.
            assert_eq!(blend.cells.iter().filter(|c| !c.is_empty()).count(), 24);
            assert_eq!(blend.cells.iter().map(Vec::len).max(), Some(3));
            let palette = Palette::for_map(town);
            let sample = |field: &GroundBlend, g: &GridGeometry, x, z| {
                field
                    .color_with_path_palette(
                        [x + g.origin_x, 0., z + g.origin_z],
                        g,
                        [-31, 17],
                        palette,
                    )
                    .expect("trampled edge")
            };
            let mut low = 1.0_f32;
            let mut high = 0.0_f32;
            for step in 1..96 {
                let z = step as f32;
                let a = sample(&blend, &grid, 15.999, z);
                let b = sample(&blend, &grid, 16.001, z);
                assert!(
                    a.iter().zip(b).all(|(u, v)| (u - v).abs() < 0.002),
                    "{town} at {z}"
                );
                let center = sample(&blend, &grid, 16., z);
                assert_eq!(center, sample(&moved, &shifted, 16., z));
                low = low.min(center[0]);
                high = high.max(center[0]);
            }
            assert!(high - low > 0.12, "{town} repeated the same edge");
        }
    }

    #[test]
    fn diagonal_candidates_do_not_leak_across_owner_changes_drops_or_water() {
        let materials = [
            Some(Lawn),
            Some(Path),
            None,
            Some(Lawn),
            Some(Water),
            None,
            None,
            None,
            None,
        ];
        let mut heights = [[0.; 4]; 9];
        let build = |heights: &[[f32; 4]], under| {
            GroundBlend::at_owned_corners(&materials, heights, &GRID, |_, y| {
                if y == 0 { "MnMankato" } else { under }
            })
        };
        let flush = build(&heights, "MnMankato");
        assert_eq!(flush.edges.len(), 1);
        assert!(!flush.cells[3].is_empty());
        assert!(flush.cells[4].is_empty());
        assert!(build(&heights, "MnBrainerd").cells[3].is_empty());
        heights[3] = [4.; 4];
        assert!(build(&heights, "MnMankato").cells[3].is_empty());
        let split = GroundBlend::at_owned_corners(&materials, &heights, &GRID, |x, _| {
            if x == 0 { "MnMankato" } else { "MnBrainerd" }
        });
        assert!(split.edges.is_empty());
    }
}
