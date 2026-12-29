use super::*;
const DARK: Paint = [0.16, 0.13, 0.09];
const OAK: Paint = [0.49, 0.30, 0.17];
const GOLD: Paint = [0.78, 0.53, 0.27];
const CREAM: Paint = [0.94, 0.84, 0.61];
const TEAL: Paint = [0.25, 0.49, 0.50];
const BLUE: Paint = [0.16, 0.34, 0.48];
const RED: Paint = [0.64, 0.27, 0.19];
const RECTS: [[usize; 4]; 10] = [
    [2, 2, 2, 2],
    [10, 2, 2, 2],
    [3, 5, 2, 1],
    [3, 6, 2, 2],
    [3, 8, 2, 1],
    [12, 8, 1, 2],
    [16, 2, 4, 2],
    [22, 2, 2, 2],
    [18, 6, 4, 2],
    [22, 6, 2, 2],
];
fn expected(n: usize, x: usize) -> u16 {
    match n {
        0 => 4,
        1 => 0x42,
        2 => {
            if x == 3 {
                1
            } else {
                2
            }
        }
        3 => {
            if x == 3 {
                0x21
            } else {
                0x22
            }
        }
        4 => {
            if x == 3 {
                0x0c
            } else {
                0x0d
            }
        }
        5 => 6,
        _ => 0x0a,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthSailorClub1F"
        && p.bank == "mn_home_house_duluthsailorclub1f"
        && (p.width, p.height) == (26, 12)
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
const SILL: Paint = [0.32, 0.46, 0.47];
const PALE: Paint = [0.69, 0.77, 0.69];
const PANEL: Paint = [0.48, 0.61, 0.58];
const LAKE: Paint = [0.30, 0.55, 0.70];
fn shell_coord(x: usize, z: usize) -> bool {
    (z == 1 && (1..25).contains(&x))
        || ((x == 1 || x == 24) && (2..10).contains(&z))
        || (z == 10 && ((1..8).contains(&x) || (10..25).contains(&x)))
        || (z == 2 && [4, 5, 6, 8, 9].contains(&x))
}
fn wall_id(x: usize, z: usize) -> u16 {
    if z == 2 {
        match x {
            4 | 5 => 5,
            6 => 0x0e,
            8 | 9 => 0x41,
            _ => 0x0a,
        }
    } else {
        0x0a
    }
}
fn shell_source(p: &Plan) -> bool {
    source(p)
        && (0..p.height).all(|z| {
            (0..p.width).all(|x| !shell_coord(x, z) || p.cell(x, z) == Some((wall_id(x, z), b'W')))
        })
}
fn bulkhead(k: &mut Kit<'_>) {
    // The original harbor club uses the painted green lodge frame,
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
    }
}
fn marine_motif(k: &mut Kit<'_>, x: usize) {
    k.block([0., 16., 0., 18.4, 0.1, 2.2], PANEL);
    if x == 4 {
        // Ornate golden light fixture, physically small rather than a flat banner.
        k.block([2.25, 13.75, 9.85, 17.65, 2.2, 2.9], OAK);
        k.block([2.7, 13.3, 10.3, 17.2, 2.9, 3.0], RED);
        k.block([7.75, 8.25, 11.1, 16.1, 3.0, 3.24], GOLD);
        k.block([4.05, 11.95, 12.35, 12.9, 3.0, 3.30], GOLD);
        for a in [4.05, 7.75, 11.45] {
            k.block([a, a + 0.48, 12.9, 14.8, 3.0, 3.28], GOLD);
            k.block([a - 0.42, a + 0.9, 14.8, 15.6, 3.0, 3.3], CREAM);
        }
    } else {
        // Native blue lake-view glazing; small sail silhouette only at the
        // original nautical scenes. Never replace source TOWN_MAP x7.
        k.block([0.65, 15.35, 9.3, 17.6, 2.2, 2.85], OAK);
        k.block([1.15, 14.85, 9.8, 17.15, 2.85, 3.03], LAKE);
        k.block([1.35, 14.65, 12.1, 12.25, 3.03, 3.14], PALE);
        for a in [1.35, 7.75, 14.15] {
            k.block([a, a + 0.48, 9.8, 17.15, 3.14, 3.48], PALE);
        }
        k.block([0.5, 15.5, 9.0, 9.5, 2.2, 3.7], SILL);
        if [6, 8].contains(&x) {
            k.block([6.05, 6.25, 10.75, 15.15, 3.08, 3.2], OAK);
            k.face(
                [
                    [6.3, 11.8, 3.21],
                    [9.9, 11.8, 3.21],
                    [6.3, 14.9, 3.21],
                    [6.3, 14.9, 3.21],
                ],
                CREAM,
            );
            k.face(
                [
                    [4.5, 11.55, 3.21],
                    [10.45, 11.55, 3.21],
                    [9.8, 10.75, 3.21],
                    [5.2, 10.75, 3.21],
                ],
                OAK,
            );
        } else {
            for (a, y) in [(2.1, 11.0), (8.4, 11.45), (4.2, 13.15)] {
                k.block([a, a + 3.45, y, y + 0.16, 3.03, 3.11], PALE);
            }
        }
        k.block([0.65, 15.35, 17.15, 17.65, 2.2, 3.5], PALE);
    }
}
pub(super) fn wall(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !shell_source(p) || !shell_coord(k.plot.x, k.plot.z) {
        return false;
    }
    let start = k.mesh.solid.positions.len();
    match (k.plot.x, k.plot.z) {
        (x, 2) if [4, 5, 6, 8, 9].contains(&x) => marine_motif(k, x),
        (_, 1) => bulkhead(k),
        (_, 10) => front_return(k),
        (x, _) => side_return(k, x == 1),
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
fn cabinet(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.6, 0.75, 15.25], DARK);
    k.block([0.85, 15.15, 0.6, 5.8, 0.95, 15.05], OAK);
    k.block([0.45, 15.55, 5.8, 6.3, 0.6, 15.4], GOLD);
    for x in [1.15, 8.15] {
        k.block([x, x + 6.7, 1.1, 5.3, 15.05, 15.35], DARK);
        for i in 0..4 {
            let a = x + 0.25 + i as f32 * 1.55;
            k.block(
                [a, a + 1.25, 1.4, 4.0 + (i % 2) as f32 * 0.75, 15.35, 15.48],
                if i % 2 == 0 { BLUE } else { RED },
            );
        }
    }
}
fn shelf(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 14., 0.85, 1.65], OAK);
    k.block([0.5, 15.5, 14., 14.4, 0.55, 2.0], GOLD);
}
fn wall_emblems(k: &mut Kit<'_>) {
    shelf(k);
    // Actual compass emblem and framed golden rope motif.
    k.block([1.0, 7.2, 7.5, 13.3, 1.65, 2.25], RED);
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.;
        let b = (i + 1) as f32 * std::f32::consts::TAU / 12.;
        let p = |a: f32, r: f32| [4.1 + r * a.cos(), 10.4 + r * a.sin(), 2.28];
        k.face([p(a, 2.1), p(b, 2.1), p(b, 1.75), p(a, 1.75)], GOLD);
    }
    k.face(
        [
            [3.65, 9.6, 2.3],
            [4.6, 9.6, 2.3],
            [4.1, 12.0, 2.3],
            [4.1, 12.0, 2.3],
        ],
        CREAM,
    );
    for x in [9.2, 11.1, 13.0] {
        k.face(
            [
                [x - 0.12, 8.0, 2.05],
                [x + 0.12, 8.0, 2.05],
                [x + 1.1, 12.2, 2.05],
                [x + 0.9, 12.2, 2.05],
            ],
            GOLD,
        );
        k.face(
            [
                [x - 0.12, 8.0, 2.06],
                [x + 0.12, 8.0, 2.06],
                [x - 0.9, 12.2, 2.06],
                [x - 1.1, 12.2, 2.06],
            ],
            GOLD,
        );
    }
}
fn log_shelf(k: &mut Kit<'_>) {
    shelf(k);
    k.block([1.1, 8.65, 7.5, 13.3, 1.65, 2.3], BLUE);
    k.face(
        [
            [1.8, 9.0, 2.32],
            [8.0, 9.0, 2.32],
            [5.6, 8.0, 2.32],
            [5.6, 8.0, 2.32],
        ],
        GOLD,
    );
    k.face(
        [
            [4.8, 9.0, 2.34],
            [4.8, 12.75, 2.34],
            [7.25, 9.85, 2.34],
            [7.25, 9.85, 2.34],
        ],
        CREAM,
    );
    for y in [8., 10., 12.] {
        k.block([10.1, 14.45, y, y + 1.03, 1.7, 2.6], GOLD);
    }
}
fn drawers(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.6, 0.75, 15.25], DARK);
    k.block([0.85, 15.15, 0.6, 5.5, 0.95, 15.05], OAK);
    k.block([0.45, 15.55, 5.5, 6.05, 0.6, 15.4], GOLD);
    for x in [1.25, 8.25] {
        k.block([x, x + 6.2, 1.1, 4.9, 15.05, 15.35], GOLD);
        k.block([x + 1.9, x + 4.35, 2.7, 3.1, 15.35, 15.65], DARK);
    }
}
fn sideboard(k: &mut Kit<'_>) {
    drawers(k);
    for y in [6.05, 6.55, 7.05] {
        k.block(
            [1.1, 6.6, y, y + 0.36, 2.1, 10.8],
            if y < 6.5 { RED } else { CREAM },
        );
    }
    k.ring(
        [11.0, 6.5],
        &[
            (2.8, 6.05, GOLD),
            (2.5, 6.25, GOLD),
            (1.95, 6.25, DARK),
            (1.7, 6.45, TEAL),
            (0., 6.45, TEAL),
        ],
    );
}
fn tea(k: &mut Kit<'_>) {
    drawers(k);
    k.ring(
        [8., 7.0],
        &[
            (1.7, 6.05, DARK),
            (2.6, 6.5, CREAM),
            (2.7, 8.0, CREAM),
            (1.8, 8.55, GOLD),
            (0.6, 8.75, GOLD),
            (0., 8.75, GOLD),
        ],
    );
    k.face(
        [
            [10.2, 7.0, 7.0],
            [12.8, 8.7, 7.0],
            [12.8, 9.0, 7.0],
            [10.2, 7.65, 7.0],
        ],
        CREAM,
    );
    for x in [3.3, 12.8] {
        k.ring(
            [x, 11.6],
            &[
                (1.5, 6.05, GOLD),
                (1.15, 6.2, CREAM),
                (1.25, 7.65, CREAM),
                (0.9, 7.65, DARK),
                (0.8, 7.35, DARK),
                (0., 7.35, DARK),
            ],
        );
    }
}
fn lamp(k: &mut Kit<'_>) {
    drawers(k);
    k.ring(
        [8., 4.2],
        &[
            (1.6, 6.05, DARK),
            (1.6, 6.3, GOLD),
            (0.3, 6.5, GOLD),
            (0.3, 10.3, GOLD),
            (2.7, 10.3, GOLD),
            (1.3, 13., CREAM),
            (0., 13., CREAM),
        ],
    );
}
fn bar(k: &mut Kit<'_>, meal: bool) {
    for x in [0.8, 14.65] {
        for z in [1.1, 14.9] {
            k.block([x, x + 0.55, 0., 4.7, z - 0.32, z + 0.32], OAK);
        }
    }
    k.block([0.5, 15.5, 4.7, 5.3, 0.6, 15.4], OAK);
    k.block([0.7, 15.3, 5.3, 5.55, 0.8, 15.2], GOLD);
    // Plank seams rather than painted icon. Long bar is empty; mess
    // table has precisely the four original place settings.
    for z in [4.1, 7.9, 11.8] {
        k.block([0.85, 15.15, 5.55, 5.58, z, z + 0.10], OAK);
    }
    if meal {
        for x in [2.2, 6.05, 9.9, 13.75] {
            k.ring(
                [x, 4.5],
                &[
                    (1.5, 5.58, DARK),
                    (1.45, 5.75, CREAM),
                    (1.05, 5.76, GOLD),
                    (0.82, 5.63, CREAM),
                    (0., 5.63, CREAM),
                ],
            );
            k.block([x + 1.40, x + 1.48, 5.58, 5.68, 3.2, 5.7], CREAM);
        }
    }
}
fn seat(k: &mut Kit<'_>) {
    for x in [1.5, 14.5] {
        for z in [1.9, 13.8] {
            k.block([x - 0.4, x + 0.4, 0., 1.5, z - 0.4, z + 0.4], OAK);
        }
    }
    k.block([0.8, 15.2, 1.5, 3.0, 0.7, 15.3], OAK);
    k.block([1.0, 15.0, 3.0, 4.5, 1.3, 14.7], TEAL);
    k.block([1.0, 15.0, 4.5, 8.2, 1.2, 3.65], BLUE);
    k.block([1.0, 15.0, 5.0, 8.35, 3.65, 4.65], TEAL);
    for x in [5.65, 10.3] {
        k.block([x, x + 0.20, 4.5, 4.57, 4.7, 14.6], BLUE);
        k.block([x, x + 0.20, 5.0, 8.3, 4.65, 4.72], BLUE);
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
            0 => wall_emblems(&mut k),
            1 => log_shelf(&mut k),
            2 => sideboard(&mut k),
            3 => drawers(&mut k),
            4 => tea(&mut k),
            5 => lamp(&mut k),
            6 => bar(&mut k, false),
            7 | 9 => seat(&mut k),
            _ => bar(&mut k, true),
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
    fn exact_sailor_club_mess_table_and_read_paths() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthSailorClub1F")
            .unwrap();
        assert!(source(p));
        assert!(shell_source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| shell_coord(x, z))
                .count(),
            67
        );
        assert!(
            !shell_coord(8, 10)
                && !shell_coord(9, 10)
                && !shell_coord(8, 11)
                && !shell_coord(9, 11)
                && !shell_coord(7, 2)
                && !shell_coord(12, 2)
        );
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            42
        );
        // Explicit Mess Table read face is modeled but its southern approach is clear.
        assert!(owns(p, 16, 3));
        for (x, z) in [
            (16, 4),
            (22, 4),
            (8, 11),
            (9, 11),
            (12, 2),
            (13, 2),
            (17, 6),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
