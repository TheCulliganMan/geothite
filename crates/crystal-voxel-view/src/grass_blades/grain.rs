//! Native Minnesota standing grain, not a yellow meadow recolour. The host
//! authenticates the complete private TALL_GRASS drawing before normalizing
//! the opaque blade glyphs to the existing Johto/Kanto grass identities.
//! The four crop maps use only those drawings; gaps retain their lawn shape.
use super::random;
use crate::mesh::SurfaceMeshData;
use bevy::prelude::Vec3;
use crystal_render_api::VisualTileSource;

pub(crate) fn native_crop(map: &str, s: &VisualTileSource) -> bool {
    if s.subtile_column >= 4 || s.subtile_row >= 4 {
        return false;
    }
    match (map, s.tileset_id.as_ref(), s.metatile_id, s.tile_index) {
        ("MnR02C00R00", "kanto", 0x0b, 0x52) => true,
        ("MnR16C00R00" | "MnR16C01R00" | "MnFieldMargin", "johto", 3, 4) => true,
        _ => false,
    }
}

fn pigment(c: [f32; 3], seed: f32, frost: f32) -> Vec3 {
    let straw = Vec3::from_array(c) * (0.89 + seed * 0.21);
    straw.lerp(Vec3::new(0.78, 0.83, 0.87), frost).min(Vec3::ONE)
}

fn vertex(out: &mut SurfaceMeshData, point: Vec3, normal: Vec3, color: Vec3, base: f32) {
    out.positions.push(point.to_array());
    out.normals.push(normal.to_array());
    out.colors.push(color.extend(1.).to_array());
    out.uvs.push([84_000., (point.y - base).max(0.)]);
}

// The stem and ear share one connected, closed-sided silhouette. Stagger the
// alternating grains slightly and shade across the ribs. Even a one-pixel ear
// has a solid core when seen along or across the rows.
struct Stalk {
    root: Vec3,
    bend: Vec3,
    height: f32,
    side: Vec3,
    forward: Vec3,
    rim: &'static [[f32; 2]],
}

const SQUARE: [[f32; 2]; 4] = [[1., 0.], [0., 1.], [-1., 0.], [0., -1.]];
const HEXAGON: [[f32; 2]; 6] = [
    [1., 0.], [0.5, 0.866_025_4], [-0.5, 0.866_025_4],
    [-1., 0.], [-0.5, -0.866_025_4], [0.5, -0.866_025_4],
];

impl Stalk {
    fn point(&self, t: f32) -> Vec3 {
        self.root + self.bend * (t * t) + Vec3::Y * (self.height * t)
    }

    fn ring(
        &self,
        out: &mut SurfaceMeshData,
        t: f32,
        width: f32,
        rise: f32,
        rib: f32,
        color: Vec3,
    ) {
        let first = out.positions.len() as u32;
        let axis = self.point(t);
        let sides = self.rim.len() as u32;
        for (j, &[cos, sin]) in self.rim.iter().enumerate() {
            let cross = self.forward * cos + self.side * sin;
            let ridge = if j % 2 == 0 { rib } else { -rib };
            let position = axis + cross * width * (1. + ridge);
            let normal = cross + Vec3::Y * (rise - cross.dot(self.bend) * 2. * t / self.height);
            let paint = color * (1. + 0.28 * ridge);
            vertex(out, position, normal.normalize(), paint.min(Vec3::ONE), self.root.y);
            if t > 0. {
                let a = first + j as u32;
                let b = first + (j as u32 + 1) % sides;
                out.indices.extend([a - sides, a, b, a - sides, b, b - sides]);
            }
        }
    }

    // Roll three alternating kernels out from the shoulder of the ear.
    // Each awn shares its root with the last two rings, so it follows the
    // very same bending stem. Only the close mesh carries this silhouette.
    fn awns(&self, out: &mut SurfaceMeshData, radius: f32, light: Vec3, seed: f32) {
        let sides = self.rim.len() as u32;
        let upper = out.positions.len() as u32 - sides - 1;
        let lower = upper - sides;
        for j in (0..sides).step_by(2) {
            let [cos, sin] = self.rim[j as usize];
            let radial = self.forward * cos + self.side * sin;
            let offset = (seed + j as f32 * 0.37).fract();
            let p = self.point(0.94 + 0.059 * offset) + radial * radius * (1.26 + 0.24 * offset);
            let normal = (radial + Vec3::Y * 0.39).normalize();
            let tip = out.positions.len() as u32;
            vertex(out, p, normal, light, self.root.y);
            let a = lower + j;
            let b = upper + (j + 1) % sides;
            let c = upper + (j + sides - 1) % sides;
            out.indices.extend([a, tip, b, a, c, tip]);
        }
    }

    fn tip(&self, out: &mut SurfaceMeshData, paint: Vec3) {
        let tip = out.positions.len() as u32;
        vertex(out, self.point(1.), Vec3::Y, paint, self.root.y);
        let sides = self.rim.len() as u32;
        let start = tip - sides;
        for j in 0..sides {
            out.indices.extend([start + j, tip, start + (j + 1) % sides]);
        }
    }

    fn leaf(&self, out: &mut SurfaceMeshData, t: f32, length: f32, width: f32, colors: [Vec3; 3]) {
        // The leaf emerges inside the stem. Both wings meet on a raised
        // midrib and share the same tapered tip, even under the wind bend.
        const FACES: [[usize; 3]; 4] = [[0, 1, 2], [0, 2, 3], [2, 1, 4], [2, 4, 3]];
        let base = self.point(t);
        let tip = base + self.side * length + Vec3::Y * (0.24 * self.height);
        let mid = base.lerp(tip, 0.47) + Vec3::Y * (0.034 * self.height);
        let fold = (tip - base).cross(self.forward).normalize_or_zero();
        let ridge = mid + fold * (length.signum() * width * 0.42);
        let points = [base, mid - self.forward * width, ridge, mid + self.forward * width, tip];
        let [root, vein, end] = colors;
        let edge = root.lerp(vein, 0.62);
        let paint = [root, edge, vein, edge, end];
        let mut normals = [Vec3::ZERO; 5];
        for [a, b, c] in FACES {
            let face = (points[b] - points[a]).cross(points[c] - points[a]);
            for i in [a, b, c] {
                normals[i] += face;
            }
        }
        let normals = normals.map(Vec3::normalize_or_zero);
        for sign in [1., -1.] {
            let first = out.positions.len() as u32;
            for i in 0..points.len() {
                vertex(out, points[i], normals[i] * sign, paint[i], self.root.y);
            }
            for face in FACES {
                let [a, b, c] = face.map(|i| first + i as u32);
                out.indices.extend(if sign > 0. { [a, b, c] } else { [a, c, b] });
            }
        }
    }
}

pub(crate) fn append_crop(
    out: &mut SurfaceMeshData,
    bounds: [f32; 4],
    base: f32,
    at: [i32; 2],
    detailed: bool,
    snow: f32,
    joined: [bool; 4],
) {
    let [w, e, n, s] = bounds;
    let unit = (e - w).min(s - n);
    if unit <= 0. {
        return;
    }
    let snow = snow.clamp(0., 1.);
    let mature = 1. - snow;
    let [west, east, north, south] = joined;
    let inset = |connected| if connected { 0.032 } else { 0.179 };
    let axis = |i: u32, drift: f32, a, b| {
        (0.17 + 0.33 * i as f32 + drift).clamp(inset(a), 1. - inset(b))
    };
    // Broad bends in the furrows and the ripening pattern stay in source
    // coordinates. The four outer stalks persist through both detail levels.
    let x = at[0] as f32;
    let z = at[1] as f32;
    let stand = (x * 0.54 + z * 0.32).sin() * 0.5 + (z * 0.81 - x * 0.24).sin() * 0.5;
    let drift = (z * 0.77 + 0.45 * stand).sin() * 0.088;
    let ripple = (x * 0.57 - 0.31 * z + stand).sin();
    let furrow = Vec3::new(stand, 0., ripple) * 0.068;
    for r in 0..3 {
        for c in 0..3 {
            if !detailed && (r == 1 || c == 1) {
                continue;
            }
            let slot = 71 + (r * 3 + c) * 19;
            let random_at = |offset| random(at[0], at[1], slot + offset);
            // Stagger the drills in the direction of the furrow. Keep the
            // same four rooted stems when switching to the distant mesh.
            let stagger = ripple * 0.057 + (c as f32 - 1.) * 0.047;
            let fx = axis(c, drift + (random_at(0) - 0.5) * 0.25, west, east);
            let fz = axis(r, stagger + (random_at(1) - 0.5) * 0.29, north, south);
            let seed = random_at(2);
            let ripe = 0.34 * seed + 0.33 + 0.21 * stand + 0.12 * ripple;
            let border = (c == 0 && !west) || (c == 2 && !east)
                || (r == 0 && !north) || (r == 2 && !south);
            let taper = if border { 0.71 + 0.28 * random_at(3) } else { 1. };
            let height = unit * (0.39 + seed * 0.23 + mature * (0.77 + ripe * 0.45)) * taper;
            let (sin, cos) = (random_at(4) * std::f32::consts::TAU).sin_cos();
            let forward = Vec3::new(cos, 0., sin);
            let stalk = Stalk {
                root: Vec3::new(w + (e - w) * fx, base, n + (s - n) * fz),
                bend: (forward * (0.042 + 0.057 * seed) + furrow)
                    * unit * if border { 0.39 } else { 1. },
                height,
                side: Vec3::new(-sin, 0., cos),
                forward,
                rim: if detailed { &HEXAGON } else { &SQUARE },
            };
            let stem = unit * (0.016 + seed * 0.008);
            let soil = pigment([0.29, 0.195, 0.078], ripe, snow * 0.32);
            let straw = pigment(
                [0.39 + 0.31 * ripe, 0.36 + 0.11 * ripe, 0.091 + 0.049 * ripe],
                ripe,
                snow * 0.54,
            );
            let gold = pigment(
                [0.50 + 0.43 * ripe, 0.42 + 0.12 * ripe, 0.10 + 0.10 * ripe],
                ripe,
                snow * 0.70,
            );
            let light = pigment([0.86 + 0.14 * ripe, 0.72, 0.35], ripe, snow * 0.76);
            stalk.ring(out, 0., stem, 0., 0., soil);
            stalk.ring(out, 0.47, stem * 0.85, 0., 0., straw);
            stalk.ring(out, 0.70, stem * 0.62, -0.30, 0., straw);
            let radius = unit * (0.048 + 0.018 * seed);
            if mature > 0.25 {
                stalk.ring(out, 0.76, radius * 0.82, -0.25, 0.17, gold * 0.87);
                if detailed {
                    stalk.ring(out, 0.84, radius, 0.05, -0.19, gold.lerp(light, 0.24));
                }
                stalk.ring(out, 0.92, radius * 0.69, 0.36, 0.18, gold.lerp(light, 0.55));
            }
            stalk.tip(out, light);
            if detailed && mature > 0.25 {
                stalk.awns(out, radius, light, seed);
            }
            let length = unit * (0.112 + 0.036 * seed);
            stalk.leaf(out, 0.27, length, stem * 1.9, [straw, gold, gold]);
            stalk.leaf(out, 0.46, -length, stem * 1.7, [straw, gold, light]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_wheat_owner_scope_and_geometry() {
        let mut src = VisualTileSource {
            tileset_id: "kanto".into(),
            metatile_id: 0x0b,
            subtile_column: 0,
            subtile_row: 0,
            tile_index: 0x52,
        };
        assert!(native_crop("MnR02C00R00", &src));
        assert!(!native_crop("MnR01C00R00", &src));
        src.tileset_id = "johto".into();
        src.metatile_id = 3;
        src.tile_index = 4;
        for map in ["MnR16C00R00", "MnR16C01R00", "MnFieldMargin"] {
            assert!(native_crop(map, &src));
        }
        assert!(!native_crop("MnFormerShores", &src));
        src.tile_index = 5;
        assert!(!native_crop("MnFieldMargin", &src));
        let mut a = SurfaceMeshData::default();
        let mut b = SurfaceMeshData::default();
        append_crop(&mut a, [0., 8., 0., 8.], 2., [17, 23], true, 0., [false; 4]);
        append_crop(&mut b, [0., 8., 0., 8.], 2., [17, 23], true, 1., [false; 4]);
        let height = |s: &SurfaceMeshData| s.positions.iter().map(|p| p[1]).fold(0., f32::max);
        assert!(height(&a) > 11. && height(&a) < 17.);
        assert!(height(&b) < 8.);
        assert!(a.positions.iter().chain(&b.positions).all(|p| p[0] >= 0.
            && p[0] <= 8.
            && p[2] >= 0.
            && p[2] <= 8.
            && p[1] >= 2.));
        assert!(a.uvs.iter().all(|uv| uv[0] == 84000.));
        assert!(a.uvs.iter().any(|uv| uv[1] == 0.));
        assert!(a.normals.iter().flatten().all(|v| v.is_finite()));
        assert!(a.indices.len() > b.indices.len());
        assert!(a.colors.iter().all(|c| c[0] >= c[1] && c[1] >= c[2]));
    }
}
