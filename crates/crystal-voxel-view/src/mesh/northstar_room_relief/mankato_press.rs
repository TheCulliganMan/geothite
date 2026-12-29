use super::*;
const DARK: Paint = [0.14, 0.15, 0.16];
const WOOD: Paint = [0.49, 0.29, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const PAPER: Paint = [0.94, 0.86, 0.65];
const BLUE: Paint = [0.24, 0.47, 0.64];
const STEEL: Paint = [0.53, 0.65, 0.66];
const GREEN: Paint = [0.31, 0.48, 0.30];
const RED: Paint = [0.65, 0.29, 0.23];
const RECTS: [[usize; 4]; 7] = [
    [0, 0, 4, 2],
    [8, 0, 6, 2],
    [7, 3, 2, 2],
    [3, 4, 2, 1],
    [0, 6, 1, 2],
    [14, 2, 4, 2],
    [18, 2, 2, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 | 1 => 4,
        2 => match (x, z) {
            (7, 3) => 1,
            (8, 3) => 2,
            (7, 4) => 0x0c,
            _ => 0x0d,
        },
        3 => {
            if x == 3 {
                0x0c
            } else {
                0x0d
            }
        }
        4 => 6,
        _ => 0x0a,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnMankatoPress"
        && p.bank == "mn_home_house_stpaulsummitpresshouse"
        && (p.width, p.height) == (22, 8)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.68, 0.43, 0.25]);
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
fn clock_face(k: &mut Kit<'_>, x: f32, y: f32, z: f32, r: f32) {
    for i in 0..20 {
        let a = i as f32 * std::f32::consts::TAU / 20.;
        let b = (i + 1) as f32 * std::f32::consts::TAU / 20.;
        let p = |a: f32, v: f32, d: f32| [x + r * v * a.cos(), y + r * v * a.sin(), z + d];
        k.face(
            [
                p(a, 0.87, 0.05),
                p(a, 1., 0.05),
                p(b, 1., 0.05),
                p(b, 0.87, 0.05),
            ],
            GOLD,
        );
        k.face(
            [
                [x, y, z + 0.025],
                p(a, 0.87, 0.025),
                p(b, 0.87, 0.025),
                [x, y, z + 0.025],
            ],
            PAPER,
        );
    }
    k.block(
        [x - 0.12, x + 0.12, y, y + r * 0.58, z + 0.05, z + 0.14],
        DARK,
    );
    k.block(
        [x, x + r * 0.48, y - 0.11, y + 0.11, z + 0.05, z + 0.14],
        DARK,
    );
}
fn rear(k: &mut Kit<'_>, clock: bool) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 13.8, 0.85, 1.65], WOOD);
    for i in 0..4 {
        let x = 1.1 + i as f32 * 3.5;
        k.block(
            [x, x + 3.1, 1.4, 5.2, 15.4, 15.5],
            if i % 2 == 0 { BLUE } else { RED },
        );
        k.block([x + 0.35, x + 2.75, 3.6, 3.9, 15.5, 15.6], PAPER);
    }
    if clock {
        clock_face(k, 3.0, 10.5, 1.7, 2.7);
    }
    for x in [6.5, 11.0] {
        k.block([x - 1.5, x + 1.5, 7.6, 12.7, 1.65, 1.95], GREEN);
        k.face(
            [
                [x - 0.95, 8.15, 1.98],
                [x - 0.48, 8.15, 1.98],
                [x + 1.1, 12.2, 1.98],
                [x + 0.58, 12.15, 1.98],
            ],
            PAPER,
        );
    }
}
fn cabinet_files(k: &mut Kit<'_>) {
    cabinet(k);
    for (a, b) in [(1.1, 6.8), (8.4, 14.8)] {
        k.block([a, b, 6.3, 10.5, 1.8, 2.3], WOOD);
        k.block([a, b, 10.5, 10.85, 1.55, 15.2], GOLD);
    }
    for i in 0..5 {
        let x = 8.55 + i as f32 * 1.23;
        k.block(
            [x, x + 1.04, 6.6, 9.95 - (i % 3) as f32 * 0.2, 2.3, 14.8],
            [BLUE, GREEN, RED][i % 3],
        );
        k.block([x + 0.1, x + 0.93, 7.2, 7.4, 14.8, 14.89], PAPER);
    }
    // Flat stacked proofs in the actual left lower cubby.
    for i in 0..5 {
        let y = 6.35 + i as f32 * 0.58;
        k.block(
            [1.3, 6.6, y, y + 0.47, 3.8, 14.6],
            if i % 2 == 0 { BLUE } else { PAPER },
        );
    }
    k.block([0.5, 15.5, 10.85, 11.4, 0.65, 15.45], GOLD);
}
fn proof_box(k: &mut Kit<'_>) {
    cabinet(k);
    for x in [4.1, 11.6] {
        k.block([x - 3.0, x + 3.0, 6.3, 10.2, 2.0, 9.9], GREEN);
        k.block([x - 3.12, x + 3.12, 10.2, 10.55, 1.85, 10.05], GOLD);
        k.block([x - 1.35, x + 1.35, 8.15, 8.8, 9.9, 10.2], PAPER);
    }
}
fn desk(k: &mut Kit<'_>) {
    for x in [1., 15.] {
        for z in [1., 15.] {
            k.block([x - 0.33, x + 0.33, 0., 4.6, z - 0.33, z + 0.33], WOOD);
        }
    }
    k.block([0.45, 15.55, 4.6, 5.1, 0.45, 15.55], WOOD);
    k.block([0.7, 15.3, 5.1, 5.5, 0.7, 15.3], GOLD);
    // Actual ink bottle, resting quill, and stack of three edition
    // proofs on the small editorial worktable.
    k.ring(
        [3.6, 4.5],
        &[
            (1.3, 5.5, DARK),
            (1.35, 5.8, RED),
            (1.25, 7.4, RED),
            (0.72, 7.7, DARK),
            (0.75, 8.0, GOLD),
            (0., 8.0, GOLD),
        ],
    );
    k.face(
        [
            [4.0, 5.66, 7.1],
            [4.35, 5.66, 7.3],
            [7.7, 5.66, 12.3],
            [7.45, 5.66, 12.45],
        ],
        PAPER,
    );
    k.face(
        [
            [5.5, 5.68, 9.9],
            [5.85, 5.68, 9.65],
            [7.7, 5.68, 12.3],
            [7.1, 5.68, 12.8],
        ],
        PAPER,
    );
    for i in 0..3 {
        let y = 5.5 + i as f32 * 0.55;
        k.block(
            [8.4, 14.6, y, y + 0.42, 2.1, 12.7],
            if i % 2 == 0 { BLUE } else { RED },
        );
        k.block([8.6, 14.4, y + 0.42, y + 0.5, 2.3, 12.5], PAPER);
    }
    for z in [4.1, 5.5, 6.9, 8.3, 9.7, 11.1] {
        k.block([9.0, 14.0, 7.1, 7.15, z, z + 0.11], WOOD);
    }
}
fn records(k: &mut Kit<'_>) {
    for x in [1., 15.] {
        for z in [1., 15.] {
            k.block([x - 0.33, x + 0.33, 0., 4.6, z - 0.33, z + 0.33], WOOD);
        }
    }
    k.block([0.45, 15.55, 4.6, 5.1, 0.45, 15.55], WOOD);
    k.block([0.7, 15.3, 5.1, 5.5, 0.7, 15.3], GOLD);
    for x in [1.7, 8.8] {
        k.block([x, x + 5.5, 5.5, 5.77, 2.0, 9.8], BLUE);
        k.block([x + 0.18, x + 5.32, 5.77, 5.93, 2.2, 9.6], PAPER);
        for z in [3.5, 5.05, 6.6, 8.15] {
            k.block([x + 0.4, x + 5.1, 5.93, 5.97, z, z + 0.15], WOOD);
        }
    }
}
fn entry(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([1.2, 14.8, 6.3, 14.2, 1.3, 2.0], WOOD);
    clock_face(k, 8., 10.25, 2.0, 3.5);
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
            0 => rear(&mut k, true),
            1 => rear(&mut k, false),
            2 => proof_box(&mut k),
            3 => desk(&mut k),
            4 => entry(&mut k),
            5 => cabinet_files(&mut k),
            _ => records(&mut k),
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
    fn exact_mankato_press_proofs_and_walkable_read_access() {
        let p = plans().iter().find(|p| p.map == "MnMankatoPress").unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            40
        );
        assert!(owns(p, 14, 3));
        for (x, z) in [(14, 4), (15, 4), (2, 7), (3, 7), (7, 1), (3, 5), (7, 5)] {
            assert!(!owns(p, x, z));
        }
    }
}
