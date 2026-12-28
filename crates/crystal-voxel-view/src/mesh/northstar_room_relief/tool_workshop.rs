use super::*;
const DARK: Paint = [0.14, 0.16, 0.17];
const WOOD: Paint = [0.49, 0.29, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const PAPER: Paint = [0.94, 0.86, 0.65];
const BLUE: Paint = [0.24, 0.47, 0.64];
const STEEL: Paint = [0.62, 0.70, 0.70];
const GREEN: Paint = [0.32, 0.49, 0.29];
const RED: Paint = [0.65, 0.29, 0.23];
const RECTS: [[usize; 4]; 7] = [
    [0, 0, 2, 2],
    [8, 0, 8, 2],
    [9, 3, 2, 2],
    [13, 3, 1, 2],
    [0, 6, 1, 2],
    [16, 2, 4, 2],
    [20, 2, 2, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 | 1 => 4,
        2 => match (x, z) {
            (9, 3) => 1,
            (10, 3) => 2,
            (9, 4) => 0x0c,
            _ => 0x0d,
        },
        3 => {
            if z == 3 {
                1
            } else {
                0x0c
            }
        }
        4 => 6,
        _ => 0x0a,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisToolWorkshop"
        && p.bank == "mn_home_house_minneapolistoolworkshop"
        && (p.width, p.height) == (24, 8)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.67, 0.62, 0.50]);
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
fn rear_small(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 14.0, 0.85, 1.65], WOOD);
    k.block([1.2, 7.2, 7.5, 12.9, 1.65, 2.15], GREEN);
    k.block([1.7, 6.7, 8.3, 12.1, 2.15, 2.25], PAPER);
    for y in [9.0, 10.1, 11.2] {
        k.block([2.0, 6.4, y, y + 0.18, 2.25, 2.31], BLUE);
    }
    k.block([8.5, 14.6, 7.4, 12.85, 1.65, 2.6], GOLD);
}
fn rear_shop(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 14.1, 0.85, 1.65], WOOD);
    // Actual coats, tool emblems and narrow blue lockers in the
    // original long wall. Never replace the adjacent TV/radio.
    for x in [2.2, 4.6] {
        k.block([x - 0.65, x + 0.65, 7.0, 10.9, 2.0, 2.45], GREEN);
        k.face(
            [
                [x - 0.5, 10.9, 2.46],
                [x + 0.5, 10.9, 2.46],
                [x, 9.9, 2.46],
                [x, 9.9, 2.46],
            ],
            PAPER,
        );
    }
    for x in [7.2, 8.85, 10.5] {
        k.block([x, x + 1.45, 6.3, 12.75, 1.65, 4.2], BLUE);
        for y in [10.4, 11.0, 11.6] {
            k.block([x + 0.21, x + 1.24, y, y + 0.14, 4.2, 4.28], STEEL);
        }
        k.block([x + 0.97, x + 1.2, 8.1, 8.5, 4.2, 4.35], DARK);
    }
    k.block([12.3, 14.8, 6.3, 10.8, 1.8, 4.2], GREEN);
    k.block([12.85, 14.2, 8.65, 9.1, 4.2, 4.4], PAPER);
}
fn table(k: &mut Kit<'_>) {
    for x in [1., 15.] {
        for z in [1., 15.] {
            k.block([x - 0.33, x + 0.33, 0., 4.6, z - 0.33, z + 0.33], WOOD);
        }
    }
    k.block([0.45, 15.55, 4.6, 5.1, 0.45, 15.55], WOOD);
    k.block([0.7, 15.3, 5.1, 5.5, 0.7, 15.3], GOLD);
}
fn hand_tools(k: &mut Kit<'_>) {
    table(k);
    // Actual hammer and spanner on the upper table, gear and box below.
    k.face(
        [
            [1.7, 5.55, 8.0],
            [2.2, 5.55, 8.15],
            [5.3, 5.55, 2.4],
            [4.8, 5.55, 2.3],
        ],
        WOOD,
    );
    k.block([3.2, 6.8, 5.5, 5.95, 1.55, 3.2], STEEL);
    k.face(
        [
            [8.6, 5.55, 8.1],
            [9.15, 5.55, 8.35],
            [12.65, 5.55, 2.6],
            [12.1, 5.55, 2.4],
        ],
        STEEL,
    );
    k.face(
        [
            [11.9, 5.55, 2.9],
            [12.4, 5.55, 3.0],
            [14.0, 5.55, 1.65],
            [13.5, 5.55, 1.25],
        ],
        STEEL,
    );
    k.face(
        [
            [11.9, 5.55, 2.9],
            [11.3, 5.55, 1.6],
            [10.8, 5.55, 1.85],
            [11.4, 5.55, 3.2],
        ],
        STEEL,
    );
    let x = 4.25;
    let z = 11.1;
    for i in 0..12 {
        let a = std::f32::consts::TAU * i as f32 / 12.;
        let b = std::f32::consts::TAU * (i + 1) as f32 / 12.;
        let p = |a: f32, r: f32| [x + r * a.cos(), 5.68, z + r * a.sin()];
        k.face([p(b, 2.1), p(a, 2.1), p(a, 1.0), p(b, 1.0)], GOLD);
        k.face(
            [p(b, 2.1), p(a, 2.1), p(a, 2.62), p(b, 2.62)],
            if i % 2 == 0 { GOLD } else { DARK },
        );
    }
    k.block([9.2, 14.6, 5.5, 8.1, 9.1, 14.4], WOOD);
    k.block([9.0, 14.8, 8.1, 8.45, 8.9, 14.6], GOLD);
    k.block([11., 12.8, 6.95, 7.25, 14.4, 14.65], DARK);
}
fn shelf(k: &mut Kit<'_>) {
    cabinet(k);
    for y in [6.3, 9.3] {
        k.block([0.65, 15.35, y, y + 0.45, 1.0, 15.0], GOLD);
        k.block([1.2, 14.8, y + 0.45, y + 1.95, 1.8, 14.2], BLUE);
        k.block([3.1, 12.9, y + 1.95, y + 2.1, 2.1, 13.9], PAPER);
    }
}
fn entry(k: &mut Kit<'_>) {
    cabinet(k);
    k.ring(
        [8., 4.1],
        &[
            (1.8, 6.3, DARK),
            (2.0, 6.5, BLUE),
            (1.55, 8.85, BLUE),
            (1.05, 9.15, STEEL),
            (0., 9.15, STEEL),
        ],
    );
}
fn workstation(k: &mut Kit<'_>) {
    table(k);
    // The dark tool clamp, two actual steel/brown handtools, slotted
    // tray; fully dimensional jaws and the screw handle remain visible.
    k.block([1.2, 4.4, 5.5, 6.1, 2.0, 10.0], DARK);
    k.block([1.35, 4.25, 6.1, 6.65, 3.0, 8.9], STEEL);
    for z in [3.1, 8.1] {
        k.block([1.35, 4.25, 6.65, 8.0, z, z + 0.85], BLUE);
    }
    k.block([2.6, 2.92, 8.0, 11.2, 6.1, 6.45], STEEL);
    k.block([1.3, 4.2, 10.9, 11.18, 6.1, 6.45], STEEL);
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
            0 => rear_small(&mut k),
            1 => rear_shop(&mut k),
            2 => hand_tools(&mut k),
            3 => shelf(&mut k),
            4 => entry(&mut k),
            5 => workstation(&mut k),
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
    fn original_repair_workshop_and_tool_read_paths() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisToolWorkshop")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            40
        );
        assert!(owns(p, 16, 3));
        for (x, z) in [
            (16, 4),
            (17, 4),
            (2, 7),
            (3, 7),
            (2, 1),
            (7, 1),
            (9, 5),
            (13, 5),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
