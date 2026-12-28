//! Ten dimensional industrial museum models on the original installed exhibit
//! cases; actual museum artifact drawings, signs, actors and story stay intact.
use super::*;
const DARK: Paint = [0.10, 0.14, 0.16];
const STEEL: Paint = [0.36, 0.46, 0.49];
const IRON: Paint = [0.22, 0.28, 0.31];
const BRASS: Paint = [0.79, 0.54, 0.23];
const OAK: Paint = [0.49, 0.30, 0.17];
const SAND: Paint = [0.70, 0.67, 0.56];
const BLUE: Paint = [0.27, 0.43, 0.49];
const RUST: Paint = [0.54, 0.22, 0.12];
const CASES: [(&str, [usize; 4]); 10] = [
    ("gear", [10, 6, 2, 2]),
    ("train", [14, 6, 2, 2]),
    ("boat", [18, 6, 2, 2]),
    ("lathe", [28, 6, 2, 2]),
    ("rolls", [30, 6, 2, 2]),
    ("lathe", [10, 10, 2, 2]),
    ("runner", [12, 10, 2, 2]),
    ("press", [26, 10, 2, 2]),
    ("mill", [4, 16, 2, 2]),
    ("forge", [6, 16, 2, 2]),
];
fn mine(p: &Plan) -> bool {
    p.map == "MnMinneapolisFoundryMuseum"
}
fn paint(k: &mut Kit<'_>, s: usize) {
    k.mesh.solid.uvs[s..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}
pub(super) fn wall(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !mine(p) || k.plot.role != b'W' {
        return false;
    }
    let start = k.mesh.solid.positions.len();
    let back = k.plot.z < 2;
    let h = if back {
        if k.plot.z == 0 { 29. } else { 23. }
    } else if k.plot.z + 2 >= p.height {
        2.8
    } else {
        6.3
    };
    k.block([0., 16., 0., 1.4, 0., 16.], IRON);
    k.block(
        [0., 16., 1.4, h - 0.6, 0.45, 15.55],
        if back { SAND } else { BLUE },
    );
    k.block([0., 16., h - 0.6, h, 0., 16.], IRON);
    if back {
        k.block([0.2, 15.8, 4.5, h - 1.6, 15.55, 15.77], DARK);
        k.front([1., 15., 5.3, h - 2.1, 15.79]);
        for x in [0.25, 14.95] {
            k.block([x, x + 0.8, 3.7, h - 1.3, 15.5, 15.98], STEEL);
        }
        k.block([0., 16., 3.9, 4.5, 15.55, 15.98], BRASS);
    }
    paint(k, start);
    true
}
pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !mine(p) {
        return false;
    }
    if k.plot.role == b'D' {
        k.top(0.02);
        return true;
    }
    if k.plot.role != b'S' {
        return false;
    }
    // Other original archive, instrument and interpretive panels remain
    // legible. Low furniture behind the standing host rather than random tall walls.
    let start = k.mesh.solid.positions.len();
    let h = if k.plot.z < 4 { 12.5 } else { 5.8 };
    k.block([0.6, 15.4, 0., 0.8, 0.6, 15.4], DARK);
    k.block([0.8, 15.2, 0.8, h - 0.4, 0.8, 15.2], OAK);
    k.block([0., 16., h - 0.4, h, 0., 16.], BRASS);
    if k.plot.z < 4 {
        k.front([0.6, 15.4, 1.3, h - 0.7, 15.21]);
    } else {
        k.top(h + 0.02);
    }
    paint(k, start);
    true
}
/// An upright ring with real aperture, rim and radial spokes on a display base.
fn wheel(k: &mut Kit<'_>, center: [f32; 3], r: f32, teeth: bool) {
    let [cx, cy, cz] = center;
    let n = 24;
    let v = |a: f32, rad: f32, z: f32| [cx + a.cos() * rad, cy + a.sin() * rad, z];
    for j in 0..n {
        let a = std::f32::consts::TAU * j as f32 / n as f32;
        let b = std::f32::consts::TAU * (j + 1) as f32 / n as f32;
        let rim = if teeth && j % 2 == 0 { r + 0.42 } else { r };
        let inner = r * 0.74;
        let za = cz - 0.95;
        let zb = cz + 0.95;
        k.face(
            [
                v(a, inner, zb),
                v(a, rim, zb),
                v(b, rim, zb),
                v(b, inner, zb),
            ],
            BRASS,
        );
        k.face(
            [
                v(b, inner, za),
                v(b, rim, za),
                v(a, rim, za),
                v(a, inner, za),
            ],
            IRON,
        );
        k.face(
            [v(a, rim, za), v(b, rim, za), v(b, rim, zb), v(a, rim, zb)],
            STEEL,
        );
        k.face(
            [
                v(a, inner, zb),
                v(b, inner, zb),
                v(b, inner, za),
                v(a, inner, za),
            ],
            IRON,
        );
    }
    for j in 0..6 {
        let a = std::f32::consts::TAU * j as f32 / 6.;
        let b = a - 0.10;
        let c = a + 0.10;
        k.face(
            [
                v(b, 0.5, cz + 0.8),
                v(b, r * 0.83, cz + 0.8),
                v(c, r * 0.83, cz + 0.8),
                v(c, 0.5, cz + 0.8),
            ],
            STEEL,
        );
        k.face(
            [
                v(c, 0.5, cz - 0.8),
                v(c, r * 0.83, cz - 0.8),
                v(b, r * 0.83, cz - 0.8),
                v(b, 0.5, cz - 0.8),
            ],
            IRON,
        );
    }
    k.block(
        [cx - 0.8, cx + 0.8, cy - 0.8, cy + 0.8, cz - 1.25, cz + 1.25],
        BRASS,
    );
}
fn plinth(k: &mut Kit<'_>) {
    k.block([0.3, 15.7, 0., 0.75, 0.35, 15.65], DARK);
    k.block([0.8, 15.2, 0.75, 3.7, 0.9, 15.1], OAK);
    k.block([0.25, 15.75, 3.7, 4.4, 0.25, 15.75], SAND);
    k.block([4., 12., 1.8, 3.2, 15.1, 15.25], IRON);
    k.block([5., 11., 2.15, 2.85, 15.25, 15.38], BRASS);
}
fn exhibit(k: &mut Kit<'_>, kind: &str) {
    let start = k.mesh.solid.positions.len();
    plinth(k);
    match kind {
        "gear" => {
            k.block([7., 9., 4.4, 8.7, 7., 9.], IRON);
            wheel(k, [8., 11.0, 8.], 3.8, true);
        }
        "train" => {
            k.block([1., 15., 4.4, 4.9, 3.3, 12.7], IRON);
            k.block([2., 14., 5., 6.8, 5.5, 10.5], DARK);
            k.block([2.8, 6.1, 6.8, 10.5, 5.9, 10.1], RUST);
            k.block([6.1, 12.1, 6.8, 9.0, 6.3, 9.7], IRON);
            k.block([7.7, 9.6, 9., 11.6, 7.2, 8.8], DARK);
            for x in [4., 8., 12.] {
                wheel(k, [x, 5.8, 10.8], 1.0, false);
            }
        }
        "boat" => {
            // Wood lake freighter with raked bow, open cargo deck, cabin.
            let a = [2., 6.5, 8.];
            let b = [5., 5.0, 4.4];
            let c = [13., 5., 4.4];
            let d = [14.6, 6.5, 8.];
            k.face([a, b, c, d], OAK);
            k.face([d, [13., 5., 11.6], [5., 5., 11.6], a], RUST);
            k.face([a, [5., 6.9, 4.4], [13., 6.9, 4.4], d], OAK);
            k.face([d, [13., 6.9, 11.6], [5., 6.9, 11.6], a], OAK);
            k.block([5., 13., 6.0, 6.5, 5., 11.], OAK);
            k.block([10., 13., 6.5, 10., 6.3, 9.7], SAND);
            k.block([10.2, 12.8, 8.0, 8.9, 9.7, 9.85], BLUE);
            k.block([10., 13., 10., 10.4, 6.1, 9.9], RUST);
        }
        "lathe" => {
            k.block([1.2, 14.8, 4.4, 6.0, 4.5, 11.5], STEEL);
            k.block([1.5, 5., 6., 11.0, 5., 11.], IRON);
            k.block([11., 14.3, 6., 9., 5.7, 10.3], IRON);
            k.block([4.7, 11.6, 8.0, 8.8, 7.1, 8.9], BRASS);
            k.block([7.0, 9.6, 6.0, 8.3, 7., 11.0], BLUE);
            wheel(k, [3.3, 8.2, 11.1], 1.25, false);
        }
        "rolls" => {
            for x in [2., 12.] {
                k.block([x, x + 2., 4.4, 12.5, 4.4, 11.5], IRON);
            }
            for y in [7., 10.] {
                k.block([3., 13., y, y + 1.7, 6., 10.], STEEL);
                wheel(k, [3.2, y + 0.7, 11.5], 1.25, false);
            }
            k.block([1.2, 14.8, 12.5, 13.1, 4.1, 11.9], BRASS);
        }
        "runner" => {
            k.ring(
                [8., 8.],
                &[
                    (3.8, 4.4, IRON),
                    (4.2, 5., STEEL),
                    (4., 5.8, STEEL),
                    (1.2, 5.8, IRON),
                    (1.2, 7.5, BRASS),
                    (0., 8.0, BRASS),
                ],
            );
            for j in 0..8 {
                let a = j as f32 * std::f32::consts::TAU / 8.;
                let q =
                    |r: f32, b: f32, y: f32| [8. + r * (a + b).cos(), y, 8. + r * (a + b).sin()];
                k.face(
                    [
                        q(1.1, 0., 5.9),
                        q(3.9, 0.4, 5.9),
                        q(3.9, 0.4, 7.3),
                        q(1.1, 0., 7.3),
                    ],
                    BRASS,
                );
            }
        }
        "press" => {
            for x in [2., 12.] {
                k.block([x, x + 2., 4.4, 14., 4.7, 11.3], RUST);
            }
            k.block([1.7, 14.3, 13.5, 15., 4.4, 11.6], IRON);
            k.block([4., 12., 5.5, 6.3, 5.5, 10.5], STEEL);
            k.ring([8., 8.], &[(0.8, 8.5, STEEL), (0.8, 13.5, STEEL)]);
            k.block([6.1, 9.9, 7.7, 8.7, 6.3, 9.7], BRASS);
        }
        "mill" => {
            k.block([2., 10., 4.4, 10.9, 3.3, 11.8], OAK);
            k.block([1.7, 10.3, 10.9, 11.5, 3., 12.1], RUST);
            k.block([5.5, 13.5, 7.7, 8.4, 7.0, 8.7], STEEL);
            wheel(k, [12., 8.4, 9.7], 3.0, false);
        }
        _ => {
            k.block([2., 14., 4.4, 7.9, 3.4, 12.6], RUST);
            k.block([3., 13., 7.9, 8.7, 4., 12.], IRON);
            k.block([4.5, 11.5, 8.7, 12.2, 5.0, 10.7], DARK);
            k.block([5.0, 11.0, 9.0, 11.5, 10.7, 10.85], [0.84, 0.36, 0.10]);
            k.block([6.8, 9.2, 12.2, 15.0, 6.7, 9.1], IRON);
        }
    }
    paint(k, start);
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !mine(p) {
        return;
    }
    for (kind, rect) in CASES {
        let Some(pp) = link::group(mesh, g, plots, b'D', rect) else {
            continue;
        };
        let s = mesh.solid.positions.len();
        let mut k = link::model(mesh, g, &pp, finish(&p.style));
        exhibit(&mut k, kind);
        k.mesh
            .solid
            .cutaway_ranges
            .push(s..k.mesh.solid.positions.len());
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_ten_cases_are_exact_and_complete() {
        let p = plans().iter().find(|p| mine(p)).unwrap();
        assert_eq!((p.width, p.height), (36, 24));
        let mut cells = std::collections::BTreeSet::new();
        for (_, [x, z, w, h]) in CASES {
            for zz in z..z + h {
                for xx in x..x + w {
                    assert_eq!(p.cell(xx, zz), Some((2, b'D')));
                    assert!(cells.insert((xx, zz)));
                }
            }
        }
        assert_eq!(cells.len(), 40);
        for (x, z) in [
            (13, 5),
            (19, 9),
            (27, 5),
            (19, 17),
            (25, 11),
            (25, 20),
            (2, 7),
            (3, 7),
        ] {
            assert_eq!(p.role(x, z), b'.');
        }
    }
}
