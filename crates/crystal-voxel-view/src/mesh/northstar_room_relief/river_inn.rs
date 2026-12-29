use super::*;
const DARK: Paint = [0.15, 0.12, 0.15];
const WOOD: Paint = [0.49, 0.29, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const CREAM: Paint = [0.94, 0.86, 0.65];
const BLUE: Paint = [0.24, 0.47, 0.64];
const NAVY: Paint = [0.20, 0.31, 0.46];
const ROSE: Paint = [0.63, 0.30, 0.46];
const RECTS: [[usize; 4]; 6] = [
    [6, 0, 6, 2],
    [7, 2, 1, 2],
    [8, 2, 1, 2],
    [3, 3, 2, 2],
    [12, 2, 2, 2],
    [14, 2, 2, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => {
            if x < 8 {
                0x29
            } else {
                9
            }
        }
        1 => 0x47,
        2 => 0x0b,
        3 => match (x, z) {
            (3, 3) => 0x45,
            (4, 3) => 0x46,
            (3, 4) => 0x48,
            _ => 0x49,
        },
        _ => 0,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisRiverInn"
        && p.bank == "mn_mill_inn"
        && (p.width, p.height) == (18, 8)
        && RECTS.iter().enumerate().all(|(n, &[x, z, w, h])| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((expected(n, i, j), b'D'))))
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
fn lamp(k: &mut Kit<'_>, x: f32, y: f32, z: f32, r: f32) {
    k.ring(
        [x, z],
        &[
            (r * 0.65, y, DARK),
            (r * 0.65, y + 0.2, GOLD),
            (r * 0.11, y + 0.4, GOLD),
            (r * 0.11, y + 3.7, GOLD),
            (r, y + 3.7, GOLD),
            (r * 0.48, y + 6.1, CREAM),
            (0., y + 6.1, CREAM),
        ],
    );
}
fn rear(k: &mut Kit<'_>) {
    cabinet(k);
    // Genuine rear blue daylight panes, bronze lamp and hanging
    // coat rack above the original drawer cabinet.
    k.block([0.8, 15.2, 6.3, 13.8, 0.85, 1.65], WOOD);
    for x in [2.6, 12.6] {
        k.block([x - 1.8, x + 1.8, 7.3, 12.9, 1.65, 2.2], GOLD);
        k.block([x - 1.5, x + 1.5, 7.6, 12.6, 2.2, 2.34], NAVY);
        k.block([x - 1.25, x + 1.25, 9.5, 12.4, 2.34, 2.45], BLUE);
    }
    lamp(k, 7.7, 6.3, 4.6, 1.65);
}
fn bed(k: &mut Kit<'_>) {
    k.block([0.55, 15.45, 0., 0.6, 0.6, 15.4], DARK);
    k.block([0.75, 15.25, 0.6, 3.95, 0.8, 15.2], WOOD);
    k.block([0.7, 15.3, 3.95, 5.0, 0.8, 15.2], CREAM);
    k.block([1.6, 14.4, 5.0, 5.98, 1.0, 5.0], CREAM);
    k.block([1.0, 15.0, 5.0, 5.55, 5.3, 14.75], BLUE);
    for x in [4.25, 10.9] {
        for z in [7.2, 11.7] {
            k.block([x - 1.1, x + 1.1, 5.55, 5.65, z - 0.75, z + 0.75], CREAM);
        }
    }
    k.block([0.65, 15.35, 3.95, 8.1, 0.65, 1.5], WOOD);
}
fn bedside(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([1.1, 14.9, 6.3, 11.25, 1.8, 2.4], GOLD);
    k.block([1.6, 14.4, 6.8, 10.75, 2.4, 2.5], BLUE);
    for i in 0..4 {
        for j in 0..3 {
            if (i + j) % 2 == 0 {
                let x = 2.1 + i as f32 * 3.0;
                let y = 7.1 + j as f32 * 1.1;
                k.block([x, x + 2.7, y, y + 0.95, 2.50, 2.58], CREAM);
            }
        }
    }
}
fn reading(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([1.25, 7.3, 6.3, 6.5, 2.0, 12.5], BLUE);
    k.block([1.5, 7.05, 6.5, 6.68, 2.3, 12.2], CREAM);
    k.block([4.2, 4.41, 6.68, 6.9, 2.3, 12.2], WOOD);
    for x in [1.9, 4.7] {
        for z in [3.5, 5.2, 6.9, 8.6, 10.3] {
            k.block([x, x + 1.95, 6.68, 6.73, z, z + 0.15], WOOD);
        }
    }
    lamp(k, 11.3, 6.3, 5.1, 2.);
}
fn seat(k: &mut Kit<'_>) {
    for x in [1.5, 14.5] {
        for z in [1.9, 13.8] {
            k.block([x - 0.4, x + 0.4, 0., 1.5, z - 0.4, z + 0.4], WOOD);
        }
    }
    k.block([0.8, 15.2, 1.5, 3.0, 0.7, 15.3], WOOD);
    k.block([1.0, 15.0, 3.0, 4.5, 1.3, 14.7], BLUE);
    k.block([1.0, 15.0, 4.5, 8.2, 1.2, 3.65], NAVY);
    k.block([1.0, 15.0, 5.0, 8.35, 3.65, 4.65], BLUE);
    for x in [5.65, 10.3] {
        k.block([x, x + 0.20, 4.5, 4.57, 4.7, 14.6], NAVY);
        k.block([x, x + 0.20, 5.0, 8.3, 4.65, 4.72], NAVY);
    }
    for x in [0.65, 14.35] {
        k.block([x, x + 1., 3.0, 6.15, 3.8, 14.8], GOLD);
    }
}
fn register(k: &mut Kit<'_>) {
    for x in [1., 15.] {
        for z in [1., 15.] {
            k.block([x - 0.33, x + 0.33, 0., 4.6, z - 0.33, z + 0.33], WOOD);
        }
    }
    k.block([0.45, 15.55, 4.6, 5.1, 0.45, 15.55], WOOD);
    k.block([0.7, 15.3, 5.1, 5.5, 0.7, 15.3], GOLD);
    for x in [1.7, 8.8] {
        k.block([x, x + 5.5, 5.5, 5.77, 2.0, 9.8], ROSE);
        k.block([x + 0.18, x + 5.32, 5.77, 5.93, 2.2, 9.6], CREAM);
        for z in [3.5, 5.05, 6.6, 8.15] {
            k.block([x + 0.4, x + 5.1, 5.93, 5.97, z, z + 0.15], WOOD);
        }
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
            0 => rear(&mut k),
            1 => bed(&mut k),
            2 => bedside(&mut k),
            3 => reading(&mut k),
            4 => seat(&mut k),
            _ => register(&mut k),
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
    fn original_guest_lounge_preserves_exit_and_read_access() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisRiverInn")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            28
        );
        assert!(owns(p, 12, 3));
        for (x, z) in [
            (12, 4),
            (13, 4),
            (3, 7),
            (4, 7),
            (0, 1),
            (2, 1),
            (7, 4),
            (8, 4),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
