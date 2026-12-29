use super::*;
const DARK: Paint = [0.15, 0.15, 0.16];
const WOOD: Paint = [0.49, 0.29, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const PAPER: Paint = [0.94, 0.86, 0.65];
const BLUE: Paint = [0.24, 0.47, 0.64];
const STEEL: Paint = [0.53, 0.65, 0.66];
const GREEN: Paint = [0.31, 0.48, 0.30];
const RED: Paint = [0.65, 0.29, 0.23];
const RECTS: [[usize; 4]; 9] = [
    [2, 2, 2, 2],
    [5, 2, 3, 2],
    [10, 2, 2, 2],
    [2, 6, 2, 2],
    [11, 6, 1, 2],
    [2, 12, 2, 2],
    [6, 12, 4, 2],
    [4, 14, 2, 2],
    [10, 14, 2, 2],
];
fn expected(n: usize, x: usize) -> u16 {
    match n {
        0 => 0x42,
        1 => {
            if x == 5 {
                0x43
            } else {
                0x44
            }
        }
        2 => 0x45,
        3 => 0x46,
        4 => 0x48,
        _ => 0,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthMaritimeCoop2F"
        && p.bank == "mn_shop_duluthmaritimecoop2f"
        && (p.width, p.height) == (16, 20)
        && RECTS.iter().enumerate().all(|(n, &[x, z, w, h])| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((expected(n, i), b'D'))))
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.70, 0.43, 0.25]);
    true
}
fn cabinet(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.6, 0.7, 15.3], DARK);
    k.block([0.85, 15.15, 0.6, 5.8, 0.95, 15.05], WOOD);
    k.block([0.45, 15.55, 5.8, 6.3, 0.55, 15.45], GOLD);
    for x in [1.2, 8.3] {
        k.block([x, x + 6.5, 1.1, 5.25, 15.05, 15.4], GOLD);
        k.block([x + 2., x + 4.5, 3.1, 3.45, 15.4, 15.6], DARK);
    }
}
fn bottle(k: &mut Kit<'_>, x: f32, z: f32, r: f32, c: Paint) {
    k.ring(
        [x, z],
        &[
            (r * 0.85, 6.3, DARK),
            (r, 6.55, c),
            (r, 8.5, c),
            (r * 0.65, 9.15, c),
            (r * 0.65, 9.65, PAPER),
            (r * 0.70, 9.65, GOLD),
            (r * 0.70, 9.95, GOLD),
            (0., 9.95, GOLD),
        ],
    );
    k.block(
        [
            x - r * 0.55,
            x + r * 0.55,
            7.15,
            8.10,
            z + r * 0.84,
            z + r * 0.95,
        ],
        PAPER,
    );
}
fn supplies(k: &mut Kit<'_>, aid: bool) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 13.9, 0.85, 1.65], WOOD);
    bottle(k, 2.35, 4.0, 1.3, RED);
    bottle(k, 5.7, 4.0, 1.3, BLUE);
    if aid {
        k.block([8.1, 14.8, 6.3, 11.5, 2.3, 6.4], PAPER);
        k.block([10.95, 11.95, 7.15, 10.6, 6.4, 6.6], RED);
        k.block([9.7, 13.25, 8.4, 9.35, 6.4, 6.6], RED);
    } else {
        bottle(k, 9.8, 4.0, 1.45, RED);
        bottle(k, 13.35, 4.0, 1.4, BLUE);
    }
}
fn back_counter(k: &mut Kit<'_>) {
    k.block([0.35, 15.65, 0., 0.65, 0.8, 15.2], DARK);
    k.block([0.55, 15.45, 0.65, 6.1, 1.0, 14.9], WOOD);
    k.block([0.35, 15.65, 6.1, 6.65, 0.6, 15.4], GOLD);
    k.block([0.6, 15.4, 6.65, 14.2, 0.7, 1.65], WOOD);
    for i in 0..3 {
        let x = 0.65 + i as f32 * 4.95;
        k.block([x, x + 4.7, 1.3, 5.4, 14.9, 15.2], DARK);
        k.block([x + 0.14, x + 4.56, 1.55, 5.15, 15.2, 15.42], GOLD);
        k.block([x + 1.6, x + 3.1, 3.1, 3.3, 15.42, 15.59], WOOD);
    }
}
fn oils(k: &mut Kit<'_>) {
    cabinet(k);
    bottle(k, 4.8, 5.0, 2.4, BLUE);
    bottle(k, 11.2, 5.0, 2.2, GREEN);
}
fn bins(k: &mut Kit<'_>) {
    // Actual eight steel parts bins, not a blue decal. Each one is
    // open topped, with a small exposed steel bolt in its container.
    k.block([0.65, 15.35, 0., 0.6, 0.7, 15.3], DARK);
    for x in [0.8, 7.8, 14.9] {
        k.block([x, x + 0.35, 0.6, 11.45, 0.9, 15.0], STEEL);
    }
    k.block([0.8, 15.2, 0.6, 11.45, 0.9, 1.7], STEEL);
    for y in [1.15, 6.3] {
        k.block([0.65, 15.35, y, y + 0.4, 0.8, 15.2], GOLD);
        for i in 0..4 {
            let x = 1.25 + i as f32 * 3.45;
            k.block([x, x + 2.9, y + 0.4, y + 0.65, 3.0, 14.75], DARK);
            k.block([x, x + 0.23, y + 0.65, y + 3.9, 3.0, 14.75], STEEL);
            k.block([x + 2.67, x + 2.9, y + 0.65, y + 3.9, 3.0, 14.75], STEEL);
            k.block([x + 0.23, x + 2.67, y + 0.65, y + 2.55, 14.5, 14.75], STEEL);
            k.block([x + 0.23, x + 2.67, y + 0.65, y + 3.9, 3.0, 3.23], STEEL);
            k.block([x + 1.05, x + 1.86, y + 1.6, y + 1.86, 14.75, 14.95], PAPER);
            // Original repair-supplies read refers to spare gear/bolt.
            k.block([x + 1.0, x + 1.9, y + 0.65, y + 1.15, 5.8, 10.6], STEEL);
            k.block([x + 0.65, x + 2.25, y + 0.65, y + 1.45, 5.8, 6.5], GOLD);
        }
    }
    k.block([0.4, 15.6, 11.45, 11.95, 0.55, 15.45], STEEL);
}
fn bench(k: &mut Kit<'_>) {
    for x in [1., 15.] {
        for z in [1., 15.] {
            k.block([x - 0.33, x + 0.33, 0., 4.6, z - 0.33, z + 0.33], WOOD);
        }
    }
    k.block([0.45, 15.55, 4.6, 5.1, 0.45, 15.55], WOOD);
    k.block([0.7, 15.3, 5.1, 5.5, 0.7, 15.3], GOLD);
    // Native raised screw clamp, spanner/hammer, parts tray.
    k.block([1.2, 4.4, 5.5, 6.1, 2.0, 10.0], DARK);
    k.block([1.35, 4.25, 6.1, 6.65, 3.0, 8.9], STEEL);
    for z in [3.1, 8.1] {
        k.block([1.35, 4.25, 6.65, 8.0, z, z + 0.85], BLUE);
    }
    k.block([2.6, 2.92, 8.0, 10.5, 6.1, 6.45], STEEL);
    k.block([1.3, 4.2, 10.15, 10.43, 6.1, 6.45], STEEL);
    k.face(
        [
            [5.1, 5.58, 11.6],
            [5.45, 5.58, 11.75],
            [8.15, 5.58, 3.4],
            [7.7, 5.58, 3.2],
        ],
        STEEL,
    );
    k.face(
        [
            [7.7, 5.58, 3.2],
            [8.15, 5.58, 3.4],
            [8.9, 5.58, 1.65],
            [8.4, 5.58, 1.25],
        ],
        STEEL,
    );
    k.face(
        [
            [7.7, 5.58, 3.2],
            [7.15, 5.58, 1.35],
            [6.75, 5.58, 1.6],
            [7.25, 5.58, 3.45],
        ],
        STEEL,
    );
    k.face(
        [
            [8.6, 5.58, 12.55],
            [8.95, 5.58, 12.7],
            [10.6, 5.58, 4.5],
            [10.3, 5.58, 4.35],
        ],
        WOOD,
    );
    k.block([9.7, 12.0, 5.5, 5.95, 3.7, 4.9], STEEL);
    k.block([12.1, 14.9, 5.5, 6.0, 6.0, 14.5], DARK);
    for z in [6.5, 8.4, 10.3, 12.2] {
        k.block([12.35, 14.65, 6.0, 6.23, z, z + 0.65], STEEL);
    }
}
fn gear(k: &mut Kit<'_>) {
    cabinet(k);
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
            0 => supplies(&mut k, true),
            1 => back_counter(&mut k),
            2 | 3 => supplies(&mut k, false),
            4 => oils(&mut k),
            5 => bins(&mut k),
            6 => bench(&mut k),
            _ => gear(&mut k),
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
    fn exact_maritime_repair_bench_preserves_read_and_checkout() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthMaritimeCoop2F")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            40
        );
        assert!(owns(p, 2, 13));
        for (x, z) in [(2, 14), (6, 14), (8, 2), (12, 2), (4, 3), (4, 4), (4, 5)] {
            assert!(!owns(p, x, z));
        }
    }
}
