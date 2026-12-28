//! Glacier streamliner, in tiles relative to the center of the rail heads.
//! All three meshes use one opaque material with linear vertex colors.

use std::f32::consts::TAU;

use bevy::math::Vec3;

use crate::mesh::SurfaceMeshData;

type Paint = [f32; 3];

const RUBBER: Paint = [0.012, 0.019, 0.025];
const IRON: Paint = [0.054, 0.081, 0.093];
const STEEL: Paint = [0.30, 0.39, 0.41];
const BRASS: Paint = [0.81, 0.42, 0.095];
const GOLD: Paint = [0.99, 0.70, 0.27];
const CREAM: Paint = [0.97, 0.81, 0.52];
const OXBLOOD: Paint = [0.28, 0.023, 0.018];
const RED: Paint = [0.58, 0.065, 0.036];
const GLASS: Paint = [0.015, 0.064, 0.105];
const TEAL: Paint = [0.022, 0.15, 0.16];
const PATINA: Paint = [0.077, 0.27, 0.26];

#[derive(Default)]
struct Coachwork(SurfaceMeshData);

impl Coachwork {
    // Convex faces. Use an outward hint so mirroring a whole side also
    // reverses winding, including on the curved windscreen and wheel rims.
    fn face<const N: usize>(&mut self, points: [Vec3; N], outward: Vec3, paint: Paint) {
        let base = self.0.positions.len() as u32;
        let normal = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize();
        let reverse = normal.dot(outward) < 0.;
        let normal = if reverse { -normal } else { normal };
        for p in points {
            let color = if paint == GLASS {
                let sky = ((p.y - 1.55) / 0.56).clamp(0., 1.);
                Vec3::from_array(GLASS).lerp(Vec3::new(0.135, 0.36, 0.47), sky)
            } else {
                Vec3::from_array(paint)
            };
            self.0.positions.push(p.to_array());
            self.0.normals.push(normal.to_array());
            self.0.uvs.push([0.; 2]);
            self.0.colors.push(color.extend(1.).to_array());
        }
        for i in 1..N as u32 - 1 {
            let a = base + i;
            self.0.indices.extend(if reverse {
                [base, a + 1, a]
            } else {
                [base, a, a + 1]
            });
        }
    }

    fn block(&mut self, center: [f32; 3], size: [f32; 3], paint: Paint) {
        let c = Vec3::from_array(center);
        let [x, y, z] = size.map(|d| d * 0.5);
        let (x, y, z) = (Vec3::X * x, Vec3::Y * y, Vec3::Z * z);
        for (n, a, b) in [(x, y, z), (y, x, z), (z, x, y)] {
            for normal in [n, -n] {
                let p = c + normal;
                self.face([p - a - b, p + a - b, p + a + b, p - a + b], normal, paint);
            }
        }
    }

    // Turn a profile around a horizontal axle. Each step gives the axial
    // offset, radius and finish of the surface leading up to it.
    fn turned(&mut self, center: Vec3, axis: Vec3, profile: &[(f32, f32, Paint)], lens: Paint) {
        let tangent = Vec3::Y.cross(axis);
        let ring = |depth: f32, r: f32| -> [Vec3; 12] {
            std::array::from_fn(|i| {
                let (s, c) = (TAU * i as f32 / 12.).sin_cos();
                center + depth * axis + r * (s * tangent - c * Vec3::Y)
            })
        };
        let mut previous = ring(profile[0].0, profile[0].1);
        self.face(previous, -axis, profile[0].2);
        for &(depth, radius, paint) in &profile[1..] {
            let next = ring(depth, radius);
            for i in 0..12 {
                let j = (i + 1) % 12;
                let radial = previous[i] - center;
                self.face(
                    [previous[i], previous[j], next[j], next[i]],
                    radial + axis,
                    paint,
                );
            }
            previous = next;
        }
        self.face(previous, axis, lens);
    }
}

// Height, half-width, cab projection, finish below this seam. The roof
// rolls in both directions and the windshield leans back into the brow.
const SEAMS: [(f32, f32, f32, Paint); 17] = [
    (0.49, 0.955, 2.20, RUBBER),
    (0.57, 1.005, 2.28, IRON),
    (0.67, 1.045, 2.34, OXBLOOD),
    (0.74, 1.065, 2.36, RED),
    (0.775, 1.065, 2.37, GOLD),
    (1.325, 1.065, 2.38, RED),
    (1.37, 1.065, 2.38, BRASS),
    (1.515, 1.065, 2.36, CREAM),
    (1.555, 1.065, 2.35, CREAM),
    (2.13, 1.065, 2.075, CREAM),
    (2.215, 1.065, 2.045, CREAM),
    (2.265, 1.083, 2.055, GOLD),
    (2.33, 1.083, 2.055, IRON),
    (2.50, 1.01, 2.02, TEAL),
    (2.635, 0.83, 1.97, TEAL),
    (2.74, 0.53, 1.92, TEAL),
    (2.79, 0.24, 1.89, TEAL),
];

fn outline(cab: bool, side: f32, seam: usize) -> Vec<Vec3> {
    let (y, w, tip, _) = SEAMS[seam];
    let end = 2.30 - 0.24 * (1.065 - w);
    let z = side * w;
    let mut points = vec![
        Vec3::new(-end, y, 0.),
        Vec3::new(-end, y, z * 0.86),
        Vec3::new(0.12 - end, y, z),
    ];
    if cab {
        // The waist stripe sweeps down beneath the two lamps.
        for i in 0..=6 {
            let (s, c) = (TAU * i as f32 / 24.).sin_cos();
            let sweep = if matches!(seam, 5 | 6) {
                0.46 * s * s
            } else {
                0.
            };
            points.push(Vec3::new(1.21 + (tip - 1.21) * s, y - sweep, z * c.max(0.)));
        }
    } else {
        points.extend([
            Vec3::new(end - 0.12, y, z),
            Vec3::new(end, y, z * 0.86),
            Vec3::new(end, y, 0.),
        ]);
    }
    points
}

fn body(mesh: &mut Coachwork, cab: bool, side: f32) {
    let mut lower = outline(cab, side, 0);
    for pair in lower.windows(2) {
        mesh.face([Vec3::Y * SEAMS[0].0, pair[0], pair[1]], -Vec3::Y, RUBBER);
    }
    for (seam, &(_, _, _, paint)) in SEAMS.iter().enumerate().skip(1) {
        let upper = outline(cab, side, seam);
        for i in 0..lower.len() - 1 {
            let [a, b, c, d] = [lower[i], lower[i + 1], upper[i + 1], upper[i]];
            let out = Vec3::new(a.z - b.z, 0., b.x - a.x) * side;
            let shield = cab && i >= 3;
            let finish = match (shield, seam) {
                (true, 8) => BRASS,
                (true, 9) => GLASS,
                _ => paint,
            };
            mesh.face([a, b, c, d], out, finish);
            if shield && seam == 9 && matches!(i, 3 | 6 | 8) {
                // Three brass mullions follow the actual rake of the glass.
                let lift = out.normalize() * 0.012;
                let offset = if i == 8 { 0.93 } else { 0. };
                let along = |t| [a.lerp(b, t) + lift, d.lerp(c, t) + lift];
                let [p, q] = along(offset);
                let [r, s] = along(offset + if i == 8 { 0.07 } else { 0.13 });
                mesh.face([p, r, s, q], out, BRASS);
            }
        }
        lower = upper;
    }
    for pair in lower.windows(2) {
        mesh.face([Vec3::Y * pair[0].y, pair[0], pair[1]], Vec3::Y, TEAL);
    }
}

fn window(mesh: &mut Coachwork, side: f32, x: f32, width: f32, depth: f32) {
    let out = Vec3::Z * side;
    let frame = |inset: f32, z: f32| {
        let w = 0.5 * width - inset;
        let h = 0.315 - inset;
        let r = 0.073 - inset * 0.5;
        [
            (-w + r, -h),
            (w - r, -h),
            (w, -h + r),
            (w, h - r),
            (w - r, h),
            (-w + r, h),
            (-w, h - r),
            (-w, -h + r),
        ]
        .map(|(u, v)| Vec3::new(x + u, 1.84 + v, (depth + z) * side))
    };
    let outer = frame(0., 0.);
    let rim = frame(0.026, 0.027);
    let glass = frame(0.052, 0.012);
    for (a, b, finish) in [(outer, rim, BRASS), (rim, glass, RUBBER)] {
        for i in 0..8 {
            let j = (i + 1) % 8;
            mesh.face([a[i], a[j], b[j], b[i]], out, finish);
        }
    }
    mesh.face(glass, out, GLASS);
    let bar = Vec3::new(0., 0.035, 0.);
    let left = glass[6] + 0.006 * out;
    let right = glass[3] + 0.006 * out;
    mesh.face([left, right, right - bar, left - bar], out, STEEL);
}

fn star(mesh: &mut Coachwork, center: Vec3, out: Vec3, radius: f32) {
    let across = Vec3::Y.cross(out);
    let tip = center + out * 0.021;
    let ray = |i: usize| {
        let (s, c) = (TAU * i as f32 / 8.).sin_cos();
        center + radius * (s * across + c * Vec3::Y) * if i.is_multiple_of(2) { 1. } else { 0.33 }
    };
    for i in 0..8 {
        mesh.face(
            [tip, ray(i), ray((i + 1) % 8)],
            out,
            if i.is_multiple_of(2) { GOLD } else { CREAM },
        );
    }
}

fn flank(mesh: &mut Coachwork, cab: bool, side: f32) {
    // Recessed vestibule with a raised tread, grab handle and brass kick plate.
    let mut detail = |x, y, z, size, paint| mesh.block([x, y, z * side], size, paint);
    detail(-1.79, 1.435, 1.057, [0.66, 1.55, 0.052], RUBBER);
    detail(-1.79, 1.435, 1.079, [0.585, 1.49, 0.036], OXBLOOD);
    detail(-1.79, 0.81, 1.097, [0.53, 0.11, 0.022], BRASS);
    detail(-1.79, 0.65, 1.065, [0.70, 0.075, 0.122], STEEL);
    detail(-1.575, 1.265, 1.108, [0.044, 0.215, 0.036], GOLD);
    window(mesh, side, -1.79, 0.45, 1.098);
    let (count, pitch) = if cab { (4, 0.64) } else { (6, 0.59) };
    let center = -1.38 + count as f32 * pitch * 0.5;
    for i in 0..count {
        window(
            mesh,
            side,
            -1.38 + (i as f32 + 0.5) * pitch,
            pitch - 0.085,
            1.067,
        );
    }
    let out = Vec3::Z * side;
    let badge = Vec3::new(center, 1.055, side * 1.077);
    star(mesh, badge, out, 0.221);
    for direction in [-1., 1.] {
        for (rise, length) in [(0.036, 0.97), (-0.046, 0.74)] {
            let wing = |u: f32, v: f32| badge + Vec3::new(direction * u, rise + v, 0.);
            mesh.face(
                [
                    wing(0.25, 0.),
                    wing(length, 0.045),
                    wing(length, 0.067),
                    wing(0.25, 0.055),
                ],
                out,
                GOLD,
            );
        }
    }
}

fn nose(mesh: &mut Coachwork) {
    for side in [-1., 1.] {
        let normal = Vec3::new(0.91, 0., side * 0.42).normalize();
        mesh.turned(
            Vec3::new(2.282, 1.185, side * 0.402),
            normal,
            &[
                (-0.052, 0.176, IRON),
                (0.036, 0.176, OXBLOOD),
                (0.069, 0.148, BRASS),
                (0.079, 0.114, GOLD),
            ],
            [1., 0.95, 0.69],
        );
    }
    mesh.turned(
        Vec3::new(2.37, 1.19, 0.),
        Vec3::X,
        &[
            (-0.03, 0.213, IRON),
            (0.016, 0.213, BRASS),
            (0.029, 0.185, GOLD),
        ],
        TEAL,
    );
    star(mesh, Vec3::new(2.405, 1.19, 0.), Vec3::X, 0.165);
}

fn gangway(mesh: &mut Coachwork, end: f32) {
    mesh.block([end * 2.326, 1.49, 0.], [0.226, 1.66, 0.97], RUBBER);
    for x in [2.318, 2.374, 2.43] {
        mesh.block([end * x, 1.49, 0.], [0.028, 1.725, 1.036], IRON);
    }
    mesh.block([end * 2.444, 1.49, 0.], [0.018, 1.50, 0.78], RUBBER);
}

fn roof(mesh: &mut Coachwork, cab: bool) {
    // A pair of raised air intakes reads from the high travelling camera.
    for x in [-1.22, if cab { 0.76 } else { 1.22 }] {
        mesh.block([x, 2.796, 0.], [0.80, 0.072, 0.65], IRON);
        for i in -2..=2 {
            let u = x + i as f32 * 0.145;
            mesh.block([u, 2.855, 0.], [0.096, 0.076, 0.59], PATINA);
        }
    }
    for side in [-1., 1.] {
        mesh.block([-0.14, 2.735, side * 0.52], [3.52, 0.064, 0.075], PATINA);
    }
}

/// Passenger shell with a cab facing +X, or a through coach with two gangways.
pub(super) fn shell(cab: bool) -> SurfaceMeshData {
    let mut mesh = Coachwork::default();
    for side in [-1., 1.] {
        body(&mut mesh, cab, side);
        flank(&mut mesh, cab, side);
    }
    roof(&mut mesh, cab);
    gangway(&mut mesh, -1.);
    if cab {
        nose(&mut mesh);
    } else {
        gangway(&mut mesh, 1.);
    }
    mesh.0
}

/// Snow travels with the coach. Only the exposed curved roof shell and
/// outer shoulder tops accumulate; active radiator grilles, windows,
/// wheels, livery and the original rigid shell remain unchanged.
pub(super) fn winter_shell(cab:bool)->SurfaceMeshData {
    let mut m=shell(cab);
    for i in 0..m.positions.len() {
        let [x,y,z]=m.positions[i];let ny=m.normals[i][1];
        let pigment=m.colors[i];
        if y<2.51||ny<=0.18||pigment[..3]!=TEAL {continue;}
        let ripple=(x*2.1+z*4.7).sin()*0.045+(x*4.2-z*2.5).cos()*0.025;
        let alpha=((ny-0.18)*1.35+ripple).clamp(0.,0.92);
        for k in 0..3 {m.colors[i][k]=pigment[k]*(1.-alpha)+[0.82,0.90,0.94][k]*alpha;}
    }
    m
}

#[cfg(test)]
#[test]
fn winter_shell_changes_only_exposed_teal_roof_not_running_gear_livery_or_envelope() {
    for cab in [false,true] {
        let clear=shell(cab);let snow=winter_shell(cab);
        assert_eq!(clear.positions,snow.positions);assert_eq!(clear.indices,snow.indices);
        assert_eq!(clear.normals,snow.normals);
        let mut changed=0;
        for i in 0..clear.positions.len() {
            if clear.colors[i]!=snow.colors[i] {
                assert!(clear.positions[i][1]>=2.51&&clear.normals[i][1]>0.18&&clear.colors[i][..3]==TEAL);
                changed+=1;
            }
        }
        assert!(changed>30);
    }
}

/// Drawbar stretched between the vestibules on the two adjacent cars.
pub(super) fn coupling() -> SurfaceMeshData {
    let mut mesh = Coachwork::default();
    mesh.block([0., 0., 0.], [1., 0.18, 0.29], IRON);
    mesh.block([0., 0., 0.], [0.27, 0.24, 0.36], STEEL);
    mesh.0
}

/// Reusable two-axle truck pivoting at its center. Treads sit on Y = 0.
pub(super) fn bogie() -> SurfaceMeshData {
    let mut mesh = Coachwork::default();
    mesh.block([0., 0.45, 0.], [1.195, 0.22, 1.79], RUBBER);
    for x in [-0.36, 0.36] {
        mesh.block([x, 0.27, 0.], [0.18, 0.18, 1.915], IRON);
        for side in [-1., 1.] {
            mesh.turned(
                Vec3::new(x, 0.27, side),
                Vec3::Z * side,
                &[
                    (-0.065, 0.27, IRON),
                    (0.043, 0.27, IRON),
                    (0.062, 0.237, STEEL),
                    (0.064, 0.119, RUBBER),
                    (0.086, 0.095, IRON),
                ],
                BRASS,
            );
        }
    }
    for side in [-1., 1.] {
        mesh.block([0., 0.455, side * 0.973], [1.238, 0.095, 0.21], IRON);
        mesh.block([0., 0.34, side * 1.026], [0.46, 0.17, 0.08], RUBBER);
        mesh.block([0., 0.32, side * 1.062], [0.40, 0.06, 0.046], STEEL);
    }
    mesh.0
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec3;

    use super::{bogie, shell};
    use crate::mesh::SurfaceMeshData;

    fn check(mesh: &SurfaceMeshData, budget: usize, min: Vec3, max: Vec3) {
        let vertices = mesh.positions.len();
        assert_eq!(mesh.colors.len(), vertices);
        assert_eq!(mesh.normals.len(), vertices);
        assert_eq!(mesh.uvs.len(), vertices);
        assert!(vertices <= u16::MAX as usize);
        for &point in &mesh.positions {
            let p = Vec3::from_array(point);
            assert!(
                p.cmpge(min).all() && p.cmple(max).all(),
                "clearance at {p:?}"
            );
        }
        for &normal in &mesh.normals {
            assert!(Vec3::from_array(normal).is_normalized());
        }
        for color in &mesh.colors {
            assert_eq!(color[3], 1.);
            assert!(color.iter().all(|c| (0.0..=1.).contains(c)));
        }
        let (triangles, rest) = mesh.indices.as_chunks::<3>();
        assert!(rest.is_empty());
        assert!(
            (1..=budget).contains(&triangles.len()),
            "{} triangles",
            triangles.len()
        );
        for &[a, b, c] in triangles {
            let [p, q, r] = [a, b, c].map(|i| Vec3::from_array(mesh.positions[i as usize]));
            let normal = Vec3::from_array(mesh.normals[a as usize]);
            assert!((q - p).cross(r - p).dot(normal) > 0., "winding at {p:?}");
        }
    }

    #[test]
    fn both_shells_clear_the_bridge_and_have_a_rear_gangway() {
        for cab in [true, false] {
            let mesh = shell(cab);
            check(
                &mesh,
                2000,
                Vec3::new(-2.46, 0.48, -1.13),
                Vec3::new(2.46, 2.92, 1.13),
            );
            for end in [-1., 1.] {
                let gangway = mesh
                    .positions
                    .iter()
                    .any(|&[x, y, z]| x * end > 2.44 && y > 2. && z.abs() < 0.5);
                assert_eq!(gangway, !cab || end < 0.);
            }
            let brow = mesh
                .positions
                .iter()
                .any(|&[x, y, _]| x > 2.3 && (1.51..1.6).contains(&y));
            assert_eq!(brow, cab);
        }
    }

    #[test]
    fn truck_treads_span_both_rails_at_both_axles() {
        let truck = bogie();
        check(
            &truck,
            600,
            Vec3::new(-0.64, 0., -1.09),
            Vec3::new(0.64, 0.58, 1.09),
        );
        for axle in [-0.36, 0.36] {
            for rail in [-1., 1.] {
                for side in [-1., 1.] {
                    assert!(
                        truck
                            .positions
                            .iter()
                            .any(|&[x, y, z]| { x == axle && y == 0. && (z - rail) * side > 0.04 })
                    );
                }
            }
        }
    }
}
