use super::*;
const OAK: Paint = [0.53, 0.32, 0.19];
const DARK: Paint = [0.15, 0.12, 0.10];
const GOLD: Paint = [0.78, 0.53, 0.25];
const PAPER: Paint = [0.92, 0.88, 0.65];
const LAKE: Paint = [0.34, 0.63, 0.73];
const GREEN: Paint = [0.25, 0.48, 0.32];
const BLUE: Paint = [0.24, 0.41, 0.53];
const RED: Paint = [0.65, 0.23, 0.14];
const RECTS: [([usize; 4], u16); 6] = [
    ([12, 2, 2, 2], 8),
    ([14, 2, 2, 2], 0x4a),
    ([2, 4, 2, 2], 0x14),
    ([14, 4, 2, 2], 0x50),
    ([0, 6, 2, 2], 0x50),
    ([12, 8, 2, 2], 0x14),
];
fn source(p: &Plan) -> bool {
    p.map == "MnBrainerdRangerStation"
        && p.bank == "mn_echo_ranger"
        && (p.width, p.height) == (16, 12)
        && RECTS.iter().all(|&([x, z, w, h], id)| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((id, b'D'))))
        })
}
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS
            .iter()
            .any(|&([a, b, w, h], _)| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}
pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !owns(p, k.plot.x, k.plot.z) {
        return false;
    }
    k.block([0., 16., 0., 0.08, 0., 16.], [0.67, 0.54, 0.38]);
    true
}
fn shelf(k: &mut Kit<'_>, books: bool) {
    k.block([0.55, 15.45, 0., 0.6, 0.65, 15.35], DARK);
    k.block([0.8, 15.2, 0.6, 5.6, 0.9, 15.1], OAK);
    k.block([0.45, 15.55, 5.6, 6.1, 0.45, 15.55], GOLD);
    if books {
        k.block([1.4, 14.6, 1.15, 5.12, 15.1, 15.35], DARK);
        for i in 0..8 {
            let x = 1.6 + i as f32 * 1.58;
            let y = 3.7 + (i % 3) as f32 * 0.45;
            k.block(
                [x, x + 1.42, 1.5, y, 15.35, 15.65],
                if i % 2 == 0 { GREEN } else { BLUE },
            );
            k.block(
                [x + 0.15, x + 1.27, y - 0.55, y - 0.22, 15.65, 15.75],
                PAPER,
            );
        }
    } else {
        for x in [1.6, 8.15] {
            k.block([x, x + 6.1, 1.2, 4.9, 15.1, 15.35], DARK);
            k.block([x + 0.28, x + 5.82, 1.5, 4.6, 15.35, 15.55], OAK);
            k.block([x + 2.1, x + 4.0, 3.3, 3.62, 15.55, 15.75], GOLD);
        }
    }
}
fn logbook(k: &mut Kit<'_>) {
    shelf(k, false);
    k.block([0.95, 8.8, 6.1, 6.35, 3.4, 12.85], DARK);
    for x in [1.2, 4.9] {
        k.block([x, x + 3.5, 6.35, 6.62, 3.6, 12.6], PAPER);
        for i in 0..6 {
            let z = 4.45 + i as f32 * 1.16;
            k.block([x + 0.45, x + 3.05, 6.62, 6.66, z, z + 0.11], DARK);
        }
    }
    k.ring(
        [11.9, 6.9],
        &[
            (2.1, 6.1, DARK),
            (2.1, 6.35, GOLD),
            (0.39, 6.55, GOLD),
            (0.38, 9.4, GOLD),
            (1.6, 9.4, GREEN),
            (2.5, 10.6, GREEN),
            (2.0, 11.8, GREEN),
            (0., 12., GREEN),
        ],
    );
    k.block([1.9, 6.7, 6.1, 6.4, 1.5, 2.85], PAPER);
    k.block([2.4, 6.2, 6.4, 6.46, 2.0, 2.14], DARK);
}
fn equipment(k: &mut Kit<'_>) {
    shelf(k, false);
    k.block([1.0, 14.9, 6.1, 13.2, 1.2, 3.3], DARK);
    k.block([1.5, 14.4, 6.6, 12.75, 3.3, 3.55], BLUE);
    k.block([2.1, 7.8, 7.2, 12.15, 3.55, 3.72], LAKE);
    k.block([8.4, 13.8, 7.2, 12.15, 3.55, 3.72], PAPER);
    for i in 0..4 {
        let y = 7.8 + i as f32 * 0.99;
        k.block([8.9, 13.25, y, y + 0.12, 3.72, 3.85], BLUE);
    }
    k.block([2.0, 8.5, 6.1, 6.5, 8.9, 12.75], DARK);
    for i in 0..4 {
        let x = 2.35 + i as f32 * 1.45;
        k.block([x, x + 1.12, 6.5, 6.68, 9.35, 12.1], PAPER);
    }
    k.ring(
        [12.0, 11.2],
        &[
            (2.5, 6.1, DARK),
            (2.2, 6.4, RED),
            (1.0, 8.6, RED),
            (0.7, 8.92, GOLD),
            (0., 8.92, GOLD),
        ],
    );
}
fn map(k: &mut Kit<'_>, books: bool) {
    shelf(k, books);
    k.block([1.0, 15.0, 6.1, 14.4, 1.0, 2.2], OAK);
    k.block([1.35, 14.65, 6.55, 14.0, 2.2, 2.55], BLUE);
    k.block([1.8, 14.2, 7.0, 13.6, 2.55, 2.72], PAPER);
    // Real pale map design is a sinuous blue watershed, not GPS fiction.
    let p = [
        (2.1, 10.8),
        (3.9, 9.6),
        (5.5, 8.1),
        (7.2, 9.1),
        (9.1, 10.1),
        (11.3, 11.15),
        (13.8, 12.55),
    ];
    for v in p.windows(2) {
        let (a, b) = v[0];
        let (c, d) = v[1];
        k.face(
            [
                [a, b - 0.47, 2.77],
                [c, d - 0.47, 2.77],
                [c, d + 0.47, 2.77],
                [a, b + 0.47, 2.77],
            ],
            LAKE,
        );
    }
    for (x, y) in [(3.1, 12.05), (7.1, 7.9), (11.9, 10.1)] {
        k.block([x - 0.18, x + 0.18, y - 0.18, y + 0.18, 2.72, 2.95], DARK);
    }
}
fn kit(k: &mut Kit<'_>) {
    shelf(k, false);
    k.block([1.0, 15., 6.1, 14.0, 1.1, 1.65], GREEN);
    k.block([0.55, 15.45, 14., 14.6, 0.7, 3.5], GOLD);
    // Recognizable two native objects: thermos and hanging coat.
    k.ring(
        [4., 7.5],
        &[
            (1.55, 6.1, DARK),
            (1.65, 6.4, BLUE),
            (1.65, 10.7, BLUE),
            (1.35, 11.05, PAPER),
            (1.38, 11.65, GREEN),
            (0., 11.65, GREEN),
        ],
    );
    k.block([3.1, 4.9, 8.05, 9.45, 9.03, 9.19], PAPER);
    k.block([11.65, 11.95, 13.0, 13.7, 1.65, 4.3], GOLD);
    k.face(
        [
            [9.45, 6.2, 4.3],
            [14.1, 6.2, 4.3],
            [13.45, 12.65, 4.3],
            [10.1, 12.65, 4.3],
        ],
        GREEN,
    );
    k.face(
        [
            [8.1, 7.35, 4.55],
            [9.9, 6.85, 4.55],
            [10.65, 12.2, 4.55],
            [9.65, 12.25, 4.55],
        ],
        BLUE,
    );
    k.face(
        [
            [13.5, 6.85, 4.55],
            [15.15, 7.35, 4.55],
            [13.85, 12.25, 4.55],
            [12.85, 12.2, 4.55],
        ],
        BLUE,
    );
    k.block([11.65, 11.92, 6.45, 12.3, 4.35, 4.55], PAPER);
}
fn rescue(k: &mut Kit<'_>) {
    shelf(k, true);
    k.block([1.0, 15., 6.1, 14.15, 1.1, 1.65], GREEN);
    // Actual rescue ring on left and pair of oars on right.
    let c = [4.6, 10.1];
    let n = 24;
    for i in 0..n {
        let a = i as f32 * std::f32::consts::TAU / n as f32;
        let b = (i + 1) as f32 * std::f32::consts::TAU / n as f32;
        let p = |r: f32, t: f32, z: f32| [c[0] + r * t.cos(), c[1] + r * t.sin(), z];
        let col = if i % 6 < 2 { PAPER } else { RED };
        k.face(
            [
                p(3.1, a, 3.0),
                p(3.1, b, 3.0),
                p(2.85, b, 3.65),
                p(2.85, a, 3.65),
            ],
            col,
        );
        k.face(
            [
                p(2.85, a, 3.65),
                p(2.85, b, 3.65),
                p(1.55, b, 3.65),
                p(1.55, a, 3.65),
            ],
            col,
        );
        k.face(
            [
                p(1.55, a, 3.65),
                p(1.55, b, 3.65),
                p(1.4, b, 3.0),
                p(1.4, a, 3.0),
            ],
            col,
        );
    }
    for x in [10.2, 13.2] {
        k.block([x - 0.24, x + 0.24, 7.2, 13.6, 3.1, 3.55], GOLD);
        k.block([x - 0.85, x + 0.85, 6.35, 9.2, 2.9, 3.7], OAK);
        k.block([x - 0.5, x + 0.5, 13.5, 13.9, 3.05, 3.6], GOLD);
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    for (i, &(r, _)) in RECTS.iter().enumerate() {
        let Some(group) = link::group(mesh, g, plots, b'D', r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        match i {
            0 => logbook(&mut k),
            1 => equipment(&mut k),
            2 => map(&mut k, true),
            3 => map(&mut k, false),
            4 => kit(&mut k),
            _ => rescue(&mut k),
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
    fn ranger_exact_habitat_log_and_life_safety_items() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnBrainerdRangerStation")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            24
        );
        assert!(owns(p, 12, 3));
        for (x, z) in [(8, 11), (9, 11), (8, 9), (12, 4), (13, 7), (3, 6)] {
            assert!(!owns(p, x, z));
        }
    }
}
