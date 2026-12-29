use super::*;
const DARK: Paint = [0.15, 0.15, 0.22];
const WOOD: Paint = [0.49, 0.29, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const PAPER: Paint = [0.95, 0.87, 0.66];
const BLUE: Paint = [0.24, 0.40, 0.57];
const GREEN: Paint = [0.32, 0.48, 0.32];
const RED: Paint = [0.65, 0.28, 0.23];
const PURPLE: Paint = [0.46, 0.31, 0.56];
const STEEL: Paint = [0.64, 0.70, 0.73];
const RECTS: [[usize; 4]; 10] = [
    [0, 0, 2, 2],
    [6, 0, 2, 2],
    [8, 0, 4, 2],
    [12, 0, 4, 2],
    [0, 2, 2, 2],
    [4, 2, 2, 1],
    [6, 2, 2, 2],
    [6, 4, 2, 2],
    [8, 4, 4, 2],
    [14, 4, 2, 2],
];
const IDS: [u16; 10] = [4, 0x1a, 0x0a, 0x0a, 0x41, 0x2d, 0x42, 0x46, 0x0a, 0x0a];
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisBookbinder"
        && p.bank == "mn_home_house_minneapolisbookbinder"
        && (p.width, p.height) == (16, 8)
        && RECTS.iter().enumerate().all(|(n, &[x, z, w, h])| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((IDS[n], b'D'))))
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.70, 0.43, 0.26]);
    true
}
fn cabinet(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.6, 0.7, 15.3], DARK);
    k.block([0.85, 15.15, 0.6, 5.8, 0.95, 15.05], WOOD);
    k.block([0.45, 15.55, 5.8, 6.3, 0.55, 15.45], GOLD);
    for x in [1.2, 8.3] {
        k.block([x, x + 6.5, 1.1, 5.3, 15.05, 15.4], GOLD);
        k.block([x + 0.3, x + 6.2, 1.4, 5.0, 15.4, 15.5], WOOD);
        k.block([x + 2., x + 4.5, 3.1, 3.45, 15.5, 15.7], DARK);
    }
}
fn shelves(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 14.3, 0.8, 1.6], WOOD);
    for x in [0.75, 14.5] {
        k.block([x, x + 0.75, 6.3, 14.3, 1.65, 13.1], WOOD);
    }
    for y in [10.3, 13.9] {
        k.block([0.8, 15.2, y, y + 0.4, 1.6, 13.2], GOLD);
    }
    for y in [6.3, 10.7] {
        for i in 0..7 {
            let x = 1.75 + i as f32 * 1.83;
            let h = 2.7 - (i % 3) as f32 * 0.18;
            let c = [BLUE, PURPLE, RED, GREEN][i % 4];
            k.block([x, x + 1.55, y, y + h, 1.7, 9.35], c);
            for dy in [0.55, 1.9] {
                k.block(
                    [x + 0.15, x + 1.4, y + dy, y + dy + 0.15, 9.35, 9.47],
                    PAPER,
                );
            }
        }
    }
}
fn tall_drawers(k: &mut Kit<'_>) {
    cabinet(k);
    for x in [0.9, 8.1] {
        k.block([x, x + 6.9, 6.3, 13.8, 1.0, 14.95], WOOD);
        for y in [6.5, 9.0, 11.5] {
            k.block([x + 0.23, x + 6.67, y, y + 2.2, 14.95, 15.25], GOLD);
            k.block([x + 2.05, x + 4.85, y + 0.95, y + 1.25, 15.25, 15.47], DARK);
        }
    }
}
fn table(k: &mut Kit<'_>) {
    for x in [1., 15.] {
        for z in [1., 15.] {
            k.block([x - 0.35, x + 0.35, 0., 4.6, z - 0.35, z + 0.35], WOOD);
        }
    }
    k.block([0.45, 15.55, 4.6, 5.1, 0.45, 15.55], WOOD);
    k.block([0.7, 15.3, 5.1, 5.5, 0.7, 15.3], GOLD);
}
fn stacked(k: &mut Kit<'_>, x: f32, z: f32, y: f32) {
    for (i, c) in [PURPLE, BLUE, RED].into_iter().enumerate() {
        let a = y + i as f32 * 0.85;
        k.block([x, x + 4.9, a, a + 0.82, z, z + 4.5], c);
        k.block(
            [x + 0.12, x + 4.78, a + 0.16, a + 0.65, z + 4.5, z + 4.58],
            PAPER,
        );
    }
}
fn open(k: &mut Kit<'_>, x: f32, z: f32, y: f32) {
    k.block([x, x + 5.5, y, y + 0.16, z, z + 5.8], RED);
    for i in 0..2 {
        let a = x + 0.13 + i as f32 * 2.65;
        let y0 = y + 0.27 + i as f32 * 0.08;
        let y1 = y + 0.35 - i as f32 * 0.08;
        k.face(
            [
                [a, y0, z + 5.6],
                [a + 2.55, y1, z + 5.6],
                [a + 2.55, y1, z + 0.15],
                [a, y0, z + 0.15],
            ],
            PAPER,
        );
        for t in [1.0, 2.15, 3.3, 4.45] {
            let h = |f: f32| y0 + (y1 - y0) * f / 2.55 + 0.025;
            k.face(
                [
                    [a + 0.35, h(0.35), z + t + 0.15],
                    [a + 2.2, h(2.2), z + t + 0.15],
                    [a + 2.2, h(2.2), z + t],
                    [a + 0.35, h(0.35), z + t],
                ],
                WOOD,
            );
        }
    }
}
fn spool(k: &mut Kit<'_>, x: f32, z: f32, y: f32, c: Paint) {
    k.ring(
        [x, z],
        &[
            (1.6, y, DARK),
            (1.6, y + 0.35, GOLD),
            (1.15, y + 0.38, c),
            (1.15, y + 2.05, c),
            (1.6, y + 2.08, GOLD),
            (1.6, y + 2.42, GOLD),
            (0., y + 2.42, DARK),
        ],
    );
}
fn sewing(k: &mut Kit<'_>) {
    table(k);
    stacked(k, 1.3, 3.0, 5.5);
    for (x, c) in [(8.0, RED), (11., GOLD), (14., PURPLE)] {
        spool(k, x, 4.6, 5.5, c);
    }
    for x in [1.2, 14.8] {
        k.block([x - 0.28, x + 0.28, 5.5, 10.5, 13.2, 13.75], WOOD);
    }
    k.block([0.9, 15.1, 10.1, 10.7, 13.1, 13.85], GOLD);
    for x in [4.0, 6.7, 9.4, 12.1] {
        k.block([x, x + 0.12, 5.9, 10.1, 13.35, 13.49], PAPER);
    }
}
fn quill(k: &mut Kit<'_>, x: f32, z: f32, y: f32) {
    k.ring(
        [x, z],
        &[
            (1.2, y, DARK),
            (1.45, y + 0.25, BLUE),
            (1.35, y + 1.25, BLUE),
            (0.77, y + 1.55, STEEL),
            (0.48, y + 1.55, DARK),
            (0., y + 1.38, DARK),
        ],
    );
    k.face(
        [
            [x - 0.23, y + 1.4, z],
            [x + 0.05, y + 1.4, z],
            [x + 2.6, y + 5.35, z],
            [x + 2.4, y + 5.35, z],
        ],
        WOOD,
    );
    k.face(
        [
            [x + 0.25, y + 2.15, z + 0.02],
            [x + 2.56, y + 5.42, z + 0.02],
            [x + 1.6, y + 5.15, z + 0.02],
            [x + 0.4, y + 3.8, z + 0.02],
        ],
        PAPER,
    );
}
fn ledger(k: &mut Kit<'_>) {
    cabinet(k);
    open(k, 1.7, 3.3, 6.3);
    spool(k, 11.1, 6.4, 6.3, RED);
}
fn binding_tools(k: &mut Kit<'_>) {
    table(k);
    open(k, 1.25, 2.65, 5.5);
    quill(k, 8.45, 5.0, 5.5);
    stacked(k, 10.1, 9.4, 5.5);
}
fn small_bench(k: &mut Kit<'_>) {
    table(k);
    spool(k, 4.5, 6.3, 5.5, RED);
    open(k, 8.65, 3.2, 5.5);
}
fn display(k: &mut Kit<'_>) {
    cabinet(k);
    quill(k, 3.1, 5., 6.3);
    open(k, 9.1, 3.1, 6.3);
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
            0 | 1 | 3 => shelves(&mut k),
            2 => tall_drawers(&mut k),
            4 | 5 => sewing(&mut k),
            6 => display(&mut k),
            7 => ledger(&mut k),
            8 => binding_tools(&mut k),
            _ => small_bench(&mut k),
        };
        k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        let end = k.mesh.solid.positions.len();
        k.mesh.solid.cutaway_ranges.push(start..end);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_bookbinder_real_binding_tools_and_read() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisBookbinder")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            50
        );
        assert!(owns(p, 8, 1));
        for (x, z) in [
            (2, 7),
            (3, 7),
            (2, 1),
            (3, 0),
            (5, 0),
            (4, 3),
            (5, 3),
            (8, 2),
            (8, 3),
            (12, 4),
            (13, 4),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
