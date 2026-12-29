use super::*;
const DARK: Paint = [0.16, 0.14, 0.20];
const WOOD: Paint = [0.48, 0.27, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const BLUE: Paint = [0.29, 0.57, 0.71];
const CREAM: Paint = [0.95, 0.87, 0.66];
const RED: Paint = [0.66, 0.29, 0.24];
const CLAY: Paint = [0.72, 0.41, 0.28];
const GREEN: Paint = [0.32, 0.52, 0.34];
const BRICK: Paint = [0.51, 0.25, 0.17];
const RECTS: [[usize; 4]; 5] = [
    [2, 2, 2, 2],
    [4, 2, 2, 2],
    [6, 2, 2, 2],
    [2, 8, 2, 2],
    [7, 7, 2, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => 4,
        1 | 2 => 0x1f,
        3 => 0x46,
        _ => match (x, z) {
            (7, 7) => 1,
            (8, 7) => 2,
            (7, 8) => 0x0c,
            _ => 0x0d,
        },
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthPotteryHouse"
        && p.bank == "mn_home_house_duluthpotteryhouse"
        && (p.width, p.height) == (12, 12)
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
fn vase(k: &mut Kit<'_>, x: f32, z: f32, y: f32, r: f32, c: Paint) {
    k.ring(
        [x, z],
        &[
            (r * 0.6, y, DARK),
            (r * 0.9, y + 0.38, c),
            (r, y + 1.4, c),
            (r * 0.93, y + 2.65, c),
            (r * 0.54, y + 3.25, c),
            (r * 0.53, y + 3.85, c),
            (r * 0.66, y + 4.05, CREAM),
            (r * 0.45, y + 4.05, c),
            (r * 0.39, y + 3.65, DARK),
            (0., y + 3.65, DARK),
        ],
    );
}
fn bowl(k: &mut Kit<'_>, x: f32, z: f32, y: f32, r: f32, c: Paint) {
    k.ring(
        [x, z],
        &[
            (r * 0.46, y, c),
            (r * 0.58, y + 0.28, c),
            (r * 0.82, y + 0.85, c),
            (r, y + 1.58, c),
            (r, y + 1.8, CREAM),
            (r * 0.82, y + 1.8, c),
            (r * 0.72, y + 1.05, c),
            (r * 0.46, y + 0.42, c),
            (0., y + 0.42, c),
        ],
    );
}
fn cabinet(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.6, 0.7, 15.3], DARK);
    k.block([0.85, 15.15, 0.6, 5.8, 0.95, 15.05], WOOD);
    k.block([0.45, 15.55, 5.8, 6.3, 0.55, 15.45], GOLD);
    for x in [1.2, 8.3] {
        k.block([x, x + 6.5, 1.1, 5.25, 15.05, 15.4], GOLD);
        k.block([x + 0.3, x + 6.2, 1.4, 4.85, 15.4, 15.5], WOOD);
        k.block([x + 2., x + 4.5, 3.1, 3.45, 15.5, 15.7], DARK);
    }
}
fn display(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 13.7, 0.8, 1.65], WOOD);
    for x in [0.75, 14.5] {
        k.block([x, x + 0.75, 6.3, 13.7, 1.65, 12.5], WOOD);
    }
    k.block([0.8, 15.2, 10.8, 11.25, 1.65, 12.5], GOLD);
    vase(k, 4.5, 6.0, 6.3, 2.2, BLUE);
    bowl(k, 11.4, 6.0, 6.3, 2.65, CREAM);
    bowl(k, 4.3, 6.0, 11.25, 2.6, GREEN);
    bowl(k, 11.45, 6.0, 11.25, 2.5, BLUE);
}
fn glaze_store(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.9, 15.1, 6.3, 14.2, 0.9, 13.7], RED);
    for y in [6.55, 10.35] {
        k.block([1.3, 14.7, y, y + 3.5, 13.7, 14.05], GOLD);
        k.block([1.6, 14.4, y + 0.35, y + 3.15, 14.05, 14.2], RED);
        k.block([11.4, 13.5, y + 1.2, y + 1.55, 14.2, 14.48], DARK);
    }
    for (x, c) in [(4.1, CREAM), (11.7, BLUE)] {
        bowl(k, x, 6.5, 14.2, 2.45, c);
    }
}
fn kiln(k: &mut Kit<'_>) {
    // Original actual glowing brick furnace: a recessed dark cavity, arched lintel,
    // courses of clay firebrick and an independent interior flame.
    k.block([0.45, 15.55, 0., 1.2, 0.55, 15.45], BRICK);
    k.block([1.0, 15.0, 1.2, 10.8, 0.9, 3.8], DARK);
    k.block([1.15, 14.85, 1.2, 2.0, 3.8, 14.8], BRICK);
    for (a, b) in [(1.0, 3.6), (12.4, 15.0)] {
        k.block([a, b, 2.0, 11.35, 0.9, 14.7], BRICK);
        for i in 0..5 {
            let y = 2.1 + i as f32 * 1.76;
            k.block(
                [a + 0.12, b - 0.12, y, y + 1.52, 14.7, 15.05],
                if i % 2 == 0 { CLAY } else { BRICK },
            );
        }
    }
    k.block([3.6, 12.4, 8.3, 11.35, 1.2, 14.7], BRICK);
    for i in 0..5 {
        let x = 3.7 + i as f32 * 1.72;
        let top = 8.6 + (2 - (i as i32 - 2).abs()) as f32 * 0.47;
        k.block([x, x + 1.55, 8.25, top, 14.7, 15.05], CLAY);
    }
    k.block([1.0, 15.0, 11.35, 12.2, 0.6, 15.2], GOLD);
    k.block([1.5, 14.5, 12.2, 13.2, 0.9, 14.9], BRICK);
    // Narrow vent and pots already drawn above the kiln.
    k.block([6.1, 9.9, 13.2, 14.3, 1.0, 4.0], DARK);
    for (x, c) in [(3.7, CLAY), (12.2, BLUE)] {
        k.ring(
            [x, 7.0],
            &[
                (1.3, 13.2, c),
                (1.9, 13.45, c),
                (1.9, 14.25, c),
                (1.48, 14.5, c),
                (0., 14.5, DARK),
            ],
        );
    }
    k.block([4.2, 11.8, 2.0, 2.6, 7.6, 13.0], DARK);
    for (x, h) in [(5.45, 5.2), (8.0, 7.1), (10.55, 5.6)] {
        k.face(
            [
                [x - 1.2, 2.6, 12.2],
                [x + 1.2, 2.6, 12.2],
                [x + 0.1, h, 11.9],
                [x + 0.1, h, 11.9],
            ],
            [0.94, 0.31, 0.08],
        );
        k.face(
            [
                [x - 0.55, 2.6, 12.24],
                [x + 0.55, 2.6, 12.24],
                [x, h - 1.15, 12.0],
                [x, h - 1.15, 12.0],
            ],
            [1., 0.73, 0.20],
        );
    }
}
fn lower(k: &mut Kit<'_>) {
    cabinet(k);
    bowl(k, 4.2, 5.7, 6.3, 2.75, RED);
    vase(k, 11.6, 5.7, 6.3, 2.35, GOLD);
}
fn pottery_table(k: &mut Kit<'_>) {
    for x in [1., 15.] {
        for z in [1., 15.] {
            k.block([x - 0.4, x + 0.4, 0., 4.6, z - 0.4, z + 0.4], WOOD);
        }
    }
    k.block([0.45, 15.55, 4.6, 5.1, 0.45, 15.55], WOOD);
    k.block([0.7, 15.3, 5.1, 5.5, 0.7, 15.3], CREAM);
    vase(k, 4.1, 4.5, 5.5, 2.35, BLUE);
    bowl(k, 11.65, 11.15, 5.5, 2.8, BLUE);
    k.ring(
        [11.55, 4.25],
        &[
            (2.25, 5.5, CLAY),
            (2.45, 5.83, CLAY),
            (2.3, 6.25, CREAM),
            (1.7, 6.3, CLAY),
            (1.35, 6.0, CLAY),
            (0., 6.0, CLAY),
        ],
    );
    // Original sculpting tools, separate from the unlabeled vessel.
    for (x, c) in [(3.0, GOLD), (5.1, WOOD)] {
        k.block([x, x + 0.45, 5.5, 5.85, 8.4, 13.5], c);
        k.block([x - 0.37, x + 0.8, 5.5, 5.98, 12.85, 14.1], CLAY);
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
            0 => display(&mut k),
            1 => glaze_store(&mut k),
            2 => kiln(&mut k),
            3 => lower(&mut k),
            _ => pottery_table(&mut k),
        };
        k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        let end = k.mesh.solid.positions.len();
        k.mesh.solid.cutaway_ranges.push(start..end);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_pottery_kiln_and_warp_flow() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthPotteryHouse")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            20
        );
        for (x, z) in [
            (6, 11),
            (7, 11),
            (9, 2),
            (6, 4),
            (7, 4),
            (7, 6),
            (8, 6),
            (7, 9),
            (8, 9),
            (4, 8),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
