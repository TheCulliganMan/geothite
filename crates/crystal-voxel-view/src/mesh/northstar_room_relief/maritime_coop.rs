use super::*;
const DARK: Paint = [0.15, 0.12, 0.15];
const WOOD: Paint = [0.49, 0.29, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const PAPER: Paint = [0.94, 0.86, 0.65];
const BLUE: Paint = [0.24, 0.47, 0.64];
const LAKE: Paint = [0.47, 0.72, 0.78];
const GREEN: Paint = [0.31, 0.48, 0.30];
const RED: Paint = [0.65, 0.29, 0.23];
const RECTS: [[usize; 4]; 8] = [
    [2, 2, 2, 2],
    [5, 2, 5, 2],
    [10, 2, 2, 2],
    [2, 6, 2, 2],
    [11, 6, 1, 2],
    [16, 2, 4, 2],
    [20, 2, 2, 2],
    [18, 6, 4, 2],
];
fn expected(n: usize, x: usize) -> u16 {
    match n {
        0 => 0x42,
        1 => {
            if x == 5 {
                0x43
            } else if x < 8 {
                0x44
            } else {
                0x45
            }
        }
        2 => 0x46,
        3 => 0x47,
        4 => 0x49,
        _ => 0,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthMaritimeCoop1F"
        && p.bank == "mn_shop_duluthmaritimecoop1f"
        && (p.width, p.height) == (24, 12)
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
const PANEL: Paint = [0.61, 0.39, 0.23];
const TRIM: Paint = [0.88, 0.69, 0.42];
const PLANK: Paint = [0.69, 0.46, 0.29];
fn shell_coord(x: usize, z: usize) -> bool {
    (z == 1 && (1..23).contains(&x))
        || ((x == 1 || x == 22) && (2..10).contains(&z))
        || (z == 10 && ((1..8).contains(&x) || (10..23).contains(&x)))
        || (z == 2 && [4, 13].contains(&x))
}
fn wall_id(x: usize, z: usize) -> u16 {
    if z == 2 {
        match x {
            4 => 0x43,
            13 => 1,
            _ => 0,
        }
    } else {
        0
    }
}
fn shell_source(p: &Plan) -> bool {
    source(p)
        && (0..p.height).all(|z| {
            (0..p.width).all(|x| !shell_coord(x, z) || p.cell(x, z) == Some((wall_id(x, z), b'W')))
        })
}
fn timber_rear(k: &mut Kit<'_>) {
    // Actual honey-stained cooperative frame and board-and-batten.
    // The source's rear equipment remains owner of its own footprints.
    k.block([0., 16., 0., 2.0, 4.5, 15.8], DARK);
    k.block([0., 16., 2.0, 19.3, 4.5, 15.2], PANEL);
    for y in [2.1_f32, 6.6, 11.1, 15.6] {
        k.block([0.05, 15.95, y, (y + 4.2).min(19.1), 15.2, 15.45], PLANK);
        k.block(
            [
                0.05,
                15.95,
                (y + 4.2).min(19.1),
                (y + 4.35).min(19.25),
                15.45,
                15.5,
            ],
            WOOD,
        );
    }
    for x in [0.5, 15.0] {
        k.block([x, x + 0.5, 2.0, 19.4, 15.5, 16.0], TRIM);
    }
    k.block([0., 16., 19.3, 20.55, 4.0, 15.85], WOOD);
    k.block([0., 16., 20.55, 20.95, 4.0, 15.85], TRIM);
}
fn timber_side(k: &mut Kit<'_>, west: bool) {
    let (a, b) = if west { (11.25, 16.) } else { (0., 4.75) };
    k.block([a, b, 0., 0.85, 0., 16.], DARK);
    k.block([a, b, 0.85, 4.1, 0., 16.], PANEL);
    k.block([a, b, 4.1, 4.65, 0., 16.], TRIM);
    let (i, j) = if west { (15.45, 16.) } else { (0., 0.55) };
    for z in [0.7, 8.0, 15.1] {
        k.block([i, j, 0.85, 4.1, z, z + 0.4], TRIM);
    }
}
fn timber_front(k: &mut Kit<'_>) {
    k.block([0., 16., 0., 0.8, 0., 4.8], DARK);
    k.block([0., 16., 0.8, 3.0, 0., 4.8], WOOD);
    k.block([0., 16., 3.0, 3.45, 0., 5.15], TRIM);
    k.block([1.35, 14.65, 1.0, 2.75, 4.8, 5.0], GOLD);
    k.block([1.8, 14.2, 1.3, 2.47, 5.0, 5.11], PLANK);
}
fn landing_panel(k: &mut Kit<'_>, x: usize) {
    // The real staircase sign stays immediately right of the original
    // stair, not across its walkable tile. The checkout-side top is
    // a plain wood wall instead of an oversized cabinet.
    k.block([0., 16., 0., 18.4, 0.1, 2.0], PANEL);
    k.block([0.65, 15.35, 9.6, 17.65, 2.0, 2.6], WOOD);
    k.block([1.1, 14.9, 10.05, 17.2, 2.6, 2.75], TRIM);
    if x == 13 {
        k.block([2.3, 13.7, 10.65, 16.6, 2.75, 2.92], PAPER);
        k.block([3.0, 13.0, 11.4, 15.85, 2.92, 3.05], WOOD);
        // Stepped wayfinding icon on the exact original sign.
        for i in 0..4 {
            let xx = 4.0 + i as f32 * 1.55;
            let yy = 12.1 + i as f32 * 0.73;
            k.block([xx, xx + 1.75, yy, yy + 0.6, 3.05, 3.16], GOLD);
        }
    } else {
        k.block([1.55, 14.45, 10.5, 16.75, 2.75, 2.88], PLANK);
    }
}
pub(super) fn wall(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !shell_source(p) || !shell_coord(k.plot.x, k.plot.z) {
        return false;
    }
    let start = k.mesh.solid.positions.len();
    match (k.plot.x, k.plot.z) {
        (x, 2) if [4, 13].contains(&x) => landing_panel(k, x),
        (_, 1) => timber_rear(k),
        (_, 10) => timber_front(k),
        (x, _) => timber_side(k, x == 1),
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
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
fn reels(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 13.9, 0.85, 1.65], WOOD);
    k.block([0.9, 7.1, 7.7, 11.3, 1.65, 2.3], BLUE);
    k.face(
        [
            [2., 8.0, 2.32],
            [4.2, 8.0, 2.32],
            [6.2, 10.6, 2.32],
            [4.3, 10.6, 2.32],
        ],
        PAPER,
    );
    for (x, c) in [(9.7, GOLD), (13.3, BLUE)] {
        k.ring(
            [x, 4.2],
            &[
                (1.5, 6.3, DARK),
                (1.5, 6.6, GOLD),
                (1.0, 6.6, c),
                (1.0, 8.8, c),
                (1.5, 8.8, GOLD),
                (1.5, 9.1, GOLD),
                (0., 9.1, GOLD),
            ],
        );
        k.block([x - 0.15, x + 0.15, 9.1, 10.2, 4.05, 4.35], DARK);
        k.block([x, x + 1.2, 10.1, 10.32, 4.05, 4.35], GOLD);
    }
}
fn back_counter(k: &mut Kit<'_>) {
    // Exact long counter back and warm timber ledge, to right of
    // the real checkout counter; no coverage of the interactive
    // checkout square or the two aisle counter cells.
    k.block([0.35, 15.65, 0., 0.65, 0.8, 15.2], DARK);
    k.block([0.55, 15.45, 0.65, 6.1, 1.0, 14.9], WOOD);
    k.block([0.35, 15.65, 6.1, 6.65, 0.6, 15.4], GOLD);
    k.block([0.6, 15.4, 6.65, 14.2, 0.7, 1.65], WOOD);
    for i in 0..5 {
        let x = 0.65 + i as f32 * 3.0;
        k.block([x, x + 2.75, 1.3, 5.4, 14.9, 15.2], DARK);
        k.block([x + 0.14, x + 2.61, 1.55, 5.15, 15.2, 15.42], GOLD);
        k.block([x + 0.95, x + 1.83, 3.1, 3.3, 15.42, 15.59], WOOD);
    }
}
fn crate_on(k: &mut Kit<'_>, y: f32) {
    k.block([0.7, 15.3, y, y + 0.45, 0.8, 15.2], DARK);
    k.block([0.9, 15.1, y + 0.45, y + 5.3, 1.0, 15.0], WOOD);
    for a in [0.7, 14.7] {
        k.block([a, a + 0.6, y + 0.45, y + 5.4, 0.8, 15.2], GOLD);
    }
    for b in [0.8, 14.7] {
        k.block([0.7, 15.3, y + 0.7, y + 1.15, b, b + 0.45], GOLD);
        k.block([0.7, 15.3, y + 4.85, y + 5.4, b, b + 0.45], GOLD);
    }
    k.block([5.4, 10.6, y + 2.5, y + 4.15, 15.0, 15.3], PAPER);
    k.block([6.25, 9.75, y + 3.05, y + 3.35, 15.3, 15.38], WOOD);
    for z in [4.5, 8.0, 11.5] {
        k.block([1.15, 14.85, y + 5.3, y + 5.4, z, z + 0.13], GOLD);
    }
}
fn crate_stack(k: &mut Kit<'_>) {
    cabinet(k);
    crate_on(k, 6.3);
}
fn toolchest(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([2.5, 13.5, 6.3, 10.1, 3.1, 11.8], RED);
    k.block([2.25, 13.75, 10.1, 10.52, 2.85, 12.05], GOLD);
    for x in [5.0, 11.0] {
        k.block([x - 0.25, x + 0.25, 8.1, 10.0, 11.8, 12.14], GOLD);
    }
    k.block([6.4, 9.6, 10.52, 10.95, 6.9, 8.2], DARK);
}
fn lending_rack(k: &mut Kit<'_>) {
    // Native two rows of tan tackle boxes. Individual boxes with
    // visible hardware on the real open timber shelves.
    k.block([0.55, 15.45, 0., 0.65, 0.8, 15.2], DARK);
    for x in [0.75, 7.8, 14.95] {
        k.block([x, x + 0.32, 0.65, 11.7, 1.0, 14.8], WOOD);
    }
    k.block([0.9, 15.1, 0.65, 11.7, 0.9, 1.7], WOOD);
    for y in [1.1, 6.2] {
        k.block([0.65, 15.35, y, y + 0.45, 1.3, 15.1], GOLD);
        for i in 0..8 {
            let x = 1.0 + i as f32 * 1.77;
            k.block([x, x + 1.53, y + 0.45, y + 3.85, 3.1, 14.6], WOOD);
            k.block([x - 0.07, x + 1.60, y + 3.85, y + 4.2, 2.9, 14.8], GOLD);
            k.block([x + 0.52, x + 1.02, y + 2.3, y + 2.63, 14.6, 14.85], GOLD);
            k.block(
                [x + 0.52, x + 1.02, y + 2.63, y + 2.75, 14.85, 14.95],
                PAPER,
            );
        }
    }
    k.block([0.4, 15.6, 11.7, 12.2, 0.55, 15.45], GOLD);
}
fn info(k: &mut Kit<'_>) {
    for x in [1., 15.] {
        for z in [1., 15.] {
            k.block([x - 0.33, x + 0.33, 0., 4.6, z - 0.33, z + 0.33], WOOD);
        }
    }
    k.block([0.45, 15.55, 4.6, 5.1, 0.45, 15.55], WOOD);
    k.block([0.7, 15.3, 5.1, 5.5, 0.7, 15.3], GOLD);
    k.block([0.8, 15.2, 5.5, 7.95, 0.85, 1.65], WOOD);
    let y = |z: f32| 5.55 + (15.2 - z) * 2.4 / 14.2;
    let p = |x: f32, z: f32, d: f32| [x, y(z) + d, z];
    k.face(
        [
            p(0.7, 15.2, 0.),
            p(15.3, 15.2, 0.),
            p(15.3, 1.0, 0.),
            p(0.7, 1.0, 0.),
        ],
        BLUE,
    );
    for x in [1.7, 10.2] {
        k.face(
            [
                p(x, 8.4, 0.035),
                p(x + 4.1, 8.4, 0.035),
                p(x + 4.1, 2.6, 0.035),
                p(x, 2.6, 0.035),
            ],
            PAPER,
        );
        for z in [4.0, 5.1, 6.2, 7.3] {
            k.face(
                [
                    p(x + 0.35, z + 0.13, 0.055),
                    p(x + 3.75, z + 0.13, 0.055),
                    p(x + 3.75, z, 0.055),
                    p(x + 0.35, z, 0.055),
                ],
                BLUE,
            );
        }
    }
}
fn gear(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([1.0, 15.0, 6.3, 12.8, 0.9, 1.7], WOOD);
    k.block([0.8, 15.2, 12.4, 12.9, 1.3, 2.3], GOLD);
    for x in [2.6, 6.15, 9.7, 13.25] {
        k.block([x - 0.92, x + 0.92, 7.3, 11.4, 2.0, 3.0], RED);
        for d in [-1., 1.] {
            k.face(
                [
                    [x + d * 0.7, 11.2, 3.05],
                    [x + d * 1.25, 11.0, 3.05],
                    [x + d * 1.68, 8.1, 3.05],
                    [x + d * 1.0, 8.0, 3.05],
                ],
                GOLD,
            );
        }
        k.face(
            [
                [x - 0.44, 11.4, 3.08],
                [x + 0.44, 11.4, 3.08],
                [x, 10.45, 3.08],
                [x, 10.45, 3.08],
            ],
            PAPER,
        );
    }
    for (x, c) in [(2.6, GREEN), (6.15, WOOD), (9.7, GREEN), (13.25, WOOD)] {
        k.block([x - 1.35, x + 1.35, 1.2, 5.2, 15.05, 15.45], c);
        k.block([x - 0.55, x + 0.55, 3.2, 3.6, 15.45, 15.65], GOLD);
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
            0 => reels(&mut k),
            1 => back_counter(&mut k),
            2 | 3 => crate_stack(&mut k),
            4 => toolchest(&mut k),
            5 => lending_rack(&mut k),
            6 => info(&mut k),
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
    fn exact_maritime_gear_exchange_keeps_checkout_and_stairs() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthMaritimeCoop1F")
            .unwrap();
        assert!(source(p));
        assert!(shell_source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| shell_coord(x, z))
                .count(),
            60
        );
        assert!(
            !shell_coord(8, 10)
                && !shell_coord(9, 10)
                && !shell_coord(8, 11)
                && !shell_coord(9, 11)
                && !shell_coord(12, 2)
                && !shell_coord(4, 3)
        );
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
            (20, 4),
            (8, 11),
            (9, 11),
            (12, 2),
            (4, 3),
            (4, 4),
            (4, 5),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
