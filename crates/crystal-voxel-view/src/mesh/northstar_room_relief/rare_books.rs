use super::*;
const DARK: Paint = [0.14, 0.12, 0.16];
const WOOD: Paint = [0.42, 0.25, 0.17];
const GOLD: Paint = [0.79, 0.54, 0.30];
const PAPER: Paint = [0.92, 0.85, 0.65];
const BLUE: Paint = [0.23, 0.36, 0.54];
const INDIGO: Paint = [0.24, 0.25, 0.40];
const RED: Paint = [0.65, 0.28, 0.25];
const GREEN: Paint = [0.25, 0.44, 0.33];
const RECTS: [[usize; 4]; 9] = [
    [6, 2, 4, 2],
    [8, 4, 2, 2],
    [12, 4, 1, 2],
    [6, 6, 4, 2],
    [11, 7, 2, 2],
    [2, 8, 1, 2],
    [2, 12, 4, 2],
    [10, 12, 2, 2],
    [6, 14, 4, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => {
            if x < 8 {
                4
            } else {
                0x41
            }
        }
        1 => 0x45,
        2 => 6,
        3 => {
            if x < 8 {
                0x1a
            } else {
                0x48
            }
        }
        4 => match (x, z) {
            (11, 7) => 1,
            (12, 7) => 2,
            (11, 8) => 0x0c,
            _ => 0x0d,
        },
        5 => 0x49,
        _ => 0x0a,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthReadingHall2F"
        && p.bank == "mn_home_house_duluthreadinghall2f"
        && (p.width, p.height) == (16, 20)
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
fn case_shell(k: &mut Kit<'_>, top: f32) {
    k.block([0.35, 15.65, 0., 0.6, 0.7, 15.3], DARK);
    k.block([0.9, 15.1, 0.6, top, 0.9, 1.7], WOOD);
    for x in [0.65, 7.8, 15.0] {
        k.block([x, x + 0.35, 0.6, top, 0.9, 14.9], WOOD);
    }
    k.block([0.4, 15.6, top, top + 0.45, 0.55, 15.45], GOLD);
}
fn books(k: &mut Kit<'_>, a: f32, b: f32, y: f32, n: usize) {
    k.block([a - 0.1, b + 0.1, y - 0.38, y - 0.10, 1.4, 14.95], GOLD);
    let w = (b - a) / n as f32;
    for i in 0..n {
        let x = a + w * i as f32;
        let h = 2.7 - (i % 4) as f32 * 0.28;
        k.block(
            [x + 0.075, x + w - 0.1, y, y + h, 12.9, 14.55],
            [BLUE, INDIGO, RED, GREEN][i % 4],
        );
        k.block(
            [
                x + 0.12,
                x + w - 0.15,
                y + h - 0.42,
                y + h - 0.23,
                14.55,
                14.63,
            ],
            PAPER,
        );
    }
}
fn drawer(k: &mut Kit<'_>, a: f32, b: f32, y: f32) {
    k.block([a, b, y, y + 1.55, 1.7, 14.78], WOOD);
    k.block([a + 0.14, b - 0.14, y + 0.13, y + 1.42, 14.78, 15.01], GOLD);
    let x = (a + b) * 0.5;
    k.block([x - 0.8, x + 0.8, y + 0.68, y + 0.95, 15.01, 15.24], DARK);
}
fn rear(k: &mut Kit<'_>) {
    case_shell(k, 12.6);
    for (a, b) in [(1.0, 7.65), (8.35, 14.9)] {
        drawer(k, a, b, 1.0);
        for y in [3.5, 6.6, 9.7] {
            books(k, a, b, y, 7);
        }
    }
}
fn shelf(k: &mut Kit<'_>) {
    case_shell(k, 10.3);
    for (a, b) in [(1.0, 7.65), (8.35, 14.9)] {
        drawer(k, a, b, 1.0);
        books(k, a, b, 3.65, 5);
        books(k, a, b, 6.8, 5);
    }
}
fn side(k: &mut Kit<'_>) {
    case_shell(k, 8.0);
    books(k, 1.1, 7.65, 4.75, 3);
    books(k, 8.35, 14.9, 4.75, 3);
    drawer(k, 1.0, 7.65, 1.2);
    drawer(k, 8.35, 14.9, 1.2);
}
fn study_bank(k: &mut Kit<'_>) {
    case_shell(k, 11.2);
    for (a, b) in [(1.0, 7.65), (8.35, 14.9)] {
        drawer(k, a, b, 1.0);
        books(k, a, b, 3.55, 7);
        books(k, a, b, 6.65, 7);
    }
    // Actual rear reading lantern pair and upper wood rail.
    for x in [4.1, 11.9] {
        k.ring(
            [x, 3.0],
            &[
                (1.25, 11.65, DARK),
                (1.25, 11.9, GOLD),
                (0.9, 12.2, GOLD),
                (0.85, 13.6, PAPER),
                (1.05, 13.8, GOLD),
                (0., 13.8, GOLD),
            ],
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
fn reading_desk(k: &mut Kit<'_>) {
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
fn catalog(k: &mut Kit<'_>) {
    case_shell(k, 8.4);
    // The original wider cabinet has lower stacked ledgers and
    // upper books beside catalog drawers, rather than more tall shelves.
    drawer(k, 1.0, 7.65, 5.8);
    drawer(k, 8.35, 14.9, 1.1);
    books(k, 8.35, 14.9, 5.4, 5);
    for i in 0..4 {
        let y = 1.1 + i as f32 * 0.75;
        k.block(
            [1.1, 7.5, y, y + 0.6, 9.7, 14.6],
            if i % 2 == 0 { BLUE } else { PAPER },
        );
    }
}
fn folio_bench(k: &mut Kit<'_>) {
    table(k);
    for x in [1.2, 4.65, 8.1, 11.55] {
        folio(k, x, 2.0, 3.05, 8.7);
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
            0 => rear(&mut k),
            1 | 7 => shelf(&mut k),
            2 | 5 => side(&mut k),
            3 => study_bank(&mut k),
            4 => reading_desk(&mut k),
            6 => catalog(&mut k),
            _ => folio_bench(&mut k),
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
    fn exact_rare_field_study_and_read_paths() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthReadingHall2F")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            48
        );
        assert!(owns(p, 2, 13));
        for (x, z) in [
            (2, 14),
            (10, 14),
            (2, 2),
            (3, 2),
            (6, 12),
            (9, 13),
            (11, 9),
            (2, 16),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
