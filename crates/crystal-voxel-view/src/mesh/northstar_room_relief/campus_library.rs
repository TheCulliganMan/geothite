use super::*;
const OAK: Paint = [0.305, 0.125, 0.048];
const DARK: Paint = [0.13, 0.075, 0.045];
const GOLD: Paint = [0.73, 0.48, 0.22];
const PAPER: Paint = [0.91, 0.83, 0.60];
const BLUE: Paint = [0.16, 0.43, 0.58];
const GREEN: Paint = [0.24, 0.49, 0.31];
const STEEL: Paint = [0.44, 0.51, 0.52];
const RECTS: [[usize; 4]; 6] = [
    [6, 4, 2, 2],
    [2, 6, 2, 2],
    [10, 6, 2, 2],
    [14, 2, 4, 2],
    [18, 2, 2, 2],
    [16, 6, 2, 2],
];
fn source(p: &Plan) -> bool {
    p.map == "MnStCloudCampusLibrary"
        && p.bank == "facility"
        && (p.width, p.height) == (22, 10)
        && RECTS.iter().all(|&[x, z, w, h]| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((0x02, b'D'))))
        })
}
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS
            .iter()
            .any(|&[a, b, w, h]| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}
pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !owns(p, k.plot.x, k.plot.z) && !(k.plot.role == b'S' && source(p)) {
        return false;
    }
    k.block([0., 16., 0., 0.08, 0., 16.], OAK);
    true
}
pub(super) fn wall(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !source(p) || k.plot.role != b'W' {
        return false;
    }
    if k.plot.x >= 20 {
        return true;
    }
    let h = if k.plot.z == 0 { 30.4 } else { 25.2 };
    k.block([0., 16., 0., h, 0., 15.24], OAK);
    k.block([0., 16., h - 0.85, h, 0., 16.], GOLD);
    if k.plot.z == 1 {
        // Native source already has distinctive clock, books and golden
        // arched windows in its rear wall. Keep the exact original picture
        // within deep walnut architecture rather than replacing with filler.
        k.block([0.55, 15.45, 3.5, 22.8, 15.24, 15.52], DARK);
        k.block([0.8, 15.2, 3.75, 22.55, 15.52, 15.7], GOLD);
        if (6..8).contains(&k.plot.x) {
            // The clock is one round face spanning both source halves.
            k.block([1.1, 14.9, 4., 22.3, 15.7, 15.77], OAK);
            let left = k.plot.x == 6;
            for j in -7_i32..=7 {
                let w = (59. - (j * j) as f32).sqrt();
                let (a, b) = if left { (16. - w, 16.) } else { (0., w) };
                let y = 13. + j as f32;
                k.block([a, b, y, y + 1., 15.77, 15.87], PAPER);
            }
            if left {
                k.block([15.35, 16., 13., 19.5, 15.87, 15.96], DARK);
            } else {
                k.block([0., 4.75, 13., 13.74, 15.87, 15.96], DARK);
            }
        } else {
            k.front([1.15, 14.85, 4.1, 22.2, 15.71]);
        }
        k.block([0.45, 15.55, 2.6, 3.45, 15.24, 15.95], GOLD);
    }
    true
}
fn desk(k: &mut Kit<'_>) {
    for x in [0.9, 13.8] {
        for z in [1.25, 13.] {
            k.block([x, x + 1.15, 0., 5.6, z, z + 1.05], OAK);
        }
    }
    k.block([0.6, 15.4, 5.6, 6.15, 0.85, 15.15], OAK);
    k.block([0.35, 15.65, 6.15, 6.52, 0.6, 15.4], OAK);
    k.block([0.89, 15.11, 6.52, 6.61, 1.13, 14.87], GOLD);
    k.block([1.03, 14.97, 6.61, 6.7, 1.29, 14.71], [0.035, 0.185, 0.152]);
    for x in [1.6, 8.6] {
        k.block([x, x + 5.7, 4.7, 5.65, 14.9, 15.15], DARK);
        k.block([x + 0.2, x + 5.5, 4.9, 5.45, 15.15, 15.29], OAK);
    }
}
fn book(k: &mut Kit<'_>, x: f32, z: f32, s: f32) {
    let h = 6.7;
    k.block(
        [
            x - 2.25 * s,
            x + 2.25 * s,
            h,
            h + 0.24,
            z - 2.15 * s,
            z + 2.15 * s,
        ],
        DARK,
    );
    for side in [-1., 1.] {
        let p = |a: f32, b: f32, d: f32| [x + side * a * s, h + 0.24 + 0.17 * a * s + d, z + b * s];
        let mut q = [
            p(0.08, -2., 0.),
            p(0.08, 2., 0.),
            p(2.1, 2., 0.),
            p(2.1, -2., 0.),
        ];
        if side < 0. {
            q.reverse();
        }
        k.face(q, PAPER);
        for i in 0..5 {
            let z = -1.52 + i as f32 * 0.65;
            let mut q = [
                p(0.29, z, 0.05),
                p(0.29, z + 0.09, 0.05),
                p(1.82, z + 0.09, 0.05),
                p(1.82, z, 0.05),
            ];
            if side < 0. {
                q.reverse();
            }
            k.face(q, OAK);
        }
    }
}
fn atlas(k: &mut Kit<'_>) {
    desk(k);
    k.block([1.4, 10.1, 6.7, 6.98, 2.2, 12.0], DARK);
    k.block([1.65, 9.85, 6.98, 7.06, 2.45, 11.75], PAPER);
    let map = [
        [2.15, 4.4],
        [4.1, 2.9],
        [6.7, 4.7],
        [8.95, 4.75],
        [8.15, 8.4],
        [6.1, 10.2],
        [3.85, 8.0],
        [2.15, 10.55],
    ];
    for i in 1..map.len() - 1 {
        let p = |v: [f32; 2]| [v[0], 7.08, v[1]];
        k.face([p(map[0]), p(map[i + 1]), p(map[i]), p(map[0])], GREEN);
    }
    for (x, z) in [(2.7, 4.4), (4.9, 6.15), (5.8, 8.7), (7.6, 6.95), (9.1, 9.9)] {
        k.block([x - 0.11, x + 0.11, 7.08, 7.14, z - 0.11, z + 0.11], BLUE);
    }
    book(k, 12.5, 5.7, 0.70);
    k.block([10.65, 14.4, 6.7, 6.90, 11.8, 12.25], STEEL);
    k.ring(
        [12.4, 11.85],
        &[
            (0.68, 6.9, DARK),
            (0.71, 7.16, GOLD),
            (0.50, 7.22, BLUE),
            (0., 7.19, BLUE),
        ],
    );
}
fn study(k: &mut Kit<'_>, kind: usize) {
    desk(k);
    if kind == 1 {
        for i in 0..3 {
            let h = 6.7 + i as f32 * 0.53;
            let x = 4.65 + (i % 2) as f32 * 0.22;
            let c = if i % 2 == 0 { BLUE } else { OAK };
            k.block([x - 2.8, x + 2.8, h, h + 0.46, 5.1, 11.0], c);
            k.block([x - 2.54, x + 2.54, h + 0.08, h + 0.38, 11.0, 11.1], PAPER);
        }
    } else {
        book(k, 6.1, 7.7, 1.34);
        k.ring(
            [12.3, 5.8],
            &[
                (0.64, 6.7, DARK),
                (0.70, 7.13, STEEL),
                (0.53, 7.34, DARK),
                (0., 7.34, DARK),
            ],
        );
        k.block([11.9, 12.1, 6.7, 6.93, 8.2, 12.3], GOLD);
    }
}
fn catalogue(k: &mut Kit<'_>) {
    k.block([0.6, 15.4, 0., 0.9, 0.6, 15.4], DARK);
    k.block([0.8, 15.2, 0.9, 13.5, 1.0, 14.7], OAK);
    k.block([0.45, 15.55, 13.5, 14.1, 0.6, 15.2], GOLD);
    for i in 0..3 {
        let y = 1.4 + i as f32 * 3.8;
        for (a, b) in [(1.4, 7.7), (8.3, 14.6)] {
            k.block([a, b, y, y + 3.3, 14.7, 14.95], DARK);
            k.block([a + 0.23, b - 0.23, y + 0.23, y + 3.07, 14.95, 15.15], OAK);
            k.block(
                [a + 0.52, b - 0.52, y + 1.75, y + 2.37, 15.15, 15.25],
                PAPER,
            );
            let x = (a + b) * 0.5;
            k.block([x - 0.68, x + 0.68, y + 0.75, y + 1.15, 15.15, 15.4], GOLD);
        }
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    for (bounds, aisle) in [
        ([0, 4, 4, 2], stacks::Aisle::North),
        ([10, 2, 2, 2], stacks::Aisle::South),
    ] {
        let Some(group) = link::group(mesh, g, plots, b'S', bounds) else { continue };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let first = k.mesh.solid.positions.len();
        stacks::case(&mut k, aisle, 16.8);
        k.mesh.solid.uvs[first..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        k.mesh.solid.cutaway_ranges.push(first..k.mesh.solid.positions.len());
    }
    for (i, &r) in RECTS.iter().enumerate() {
        let Some(group) = link::group(mesh, g, plots, b'D', r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        match i {
            0 => atlas(&mut k),
            1 | 2 | 4 => study(&mut k, i),
            3 => stacks::case(&mut k, stacks::Aisle::South, 17.6),
            _ => catalogue(&mut k),
        }
        k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        match i {
            1 => stacks::object(&mut k, "lamp", [11.8, 6.7, 5.1], 0.92),
            5 => {
                stacks::object(&mut k, "letters", [5., 14.1, 7.5], 0.95);
                stacks::object(&mut k, "stack", [11., 14.1, 9.], 0.93);
            }
            _ => {}
        }
        let end = k.mesh.solid.positions.len();
        k.mesh.solid.cutaway_ranges.push(start..end);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn campus_library_original_authored_furniture_keeps_annex_reader_and_entrance() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnStCloudCampusLibrary")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            28
        );
        assert!(!owns(p, 18, 4) && !owns(p, 6, 9));
    }
}
