//! Purpose-built civic river history museum. The original district-expanded
//! room, artifact positions and authored reading faces are the sole owners.
use super::*;
const MAP: &str = "MnStPaulCivicMuseum";
const CASES: [(&str, [usize; 4]); 7] = [
    ("gear", [10, 2, 2, 2]),
    ("rock", [4, 6, 2, 2]),
    ("rail", [8, 6, 2, 2]),
    ("bowl", [12, 6, 2, 2]),
    ("boat", [14, 6, 2, 2]),
    ("flood", [18, 2, 6, 4]),
    ("archive", [18, 8, 4, 2]),
];
const DARK: Paint = [0.13, 0.075, 0.045];
const WALNUT: Paint = [0.42, 0.24, 0.12];
const OAK: Paint = [0.58, 0.37, 0.19];
const STONE: Paint = [0.74, 0.64, 0.47];
const BRASS: Paint = [0.74, 0.53, 0.22];
const BLUE: Paint = [0.24, 0.46, 0.56];
const TEAL: Paint = [0.13, 0.38, 0.37];
const IRON: Paint = [0.23, 0.30, 0.33];
const PAPER: Paint = [0.84, 0.77, 0.60];
fn mine(p: &Plan) -> bool {
    p.map == MAP
}
fn paint(k: &mut Kit<'_>, s: usize) {
    k.mesh.solid.uvs[s..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}
pub(super) fn wall(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !mine(p) || k.plot.role != b'W' {
        return false;
    }
    let s = k.mesh.solid.positions.len();
    let back = k.plot.z <= 1;
    let h = if back {
        if k.plot.z == 0 { 26. } else { 23. }
    } else if k.plot.z + 2 >= p.height {
        2.4
    } else if k.plot.x + 2 >= p.width {
        6.2
    } else {
        4.8
    };
    k.block([0., 16., 0., 1.0, 0., 16.], DARK);
    k.block(
        [0., 16., 1., h - 0.65, 0.35, 15.65],
        if back { STONE } else { WALNUT },
    );
    k.block([0., 16., h - 0.65, h, 0., 16.], OAK);
    if back {
        k.block([0.45, 15.55, 4.0, h - 2.3, 15.65, 15.8], WALNUT);
        k.front([0.9, 15.1, 4.4, h - 2.75, 15.81]);
        for x in [0.22, 14.9] {
            k.block([x, x + 0.75, 2.7, h - 1.4, 15.7, 15.99], OAK);
        }
        k.block([0., 16., 2.7, 3.3, 15.6, 15.98], BRASS);
    }
    paint(k, s);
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
    let s = k.mesh.solid.positions.len();
    match k.plot.role {
        b'V' => {
            k.block([0., 16., 0., 4., 0., 16.], WALNUT);
            k.block([0., 16., 4., 22.5, 1.0, 4.], STONE);
            k.block([1., 15., 6.0, 21.3, 4., 4.2], BLUE);
            k.front([1.4, 14.6, 6.4, 20.9, 4.21]);
            for x in [1., 7.7, 14.3] {
                k.block([x, x + 0.65, 5.9, 21.4, 4.3, 4.8], OAK);
            }
            k.block([0., 16., 5.5, 6., 3., 5.2], BRASS);
        }
        b'S' => {
            k.block([0.6, 15.4, 0., 5.4, 0.5, 15.4], WALNUT);
            k.block([0., 16., 5.4, 6.1, 0., 16.], OAK);
            k.front([0.8, 15.2, 0.9, 5.15, 15.41]);
        }
        b'R' => {
            k.block([1., 15., 0., 6.0, 1., 15.], WALNUT);
            k.block([2., 14., 6., 10., 4., 13.], DARK);
            k.front([3., 13., 6.6, 9.4, 13.01]);
        }
        _ => return false,
    }
    paint(k, s);
    true
}
fn base(k: &mut Kit<'_>, high: f32) {
    k.block([0.25, 15.75, 0., 0.9, 0.25, 15.75], DARK);
    k.block([0.75, 15.25, 0.9, high - 0.75, 0.75, 15.25], WALNUT);
    k.block([0.35, 15.65, high - 0.75, high, 0.35, 15.65], OAK);
    k.block([4.0, 12.0, high - 2.8, high - 1.5, 15.25, 15.39], DARK);
    k.block([5., 11., high - 2.55, high - 1.75, 15.39, 15.42], BRASS);
}
fn broad_uv_top(k: &mut Kit<'_>, p: &[&Plot], h: f32) {
    let l = p.iter().map(|p| p.column).min().unwrap();
    let r = p.iter().map(|p| p.column).max().unwrap() + 1;
    let t = p.iter().map(|p| p.row).min().unwrap();
    let b = p.iter().map(|p| p.row).max().unwrap() + 1;
    let (u0, _, v0, _) = k.grid.uv(l, t);
    let (_, u1, _, v1) = k.grid.uv(r, b);
    let pts = [
        [0.5, h, 0.5],
        [0.5, h, 15.5],
        [15.5, h, 15.5],
        [15.5, h, 0.5],
    ]
    .map(|a| k.point(a));
    append_quad(
        &mut k.mesh.textured,
        pts,
        [0., 1., 0.],
        [[u0, v0], [u0, v1], [u1, v1], [u1, v0]],
        [1.; 4],
    );
}
fn flood_model(k: &mut Kit<'_>) {
    // The actual reading sign describes a south bridge submerged at the
    // high-water mark and a dry hill road. Build that physical comparison.
    base(k, 6.2);
    let shore = [
        (0.8, 10.8),
        (3.1, 10.2),
        (5.3, 9.8),
        (7.5, 8.2),
        (9.7, 7.1),
        (12.0, 6.7),
        (15.2, 5.4),
    ];
    for w in shore.windows(2) {
        let (z0, x0) = w[0];
        let (z1, x1) = w[1];
        let west = |x: f32, z: f32, h: f32| [x, h, z];
        let a = west(x0 - 1.8, z0, 6.25);
        let b = west(x1 - 1.8, z1, 6.25);
        let c = west(x1 + 1.8, z1, 6.25);
        let d = west(x0 + 1.8, z0, 6.25);
        k.face([a, b, c, d], BLUE);
        k.face([[0.7, 7.1, z0], [0.7, 7.2, z1], b, a], [0.36, 0.49, 0.27]);
        k.face(
            [d, c, [15.3, 7.65, z1], [15.3, 7.55, z0]],
            [0.48, 0.59, 0.30],
        );
        // Wet shoreline and exposed hill relief, real miniature material.
        k.face([[x0 - 2.0, 6.38, z0], [x1 - 2.0, 6.38, z1], b, a], TEAL);
        k.face([d, c, [x1 + 2.0, 6.42, z1], [x0 + 2.0, 6.42, z0]], TEAL);
    }
    // Raised dry east hillside road with tiny civic buildings; two bridge
    // abutments and board deck at the native flood site's south end.
    k.block([13.4, 14.1, 7.6, 7.72, 1.0, 15.], PAPER);
    for z in [3.0, 7.0, 11.0] {
        k.block([12.1, 13.1, 7.58, 8.5, z, z + 1.25], STONE);
        k.block([11.98, 13.22, 8.5, 8.78, z - 0.1, z + 1.35], WALNUT);
    }
    k.block([3.1, 10.1, 6.3, 6.66, 11.5, 12.6], IRON);
    for x in [3.4, 9.2] {
        k.block([x, x + 0.5, 6.25, 7., 11.5, 12.6], STONE);
    }
    for x in [0.25, 15.45] {
        k.block([x, x + 0.3, 6.2, 6.75, 0.35, 15.65], BRASS);
    }
    k.block([0.4, 15.6, 6.2, 6.75, 15.4, 15.7], BRASS);
}
fn canoe(k: &mut Kit<'_>, x: f32, z: f32, h: f32) {
    let p = [
        [x - 3.8, h, z],
        [x - 2.3, h + 0.2, z - 1.3],
        [x + 2.3, h + 0.2, z - 1.3],
        [x + 3.8, h, z],
        [x + 2.3, h + 0.2, z + 1.3],
        [x - 2.3, h + 0.2, z + 1.3],
    ];
    for i in 0..6 {
        let a = p[i];
        let b = p[(i + 1) % 6];
        let l = [a[0], a[1] + 0.95, a[2]];
        let r = [b[0], b[1] + 0.95, b[2]];
        k.face([a, b, r, l], OAK);
    }
    for a in [-1.2, 1.2] {
        k.block(
            [
                x + a - 0.14,
                x + a + 0.14,
                h + 0.6,
                h + 0.77,
                z - 1.22,
                z + 1.22,
            ],
            BRASS,
        );
    }
}
fn artifact(k: &mut Kit<'_>, kind: &str, p: &[&Plot]) {
    let s = k.mesh.solid.positions.len();
    if kind == "flood" {
        flood_model(k);
        paint(k, s);
        return;
    }
    base(k, 5.6);
    match kind {
        "gear" => {
            k.ring(
                [8., 8.],
                &[
                    (3.2, 5.6, IRON),
                    (3.6, 6.0, BRASS),
                    (3.6, 7.15, BRASS),
                    (1.35, 7.15, IRON),
                    (1.35, 7.65, BRASS),
                    (0., 7.65, BRASS),
                ],
            );
            for j in 0..8 {
                let a = j as f32 * std::f32::consts::TAU / 8.;
                let x = 8. + 3.6 * a.cos();
                let z = 8. + 3.6 * a.sin();
                k.block([x - 0.55, x + 0.55, 6., 7.0, z - 0.55, z + 0.55], BRASS);
            }
        }
        "rock" => {
            k.ring(
                [8., 8.],
                &[
                    (2.7, 5.6, [0.36, 0.27, 0.18]),
                    (3.2, 6.5, [0.47, 0.37, 0.26]),
                    (2.9, 8.1, [0.58, 0.49, 0.35]),
                    (1.9, 9.1, [0.46, 0.39, 0.28]),
                    (0., 9.5, [0.69, 0.56, 0.40]),
                ],
            );
        }
        "rail" => {
            k.block([2., 14., 5.6, 6.15, 6.7, 9.3], IRON);
            for x in [3., 7., 11.] {
                k.block([x, x + 1., 6.15, 6.85, 6.2, 9.8], OAK);
            }
            k.block([3., 13., 6.7, 7.8, 7., 9.], IRON);
            k.block([3., 6., 7.8, 10., 7., 9.], WALNUT);
            k.block([7., 12.5, 7.8, 9., 7.1, 8.9], BRASS);
        }
        "bowl" => {
            k.ring(
                [8., 8.],
                &[
                    (1.4, 5.6, TEAL),
                    (2.2, 6.1, TEAL),
                    (3.1, 7.1, BLUE),
                    (3.6, 8.4, BLUE),
                    (3.35, 8.45, BRASS),
                    (2.8, 7.0, TEAL),
                    (1.3, 6.1, TEAL),
                    (0., 6.1, TEAL),
                ],
            );
        }
        "boat" => canoe(k, 8., 8., 5.6),
        _ => {
            broad_uv_top(k, p, 5.62);
            canoe(k, 11.5, 4.3, 5.64);
            k.block([0.8, 5.7, 5.65, 6.0, 1.2, 5.4], PAPER);
            for z in [1.8, 2.5, 3.2, 3.9] {
                k.block([1.2, 4.9, 6., 6.025, z, z + 0.17], DARK);
            }
        }
    }
    paint(k, s);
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
        let t = mesh.textured.positions.len();
        let mut k = link::model(mesh, g, &pp, finish(&p.style));
        artifact(&mut k, kind, &pp);
        k.mesh
            .solid
            .cutaway_ranges
            .push(s..k.mesh.solid.positions.len());
        if k.mesh.textured.positions.len() > t {
            k.mesh
                .textured
                .cutaway_ranges
                .push(t..k.mesh.textured.positions.len());
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_expanded_museum_artifact_positions_and_gameplay_anchors() {
        let p = plans().iter().find(|p| mine(p)).unwrap();
        assert_eq!((p.width, p.height), (26, 12));
        let mut actual = std::collections::BTreeSet::new();
        for (_, [x, z, w, h]) in CASES {
            for zz in z..z + h {
                for xx in x..x + w {
                    assert_eq!(p.role(xx, zz), b'D');
                    assert!(actual.insert((xx, zz)));
                }
            }
        }
        assert_eq!(actual.len(), 52);
        for pt in [(20, 5), (20, 8)] {
            assert!(actual.contains(&pt));
        }
        for (x, z) in [(5, 3), (11, 9), (2, 11), (3, 11), (3, 10)] {
            assert_eq!(p.role(x, z), b'.');
        }
    }
}
