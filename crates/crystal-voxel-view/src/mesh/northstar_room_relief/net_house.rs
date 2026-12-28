use super::*;
const DARK: Paint = [0.14, 0.12, 0.10];
const OAK: Paint = [0.53, 0.31, 0.17];
const GOLD: Paint = [0.76, 0.51, 0.25];
const PAPER: Paint = [0.90, 0.84, 0.62];
const BLUE: Paint = [0.25, 0.44, 0.59];
const LAKE: Paint = [0.38, 0.64, 0.70];
const RED: Paint = [0.69, 0.30, 0.20];
const GREEN: Paint = [0.28, 0.45, 0.32];
const RECTS: [[usize; 4]; 5] = [
    [0, 0, 4, 2],
    [8, 0, 4, 2],
    [1, 3, 2, 2],
    [11, 2, 1, 2],
    [11, 4, 1, 4],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 | 1 => 4,
        2 => match (x, z) {
            (1, 3) => 1,
            (2, 3) => 2,
            (1, 4) => 0x0c,
            _ => 0x0d,
        },
        _ => 7,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnWinonaNetHouse"
        && p.bank == "mn_home_house_minneapolisboathouse"
        && (p.width, p.height) == (12, 8)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.72, 0.49, 0.30]);
    true
}
fn cabinets(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.65, 0.7, 15.3], DARK);
    k.block([0.85, 15.15, 0.65, 5.9, 0.95, 15.05], OAK);
    k.block([0.4, 15.6, 5.9, 6.4, 0.5, 15.5], GOLD);
    for i in 0..8 {
        let x = 1.1 + i as f32 * 1.64;
        let y = 3.75 + (i % 3) as f32 * 0.47;
        k.block(
            [x, x + 1.38, 1.15, y, 15.05, 15.35],
            if i % 2 == 0 { BLUE } else { RED },
        );
        k.block(
            [x + 0.18, x + 1.20, y - 0.62, y - 0.35, 15.35, 15.48],
            PAPER,
        );
    }
    k.block([0.8, 15.2, 6.4, 14.5, 1.1, 1.75], GREEN);
    k.block([0.45, 15.55, 14.5, 15., 0.8, 2.3], GOLD);
}
fn net_sheet(k: &mut Kit<'_>, a: f32, b: f32, y0: f32, y1: f32, z: f32) {
    // Open diamond lattice, not a flat picture, remains on the rack.
    k.block([a, b, y1 - 0.24, y1, z - 0.3, z + 0.3], GOLD);
    for i in 0..6 {
        let x = a + (b - a) * (i as f32 + 0.5) / 6.;
        for j in 0..3 {
            let y = y0 + (y1 - y0) * j as f32 / 3.;
            let y2 = y0 + (y1 - y0) * (j + 1) as f32 / 3.;
            let dx = (b - a) * 0.072;
            let x2 = if j % 2 == 0 { x + dx } else { x - dx };
            k.face(
                [
                    [x - 0.035, y, z],
                    [x + 0.035, y, z],
                    [x2 + 0.035, y2, z],
                    [x2 - 0.035, y2, z],
                ],
                GOLD,
            );
            let x2 = if j % 2 == 0 { x - dx } else { x + dx };
            k.face(
                [
                    [x - 0.035, y, z + 0.015],
                    [x + 0.035, y, z + 0.015],
                    [x2 + 0.035, y2, z + 0.015],
                    [x2 - 0.035, y2, z + 0.015],
                ],
                OAK,
            );
        }
    }
}
fn rear_nets(k: &mut Kit<'_>) {
    cabinets(k);
    for x in [1.5, 3.8] {
        k.block([x - 0.12, x + 0.12, 7.1, 13.5, 2.3, 2.75], GOLD);
        k.block([x - 0.5, x + 0.5, 7.0, 9.7, 2.25, 2.9], OAK);
    }
    net_sheet(k, 5.45, 11.4, 6.55, 13.65, 2.3);
    k.block([12.4, 14.9, 7.1, 11.85, 2.3, 3.55], RED);
    k.block([12.7, 14.6, 8.05, 10.9, 3.55, 3.75], PAPER);
    k.block([13.45, 13.85, 11.85, 13.4, 2.3, 3.2], GOLD);
}
fn wall_trout(k: &mut Kit<'_>) {
    cabinets(k);
    // Actual source trout, oar and paddle on the east work rail.
    let c = [3.15, 10.1];
    let z = 2.8;
    k.face(
        [
            [0.8, 10.1, z],
            [2.0, 8.7, z],
            [4.75, 9.0, z],
            [5.35, 10.1, z],
        ],
        LAKE,
    );
    k.face(
        [
            [0.8, 10.1, z],
            [5.35, 10.1, z],
            [4.75, 11.25, z],
            [2.0, 11.55, z],
        ],
        BLUE,
    );
    k.face(
        [
            [5.1, 10.08, z],
            [6.7, 8.95, z],
            [6.7, 11.28, z],
            [6.7, 11.28, z],
        ],
        LAKE,
    );
    k.block(
        [
            c[0] - 1.35,
            c[0] - 1.05,
            c[1] + 0.42,
            c[1] + 0.72,
            z,
            z + 0.12,
        ],
        DARK,
    );
    for x in [9.15, 12.4] {
        k.block([x - 0.15, x + 0.15, 7.2, 13.8, 2.25, 2.75], GOLD);
        k.block([x - 0.68, x + 0.68, 7.0, 9.75, 2.1, 3.0], OAK);
    }
}
fn trout(k: &mut Kit<'_>) {
    // Small specimen fish with tail and fins, just as the authored table.
    k.face(
        [
            [1.1, 5.85, 4.5],
            [2.5, 5.85, 6.6],
            [5.4, 5.85, 7.0],
            [6.9, 5.85, 4.5],
        ],
        LAKE,
    );
    k.face(
        [
            [1.1, 5.85, 4.5],
            [6.9, 5.85, 4.5],
            [5.4, 5.85, 2.3],
            [2.5, 5.85, 2.1],
        ],
        BLUE,
    );
    k.face(
        [
            [6.35, 5.88, 4.5],
            [8.0, 5.88, 6.4],
            [8.0, 5.88, 2.6],
            [8.0, 5.88, 2.6],
        ],
        LAKE,
    );
    k.block([2.1, 2.4, 5.85, 5.99, 3.7, 4.0], DARK);
}
fn fishing_table(k: &mut Kit<'_>) {
    for x in [1.4, 14.6] {
        for z in [1.4, 14.6] {
            k.block([x - 0.32, x + 0.32, 0., 4.85, z - 0.32, z + 0.32], OAK);
        }
    }
    k.block([0.5, 15.5, 4.85, 5.45, 0.5, 15.5], OAK);
    k.block([0.85, 15.15, 5.45, 5.78, 0.85, 15.15], PAPER);
    trout(k);
    // Authentic gold fishing reel on the opposite upper table square.
    k.ring(
        [11.8, 4.1],
        &[
            (2.3, 5.78, DARK),
            (2.3, 6.04, GOLD),
            (1.48, 6.04, OAK),
            (1.48, 6.35, OAK),
            (2.25, 6.35, GOLD),
            (2.25, 6.57, GOLD),
            (0., 6.57, GOLD),
        ],
    );
    k.block([11.6, 12., 6.57, 6.9, 3.9, 4.3], DARK);
    k.block([12., 14.0, 6.9, 7.15, 3.9, 4.2], GOLD);
    k.ring(
        [4.2, 11.5],
        &[
            (1.85, 5.78, DARK),
            (2.0, 6.12, LAKE),
            (1.8, 8.25, LAKE),
            (1.2, 8.65, BLUE),
            (1.2, 9.0, GOLD),
            (0., 9.0, GOLD),
        ],
    );
    for (x, z) in [(10.6, 10.3), (13.1, 12.4)] {
        k.block([x - 0.27, x + 0.27, 5.78, 6.06, z - 1.25, z + 1.4], RED);
        k.block([x - 0.29, x + 0.29, 6.06, 6.15, z - 0.45, z - 0.1], PAPER);
        k.face(
            [
                [x, 6.16, z + 1.25],
                [x, 6.16, z + 2.05],
                [x + 0.73, 6.16, z + 2.05],
                [x + 0.73, 6.16, z + 1.5],
            ],
            DARK,
        );
    }
}
fn berth(k: &mut Kit<'_>) {
    k.block([0.8, 15.2, 0., 0.65, 0.9, 15.1], DARK);
    k.block([1.1, 14.9, 0.65, 3.8, 1.1, 14.9], OAK);
    k.block([0.6, 15.4, 3.8, 4.55, 0.8, 15.2], BLUE);
    k.block([1.1, 14.9, 4.55, 5.3, 1.1, 14.9], PAPER);
    k.block([1.3, 14.7, 5.3, 5.65, 5.4, 14.7], BLUE);
    k.block([2.8, 13.2, 5.3, 6.25, 1.45, 5.0], PAPER);
    for x in [4., 8., 12.] {
        k.block([x - 0.2, x + 0.2, 5.65, 5.72, 5.9, 14.3], LAKE);
    }
    k.block([0.8, 15.2, 3.8, 8.15, 0.55, 1.5], OAK);
    k.block([0.8, 15.2, 3.8, 6.5, 14.55, 15.45], OAK);
}
fn side_net(k: &mut Kit<'_>) {
    // Four true blocked wall cells; the existing repeated nets/bait art
    // becomes shallow net hangers with small tackle pockets. No new clue.
    k.block([1.0, 15., 0., 0.6, 0.75, 15.25], DARK);
    k.block([1.3, 14.7, 0.6, 4.8, 0.9, 15.1], OAK);
    k.block([0.9, 15.1, 4.8, 5.25, 0.6, 15.4], GOLD);
    k.block([1.0, 15., 5.25, 14.25, 1.2, 2.1], GREEN);
    net_sheet(k, 1.65, 14.35, 7., 13.95, 2.4);
    for (x, z) in [(4., 7.4), (11.5, 8.8)] {
        k.block([x - 1.4, x + 1.4, 5.25, 7.0, z - 1.7, z + 1.7], RED);
        k.block([x - 1.0, x + 1.0, 7.0, 7.2, z - 1.35, z + 1.35], PAPER);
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
            0 => rear_nets(&mut k),
            1 => wall_trout(&mut k),
            2 => fishing_table(&mut k),
            3 => berth(&mut k),
            _ => side_net(&mut k),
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
    fn net_house_exact_work_fixtures_and_kite_child_route() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnWinonaNetHouse")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            26
        );
        for (x, z) in [(3, 3), (8, 4), (2, 7), (3, 7), (10, 3), (1, 5), (2, 5)] {
            assert!(!owns(p, x, z));
        }
    }
}
