use super::*;
const DARK: Paint = [0.16, 0.14, 0.14];
const STEEL: Paint = [0.48, 0.56, 0.57];
const SHADOW: Paint = [0.26, 0.35, 0.36];
const OAK: Paint = [0.56, 0.34, 0.19];
const GOLD: Paint = [0.77, 0.53, 0.28];
const CREAM: Paint = [0.91, 0.84, 0.65];
const RED: Paint = [0.58, 0.19, 0.16];
const RECTS: [([usize; 4], u16); 3] =
    [([2, 2, 2, 2], 0x15), ([12, 2, 4, 2], 0), ([16, 2, 2, 2], 0)];
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisCommunityKitchen"
        && p.bank == "mn_home_game_corner_minneapoliscommunitykitchen"
        && (p.width, p.height) == (20, 8)
        && RECTS.iter().all(|&([x, z, w, h], id)| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((id, b'D'))))
        })
}
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS
            .iter()
            .any(|&([a, b, w, h], _)| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}
pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !owns(p, k.plot.x, k.plot.z) {
        return false;
    }
    k.block([0., 16., 0., 0.08, 0., 16.], [0.71, 0.47, 0.31]);
    true
}
fn stove_fridge(k: &mut Kit<'_>) {
    // Original source blue enamel cooker and red upper/lower refrigerator.
    k.block([0.55, 7.85, 0., 0.6, 1.2, 14.65], DARK);
    k.block([0.7, 7.7, 0.6, 6.45, 1.3, 14.5], STEEL);
    k.block([0.5, 7.9, 6.45, 6.9, 1.0, 14.8], SHADOW);
    k.block([1.2, 7.2, 1.45, 4.7, 14.5, 14.8], DARK);
    k.block([1.55, 6.85, 1.75, 4.4, 14.8, 15.0], [0.27, 0.46, 0.56]);
    k.block([2.1, 6.3, 4.95, 5.32, 14.5, 15.05], CREAM);
    for (x, z) in [(2.55, 5.0), (5.75, 5.0), (2.55, 10.8), (5.75, 10.8)] {
        k.ring(
            [x, z],
            &[
                (1.06, 6.9, DARK),
                (1.06, 7.1, DARK),
                (0.78, 7.1, STEEL),
                (0.65, 7.05, DARK),
                (0., 7.05, DARK),
            ],
        );
    }
    for x in [1.4, 3.2, 5.0, 6.75] {
        k.block([x, x + 0.65, 5.65, 6.15, 14.5, 14.95], CREAM);
    }
    k.block([8.2, 15.45, 0., 0.7, 1.0, 14.75], DARK);
    k.block([8.35, 15.3, 0.7, 13.5, 1.15, 14.55], RED);
    k.block([8.55, 15.1, 0.95, 8.7, 14.55, 14.8], RED);
    k.block([8.55, 15.1, 9.12, 13.2, 14.55, 14.8], RED);
    k.block([8.8, 9.18, 5.8, 8.0, 14.8, 15.1], CREAM);
    k.block([8.8, 9.18, 9.6, 11.15, 14.8, 15.1], CREAM);
    k.block([8.25, 15.4, 13.5, 13.9, 0.95, 14.75], GOLD);
}
fn sink_counter(k: &mut Kit<'_>) {
    // Actual long station: rectangular recessed basin, cutting board,
    // two stove rings and the source paper list; never claim the aisle.
    k.block([0.35, 15.65, 0., 0.65, 0.7, 15.3], DARK);
    k.block([0.55, 15.45, 0.65, 6.15, 0.9, 15.1], OAK);
    k.block([0.35, 15.65, 6.15, 6.65, 0.5, 15.5], CREAM);
    for x in [0.8, 4.6, 8.4, 12.2] {
        k.block([x, x + 3.0, 1.3, 5.1, 15.1, 15.28], DARK);
        k.block([x + 0.18, x + 2.82, 1.55, 4.85, 15.28, 15.45], OAK);
        k.block([x + 1.0, x + 2.0, 3.8, 4.1, 15.45, 15.65], GOLD);
    }
    // Stepped inset basin; no opaque top or floating sticker.
    k.block([0.65, 4.4, 6.65, 6.85, 2.0, 13.8], SHADOW);
    k.block([0.8, 4.25, 6.85, 7.05, 2.2, 13.6], STEEL);
    k.block([1.05, 4.0, 7.05, 7.14, 3.35, 12.35], SHADOW);
    for x in [0.8, 3.85] {
        k.block([x, x + 0.4, 7.05, 7.35, 2.4, 13.45], STEEL);
    }
    for z in [2.4, 12.8] {
        k.block([1.2, 3.85, 7.05, 7.35, z, z + 0.6], STEEL);
    }
    k.block([2.3, 2.72, 7.35, 9.0, 2.8, 3.8], STEEL);
    k.block([2.3, 2.72, 8.7, 9.0, 3.8, 5.3], STEEL);
    k.block([2.3, 2.72, 8.3, 8.7, 4.95, 5.3], STEEL);
    // Board and actual little dark knife, contained in the source station.
    k.block([4.65, 7.65, 6.65, 7.02, 2.6, 12.8], GOLD);
    k.face(
        [
            [5.1, 7.04, 9.8],
            [5.45, 7.04, 10.8],
            [7.05, 7.04, 4.9],
            [6.8, 7.04, 4.15],
        ],
        STEEL,
    );
    k.block([5.05, 5.5, 7.04, 7.3, 9.2, 11.6], DARK);
    k.block([8., 12., 6.65, 6.9, 2.2, 13.6], DARK);
    for (x, z) in [(9.05, 8.1), (10.9, 8.1)] {
        k.ring(
            [x, z],
            &[
                (0.85, 6.9, SHADOW),
                (0.85, 7.08, STEEL),
                (0.67, 7.08, DARK),
                (0.62, 7.02, SHADOW),
                (0., 7.02, DARK),
            ],
        );
    }
    k.block([12.35, 15.2, 6.65, 6.77, 3.0, 12.9], PAPER_COLOR);
    for i in 0..5 {
        let zz = 4. + i as f32 * 1.55;
        k.block([12.7, 14.85, 6.77, 6.81, zz, zz + 0.12], DARK);
    }
}
const PAPER_COLOR: Paint = [0.94, 0.89, 0.73];
fn preserves(k: &mut Kit<'_>) {
    k.block([0.8, 15.2, 0., 0.65, 0.8, 15.2], DARK);
    k.block([1., 15., 0.65, 6.4, 1., 15.], OAK);
    k.block([0.45, 15.55, 6.4, 6.8, 0.45, 15.55], GOLD);
    for x in [1.65, 8.2] {
        k.block([x, x + 6.1, 1.4, 5.5, 15., 15.28], DARK);
        k.block([x + 0.28, x + 5.82, 1.7, 5.2, 15.28, 15.48], OAK);
        k.block([x + 2.15, x + 4.0, 4.0, 4.32, 15.48, 15.7], GOLD);
    }
    k.block([1.0, 15., 6.8, 13.65, 1.1, 1.6], OAK);
    for x in [0.75, 14.75] {
        k.block([x, x + 0.5, 6.8, 13.65, 1.6, 14.8], OAK);
    }
    k.block([0.45, 15.55, 13.65, 14.1, 0.65, 15.15], GOLD);
    for (i, c) in [[0.55, 0.32, 0.28], [0.63, 0.38, 0.56], [0.54, 0.40, 0.44]]
        .iter()
        .enumerate()
    {
        let x = 3.3 + i as f32 * 4.6;
        k.ring(
            [x, 8.8],
            &[
                (1.65, 6.8, DARK),
                (1.9, 7.25, *c),
                (1.9, 10.55, *c),
                (1.49, 11.03, *c),
                (1.35, 11.03, CREAM),
                (1.35, 11.55, GOLD),
                (0., 11.55, GOLD),
            ],
        );
        k.block([x - 1.05, x + 1.05, 8.2, 9.75, 10.65, 10.83], CREAM);
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    for (i, &(r, _)) in RECTS.iter().enumerate() {
        let Some(group) = link::group(mesh, g, plots, b'D', r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        match i {
            0 => stove_fridge(&mut k),
            1 => sink_counter(&mut k),
            _ => preserves(&mut k),
        }
        k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        let end = k.mesh.solid.positions.len();
        k.mesh.solid.cutaway_ranges.push(start..end);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kitchen_original_fixture_station_and_exit_safe() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisCommunityKitchen")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            16
        );
        assert!(owns(p, 12, 3));
        for (x, z) in [(2, 7), (3, 7), (2, 6), (12, 4), (14, 4), (15, 4), (16, 4)] {
            assert!(!owns(p, x, z));
        }
    }
}
