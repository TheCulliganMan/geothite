use super::*;
const DARK: Paint = [0.12, 0.16, 0.18];
const OAK: Paint = [0.47, 0.29, 0.17];
const GOLD: Paint = [0.76, 0.51, 0.28];
const PAPER: Paint = [0.95, 0.88, 0.67];
const BLUE: Paint = [0.22, 0.43, 0.58];
const LAKE: Paint = [0.46, 0.72, 0.76];
const RED: Paint = [0.68, 0.34, 0.22];
const GREEN: Paint = [0.28, 0.45, 0.29];
const RECTS: [[usize; 4]; 8] = [
    [2, 2, 2, 2],
    [10, 2, 2, 2],
    [3, 7, 2, 2],
    [12, 6, 1, 2],
    [16, 2, 4, 2],
    [22, 2, 2, 2],
    [18, 6, 2, 2],
    [22, 6, 2, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => 4,
        1 => 0x42,
        2 => match (x, z) {
            (3, 7) => 1,
            (4, 7) => 2,
            (3, 8) => 0x0c,
            _ => 0x0d,
        },
        3 => 6,
        _ => 0x0a,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthBoatClub1F"
        && p.bank == "mn_home_house_duluthboatclub1f"
        && (p.width, p.height) == (26, 12)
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
const SILL: Paint = [0.49, 0.46, 0.35];
const PALE: Paint = [0.83, 0.77, 0.60];
const PANEL: Paint = [0.64, 0.61, 0.48];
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
    // The original harbor club uses the patterned limestone-and-cream frame,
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
            k.block([a - 0.42, a + 0.9, 14.8, 15.6, 3.0, 3.3], PAPER);
        }
    } else {
        // Native blue lake-view glazing; small harbor structure only at the
        // original nautical scenes. Never replace source TOWN_MAP x7.
        k.block([0.65, 15.35, 9.3, 17.6, 2.2, 2.85], OAK);
        k.block([1.15, 14.85, 9.8, 17.15, 2.85, 3.03], LAKE);
        k.block([1.35, 14.65, 12.1, 12.25, 3.03, 3.14], PALE);
        for a in [1.35, 7.75, 14.15] {
            k.block([a, a + 0.48, 9.8, 17.15, 3.14, 3.48], PALE);
        }
        k.block([0.5, 15.5, 9.0, 9.5, 2.2, 3.7], SILL);
        if [6, 8].contains(&x) {
            // Small exact source jetty/boathouse skyline contained in the glazing.
            k.block([3.0, 12.8, 11.15, 11.55, 3.08, 3.20], OAK);
            for a in [3.1, 7.2, 11.3] {
                k.block([a, a + 0.35, 10.4, 14.05, 3.08, 3.21], BLUE);
            }
            k.face(
                [
                    [5.4, 13.6, 3.22],
                    [10.35, 13.6, 3.22],
                    [7.8, 15.2, 3.22],
                    [7.8, 15.2, 3.22],
                ],
                OAK,
            );
            k.block([5.8, 9.95, 11.55, 13.6, 3.08, 3.19], PAPER);
        } else {
            for (a, y) in [(2.1, 11.0), (8.4, 11.45), (4.2, 13.15)] {
                k.block([a, a + 3.45, y, y + 0.16, 3.03, 3.11], PALE);
            }
        }
        k.block([0.65, 15.35, 17.15, 17.65, 2.2, 3.5], PALE);
    }
}
pub(super) fn shell(k: &mut Kit<'_>, p: &Plan) -> bool {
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
    k.block([0.7, 15.3, 0., 0.6, 0.75, 15.25], DARK);
    k.block([0.9, 15.1, 0.6, 5.8, 0.95, 15.05], OAK);
    k.block([0.45, 15.55, 5.8, 6.3, 0.55, 15.45], GOLD);
    for x in [1.2, 8.3] {
        k.block([x, x + 6.5, 1.1, 5.25, 15.05, 15.4], GOLD);
        k.block([x + 2., x + 4.5, 3.1, 3.45, 15.4, 15.6], DARK);
    }
}
fn wall(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 14.0, 0.85, 1.65], OAK);
    k.block([0.5, 15.5, 14., 14.4, 0.55, 2.0], GOLD);
}
fn paddle(k: &mut Kit<'_>, x: f32, y: f32, z: f32) {
    // Diagonally mounted paddle with widened blade geometry.
    k.face(
        [
            [x - 1.6, y - 2.4, z],
            [x - 1.35, y - 2.55, z],
            [x + 1.9, y + 2.8, z],
            [x + 1.6, y + 2.95, z],
        ],
        GOLD,
    );
    k.face(
        [
            [x - 1.35, y - 1.95, z],
            [x - 0.85, y - 2.25, z],
            [x - 2.1, y - 4.55, z],
            [x - 2.8, y - 4.15, z],
        ],
        GOLD,
    );
}
fn paddles(k: &mut Kit<'_>) {
    wall(k);
    paddle(k, 4.4, 11.2, 1.9);
    for x in [9.0, 11.3, 13.6] {
        k.face(
            [
                [x - 0.12, 7.3, 1.7],
                [x + 0.12, 7.3, 1.7],
                [x + 0.7, 12.8, 1.7],
                [x + 0.5, 12.8, 1.7],
            ],
            GOLD,
        );
        k.face(
            [
                [x - 0.12, 7.3, 1.72],
                [x + 0.12, 7.3, 1.72],
                [x - 0.5, 12.8, 1.72],
                [x - 0.7, 12.8, 1.72],
            ],
            PAPER,
        );
    }
}
fn rack(k: &mut Kit<'_>) {
    wall(k);
    for i in 0..5 {
        let x = 1.3 + i as f32 * 1.4;
        k.block(
            [x, x + 1.15, 7.1, 10.2 + (i % 2) as f32 * 0.95, 1.65, 2.55],
            if i % 2 == 0 { BLUE } else { RED },
        );
    }
    k.block([9.1, 14.6, 7.0, 12.8, 1.65, 2.1], GOLD);
    k.face(
        [
            [9.3, 7.2, 2.12],
            [14.4, 7.2, 2.12],
            [9.3, 12.5, 2.12],
            [9.3, 12.5, 2.12],
        ],
        PAPER,
    );
}
fn drawer(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([1.2, 14.8, 6.3, 13.2, 1.1, 2.0], OAK);
    paddle(k, 8.0, 10.7, 2.25);
}
fn table(k: &mut Kit<'_>) {
    for x in [1.0, 15.0] {
        for z in [1.0, 15.0] {
            k.block([x - 0.33, x + 0.33, 0., 4.6, z - 0.33, z + 0.33], OAK);
        }
    }
    k.block([0.45, 15.55, 4.6, 5.1, 0.45, 15.55], OAK);
    k.block([0.7, 15.3, 5.1, 5.5, 0.7, 15.3], GOLD);
}
fn chart(k: &mut Kit<'_>) {
    table(k);
    k.block([0.7, 15.3, 5.5, 7.7, 0.8, 1.2], OAK);
    let y = |z: f32| 5.55 + (15.2 - z) * 2.2 / 14.2;
    k.face(
        [
            [0.6, y(15.2), 15.2],
            [15.4, y(15.2), 15.2],
            [15.4, y(1.0), 1.0],
            [0.6, y(1.0), 1.0],
        ],
        GOLD,
    );
    k.face(
        [
            [1.25, y(14.55) + 0.02, 14.55],
            [14.75, y(14.55) + 0.02, 14.55],
            [14.75, y(1.65) + 0.02, 1.65],
            [1.25, y(1.65) + 0.02, 1.65],
        ],
        PAPER,
    );
    let pts = [
        [2.0, 2.1],
        [3.6, 6.0],
        [8.7, 13.5],
        [12.5, 7.0],
        [14.0, 2.1],
    ];
    for i in 0..pts.len() - 1 {
        let a = pts[i];
        let b = pts[i + 1];
        let p = |v: [f32; 2]| [v[0], y(v[1]) + 0.04, v[1]];
        let c = [8.0, 3.0];
        k.face([p(a), p(b), p(c), p(c)], LAKE);
    }
}
fn vessel(k: &mut Kit<'_>) {
    table(k);
    // Existing Keelwing side-profile exhibit is a proper white scale
    // boat on the same physical stand, hollow deck, raised cabin and mast.
    k.block([2.7, 4.3, 5.5, 6.0, 5.0, 11.0], DARK);
    k.block([11.7, 13.3, 5.5, 6.0, 5.0, 11.0], DARK);
    let shape = [
        [0.8, 8.0],
        [2.1, 5.4],
        [4.2, 4.8],
        [11.9, 4.8],
        [15.2, 7.1],
        [15.2, 8.9],
        [11.9, 11.2],
        [4.2, 11.2],
        [2.1, 10.6],
    ];
    let p = |a: [f32; 2], r: f32, y: f32| [8. + (a[0] - 8.) * r, y, 8. + (a[1] - 8.) * r];
    for i in 0..shape.len() {
        let a = shape[i];
        let b = shape[(i + 1) % shape.len()];
        k.face(
            [
                p(b, 0.78, 6.0),
                p(a, 0.78, 6.0),
                p(a, 1.0, 7.7),
                p(b, 1.0, 7.7),
            ],
            BLUE,
        );
        k.face(
            [
                p(b, 1.0, 7.7),
                p(a, 1.0, 7.7),
                p(a, 0.88, 7.75),
                p(b, 0.88, 7.75),
            ],
            PAPER,
        );
        k.face(
            [
                p(b, 0.88, 7.75),
                p(a, 0.88, 7.75),
                p(a, 0.78, 6.6),
                p(b, 0.78, 6.6),
            ],
            LAKE,
        );
        k.face(
            [
                p(b, 0.78, 6.6),
                p(a, 0.78, 6.6),
                [8., 6.6, 8.],
                [8., 6.6, 8.],
            ],
            PAPER,
        );
    }
    for x in [4.3, 6.1, 10.6, 12.1] {
        k.block([x, x + 0.35, 7.0, 7.3, 5.8, 10.2], PAPER);
    }
    k.block([7.3, 10.0, 6.6, 8.55, 6.3, 9.7], PAPER);
    k.block([7.15, 10.15, 8.55, 8.82, 6.15, 9.85], BLUE);
    k.block([7.55, 9.72, 7.7, 8.25, 9.7, 9.85], LAKE);
    k.block([8.05, 8.23, 8.82, 11.65, 7.75, 7.95], DARK);
    k.face(
        [
            [8.23, 10.1, 7.8],
            [10.4, 10.1, 7.8],
            [8.23, 11.55, 7.8],
            [8.23, 11.55, 7.8],
        ],
        PAPER,
    );
}
fn coat_rack(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.85, 15.15, 6.3, 13.0, 0.8, 1.65], OAK);
    k.block([0.8, 15.2, 12.6, 13.1, 1.2, 2.3], GOLD);
    for x in [4.1, 11.6] {
        // Actual two dry weather coats with sleeves and open collars.
        k.block([x - 1.4, x + 1.4, 7.3, 11.75, 2.1, 3.05], RED);
        for d in [-1., 1.] {
            k.face(
                [
                    [x + d * 1.0, 11.55, 3.06],
                    [x + d * 1.95, 11.25, 3.06],
                    [x + d * 2.65, 8.25, 3.06],
                    [x + d * 1.75, 8.10, 3.06],
                ],
                GOLD,
            );
        }
        k.face(
            [
                [x - 0.6, 11.75, 3.07],
                [x + 0.6, 11.75, 3.07],
                [x, 10.75, 3.07],
                [x, 10.75, 3.07],
            ],
            PAPER,
        );
        k.block([x - 0.1, x + 0.1, 7.35, 11.0, 3.05, 3.15], DARK);
    }
    for (x, c) in [(4.1, GREEN), (11.6, OAK)] {
        k.block([x - 2.55, x + 2.55, 1.2, 5.2, 15.05, 15.45], c);
        k.block([x - 1.0, x + 1.0, 3.2, 3.6, 15.45, 15.65], GOLD);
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
            0 => paddles(&mut k),
            1 => rack(&mut k),
            2 | 5 => chart(&mut k),
            3 => drawer(&mut k),
            4 => vessel(&mut k),
            _ => coat_rack(&mut k),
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
    fn exact_boat_club_slip_and_rack_approaches() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthBoatClub1F")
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
            34
        );
        assert!(owns(p, 16, 3));
        for (x, z) in [
            (16, 4),
            (22, 4),
            (12, 2),
            (8, 11),
            (9, 11),
            (18, 8),
            (22, 8),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
