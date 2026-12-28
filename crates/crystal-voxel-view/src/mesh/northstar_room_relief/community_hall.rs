use super::*;
const DARK: Paint = [0.15, 0.12, 0.15];
const WOOD: Paint = [0.49, 0.29, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const CREAM: Paint = [0.94, 0.86, 0.65];
const BLUE: Paint = [0.24, 0.47, 0.64];
const ROSE: Paint = [0.63, 0.30, 0.46];
const GREEN: Paint = [0.31, 0.48, 0.30];
const RED: Paint = [0.65, 0.29, 0.23];
const RECTS: [[usize; 4]; 9] = [
    [2, 2, 2, 2],
    [10, 2, 2, 2],
    [12, 4, 2, 2],
    [12, 6, 2, 2],
    [5, 7, 2, 2],
    [16, 2, 2, 2],
    [18, 2, 4, 2],
    [16, 6, 2, 2],
    [18, 6, 4, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => 0x1b,
        1 => 0x41,
        2 => 0x47,
        3 => 0x4b,
        4 => match (x, z) {
            (5, 7) => 8,
            (6, 7) => 9,
            (5, 8) => 0x0c,
            _ => 0x0d,
        },
        _ => 0,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnStPaulCommunityHall"
        && p.bank == "mn_home_players_house_stpaulcommunityhall"
        && (p.width, p.height) == (24, 12)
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
fn books(k: &mut Kit<'_>, a: f32, b: f32, y: f32, n: usize) {
    let w = (b - a) / n as f32;
    for i in 0..n {
        let x = a + w * i as f32;
        let h = 2.8 - (i % 3) as f32 * 0.24;
        k.block(
            [x + 0.08, x + w - 0.12, y, y + h, 12.8, 14.6],
            [BLUE, GREEN, ROSE, RED][i % 4],
        );
        k.block(
            [
                x + 0.12,
                x + w - 0.16,
                y + h - 0.45,
                y + h - 0.25,
                14.6,
                14.68,
            ],
            CREAM,
        );
    }
}
fn rear(k: &mut Kit<'_>, service: bool) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 14.0, 0.85, 1.65], WOOD);
    if service {
        k.ring(
            [10., 4.5],
            &[
                (1.8, 6.3, DARK),
                (2.2, 6.5, CREAM),
                (2.0, 8.2, BLUE),
                (1.1, 8.6, BLUE),
                (1.2, 8.8, GOLD),
                (0., 8.8, GOLD),
            ],
        );
        k.ring(
            [5., 5.1],
            &[
                (1.5, 6.3, GOLD),
                (1.3, 6.55, CREAM),
                (1.2, 7.2, RED),
                (0.9, 7.5, RED),
                (0., 7.5, RED),
            ],
        );
    } else {
        books(k, 1.2, 14.8, 8.2, 9);
        k.block([0.7, 15.3, 7.8, 8.2, 1.3, 15.0], GOLD);
    }
}
fn coat(k: &mut Kit<'_>, linen: bool) {
    cabinet(k);
    k.block([1.0, 15.0, 6.3, 13.5, 0.9, 1.7], WOOD);
    k.block([0.8, 15.2, 12.8, 13.35, 1.3, 2.3], GOLD);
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
            CREAM,
        );
    }
    if linen {
        for (x, c) in [(4.3, BLUE), (11.7, ROSE)] {
            for y in [1.2, 2.5, 3.8] {
                k.block([x - 2.85, x + 2.85, y, y + 0.73, 10.0, 15.5], c);
                k.block([x - 2.65, x + 2.65, y + 0.73, y + 0.86, 10.15, 15.3], CREAM);
            }
        }
    }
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
fn tea(k: &mut Kit<'_>) {
    cabinet(k);
    k.ring(
        [4.6, 5.4],
        &[
            (1.6, 6.3, DARK),
            (2.2, 6.65, BLUE),
            (2.6, 7.5, BLUE),
            (2.35, 9.1, BLUE),
            (1.85, 9.1, CREAM),
            (1.3, 8.5, DARK),
            (0., 8.5, DARK),
        ],
    );
    k.ring(
        [11.6, 5.8],
        &[
            (2.3, 6.3, WOOD),
            (2.2, 6.5, CREAM),
            (1.2, 6.5, RED),
            (1.15, 7.7, CREAM),
            (0.85, 7.7, DARK),
            (0., 7.5, DARK),
        ],
    );
    // Compact actual cup handle.
    for y in [6.7, 7.5] {
        k.block([12.7, 13.7, y, y + 0.17, 5.65, 5.95], CREAM);
    }
    k.block([13.55, 13.7, 6.7, 7.67, 5.65, 5.95], CREAM);
}
fn folio(k: &mut Kit<'_>, x: f32) {
    k.block([x, x + 5.5, 5.5, 5.77, 2.0, 9.8], BLUE);
    k.block([x + 0.18, x + 5.32, 5.77, 5.93, 2.2, 9.6], CREAM);
    for z in [3.5, 5.05, 6.6, 8.15] {
        k.block([x + 0.4, x + 5.1, 5.93, 5.97, z, z + 0.15], WOOD);
    }
}
fn meeting(k: &mut Kit<'_>) {
    table(k);
    folio(k, 1.7);
    folio(k, 8.8);
}
fn archives(k: &mut Kit<'_>) {
    cabinet(k);
    for x in [1.1, 7.85, 14.85] {
        k.block([x, x + 0.32, 6.3, 11.4, 1.0, 15.0], WOOD);
    }
    k.block([0.8, 15.2, 6.3, 11.4, 0.85, 1.8], WOOD);
    books(k, 8.2, 14.8, 7.2, 6);
    k.block([0.9, 7.5, 7.0, 10.5, 1.8, 14.8], WOOD);
    k.block([1.1, 7.3, 7.2, 10.3, 14.8, 15.0], GOLD);
    k.block([3.05, 5.5, 8.3, 8.8, 15.0, 15.3], DARK);
    k.block([0.45, 15.55, 11.4, 11.95, 0.55, 15.45], GOLD);
}
fn seat(k: &mut Kit<'_>) {
    for x in [1.5, 14.5] {
        for z in [1.9, 13.8] {
            k.block([x - 0.4, x + 0.4, 0., 1.5, z - 0.4, z + 0.4], WOOD);
        }
    }
    k.block([0.8, 15.2, 1.5, 3.0, 0.7, 15.3], WOOD);
    k.block([1.0, 15.0, 3.0, 4.5, 1.3, 14.7], GREEN);
    k.block([1.0, 15.0, 4.5, 8.2, 1.2, 3.65], DARK);
    k.block([1.0, 15.0, 5.0, 8.35, 3.65, 4.65], GREEN);
    for x in [5.65, 10.3] {
        k.block([x, x + 0.20, 4.5, 4.57, 4.7, 14.6], DARK);
        k.block([x, x + 0.20, 5.0, 8.3, 4.65, 4.72], DARK);
    }
    for x in [0.65, 14.35] {
        k.block([x, x + 1., 3.0, 6.15, 3.8, 14.8], GOLD);
    }
}
fn supper(k: &mut Kit<'_>) {
    table(k);
    for x in [2.15, 6.05, 9.95, 13.85] {
        k.ring(
            [x, 4.5],
            &[
                (1.5, 5.5, DARK),
                (1.45, 5.68, CREAM),
                (1.05, 5.69, GOLD),
                (0.82, 5.56, CREAM),
                (0., 5.56, CREAM),
            ],
        );
        k.block([x + 1.4, x + 1.48, 5.5, 5.6, 3.2, 5.7], CREAM);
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
            0 => rear(&mut k, true),
            1 => rear(&mut k, false),
            2 => coat(&mut k, true),
            3 => coat(&mut k, false),
            4 => tea(&mut k),
            5 => meeting(&mut k),
            6 => archives(&mut k),
            7 => seat(&mut k),
            _ => supper(&mut k),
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
    fn exact_public_hall_meeting_and_clear_floor() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnStPaulCommunityHall")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            44
        );
        assert!(owns(p, 16, 3));
        for (x, z) in [
            (16, 4),
            (18, 4),
            (2, 11),
            (3, 11),
            (16, 8),
            (17, 9),
            (20, 8),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
