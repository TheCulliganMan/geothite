use super::*;
const DARK: Paint = [0.15, 0.15, 0.16];
const WOOD: Paint = [0.49, 0.29, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const PAPER: Paint = [0.94, 0.86, 0.65];
const BLUE: Paint = [0.24, 0.47, 0.64];
const NAVY: Paint = [0.20, 0.31, 0.46];
const GREEN: Paint = [0.30, 0.46, 0.31];
const RED: Paint = [0.65, 0.29, 0.23];
const RECTS: [[usize; 4]; 11] = [
    [2, 2, 2, 2],
    [6, 2, 2, 2],
    [10, 2, 2, 1],
    [5, 7, 2, 2],
    [12, 6, 2, 2],
    [16, 2, 2, 2],
    [20, 2, 2, 2],
    [18, 6, 2, 2],
    [20, 6, 2, 2],
    [4, 2, 2, 1],
    [12, 2, 1, 1],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => 7,
        1 => 0x1b,
        2 => 5,
        3 => match (x, z) {
            (5, 7) => 8,
            (6, 7) => 9,
            (5, 8) => 0x0c,
            _ => 0x0d,
        },
        4 => 0x49,
        9 => 0x01,
        10 => 0x0a,
        _ => 0,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthHillsideHostel1F"
        && p.bank == "mn_home_players_house_duluthhillsidehostel1f"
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
fn pantry(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 13.8, 0.85, 1.65], GREEN);
    for (x, c) in [(4.2, GREEN), (11.6, GREEN)] {
        k.ring(
            [x, 4.8],
            &[
                (2.3, 6.3, DARK),
                (2.45, 6.6, c),
                (2.4, 8.8, c),
                (1.6, 9.2, PAPER),
                (1.55, 9.55, c),
                (0., 9.55, c),
            ],
        );
    }
}
fn books(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 13.8, 0.85, 1.65], DARK);
    for x in [0.8, 14.7] {
        k.block([x, x + 0.5, 6.3, 14., 0.85, 4.2], WOOD);
    }
    k.block([0.6, 15.4, 13.6, 14.4, 0.6, 4.4], WOOD);
    k.block([1.1, 14.9, 6.3, 7.1, 1.65, 4.], WOOD);
    for i in 0..7 {
        let x = 1.3 + i as f32 * 1.9;
        k.block(
            [x, x + 1.55, 7.1, 11.0 - (i % 3) as f32 * 0.32, 1.7, 3.6],
            [NAVY, RED, GREEN, GOLD][i % 4],
        );
        k.block([x + 0.16, x + 1.39, 7.75, 8.0, 3.6, 3.7], PAPER);
    }
}
fn window_bench(k: &mut Kit<'_>) {
    for x in [1., 14.] {
        k.block([x, x + 0.9, 0., 4.2, 1.2, 11.8], WOOD);
    }
    k.block([0.3, 15.7, 3.7, 4.65, 0.6, 12.2], WOOD);
    k.block([0.6, 15.4, 4.65, 5.45, 0.9, 11.9], GREEN);
    for x in [1.2, 10.5] {
        k.block([x, x + 4., 5.45, 7., 1.3, 7.], PAPER);
        k.block([x + 0.7, x + 1.2, 5.45, 7.05, 1.25, 7.05], RED);
    }
}

fn bell(k: &mut Kit<'_>) {
    // The cord hangs clear of the stair jamb. The brass lip and clapper
    // share an axis, with the bracket fixed to the rear post.
    let bronze = [0.61, 0.27, 0.047];
    k.block([6.2, 9.8, 15., 23., 0., 1.7], WOOD);
    k.block([7.35, 8.65, 21., 22.3, 1., 7.], DARK);
    k.ring(
        [8., 5.7],
        &[
            (0., 14.2, DARK),
            (3.6, 14.2, bronze),
            (3.6, 14.9, GOLD),
            (2.45, 16.4, bronze),
            (2.1, 19.4, GOLD),
            (0.65, 20.1, GOLD),
            (0.52, 21.1, DARK),
            (0., 21.1, DARK),
        ],
    );
    k.block([7.5, 8.5, 13.4, 14.3, 5.2, 6.2], DARK);
    k.block([7.8, 8.2, 8.4, 13.4, 5.5, 5.9], RED);
    k.block([7.4, 8.6, 7.5, 9., 5.1, 6.3], RED);
}
fn hearth(k: &mut Kit<'_>) {
    // The actual original north-wall blue-stone fireplace is modeled
    // only inside its narrow blocked row, never projecting into
    // the walkable southern floor shown in the LCD art.
    k.block([0.5, 15.5, 0., 1.2, 0.5, 15.5], NAVY);
    k.block([1.1, 14.9, 1.2, 11.5, 1.0, 6.0], NAVY);
    for (a, b) in [(0.8, 4.25), (11.75, 15.2)] {
        k.block([a, b, 1.2, 10.8, 1.1, 14.9], BLUE);
        for i in 0..5 {
            let y = 1.45 + i as f32 * 1.8;
            k.block(
                [a + 0.17, b - 0.17, y, y + 1.55, 14.9, 15.12],
                if i % 2 == 0 { NAVY } else { BLUE },
            );
            k.block([a + 0.1, b - 0.1, y + 1.55, y + 1.64, 15.12, 15.19], DARK);
        }
    }
    k.block([4.0, 12.0, 1.25, 8.65, 2.0, 5.9], DARK);
    k.block([4.0, 12.0, 8.65, 10.6, 5.9, 14.8], NAVY);
    for x in [4.5, 7.2, 9.9] {
        k.block([x, x + 2.4, 8.92, 10.32, 14.8, 15.18], BLUE);
    }
    k.block([0.45, 15.55, 10.6, 11.55, 0.7, 15.4], BLUE);
    k.block([0.85, 15.15, 11.55, 12.2, 1.0, 15.0], NAVY);
    k.block([1.1, 14.9, 12.2, 14.55, 1.15, 5.8], BLUE);
    // Source lit hearth: dimensional logs and layered triangular
    // flames remain inside firebox (orange base, warm yellow core).
    k.block([4.6, 11.4, 1.23, 2.1, 8.2, 13.9], DARK);
    k.block([4.8, 10.7, 2.1, 2.8, 9.7, 11.15], WOOD);
    k.block([6.1, 11.2, 2.1, 2.8, 11.3, 12.85], WOOD);
    for (x, h) in [(5.7, 5.3), (8.15, 7.5), (10.5, 5.65)] {
        k.face(
            [
                [x - 1.1, 2.8, 12.4],
                [x + 1.1, 2.8, 12.4],
                [x + 0.2, h, 11.7],
                [x + 0.2, h, 11.7],
            ],
            [0.92, 0.31, 0.08],
        );
        k.face(
            [
                [x - 0.52, 2.8, 12.42],
                [x + 0.58, 2.8, 12.42],
                [x, h - 1.2, 12.05],
                [x, h - 1.2, 12.05],
            ],
            [1.0, 0.73, 0.18],
        );
    }
}
fn tea(k: &mut Kit<'_>) {
    for x in [1., 15.] {
        for z in [1., 15.] {
            k.block([x - 0.33, x + 0.33, 0., 4.6, z - 0.33, z + 0.33], WOOD);
        }
    }
    k.block([0.45, 15.55, 4.6, 5.1, 0.45, 15.55], WOOD);
    k.block([0.7, 15.3, 5.1, 5.5, 0.7, 15.3], GOLD);
    k.ring(
        [8., 5.7],
        &[
            (1.7, 5.5, DARK),
            (2.6, 5.9, PAPER),
            (2.7, 7.3, PAPER),
            (1.7, 7.9, PAPER),
            (0.6, 8.15, GOLD),
            (0., 8.15, GOLD),
        ],
    );
    k.face(
        [
            [10.2, 6.4, 5.7],
            [12.8, 7.9, 5.7],
            [12.8, 8.2, 5.7],
            [10.2, 7.1, 5.7],
        ],
        PAPER,
    );
    for x in [3.5, 12.5] {
        k.ring(
            [x, 11.3],
            &[
                (1.8, 5.5, GOLD),
                (1.65, 5.7, PAPER),
                (1.15, 5.7, PAPER),
                (1.15, 6.9, PAPER),
                (0.8, 6.9, DARK),
                (0., 6.67, DARK),
            ],
        );
    }
}
fn luggage(k: &mut Kit<'_>) {
    cabinet(k);
    // Actual hiker's hat and pair of boots above the supply drawers.
    k.ring(
        [4.0, 4.8],
        &[
            (2.9, 6.3, WOOD),
            (2.9, 6.65, GOLD),
            (1.7, 6.65, GREEN),
            (1.45, 8.4, GREEN),
            (0., 8.6, GREEN),
        ],
    );
    for x in [10., 13.] {
        k.block([x - 1.1, x + 1.1, 6.3, 6.69, 3.6, 8.7], DARK);
        k.block([x - 1.1, x + 1.1, 6.69, 7.6, 3.6, 8.6], WOOD);
        k.block([x - 1., x + 1., 7.6, 10.2, 3.6, 6.], WOOD);
        k.block([x - 1.08, x + 1.08, 10.2, 10.6, 3.5, 6.1], GOLD);
        k.block([x - 0.77, x + 0.77, 10.6, 10.66, 3.8, 5.8], DARK);
        for y in [8., 8.7, 9.4] {
            k.block([x - 0.58, x + 0.58, y, y + 0.13, 6., 6.15], PAPER);
        }
    }
}
fn desk(k: &mut Kit<'_>, register: bool) {
    for x in [1., 15.] {
        for z in [1., 15.] {
            k.block([x - 0.33, x + 0.33, 0., 4.6, z - 0.33, z + 0.33], WOOD);
        }
    }
    k.block([0.45, 15.55, 4.6, 5.1, 0.45, 15.55], WOOD);
    k.block([0.7, 15.3, 5.1, 5.5, 0.7, 15.3], GOLD);
    if register {
        for x in [1.7, 8.8] {
            k.block([x, x + 5.5, 5.5, 5.77, 2.0, 9.8], NAVY);
            k.block([x + 0.18, x + 5.32, 5.77, 5.93, 2.2, 9.6], PAPER);
            for z in [3.5, 5.05, 6.6, 8.15] {
                k.block([x + 0.4, x + 5.1, 5.93, 5.97, z, z + 0.15], WOOD);
            }
        }
    } else {
        // Two authored small notices on an inclined blue check-in lectern.
        k.block([0.7, 15.3, 5.5, 7.7, 0.8, 1.2], WOOD);
        let y = |z: f32| 5.55 + (15.2 - z) * 2.2 / 14.2;
        let q = |x: f32, z: f32, d: f32| [x, y(z) + d, z];
        k.face(
            [
                q(0.5, 15.2, 0.),
                q(15.5, 15.2, 0.),
                q(15.5, 1.0, 0.),
                q(0.5, 1.0, 0.),
            ],
            BLUE,
        );
        for x in [2.5, 8.9] {
            k.face(
                [
                    q(x, 9.0, 0.05),
                    q(x + 4.6, 9.0, 0.05),
                    q(x + 4.6, 2.7, 0.05),
                    q(x, 2.7, 0.05),
                ],
                PAPER,
            );
            for z in [3.8, 5.05, 6.3, 7.55] {
                k.face(
                    [
                        q(x + 0.6, z + 0.21, 0.1),
                        q(x + 3.8, z + 0.21, 0.1),
                        q(x + 3.8, z, 0.1),
                        q(x + 0.6, z, 0.1),
                    ],
                    NAVY,
                );
            }
        }
        k.block([7.4, 8.1, 5.45, 7.55, 2.65, 10.25], RED);
        k.block([7.32, 8.18, 7.55, 7.74, 2.55, 3.7], GOLD);
        for x in [0.45, 14.95] {
            k.block([x, x + 0.6, 5.5, 7.8, 0.9, 14.9], WOOD);
        }
        k.block([0.5, 15.5, 5.5, 6.1, 14.9, 15.4], GOLD);
    }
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
            0 => pantry(&mut k),
            1 => books(&mut k),
            2 => hearth(&mut k),
            3 => tea(&mut k),
            4 => luggage(&mut k),
            5 => desk(&mut k, false),
            7 => desk(&mut k, true),
            9 => window_bench(&mut k),
            10 => bell(&mut k),
            _ => seat(&mut k),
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
    fn actual_hostel_front_desk_and_safe_hearth() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthHillsideHostel1F")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            37
        );
        assert!(owns(p, 16, 3));
        for (x, z) in [
            (16, 4),
            (20, 4),
            (8, 11),
            (9, 11),
            (13, 2),
            (10, 3),
            (11, 3),
            (5, 9),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
