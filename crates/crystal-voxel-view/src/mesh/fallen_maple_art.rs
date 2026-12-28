//! Exact native leaf litter, not a giant sprite-shaped object.
//! One dominant dry maple leaf and three smaller fallen fragments fit within
//! the 16px original printed square. Heights are source pixels, never collision.
type P = [f32; 3];
pub(super) type Face = ([P; 3], usize, f32);
const OUTLINE: [[f32; 2]; 26] = [
    [0.00, -0.94],
    [0.12, -0.72],
    [0.24, -0.66],
    [0.20, -0.49],
    [0.45, -0.54],
    [0.57, -0.75],
    [0.64, -0.48],
    [0.76, -0.53],
    [0.70, -0.30],
    [0.94, -0.20],
    [0.66, -0.12],
    [0.73, 0.07],
    [0.47, 0.03],
    [0.46, 0.34],
    [0.24, 0.30],
    [0.08, 0.51],
    [-0.08, 0.51],
    [-0.24, 0.30],
    [-0.46, 0.34],
    [-0.47, 0.03],
    [-0.73, 0.07],
    [-0.66, -0.12],
    [-0.94, -0.20],
    [-0.70, -0.30],
    [-0.57, -0.75],
    [-0.20, -0.49],
];
fn mix(a: P, b: P, k: f32) -> P {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}
fn stroke(out: &mut Vec<Face>, a: P, b: P, r: f32, ink: usize, shade: f32) {
    let dx = b[0] - a[0];
    let dz = b[2] - a[2];
    let len = (dx * dx + dz * dz).sqrt();
    if len < 1e-5 {
        return;
    }
    let n = [-dz * r / len, 0., dx * r / len];
    let offset = |p: P, k: f32| [p[0] + n[0] * k, p[1] + 0.024, p[2] + n[2] * k];
    out.push(([offset(a, 1.), offset(a, -1.), offset(b, -0.6)], ink, shade));
    out.push(([offset(a, 1.), offset(b, -0.6), offset(b, 0.6)], ink, shade));
}
fn leaf(out: &mut Vec<Face>, center: [f32; 2], radius: f32, angle: f32, index: usize, snow: bool) {
    let (sin, cos) = angle.sin_cos();
    let translate = |x: f32, z: f32, h: f32| {
        [
            center[0] + radius * (x * cos - z * sin),
            h,
            center[1] + radius * (x * sin + z * cos),
        ]
    };
    let center_pt = translate(0., 0.02, 0.16 + radius * 0.6);
    let point = |i: usize| {
        let [x, z] = OUTLINE[i % OUTLINE.len()];
        // Real curved paper-thin lamina: serrated lobe tips curl up and
        // valleys settle near the ground; same native plot in both seasons.
        let curl = 0.035
            + 0.10 * ((i * 7 + index * 3) % 9) as f32 / 8.
            + if i % 5 == 1 { radius * 0.65 } else { 0. };
        translate(x, z, curl)
    };
    for i in 0..OUTLINE.len() {
        let a = point(i);
        let b = point(i + 1);
        let k = if i < 14 { 1.05 } else { 0.86 };
        let ink = if snow && (i + index) % 7 == 0 {
            0
        } else if (i + index * 2) % 4 == 0 {
            0
        } else if i % 3 == 0 {
            2
        } else {
            1
        };
        out.push(([center_pt, a, b], ink, k));
        // Tiny turned leaf edge, actual thickness, not vertical scenery.
        let lower = |mut p: P| {
            p[1] = (p[1] - 0.025).max(0.01);
            p
        };
        out.push(([a, lower(a), lower(b)], 2, 0.72));
        out.push(([a, lower(b), b], 2, 0.72));
    }
    // Main midrib and laterals follow the folded triangular surface;
    // stem narrows as it leaves the base of the fallen lamina.
    let stem = translate(0.06, 0.49, 0.045);
    let tip = translate(0.14, 0.88, 0.045);
    stroke(out, stem, tip, radius * 0.029, 3, 0.93);
    for q in [0, 5, 9, 14, 16, 20, 24] {
        let end = mix(center_pt, point(q), 0.78);
        stroke(
            out,
            center_pt,
            end,
            radius * if q == 0 { 0.019 } else { 0.011 },
            if q == 0 { 3 } else { 2 },
            if snow { 1.05 } else { 0.90 },
        );
    }
}
pub(super) fn faces(seed: u32, snow: bool) -> Vec<Face> {
    let rotation = (seed % 29) as f32 * 0.19;
    let mut out = Vec::new();
    leaf(&mut out, [0.49, 0.41], 0.235, rotation + 0.42, 0, snow);
    leaf(&mut out, [0.73, 0.73], 0.115, rotation + 2.41, 1, snow);
    leaf(&mut out, [0.28, 0.66], 0.090, rotation - 0.94, 2, snow);
    leaf(&mut out, [0.83, 0.28], 0.062, rotation + 1.13, 3, snow);
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn folded_leaf_geometry_is_bounded_and_season_preserves_every_anchor() {
        for seed in 0..59 {
            let dry = faces(seed, false);
            let snow = faces(seed, true);
            assert!(dry.len() > 340);
            assert_eq!(dry.len(), snow.len());
            assert!(dry.iter().all(|(p, ink, k)| *ink < 4
                && *k > 0.
                && p.iter().all(|q| q.iter().all(|v| v.is_finite())
                    && q[0] >= 0.
                    && q[0] <= 1.
                    && q[2] >= 0.
                    && q[2] <= 1.
                    && q[1] >= 0.
                    && q[1] < 0.65)));
            assert_eq!(
                dry.iter().map(|f| f.0).collect::<Vec<_>>(),
                snow.iter().map(|f| f.0).collect::<Vec<_>>()
            );
            assert_ne!(dry, snow);
            assert_ne!(dry, faces(seed + 1, false));
        }
    }
}
