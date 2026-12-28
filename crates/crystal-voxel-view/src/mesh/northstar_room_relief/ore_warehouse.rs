use super::*;
const DARK: Paint = [0.14, 0.16, 0.17];
const WOOD: Paint = [0.48, 0.28, 0.16];
const GOLD: Paint = [0.78, 0.53, 0.27];
const PAPER: Paint = [0.92, 0.83, 0.63];
const STEEL: Paint = [0.40, 0.48, 0.49];
const BLUE: Paint = [0.25, 0.42, 0.57];
const RED: Paint = [0.62, 0.29, 0.20];
const GREEN: Paint = [0.26, 0.43, 0.27];
const RECTS: [[usize; 4]; 9] = [
    [8, 2, 2, 2],
    [10, 6, 2, 1],
    [12, 6, 2, 2],
    [2, 8, 2, 1],
    [4, 8, 2, 2],
    [2, 12, 2, 2],
    [6, 12, 4, 2],
    [4, 14, 2, 2],
    [10, 14, 2, 2],
];
const IDS: [u16; 9] = [6, 8, 6, 8, 6, 2, 2, 2, 2];
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthOreWarehouse2F"
        && p.bank == "facility"
        && (p.width, p.height) == (16, 20)
        && RECTS.iter().zip(IDS).all(|(&[x, z, w, h], id)| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((id, b'D'))))
        })
}
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS
            .iter()
            .any(|&[a, b, w, h]| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}
pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !owns(p, k.plot.x, k.plot.z) {
        return false;
    }
    k.block([0., 16., 0., 0.08, 0., 16.], [0.58, 0.63, 0.57]);
    true
}
fn crate_at(k: &mut Kit<'_>, a: f32, b: f32, z0: f32, z1: f32, h: f32) {
    k.block([a, b, 0., 0.55, z0, z1], DARK);
    k.block([a + 0.2, b - 0.2, 0.55, h, z0 + 0.2, z1 - 0.2], WOOD);
    for y in [1.0, h - 0.7] {
        k.block([a, b, y, y + 0.45, z0, z0 + 0.35], GOLD);
        k.block([a, b, y, y + 0.45, z1 - 0.35, z1], GOLD);
    }
    for x in [a, b - 0.45] {
        k.block([x, x + 0.45, 0.55, h, z0, z1], GOLD);
    }
    let x = (a + b) * 0.5;
    k.block(
        [x - 2.1, x + 2.1, h * 0.48, h * 0.77, z1 - 0.2, z1 + 0.1],
        PAPER,
    );
    k.block(
        [x - 1.45, x + 1.45, h * 0.59, h * 0.65, z1 + 0.1, z1 + 0.15],
        WOOD,
    );
    for j in 1..4 {
        let z = z0 + (z1 - z0) * j as f32 / 4.;
        k.block([a + 0.45, b - 0.45, h, h + 0.07, z, z + 0.12], GOLD);
    }
}
fn one_crate(k: &mut Kit<'_>) {
    crate_at(k, 0.55, 15.45, 0.65, 14.8, 6.0);
}
fn double_crate(k: &mut Kit<'_>) {
    crate_at(k, 0.55, 15.45, 0.65, 7.55, 5.65);
    crate_at(k, 0.55, 15.45, 8.1, 14.85, 5.65);
}
fn cupboard(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.6, 0.7, 15.3], DARK);
    k.block([0.85, 15.15, 0.6, 5.8, 0.95, 15.05], WOOD);
    k.block([0.45, 15.55, 5.8, 6.3, 0.55, 15.45], GOLD);
    for x in [1.2, 8.3] {
        k.block([x, x + 6.5, 1.1, 5.25, 15.05, 15.4], GOLD);
        k.block([x + 2., x + 4.5, 3.1, 3.45, 15.4, 15.6], DARK);
    }
}
fn manifests(k: &mut Kit<'_>) {
    cupboard(k);
    // Authentic shelves with individual manifest folios and drawers.
    for i in 0..7 {
        let x = 1.1 + i as f32 * 0.94;
        let y = 9.4 - (i % 3) as f32 * 0.32;
        k.block(
            [x, x + 0.75, 6.3, y, 2.4, 5.4],
            if i % 2 == 0 { BLUE } else { RED },
        );
        k.block([x + 0.1, x + 0.65, y - 0.5, y - 0.28, 5.4, 5.48], PAPER);
    }
    for y in [6.5, 8.2] {
        k.block([8.1, 14.8, y, y + 1.1, 1.6, 5.6], GOLD);
        k.block([10.2, 12.6, y + 0.35, y + 0.65, 5.6, 5.85], DARK);
    }
}
fn gear_rack(k: &mut Kit<'_>) {
    cupboard(k);
    k.block([1.0, 15.0, 6.3, 12.8, 0.9, 1.7], WOOD);
    k.block([0.8, 15.2, 12.4, 12.9, 1.3, 2.3], GOLD);
    for x in [4.3, 11.7] {
        k.block([x - 1.4, x + 1.4, 7.25, 11.55, 2.1, 3.1], RED);
        for d in [-1., 1.] {
            k.face(
                [
                    [x + d * 1.05, 11.4, 3.12],
                    [x + d * 1.9, 11.1, 3.12],
                    [x + d * 2.65, 8.3, 3.12],
                    [x + d * 1.65, 8.1, 3.12],
                ],
                GOLD,
            );
        }
        k.face(
            [
                [x - 0.6, 11.5, 3.13],
                [x + 0.6, 11.5, 3.13],
                [x, 10.55, 3.13],
                [x, 10.55, 3.13],
            ],
            PAPER,
        );
    }
    for (x, c) in [(4.3, GREEN), (11.7, WOOD)] {
        k.block([x - 2.55, x + 2.55, 1.2, 5.2, 15.05, 15.45], c);
        k.block([x - 1., x + 1., 3.2, 3.6, 15.45, 15.65], GOLD);
    }
}
fn measuring_bench(k: &mut Kit<'_>) {
    for x in [0.9, 14.7] {
        for z in [1.1, 14.9] {
            k.block([x, x + 0.55, 0., 4.8, z - 0.35, z + 0.35], STEEL);
        }
    }
    k.block([0.45, 15.55, 4.8, 5.3, 0.45, 15.55], WOOD);
    k.block([0.7, 15.3, 5.3, 5.58, 0.7, 15.3], GOLD);
    // Actual dark weighing plate, steel tools and slotted tally tray.
    k.block([1.0, 4.3, 5.58, 6.02, 2.0, 7.9], DARK);
    k.block([1.2, 4.1, 6.02, 6.25, 2.2, 7.6], STEEL);
    k.block([1.35, 3.95, 6.25, 6.30, 6.7, 7.4], BLUE);
    // Handle and forked spanner; second shorter pick/hammer.
    k.face(
        [
            [5.1, 5.66, 10.7],
            [5.65, 5.66, 10.85],
            [8.0, 5.66, 4.2],
            [7.55, 5.66, 4.0],
        ],
        STEEL,
    );
    k.face(
        [
            [7.55, 5.66, 4.0],
            [8.0, 5.66, 4.2],
            [8.7, 5.66, 2.1],
            [8.22, 5.66, 1.7],
        ],
        STEEL,
    );
    k.face(
        [
            [7.55, 5.66, 4.0],
            [7.26, 5.66, 1.8],
            [6.85, 5.66, 2.15],
            [7.0, 5.66, 4.3],
        ],
        STEEL,
    );
    k.face(
        [
            [8.65, 5.67, 12.5],
            [8.97, 5.67, 12.7],
            [10.0, 5.67, 5.1],
            [9.7, 5.67, 5.0],
        ],
        WOOD,
    );
    k.block([9.0, 11.6, 5.58, 6.0, 4.0, 5.1], STEEL);
    k.block([12.0, 14.9, 5.58, 5.95, 2.0, 9.8], DARK);
    for z in [2.6, 4.3, 6., 7.7] {
        k.block([12.24, 14.65, 5.95, 6.15, z, z + 0.6], STEEL);
    }
}
fn sample_bins(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.6, 0.7, 15.3], DARK);
    for x in [0.8, 7.8, 14.9] {
        k.block([x, x + 0.35, 0.6, 10.5, 0.9, 15.0], STEEL);
    }
    k.block([0.8, 15.2, 0.6, 10.5, 0.9, 1.7], STEEL);
    for y in [1.15, 5.6] {
        k.block([0.65, 15.35, y, y + 0.4, 0.8, 15.2], GOLD);
        for i in 0..4 {
            let x = 1.25 + i as f32 * 3.45;
            k.block([x, x + 3.0, y + 0.4, y + 3.6, 3.0, 14.75], DARK);
            k.block([x + 0.18, x + 2.82, y + 1.0, y + 2.9, 14.75, 15.0], STEEL);
            k.block([x + 1.0, x + 2.0, y + 2.9, y + 3.17, 14.75, 15.15], BLUE);
        }
    }
    k.block([0.35, 15.65, 10.5, 11.0, 0.55, 15.45], STEEL);
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    for (i, &r) in RECTS.iter().enumerate() {
        let Some(group) = link::group(mesh, g, plots, b'D', r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        match i {
            0 | 2 => manifests(&mut k),
            1 | 3 => one_crate(&mut k),
            4 => double_crate(&mut k),
            5 | 7 => gear_rack(&mut k),
            6 => measuring_bench(&mut k),
            _ => sample_bins(&mut k),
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
    fn original_ore_shipment_fixture_routes() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthOreWarehouse2F")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            36
        );
        assert!(owns(p, 2, 13));
        for (x, z) in [
            (2, 14),
            (3, 2),
            (4, 12),
            (5, 13),
            (6, 14),
            (11, 13),
            (12, 8),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
