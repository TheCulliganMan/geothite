use super::*;
const DARK: Paint = [0.12, 0.11, 0.14];
const WOOD: Paint = [0.42, 0.25, 0.17];
const GOLD: Paint = [0.79, 0.54, 0.30];
const PAPER: Paint = [0.92, 0.85, 0.65];
const BLUE: Paint = [0.23, 0.36, 0.54];
const INDIGO: Paint = [0.24, 0.25, 0.40];
const RED: Paint = [0.65, 0.28, 0.25];
const RECTS: [[usize; 4]; 10] = [
    [2, 2, 4, 2],
    [8, 2, 2, 2],
    [2, 4, 2, 4],
    [8, 4, 4, 2],
    [5, 7, 2, 2],
    [12, 6, 1, 2],
    [16, 2, 4, 2],
    [22, 2, 2, 2],
    [16, 6, 2, 2],
    [20, 6, 4, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => {
            if x < 4 {
                4
            } else {
                0x41
            }
        }
        1 => 0x42,
        2 => {
            if z < 6 {
                0x1a
            } else {
                0x47
            }
        }
        3 => {
            if x < 10 {
                0x44
            } else {
                0x45
            }
        }
        4 => match (x, z) {
            (5, 7) => 1,
            (6, 7) => 2,
            (5, 8) => 0x0c,
            _ => 0x0d,
        },
        5 => 6,
        _ => 0x0a,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthReadingHall1F"
        && p.bank == "mn_home_house_duluthreadinghall1f"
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.63, 0.40, 0.24]);
    true
}
const SILL: Paint = [0.49, 0.46, 0.35];
const PALE: Paint = [0.83, 0.77, 0.60];
const PANEL: Paint = [0.64, 0.61, 0.48];
fn shell_coord(x: usize, z: usize) -> bool {
    (z == 1 && (1..25).contains(&x))
        || ((x == 1 || x == 24) && (2..10).contains(&z))
        || (z == 10 && ((1..8).contains(&x) || (10..25).contains(&x)))
        || (z == 2 && [6, 10, 11].contains(&x))
}
fn wall_id(x: usize, z: usize) -> u16 {
    if z == 2 {
        match x {
            10 | 11 => 5,
            6 => 0x0e,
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
    // The original library uses the patterned limestone-and-cream frame,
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
    // The original reading hall carries lavender skyline panes between
    // tall record shelves. No generic marine scene; no extra sign.
    k.block([0., 16., 0., 18.4, 0.1, 2.2], PANEL);
    k.block([0.65, 15.35, 9.3, 17.6, 2.2, 2.85], WOOD);
    k.block([1.15, 14.85, 9.8, 17.15, 2.85, 3.03], INDIGO);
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
pub(super) fn shell(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !shell_source(p) || !shell_coord(k.plot.x, k.plot.z) {
        return false;
    }
    let start = k.mesh.solid.positions.len();
    match (k.plot.x, k.plot.z) {
        (x, 2) if [6, 10, 11].contains(&x) => archive_glazing(k),
        (_, 1) => bulkhead(k),
        (_, 10) => front_return(k),
        (x, _) => side_return(k, x == 1),
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
fn books(k: &mut Kit<'_>, x0: f32, x1: f32, y: f32, z: f32, count: usize) {
    let w = (x1 - x0) / count as f32;
    for i in 0..count {
        let x = x0 + w * i as f32;
        let h = 2.55 - (i % 3) as f32 * 0.31;
        let col = [INDIGO, BLUE, RED, WOOD][i % 4];
        k.block([x + 0.075, x + w - 0.10, y, y + h, z, z + 0.9], col);
        k.block(
            [
                x + 0.11,
                x + w - 0.14,
                y + h - 0.35,
                y + h - 0.17,
                z + 0.9,
                z + 0.98,
            ],
            PAPER,
        );
        if i % 3 == 0 {
            k.block(
                [x + 0.11, x + w - 0.14, y + 0.3, y + 0.44, z + 0.9, z + 0.98],
                GOLD,
            );
        }
    }
}
fn bookcase(k: &mut Kit<'_>, wide: bool) {
    k.block([0.35, 15.65, 0., 0.6, 0.7, 15.3], DARK);
    // Hollow compartments, baseboard, thick top cornice and real lips.
    for x in [0.65, 7.8, 15.0] {
        k.block([x, x + 0.35, 0.6, 9.4, 0.9, 14.9], WOOD);
    }
    k.block([0.9, 15.1, 0.6, 9.4, 0.9, 1.6], WOOD);
    for y in [1.1, 4.45, 7.8] {
        k.block([0.7, 15.3, y, y + 0.35, 1.25, 15.0], GOLD);
    }
    let n = if wide { 10 } else { 6 };
    for (a, b) in [(1.1, 7.6), (8.35, 14.8)] {
        for y in [1.45, 4.8, 8.15] {
            books(k, a, b, y, 12.95, n);
        }
    }
    k.block([0.4, 15.6, 10.9, 11.45, 0.55, 15.45], GOLD);
    for x in [0.7, 7.75, 15.0] {
        k.block([x, x + 0.35, 9.4, 10.9, 0.9, 14.9], WOOD);
    }
}
fn rear_books(k: &mut Kit<'_>) {
    bookcase(k, true);
    // Actual old wall open volume above the records at the west side.
    k.block([1.0, 4.7, 11.45, 13.5, 1.15, 1.75], GOLD);
    for (x, x2) in [(1.15, 2.8), (2.85, 4.55)] {
        k.block([x, x2, 11.6, 13.35, 1.75, 1.86], PAPER);
        for y in [11.95, 12.45, 12.95] {
            k.block([x + 0.18, x2 - 0.18, y, y + 0.10, 1.86, 1.91], WOOD);
        }
    }
}
fn rope_books(k: &mut Kit<'_>) {
    bookcase(k, false);
    for x in [4.0, 7.3, 10.6] {
        k.face(
            [
                [x - 0.14, 11.45, 2.0],
                [x + 0.14, 11.45, 2.0],
                [x + 0.72, 14.0, 2.0],
                [x + 0.50, 14.0, 2.0],
            ],
            GOLD,
        );
        k.face(
            [
                [x - 0.14, 11.45, 2.02],
                [x + 0.14, 11.45, 2.02],
                [x - 0.50, 14.0, 2.02],
                [x - 0.72, 14.0, 2.02],
            ],
            PAPER,
        );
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
fn folio(k: &mut Kit<'_>, x: f32, z: f32, w: f32, h: f32) {
    k.block([x, x + w, 5.5, 5.77, z, z + h], BLUE);
    k.block(
        [x + 0.15, x + w - 0.15, 5.77, 5.93, z + 0.20, z + h - 0.20],
        PAPER,
    );
    for j in 0..4 {
        let b = z + h * (j as f32 + 1.) / 5.;
        k.block([x + 0.32, x + w - 0.32, 5.93, 5.97, b, b + 0.12], WOOD);
    }
}
fn reading_table(k: &mut Kit<'_>) {
    table(k);
    folio(k, 1.9, 1.8, 5.5, 9.6);
    folio(k, 8.6, 1.8, 5.5, 9.6);
}
fn study_desk(k: &mut Kit<'_>) {
    table(k);
    for (x, z) in [(1.9, 9.1), (8.35, 9.1), (8.35, 1.6)] {
        folio(k, x, z, 5.5, 4.7);
    }
    k.ring(
        [4.0, 3.8],
        &[
            (1.4, 5.5, DARK),
            (1.4, 5.75, GOLD),
            (0.35, 5.8, GOLD),
            (0.35, 8.65, GOLD),
            (1.8, 8.65, GOLD),
            (0.95, 10.25, PAPER),
            (0., 10.25, PAPER),
        ],
    );
}
fn drawers(k: &mut Kit<'_>, single: bool) {
    k.block([0.65, 15.35, 0., 0.6, 0.7, 15.3], DARK);
    k.block([0.85, 15.15, 0.6, 5.8, 0.95, 15.05], WOOD);
    k.block([0.45, 15.55, 5.8, 6.3, 0.55, 15.45], GOLD);
    for z in [1.25, 8.2] {
        k.block([1.1, 7.2, 1.1, 5.2, z, z + 5.6], DARK);
        for y in [1.4, 3.5] {
            books(k, 1.3, 7.0, y, z + 4.65, 5);
            k.block([1.0, 7.3, y - 0.3, y - 0.08, z, z + 5.7], GOLD);
        }
        k.block([8.0, 14.8, 1.1, 5.2, z, z + 5.6], WOOD);
        for y in [1.5, 3.5] {
            k.block([8.2, 14.55, y, y + 1.4, z + 5.6, z + 5.83], GOLD);
            k.block([10.2, 12.55, y + 0.5, y + 0.8, z + 5.83, z + 6.02], DARK);
        }
    }
    if single {
        k.ring(
            [8., 5.],
            &[
                (2.7, 6.3, BLUE),
                (2.3, 6.7, BLUE),
                (1.34, 6.9, GOLD),
                (1.3, 7.4, PAPER),
                (0., 7.4, PAPER),
            ],
        );
    }
}
fn append_shelf(k: &mut Kit<'_>) {
    bookcase(k, true);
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
            0 => rear_books(&mut k),
            1 => rope_books(&mut k),
            2 | 3 | 6 => append_shelf(&mut k),
            4 => study_desk(&mut k),
            5 => drawers(&mut k, true),
            7 => reading_table(&mut k),
            _ => drawers(&mut k, false),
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
    fn exact_reading_hall_lending_rows_and_access() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthReadingHall1F")
            .unwrap();
        assert!(source(p));
        assert!(shell_source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| shell_coord(x, z))
                .count(),
            65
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
            58
        );
        assert!(owns(p, 16, 3));
        for (x, z) in [
            (16, 4),
            (22, 4),
            (12, 2),
            (8, 11),
            (9, 11),
            (17, 8),
            (20, 8),
            (5, 9),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
