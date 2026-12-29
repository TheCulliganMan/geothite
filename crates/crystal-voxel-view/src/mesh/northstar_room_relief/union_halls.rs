use super::*;
const OAK: Paint = [0.45, 0.24, 0.12];
const DARK: Paint = [0.13, 0.075, 0.045];
const GOLD: Paint = [0.73, 0.47, 0.23];
const PAPER: Paint = [0.91, 0.83, 0.60];
const BLUE: Paint = [0.19, 0.39, 0.51];
const GREEN: Paint = [0.22, 0.39, 0.23];
const STEEL: Paint = [0.47, 0.53, 0.52];
const FIRST: [([usize; 4], u8); 5] = [
    ([16, 2, 2, 2], 0),
    ([20, 2, 2, 2], 1),
    ([22, 2, 2, 2], 2),
    ([18, 6, 4, 2], 3),
    ([22, 6, 2, 2], 4),
];
const SECOND: [([usize; 4], u8); 4] = [
    ([2, 12, 2, 2], 1),
    ([4, 12, 2, 2], 2),
    ([10, 12, 2, 2], 2),
    ([6, 14, 4, 2], 5),
];
fn groups(p: &Plan) -> &'static [([usize; 4], u8)] {
    let r = match (p.map.as_str(), p.bank.as_str(), p.width, p.height) {
        ("MnDuluthUnionHall1F", "mn_home_house_duluthunionhall1f", 26, 12) => &FIRST[..],
        ("MnDuluthUnionHall2F", "mn_home_house_duluthunionhall2f", 16, 20) => &SECOND[..],
        _ => return &[],
    };
    if r.iter().all(|&([x, z, w, h], _)| {
        (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((0x0a, b'D'))))
    }) {
        r
    } else {
        &[]
    }
}
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    groups(p)
        .iter()
        .any(|&([a, b, w, h], _)| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}
pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !owns(p, k.plot.x, k.plot.z) {
        return false;
    }
    k.block([0., 16., 0., 0.08, 0., 16.], OAK);
    true
}
const SILL: Paint = [0.49, 0.46, 0.35];
const PALE: Paint = [0.83, 0.77, 0.60];
const PANEL: Paint = [0.64, 0.61, 0.48];
fn shell_coord(x: usize, z: usize) -> bool {
    (z == 1 && (1..25).contains(&x))
        || ((x == 1 || x == 24) && (2..10).contains(&z))
        || (z == 10 && ((1..8).contains(&x) || (10..25).contains(&x)))
        || (z == 2 && [2, 3, 4, 6, 7, 8, 9, 10, 11].contains(&x))
}
fn wall_id(x: usize, z: usize) -> u16 {
    if z == 2 {
        match x {
            2 | 3 => 5,
            4 => 0x1e,
            6 | 7 => 0x41,
            8 | 9 => 4,
            10 | 11 => 0x42,
            _ => 0x0a,
        }
    } else {
        0x0a
    }
}
fn shell_source(p: &Plan) -> bool {
    p.map == "MnDuluthUnionHall1F"
        && p.bank == "mn_home_house_duluthunionhall1f"
        && (p.width, p.height) == (26, 12)
        && !groups(p).is_empty()
        && (0..p.height).all(|z| {
            (0..p.width).all(|x| !shell_coord(x, z) || p.cell(x, z) == Some((wall_id(x, z), b'W')))
        })
}
fn bulkhead(k: &mut Kit<'_>) {
    // The original union hall uses the patterned limestone-and-cream frame,
    // not a screen-sized external backdrop. Rear wall follows row one.
    k.block([0., 16., 0., 2.0, 4.5, 15.9], SILL);
    k.block([0., 16., 2.0, 19.35, 4.5, 15.2], PANEL);
    k.block([0., 16., 19.35, 20.9, 4.0, 15.8], SILL);
    k.block([0., 16., 20.9, 21.3, 4.0, 15.85], PALE);
    for y in [2.0, 6.15] {
        k.block([0., 16., y, y + 0.5, 15.2, 15.8], PALE);
    }
    for x in [1.0, 8.0, 15.0] {
        k.block([x - 0.24, x + 0.24, 2.5, 6.15, 15.25, 15.62], SILL);
    }
}
fn side_return(k: &mut Kit<'_>, west: bool) {
    let (a, b) = if west { (11.3, 16.) } else { (0., 4.7) };
    k.block([a, b, 0., 0.9, 0., 16.], SILL);
    k.block([a, b, 0.9, 4.2, 0., 16.], PANEL);
    k.block([a, b, 4.2, 4.78, 0., 16.], PALE);
    let (i, j) = if west { (15.45, 16.) } else { (0., 0.55) };
    for z in [1.5, 7.75, 14.0] {
        k.block([i, j, 1.1, 4.2, z, z + 0.38], SILL);
    }
}
fn front_return(k: &mut Kit<'_>) {
    k.block([0., 16., 0., 0.85, 0., 4.9], SILL);
    k.block([0., 16., 0.85, 2.75, 0., 4.9], PANEL);
    k.block([0., 16., 2.75, 3.25, 0., 5.3], PALE);
    for x in [1.4, 7.8, 14.2] {
        k.block([x, x + 0.4, 0.85, 2.75, 4.9, 5.2], SILL);
        k.block([x + 0.85, x + 1.15, 1.9, 2.15, 4.9, 5.12], PALE);
    }
}
fn archive_glazing(k: &mut Kit<'_>) {
    // The original union hall carries lavender skyline panes between
    // meeting-room notices. No generic marine scene or invented sign.
    k.block([0., 16., 0., 18.4, 0.1, 2.2], PANEL);
    k.block([0.65, 15.35, 9.3, 17.6, 2.2, 2.85], OAK);
    k.block([1.15, 14.85, 9.8, 17.15, 2.85, 3.03], BLUE);
    for (a, h) in [(2.0, 2.0), (4.6, 3.6), (8.1, 2.6), (11.05, 4.3)] {
        k.block([a, a + 1.9, 10.2, 10.2 + h, 3.03, 3.13], [0.34, 0.30, 0.44]);
        for y in [10.8, 11.6] {
            k.block([a + 0.58, a + 0.91, y, y + 0.28, 3.13, 3.18], PAPER);
        }
    }
    for a in [1.35, 7.75, 14.15] {
        k.block([a, a + 0.48, 9.8, 17.15, 3.18, 3.48], PALE);
    }
    k.block([0.5, 15.5, 9.0, 9.5, 2.2, 3.7], SILL);
    k.block([0.65, 15.35, 17.15, 17.65, 2.2, 3.5], PALE);
}

fn union_notice(k: &mut Kit<'_>, x: usize) {
    // Actual clock at x2, golden lamp ornament on the bookshelf
    // upper faces, and paper announcement at x11. Underlying shelf
    // interactions and the adjacent town map and TV remain original.
    k.block([0., 16., 0., 18.4, 0.1, 2.2], PANEL);
    k.block([2.1, 13.9, 9.75, 17.6, 2.2, 2.9], OAK);
    k.block([2.5, 13.5, 10.15, 17.2, 2.9, 3.05], GOLD);
    if x == 2 {
        let center = [8.0, 13.7];
        for i in 0..16 {
            let a = std::f32::consts::TAU * i as f32 / 16.;
            let b = std::f32::consts::TAU * (i + 1) as f32 / 16.;
            let q = |angle: f32, r: f32| {
                [
                    center[0] + angle.cos() * r,
                    center[1] + angle.sin() * r,
                    3.24,
                ]
            };
            let c = [center[0], center[1], 3.25];
            k.face([c, q(a, 3.1), q(b, 3.1), q(b, 3.1)], PAPER);
            k.face([q(a, 3.1), q(a, 3.4), q(b, 3.4), q(b, 3.1)], DARK);
        }
        k.block([7.87, 8.13, 13.7, 15.75, 3.25, 3.37], DARK);
        k.block([8.0, 9.37, 13.55, 13.85, 3.25, 3.37], DARK);
    } else if x == 11 {
        k.block([3.1, 12.9, 10.7, 16.65, 3.05, 3.18], PAPER);
        for y in [11.65, 12.85, 14.05, 15.25] {
            k.block([4.0, 12.0, y, y + 0.2, 3.18, 3.23], OAK);
        }
    } else {
        k.block([7.75, 8.25, 11.1, 16.1, 3.0, 3.24], GOLD);
        k.block([4.05, 11.95, 12.35, 12.9, 3.0, 3.30], GOLD);
        for a in [4.05, 7.75, 11.45] {
            k.block([a, a + 0.48, 12.9, 14.8, 3.0, 3.28], GOLD);
            k.block([a - 0.42, a + 0.9, 14.8, 15.6, 3.0, 3.3], PAPER);
        }
    }
}
pub(super) fn shell(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !shell_source(p) || !shell_coord(k.plot.x, k.plot.z) {
        return false;
    }
    let start = k.mesh.solid.positions.len();
    match (k.plot.x, k.plot.z) {
        (x, 2) if [2, 8, 9, 11].contains(&x) => union_notice(k, x),
        (x, 2) if [3, 4, 6, 7, 10].contains(&x) => archive_glazing(k),
        (_, 1) => bulkhead(k),
        (_, 10) => front_return(k),
        (x, _) => side_return(k, x == 1),
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
fn desk(k: &mut Kit<'_>) {
    for x in [0.85, 13.75] {
        for z in [1.2, 13.2] {
            k.block([x, x + 1.25, 0., 5.6, z, z + 0.9], OAK);
        }
    }
    k.block([0.6, 15.4, 5.6, 6.2, 0.8, 15.2], OAK);
    k.block([0.35, 15.65, 6.2, 6.7, 0.6, 15.4], GOLD);
    k.block([0.7, 15.3, 4.85, 5.6, 14.85, 15.12], DARK);
}
fn book(k: &mut Kit<'_>, [x, z]: [f32; 2], s: f32, ledger: bool) {
    let h = 6.7;
    k.block(
        [
            x - 2.4 * s,
            x + 2.4 * s,
            h,
            h + 0.28,
            z - 2.2 * s,
            z + 2.2 * s,
        ],
        DARK,
    );
    for side in [-1., 1.] {
        let p = |a: f32, b: f32, d: f32| [x + side * a * s, h + 0.28 + 0.18 * a * s + d, z + b * s];
        let mut q = [
            p(0.06, -2., 0.),
            p(0.06, 2., 0.),
            p(2.25, 2., 0.),
            p(2.25, -2., 0.),
        ];
        if side < 0. {
            q.reverse();
        }
        k.face(q, PAPER);
        for j in 0..6 {
            let z = -1.65 + j as f32 * 0.61;
            let mut q = [
                p(0.25, z, 0.05),
                p(0.25, z + 0.1, 0.05),
                p(1.9, z + 0.1, 0.05),
                p(1.9, z, 0.05),
            ];
            if side < 0. {
                q.reverse();
            }
            k.face(q, OAK);
        }
        if ledger {
            for a in [0.85, 1.52] {
                let mut q = [
                    p(a, -1.7, 0.055),
                    p(a, 1.7, 0.055),
                    p(a + 0.10, 1.7, 0.055),
                    p(a + 0.10, -1.7, 0.055),
                ];
                if side < 0. {
                    q.reverse();
                }
                k.face(q, STEEL);
            }
        }
    }
}
fn shift(k: &mut Kit<'_>) {
    desk(k);
    // Actual harbor shift meeting desk with open ruled register, pencil,
    // and the real place to read the existing source note.
    book(k, [7.3, 7.7], 1.55, true);
    k.ring(
        [12.65, 3.1],
        &[
            (0.56, 6.7, DARK),
            (0.61, 7.15, GOLD),
            (0.44, 7.28, BLUE),
            (0., 7.28, BLUE),
        ],
    );
    k.block([12.6, 12.83, 6.7, 6.98, 8.05, 12.5], STEEL);
}
fn file(k: &mut Kit<'_>, volumes: bool) {
    k.block([0.6, 15.4, 0., 0.85, 0.65, 15.35], DARK);
    k.block([0.85, 15.15, 0.85, 14.9, 0.9, 14.7], OAK);
    k.block([0.5, 15.5, 14.9, 15.6, 0.6, 15.2], GOLD);
    k.block([1.15, 14.85, 1.35, 8.15, 14.7, 14.94], DARK);
    for (a, b) in [(1.45, 7.7), (8.3, 14.55)] {
        k.block([a, b, 1.55, 7.9, 14.94, 15.15], OAK);
        k.block([a + 0.35, b - 0.35, 5.55, 6.2, 15.15, 15.27], PAPER);
        let x = (a + b) * 0.5;
        k.block([x - 0.7, x + 0.7, 3.0, 3.47, 15.15, 15.37], GOLD);
    }
    k.block([1.2, 14.8, 8.6, 14.5, 14.7, 15.0], DARK);
    if volumes {
        for i in 0..6 {
            let x = 1.5 + i as f32 * 2.2;
            let c = [BLUE, GREEN, GOLD, OAK, STEEL, PAPER][i];
            k.block(
                [x, x + 1.8, 8.9, 13.8 + (i % 2) as f32 * 0.2, 15.0, 15.28],
                c,
            );
            k.block([x + 0.1, x + 1.7, 9.15, 9.45, 15.28, 15.4], PAPER);
        }
    } else {
        for y in [9.05, 11.05, 13.05] {
            k.block([1.45, 14.55, y, y + 1.35, 15.0, 15.21], OAK);
            k.block([2.05, 12.05, y + 0.18, y + 0.5, 15.21, 15.3], PAPER);
            k.block([12.65, 13.6, y + 0.42, y + 0.72, 15.21, 15.42], GOLD);
        }
    }
    k.block([0.75, 15.25, 8.15, 8.6, 14.7, 15.48], GOLD);
}
fn meeting(k: &mut Kit<'_>, log: bool) {
    desk(k);
    book(k, [4.1, 7.7], 1.33, true);
    book(k, [11.7, 7.7], 1.33, true);
    if !log {
        // Actual loose agenda sheet between the meeting registers.
        k.block([6.8, 9.2, 6.7, 6.88, 3.6, 5.8], PAPER);
        for z in [4.0, 4.6, 5.2] {
            k.block([7.05, 8.95, 6.88, 6.95, z, z + 0.09], OAK);
        }
    }
}
fn waiting(k: &mut Kit<'_>) {
    for (x, z) in [(1.5, 1.7), (12.8, 1.7), (1.5, 13.2), (12.8, 13.2)] {
        k.block([x, x + 1.15, 0., 4.1, z, z + 0.9], OAK);
    }
    k.block([0.9, 15.1, 4.1, 5.0, 1.2, 14.8], GOLD);
    for (a, b) in [(1.25, 7.75), (8.25, 14.75)] {
        k.block([a, b, 5.0, 6.15, 1.55, 14.45], GREEN);
        k.block([a + 0.12, b - 0.12, 6.15, 6.35, 1.75, 14.2], BLUE);
    }
    k.block([0.95, 15.05, 6.35, 11.1, 1.45, 2.25], OAK);
    k.block([1.3, 14.7, 6.65, 10.75, 2.25, 2.5], GREEN);
    for x in [0.8, 14.3] {
        k.block([x, x + 0.9, 5.1, 8.9, 2.3, 14.65], OAK);
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    for &(r, kind) in groups(p) {
        let Some(group) = link::group(mesh, g, plots, b'D', r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        match kind {
            0 => shift(&mut k),
            1 => file(&mut k, false),
            2 => file(&mut k, true),
            3 => meeting(&mut k, false),
            4 => waiting(&mut k),
            _ => meeting(&mut k, true),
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
    fn two_union_hall_floors_match_actual_furniture_and_read_faces() {
        for (name, n) in [("MnDuluthUnionHall1F", 24), ("MnDuluthUnionHall2F", 20)] {
            let p = plans().iter().find(|p| p.map == name).unwrap();
            assert_eq!(
                (0..p.height)
                    .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                    .filter(|&(x, z)| owns(p, x, z))
                    .count(),
                n
            );
            if n == 24 {
                assert!(owns(p, 16, 3));
                assert!(!owns(p, 20, 4));
            } else {
                assert!(owns(p, 2, 13));
                assert!(!owns(p, 8, 13));
            }
        }
    }
}

#[cfg(test)]
mod shell_tests {
    use super::*;
    #[test]
    fn union_first_floor_shell_keeps_stairs_and_reads() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthUnionHall1F")
            .unwrap();
        assert!(shell_source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| shell_coord(x, z))
                .count(),
            71
        );
        for (x, z) in [
            (8, 10),
            (9, 10),
            (8, 11),
            (9, 11),
            (5, 2),
            (4, 3),
            (12, 2),
            (8, 3),
            (9, 3),
        ] {
            assert!(!shell_coord(x, z));
        }
    }
}
