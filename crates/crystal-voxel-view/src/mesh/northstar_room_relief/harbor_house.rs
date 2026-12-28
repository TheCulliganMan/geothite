use super::*;
const DARK: Paint = [0.13, 0.12, 0.12];
const OAK: Paint = [0.52, 0.30, 0.16];
const GOLD: Paint = [0.76, 0.49, 0.25];
const WHITE: Paint = [0.91, 0.85, 0.64];
const BLUE: Paint = [0.26, 0.44, 0.59];
const STEEL: Paint = [0.33, 0.40, 0.45];
const LAKE: Paint = [0.30, 0.57, 0.70];
const RED: Paint = [0.65, 0.26, 0.17];
const RECTS: [[usize; 4]; 5] = [
    [0, 0, 2, 2],
    [8, 0, 2, 2],
    [3, 3, 2, 2],
    [9, 2, 1, 2],
    [9, 4, 1, 1],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => 4,
        2 => match (x, z) {
            (3, 3) => 1,
            (4, 3) => 2,
            (3, 4) => 0x0c,
            _ => 0x0d,
        },
        _ => 0x0a,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthHarborHouse"
        && p.bank == "mn_home_house_duluthharborhouse"
        && (p.width, p.height) == (10, 8)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.74, 0.50, 0.31]);
    true
}
fn shelf(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.65, 0.7, 15.3], DARK);
    k.block([0.85, 15.15, 0.65, 5.8, 0.95, 15.05], OAK);
    k.block([0.45, 15.55, 5.8, 6.35, 0.55, 15.45], GOLD);
    for x in [1.5, 8.1] {
        k.block([x, x + 6.2, 1.4, 5.0, 15.05, 15.35], DARK);
        for i in 0..3 {
            let a = x + i as f32 * 1.93;
            k.block(
                [
                    a + 0.18,
                    a + 1.8,
                    1.55,
                    4.45 - (i % 2) as f32 * 0.45,
                    15.35,
                    15.6,
                ],
                if i % 2 == 0 { BLUE } else { RED },
            );
            k.block([a + 0.43, a + 1.5, 3.25, 3.55, 15.6, 15.76], WHITE);
        }
    }
    // The authentic framed harbor scene with sail appears left of the
    // room; no extra clue, ship name or launch-puzzle answer is added.
    k.block([0.8, 15.2, 6.35, 14.1, 1.2, 2.3], OAK);
    k.block([1.35, 11.9, 6.7, 13.65, 2.3, 2.8], GOLD);
    k.block([1.8, 11.45, 7.15, 13.2, 2.8, 3.1], LAKE);
    k.block([2.1, 11.2, 7.4, 9.55, 3.1, 3.2], BLUE);
    k.face(
        [
            [4.2, 9.4, 3.24],
            [8.15, 9.4, 3.24],
            [5.85, 12.55, 3.24],
            [5.85, 12.55, 3.24],
        ],
        WHITE,
    );
    k.block([5.75, 5.95, 8.75, 12.65, 3.22, 3.35], DARK);
    k.face(
        [
            [3.7, 8.65, 3.24],
            [8.8, 8.65, 3.24],
            [8.2, 9.3, 3.24],
            [4.35, 9.3, 3.24],
        ],
        OAK,
    );
    k.ring(
        [13.2, 7.9],
        &[
            (1.35, 6.35, DARK),
            (1.6, 6.65, RED),
            (1.42, 8.55, RED),
            (1.55, 8.8, GOLD),
            (1.2, 8.8, DARK),
            (0., 8.8, DARK),
        ],
    );
    for (xx, zz, y) in [(13.4, 6.85, 11.8), (12.85, 8.6, 10.95), (14.0, 8.0, 10.5)] {
        k.face(
            [
                [13.2, 8.85, 7.9],
                [xx - 0.35, y - 0.5, zz],
                [xx, y, zz],
                [xx + 0.23, y - 0.7, zz],
            ],
            [0.30, 0.46, 0.23],
        );
    }
}
fn hearth(k: &mut Kit<'_>) {
    // Stone hearth with real void and its original glowing logs. The
    // central opening is left recessed; no giant opaque fireplace cube.
    k.block([0.35, 15.65, 0., 0.85, 0.5, 15.5], STEEL);
    k.block([0.65, 15.35, 0.85, 14.4, 1.0, 2.45], DARK);
    for x in [0.65, 11.85] {
        for j in 0..5 {
            let y = 0.85 + j as f32 * 2.15;
            k.block(
                [x, x + 3.5, y, y + 2.0, 2.45, 12.9],
                if j % 2 == 0 {
                    STEEL
                } else {
                    [0.40, 0.47, 0.47]
                },
            );
        }
    }
    k.block([0.35, 15.65, 11.6, 12.3, 0.65, 13.8], OAK);
    k.block([0.35, 15.65, 12.3, 13.15, 0.65, 14.0], GOLD);
    k.block([4.15, 11.7, 7.5, 11.6, 2.45, 12.9], STEEL);
    k.block([4.2, 11.7, 0.85, 1.35, 3.0, 12.65], DARK);
    for z in [6.3, 9.5] {
        k.block([4.7, 11.25, 1.35, 2.25, z, z + 1.5], OAK);
        k.block([4.7, 5.0, 1.45, 2.15, z + 0.13, z + 1.37], GOLD);
    }
    for (x, h, c) in [
        (5.6, 5.7, RED),
        (7.25, 6.9, GOLD),
        (8.85, 5.9, RED),
        (10.2, 4.6, GOLD),
    ] {
        k.face(
            [
                [x - 0.65, 2.1, 8.45],
                [x + 0.65, 2.1, 8.45],
                [x + 0.18, h, 8.45],
                [x - 0.18, h - 1.1, 8.45],
            ],
            c,
        );
    }
    // The mantel's little lake souvenir is kept dimensional, not a new clue.
    k.block([5.85, 10.15, 13.15, 13.48, 3.5, 10.8], OAK);
    k.face(
        [
            [6.2, 13.48, 7.5],
            [9.8, 13.48, 7.5],
            [8.0, 15.65, 7.5],
            [8.0, 15.65, 7.5],
        ],
        WHITE,
    );
    k.block([7.9, 8.1, 13.4, 15.8, 7.3, 7.7], DARK);
}
fn lamp(k: &mut Kit<'_>, x: f32, z: f32, y: f32) {
    k.ring(
        [x, z],
        &[
            (1.3, y, DARK),
            (1.3, y + 0.3, GOLD),
            (0.3, y + 0.45, GOLD),
            (0.28, y + 2.05, GOLD),
            (1.45, y + 2.05, GOLD),
            (0.8, y + 3.2, WHITE),
            (0.4, y + 3.35, GOLD),
            (0., y + 3.35, GOLD),
        ],
    );
}
fn tea(k: &mut Kit<'_>) {
    // Actual four-piece cozy host table: map, lamp, closed books and mug.
    for x in [1.25, 14.25] {
        for z in [1.25, 14.25] {
            k.block([x - 0.35, x + 0.35, 0., 4.8, z - 0.35, z + 0.35], OAK);
        }
    }
    k.block([0.5, 15.5, 4.8, 5.4, 0.5, 15.5], OAK);
    k.block([0.85, 15.15, 5.4, 5.68, 0.85, 15.15], GOLD);
    k.block([1.45, 7.65, 5.68, 5.8, 1.9, 8.4], WHITE);
    for (x, z) in [(3.0, 3.15), (5., 4.7), (6.15, 6.5)] {
        k.block([x - 0.3, x + 0.3, 5.8, 5.87, z - 0.4, z + 0.4], BLUE);
    }
    lamp(k, 11.5, 4.5, 5.68);
    for i in 0..2 {
        let x = 1.9 + i as f32 * 2.6;
        k.block([x, x + 2.3, 5.68, 5.93, 9.6, 13.75], RED);
        k.block([x + 0.16, x + 2.14, 5.93, 6.6, 9.75, 13.6], WHITE);
        k.block([x, x + 2.3, 6.6, 6.78, 9.6, 13.75], GOLD);
    }
    k.ring(
        [11.7, 11.3],
        &[
            (1.3, 5.68, GOLD),
            (1.3, 5.95, GOLD),
            (1.1, 7.5, GOLD),
            (0.84, 7.5, DARK),
            (0.72, 7.3, DARK),
            (0., 7.3, DARK),
        ],
    );
    k.block([12.75, 13.35, 6.1, 7.1, 11.1, 11.65], GOLD);
}
fn berth(k: &mut Kit<'_>) {
    // Only the right blocked two-cell berth is owned; surrounding floor
    // remains walkable, as the source has a narrow house.
    k.block([1., 15.0, 0., 0.65, 0.9, 15.1], DARK);
    k.block([1.3, 14.7, 0.65, 3.5, 1.1, 14.9], OAK);
    k.block([0.8, 15.2, 3.5, 4.4, 0.8, 15.2], BLUE);
    k.block([1.2, 14.8, 4.4, 5.15, 1.2, 14.8], WHITE);
    k.block([1.35, 14.65, 5.15, 5.5, 5.6, 14.55], BLUE);
    for x in [4.0, 8., 12.] {
        k.block([x - 0.22, x + 0.22, 5.5, 5.53, 6.1, 14.1], WHITE);
    }
    k.block([2.45, 13.55, 5.15, 6.05, 1.7, 5.05], WHITE);
    k.block([0.9, 15.1, 3.35, 8.25, 0.55, 1.55], OAK);
    k.block([0.9, 15.1, 3.35, 6.2, 14.55, 15.45], OAK);
}
fn bedside(k: &mut Kit<'_>) {
    k.block([1.0, 15.0, 0., 4.75, 1., 15.], OAK);
    k.block([0.55, 15.45, 4.75, 5.3, 0.65, 15.35], GOLD);
    lamp(k, 8., 8., 5.3);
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
            0 => shelf(&mut k),
            1 => hearth(&mut k),
            2 => tea(&mut k),
            3 => berth(&mut k),
            _ => bedside(&mut k),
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
    fn harbor_house_exact_small_lodge_footprint() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthHarborHouse")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            15
        );
        for (x, z) in [
            (2, 7),
            (3, 7),
            (3, 6),
            (2, 4),
            (5, 4),
            (3, 5),
            (4, 5),
            (8, 3),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
