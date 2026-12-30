//! Indexed, smooth ring lofts in the supplied human bind space (+Y up, +Z forward).
//! Each ring carries its own skin blend, so shoulders and knees flex with the rig.
use bevy::math::{Quat, Vec3, vec3 as v};
use std::f32::consts::TAU;

pub(crate) const BONES: [&str; 23] = [
    "Hips",
    "Spine",
    "Chest",
    "UpperChest",
    "Head",
    "LeftArm",
    "LeftForeArm",
    "LeftHand",
    "RightArm",
    "RightForeArm",
    "RightHand",
    "LeftUpLeg",
    "LeftLeg",
    "LeftFoot",
    "RightUpLeg",
    "RightLeg",
    "RightFoot",
    "LeftHandIndex1",
    "LeftHandIndex2",
    "LeftHandThumb1",
    "RightHandIndex1",
    "RightHandIndex2",
    "RightHandThumb1",
];
// The supplied rig curls the four fingers together, separately from the thumb.
pub(crate) const DIGITS: [[u16; 3]; 2] = [[17, 18, 19], [20, 21, 22]];
pub(super) const HIPS: u16 = 0;
pub(super) const SPINE: u16 = 1;
pub(super) const CHEST: u16 = 2;
pub(super) const SHOULDERS: u16 = 3;
pub(super) const HEAD: u16 = 4;
pub(super) const SIDES: [(f32, u16, u16); 2] = [(1., 5, 11), (-1., 8, 14)];

pub(super) fn shade(rgb: u32, factor: f32) -> u32 {
    let ch = |n: u32| (((rgb >> n & 255) as f32 * factor).round().clamp(0., 255.) as u32) << n;
    ch(16) | ch(8) | ch(0)
}
pub(super) fn pigment(rgb: u32) -> [f32; 4] {
    // The cast uses eight-bit swatches, including the many individually
    // shaded vertices on cloth and hair. Decode each channel only once.
    static LINEAR: std::sync::LazyLock<[f32; 256]> = std::sync::LazyLock::new(|| {
        std::array::from_fn(|level| {
            let c = level as f32 / 255.;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        })
    });
    let table = &*LINEAR;
    let ch = |n: u32| table[((rgb >> n) & 255) as usize];
    [ch(16), ch(8), ch(0), 1.]
}

#[derive(Clone, Copy)]
pub(super) struct Ring {
    center: Vec3,
    rx: f32,
    rz: f32,
    bones: [u16; 2],
    mix: f32,
}
impl Ring {
    pub fn at(bone: u16, center: Vec3, rx: f32, rz: f32) -> Self {
        Self {
            center,
            rx,
            rz,
            bones: [bone, 0],
            mix: 0.,
        }
    }
    pub fn blend(mut self, other: u16, weight: f32) -> Self {
        self.bones[1] = other;
        self.mix = weight;
        self
    }
}

pub(crate) struct Figure {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
    pub joints: Vec<[u16; 4]>,
    pub weights: Vec<[f32; 4]>,
    pub(super) finishes: Vec<(std::ops::Range<usize>, super::detail::Layer)>,
}
impl Default for Figure {
    fn default() -> Self {
        // Reserve a typical fitted outfit and head in a single pass.
        // Larger mantles grow normally. No shared mutable mesh cache.
        const POINTS: usize = 11_264;
        Self {
            positions: Vec::with_capacity(POINTS),
            normals: Vec::with_capacity(POINTS),
            colors: Vec::with_capacity(POINTS),
            indices: Vec::with_capacity(POINTS * 6),
            joints: Vec::with_capacity(POINTS),
            weights: Vec::with_capacity(POINTS),
            finishes: Vec::new(),
        }
    }
}
impl Figure {
    pub(super) fn finish(&mut self, first: usize, layer: super::detail::Layer) {
        if first < self.positions.len() {
            self.finishes.push((first..self.positions.len(), layer));
        }
    }

    pub(super) fn loft(
        &mut self,
        color: u32,
        rotation: Quat,
        sections: usize,
        power: f32,
        rings: &[Ring],
    ) {
        self.shaped_loft(color, rotation, sections, power, rings, |_, _| (1., 1.));
    }

    /// Shape and paint the same cross section before evaluating normals.
    /// The callback supplies radial scale and lightness at each stitch.
    pub(super) fn shaped_loft(
        &mut self,
        color: u32,
        rotation: Quat,
        sections: usize,
        power: f32,
        rings: &[Ring],
        shape: impl Fn(usize, [f32; 2]) -> (f32, f32),
    ) {
        let start = self.positions.len();
        let paint = pigment(color);
        let curve = |f: f32| f.signum() * f.abs().powf(power);
        // Every ring in a loft follows the same unit cross-section.
        // Cache common sizes inline and sample unusually wide sections on demand.
        let sample = |i: usize| {
            let angle = i as f32 * TAU / sections as f32;
            [curve(angle.sin()), curve(angle.cos())]
        };
        let mut axes = [[0.; 2]; 32];
        for (i, axis) in axes.iter_mut().take(sections).enumerate() {
            *axis = sample(i);
        }
        for (row, ring) in rings.iter().enumerate() {
            let edge = if rings.len() >= 4 && row == 0 {
                0.77
            } else if row + 1 == rings.len() {
                1.075
            } else {
                1.
            };
            for i in 0..sections {
                let [x, z] = axes.get(i).copied().unwrap_or_else(|| sample(i));
                let (scale, light) = shape(row, [x, z]);
                let p = ring.center + rotation * (v(ring.rx * x, 0., ring.rz * z) * scale);
                self.positions.push(p.to_array());
                self.colors.push(tint(paint, edge * light));
                self.joints.push([ring.bones[0], ring.bones[1], 0, 0]);
                self.weights.push([1. - ring.mix, ring.mix, 0., 0.]);
            }
        }
        let last = rings.len() - 1;
        let fallback = rotation * Vec3::Z;
        let idx = |j: usize, i: usize| start + j * sections + (i % sections);
        let point = |j, i| Vec3::from_array(self.positions[idx(j, i)]);
        for j in 0..=last {
            for i in 0..sections {
                let right = point(j, i + 1) - point(j, i + sections - 1);
                // A narrow bevel next to a long sleeve should contribute
                // its slope even when the rings are spaced very unevenly.
                let p = point(j, i);
                let before = p - point(j.saturating_sub(1), i);
                let after = point((j + 1).min(last), i) - p;
                let up = before.normalize_or_zero() + after.normalize_or_zero();
                let mut normal = right.cross(up).normalize_or(fallback);
                if j == 0 || j == last {
                    normal =
                        (normal + rotation * Vec3::Y * if j == 0 { -0.6 } else { 0.6 }).normalize();
                }
                self.normals.push(normal.to_array());
                if j < last {
                    let a = idx(j, i) as u32;
                    let b = idx(j, i + 1) as u32;
                    let n = sections as u32;
                    self.indices.extend([a, b, a + n, b, b + n, a + n]);
                }
            }
        }
        for i in 1..sections - 1 {
            let a = idx(0, 0) as u32;
            let b = idx(last, 0) as u32;
            let k = i as u32;
            self.indices
                .extend([a, a + k + 1, a + k, b, b + k, b + k + 1]);
        }
    }

    pub fn oval(&mut self, bone: u16, color: u32, center: Vec3, r: Vec3) {
        self.turned(bone, color, center, r, Quat::IDENTITY);
    }
    pub fn turned(&mut self, bone: u16, color: u32, center: Vec3, r: Vec3, q: Quat) {
        if bone != HEAD && r.max_element() < 0.062 {
            // Shirt buttons, buckles and fingertips never form a broad silhouette.
            let rings = [
                (-0.994, 0.132),
                (-0.677, 0.744),
                (0., 1.),
                (0.677, 0.744),
                (0.994, 0.132),
            ]
            .map(|(h, w)| Ring::at(bone, center + q * Vec3::Y * (r.y * h), r.x * w, r.z * w));
            self.loft(color, q, 8, 1., &rings);
            return;
        }
        let rings = [
            (-0.99, 0.14),
            (-0.77, 0.64),
            (-0.37, 0.93),
            (0., 1.),
            (0.37, 0.93),
            (0.77, 0.64),
            (0.99, 0.14),
        ]
        .map(|(h, w)| Ring::at(bone, center + q * Vec3::Y * (r.y * h), r.x * w, r.z * w));
        self.loft(
            color,
            q,
            if r.max_element() > 0.28 { 16 } else { 10 },
            1.,
            &rings,
        );
    }
    pub fn block(&mut self, bone: u16, color: u32, center: Vec3, r: Vec3) {
        let rings = [(-1., 0.86), (-0.8, 1.), (0.8, 1.), (1., 0.86)]
            .map(|(h, w)| Ring::at(bone, center + Vec3::Y * (r.y * h), r.x * w, r.z * w));
        let sides = if bone != HEAD && r.max_element() < 0.106 {
            8
        } else {
            12
        };
        self.loft(color, Quat::IDENTITY, sides, 0.34, &rings);
    }
    pub fn taper(&mut self, bone: u16, color: u32, a: Vec3, b: Vec3, r: f32, end: f32) {
        let q = Quat::from_rotation_arc(Vec3::Y, (b - a).normalize());
        let rings = [
            (0., r * 0.82),
            (0.12, r),
            (0.82, end * 0.87 + r * 0.13),
            (1., end),
        ]
        .map(|(t, w)| Ring::at(bone, a.lerp(b, t), w, w));
        let sides = if bone != HEAD && r.max(end) < 0.029 {
            6
        } else {
            8
        };
        self.loft(color, q, sides, 1., &rings);
    }
    pub fn line(&mut self, bone: u16, color: u32, a: Vec3, b: Vec3, r: f32) {
        self.taper(bone, color, a, b, r, r);
    }
    pub fn hoop(&mut self, bone: u16, color: u32, p: Vec3, rx: f32, ry: f32, r: f32) {
        self.fabric(24, 8, false, |i, j| {
            let a = i as f32 * TAU / 24.;
            let b = j as f32 * TAU / 8.;
            let pos = p + v(
                (rx + r * b.cos()) * a.cos(),
                (ry + r * b.cos()) * a.sin(),
                r * b.sin(),
            );
            Stitch::new(pos, bone, color)
        });
    }
    /// Parametric patch. The row and column counts are intervals, inclusive
    /// of both endpoints. Use the same seam samples to fit piping and linings.
    pub(super) fn fabric(
        &mut self,
        cols: usize,
        rows: usize,
        reverse: bool,
        mut point: impl FnMut(usize, usize) -> Stitch,
    ) {
        let start = self.positions.len();
        let stride = cols + 1;
        for row in 0..=rows {
            for col in 0..=cols {
                let s = point(col, row);
                self.positions.push(s.p.to_array());
                self.colors.push(tint(pigment(s.rgb), s.light));
                self.joints.push([s.bones[0], s.bones[1], 0, 0]);
                self.weights.push([1. - s.t, s.t, 0., 0.]);
            }
        }
        let at = |x, y| Vec3::from_array(self.positions[start + y * stride + x]);
        // A closed patch repeats its edge for the lining and trim. Use
        // both neighbors there so the cel boundary crosses uninterrupted.
        // A slit or a patch tapering to a point stays open along that axis.
        let around = cols > 2 && (0..=rows).all(|y| at(0, y).abs_diff_eq(at(cols, y), 1e-5));
        let across = rows > 2 && (0..=cols).all(|x| at(x, 0).abs_diff_eq(at(x, rows), 1e-5));
        let neighbors = |i: usize, last: usize, closed: bool| {
            if closed && (i == 0 || i == last) {
                (last - 1, 0, 1)
            } else {
                (i.saturating_sub(1), i, (i + 1).min(last))
            }
        };
        for y in 0..=rows {
            let (bottom, row, top) = neighbors(y, rows, across);
            for x in 0..=cols {
                let (left, col, right) = neighbors(x, cols, around);
                let dx = at(right, row) - at(left, row);
                let dy = at(col, top) - at(col, bottom);
                let n = dx.cross(dy).normalize_or(Vec3::Z);
                self.normals.push((if reverse { -n } else { n }).to_array());
                if y < rows && x < cols {
                    let a = (start + y * stride + x) as u32;
                    let b = a + stride as u32;
                    if reverse {
                        self.indices.extend([a, b, a + 1, b, b + 1, a + 1]);
                    } else {
                        self.indices.extend([a, a + 1, b, b, a + 1, b + 1]);
                    }
                }
            }
        }
    }
}
fn tint([r, g, b, _]: [f32; 4], light: f32) -> [f32; 4] {
    [
        (r * light).min(1.),
        (g * light).min(1.),
        (b * light).min(1.),
        1.,
    ]
}
#[derive(Copy, Clone)]
pub(super) struct Stitch {
    pub p: Vec3,
    pub rgb: u32,
    pub light: f32,
    bones: [u16; 2],
    t: f32,
}
impl Stitch {
    pub fn new(p: Vec3, bone: u16, rgb: u32) -> Self {
        Self {
            p,
            rgb,
            bones: [bone, 0],
            t: 0.,
            light: 1.,
        }
    }
    pub fn blend(mut self, other: u16, t: f32) -> Self {
        self.bones[1] = other;
        self.t = t;
        self
    }
    pub fn lit(mut self, factor: f32) -> Self {
        self.light = factor;
        self
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use bevy::math::Vec3;

    use super::{Figure, HEAD, Stitch};

    #[test]
    fn wrapped_fabric_shares_normals_but_open_edges_remain_independent() {
        let mut m = Figure::default();
        m.hoop(HEAD, 0xffffff, Vec3::ZERO, 0.45, 0.36, 0.04);
        for row in 0..=8 {
            assert_eq!(m.normals[row * 25], m.normals[row * 25 + 24]);
        }
        for col in 0..=24 {
            assert_eq!(m.normals[col], m.normals[8 * 25 + col]);
        }

        let start = m.normals.len();
        m.fabric(8, 1, false, |i, j| {
            let (x, z) = (PI * i as f32 / 8.).sin_cos();
            Stitch::new(Vec3::new(x, j as f32, z), HEAD, 0xffffff)
        });
        assert!(m.normals[start][2] > 0.9);
        assert!(m.normals[start + 8][2] < -0.9);
    }
}
