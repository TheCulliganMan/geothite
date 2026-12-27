//! Indexed, closed lofts for articulated figures. A single vertex at each
//! pole avoids both pinholes and zero-area triangles when a section tapers.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::{Mat3, Quat, Vec3};

use super::seams::{self, Oval};
use super::{CREST, Gaze, HEAD, LEFT, LEFT_FOOT, LEFT_HIND, LEFT_TIP};
use crate::mesh::SurfaceMeshData;
use crate::regional_species::{BRUSH, EYE_TRACKS, EYES, JAW, LEFT_BROW, RIGHT_BROW};
use crate::species_rig::{self, Anatomy};

pub(super) type Point = [i32; 3];

pub(super) const WHITE: usize = 0;
pub(super) const LIGHT: usize = 1;
pub(super) const DARK: usize = 2;
pub(super) const INK: usize = 3;

// Interpolate proportions, never RGB channels. The remaining weight is ink.
const PIGMENTS: [Vec3; 4] = [Vec3::X, Vec3::Y, Vec3::Z, Vec3::ZERO];

// The superellipsoid surface and its normal must use the same exponent.
const ROUNDNESS: f32 = 0.43;

fn point(p: Point) -> Vec3 {
    Vec3::from_array(p.map(|n| n as f32))
}

pub(crate) struct Model {
    pub(crate) mesh: SurfaceMeshData,
    pub(crate) parts: Vec<Anatomy>,
    pub(crate) owners: Vec<usize>,
    pub(crate) neck: Vec3,
    pub(crate) tail: Option<[Vec3; 2]>,
    pub(crate) hinges: [Option<Vec3>; EYES],
    pub(crate) eyes: Vec<EyeLine>,
    pub(crate) paint: Vec<[u8; 3]>,
    palette: [[u8; 3]; 4],
    pub(super) gaze: Gaze,
    ovals: Vec<Oval>,
}

/// A matched pair shares a blink axis. A second face, stalk or tail
/// carries its own pair so that an eye never swims across the skin.
pub(crate) struct EyeLine {
    pub(crate) parent: usize,
    pub(crate) height: f32,
    pub(crate) radius: f32,
}

#[derive(Clone, Copy)]
enum Shape {
    Oval,
    Iris,
    Block,
    Leaf,
    Taper { base: f32, tip: f32 },
}

impl Shape {
    // Unit longitudinal position and cross-section radius.
    fn section(self, t: f32) -> (f32, f32) {
        let (sin, cos) = (PI * t - FRAC_PI_2).sin_cos();
        match self {
            Self::Oval | Self::Iris => (sin, cos),
            Self::Block => (rounded(sin), rounded(cos)),
            Self::Leaf => (sin, cos * cos),
            Self::Taper { base, tip } => {
                // Two close rings bevel the caps. Cones need no end ring
                // where the cross-section vanishes.
                let u = (1.12 * t - 0.06).clamp(0., 1.);
                let radius = base + u * (tip - base);
                let bevel = 1. - 0.24 * ((u - 0.5).abs() * 2.).powi(12);
                (2. * u - 1., radius * bevel)
            }
        }
    }
}

fn rounded(x: f32) -> f32 {
    if x.abs() < 0.00001 {
        0.
    } else {
        x.signum() * x.abs().powf(ROUNDNESS)
    }
}

impl Model {
    pub(super) fn new(palette: [[u8; 3]; 4], gaze: Gaze) -> Self {
        Self {
            mesh: SurfaceMeshData::default(),
            parts: Vec::new(),
            owners: Vec::new(),
            neck: Vec3::ZERO,
            tail: None,
            hinges: [None; EYES],
            eyes: Vec::new(),
            paint: Vec::new(),
            ovals: Vec::new(),
            palette,
            gaze,
        }
    }

    /// Place a joint at the actual fold or root of an appendage.
    /// Use the same sculpt coordinates as the surfaces it carries.
    pub(super) fn hinge(&mut self, joint: usize, pivot: Point) {
        self.hinges[joint] = Some(point(pivot));
    }

    /// Anchor the travelling bend at the spine and fin.
    /// Both points use the sculpt's coordinates.
    pub(super) fn tail_pivots(&mut self, base: Point, tip: Point) {
        self.tail = Some([point(base), point(tip)]);
    }

    /// A mammal's tail follows its pelvis, leaving both arms independent.
    pub(super) fn brush(&mut self, base: Point) -> usize {
        self.hinges[BRUSH] = Some(point(base));
        BRUSH
    }

    pub(super) fn jaw(&mut self, hinge: Point) -> usize {
        self.hinges[JAW] = Some(point(hinge));
        JAW
    }

    pub(super) fn brow(&mut self, center: Point, color: usize, radii: Point, tilt: i32) {
        let joint = if center[0] < 0 { LEFT_BROW } else { RIGHT_BROW };
        self.hinges[joint] = Some(point(center));
        self.tilt(joint, color, center, radii, [0, 0, tilt]);
    }

    pub(super) fn finish(&mut self) {
        seams::blend(&mut self.mesh, &self.ovals);
        let (min, max) =
            species_rig::point_bounds(self.mesh.positions.iter().copied().map(Vec3::from_array));
        let base = ((min + max) * 0.5).with_y(min.y);
        for pivot in self.hinges.iter_mut().flatten() {
            *pivot = (*pivot - base) / (max.y - min.y);
        }
        for line in &mut self.eyes {
            line.height = (line.height - base.y) / (max.y - min.y);
            line.radius /= max.y - min.y;
        }
        self.tail = self
            .tail
            .map(|pivots| pivots.map(|p| (p - base) / (max.y - min.y)));
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for (p, &owner) in self.mesh.positions.iter_mut().zip(&self.owners) {
            let v = (Vec3::from_array(*p) - base) / (max.y - min.y);
            *p = v.to_array();
            if owner == HEAD
                || (owner >= EYES && self.eyes[(owner - EYES) / EYE_TRACKS].parent == HEAD)
            {
                lo = lo.min(v);
                hi = hi.max(v);
            }
        }
        self.neck = if lo.is_finite() {
            // Follow the actual jaw on low, long-bodied and upright species.
            (lo + 0.40 * (hi - lo)).with_x((lo.x + hi.x) * 0.5)
        } else {
            Vec3::Y * 0.55
        };
        self.paint = super::shading::bake(&mut self.mesh, &self.parts, &self.owners);
        super::shading::apply_palette(&self.paint, self.palette, &mut self.mesh.colors);
        self.mesh.positions.shrink_to_fit();
        self.mesh.normals.shrink_to_fit();
        self.mesh.colors.shrink_to_fit();
        self.mesh.uvs.shrink_to_fit();
        self.mesh.indices.shrink_to_fit();
    }

    fn loft(&mut self, joint: usize, color: usize, center: Vec3, basis: Mat3, shape: Shape) {
        let mesh = &mut self.mesh;
        let first = mesh.positions.len();
        let size = basis
            .x_axis
            .length()
            .max(basis.z_axis.length())
            .max(basis.y_axis.length());
        // Spend the extra rings on broad silhouettes and the rims of
        // small round parts. Fine markings keep their compact topology.
        let round = matches!(shape, Shape::Oval | Shape::Block);
        let (sides, rows) = if matches!(shape, Shape::Iris) {
            (16, 10)
        } else if round && size >= 20. {
            (24, 14)
        } else if size >= 20. {
            (20, 12)
        } else if round && size >= 9. {
            (16, 10)
        } else if size >= 9. {
            (16, 8)
        } else if round && size >= 4. {
            (12, 6)
        } else {
            (8, 6)
        };
        let smooth = !matches!(shape, Shape::Taper { .. });
        let normal_matrix = basis.inverse().transpose();
        for row in 0..=rows {
            let pole = row == 0 || row == rows;
            let (y, radius) = shape.section(row as f32 / rows as f32);
            for col in 0..if pole { 1 } else { sides } {
                let (mut z, mut x) = (TAU * col as f32 / sides as f32).sin_cos();
                if matches!(shape, Shape::Block) {
                    x = rounded(x);
                    z = rounded(z);
                }
                let local = if pole {
                    Vec3::Y * if row == 0 { -1. } else { 1. }
                } else {
                    Vec3::new(x * radius, y, z * radius)
                };
                mesh.positions.push((center + basis * local).to_array());
                let mut paint = PIGMENTS[color];
                // Lift broad black forms just enough for light to describe
                // the volume. Preserve solid ink on pupils, claws and lines.
                if color == INK && size >= 9. && joint < EYES {
                    paint = PIGMENTS[WHITE] * 0.014;
                }
                if matches!(shape, Shape::Leaf) && size >= 10. {
                    // A folded central rib and a darker turned edge on both
                    // faces of a leaf. The markings taper with the section.
                    let rib = (radius - 3.6 * x.abs()).max(0.);
                    paint *= 1. - 0.18 * x * x;
                    paint = paint.lerp(PIGMENTS[WHITE], 0.068 * rib);
                }
                mesh.colors.push(paint.extend(1.).to_array());
                // The gradient of the implicit surface is independent of
                // the triangle diagonals. It stays smooth on elongated
                // cheeks and the corners of a rounded box.
                let normal = match shape {
                    Shape::Oval | Shape::Iris => normal_matrix * local,
                    Shape::Block => {
                        normal_matrix * (local.signum() * local.abs().powf(2. / ROUNDNESS - 1.))
                    }
                    // A leaf has section radius 1 - y². Its analytic
                    // tangent avoids diagonal creases across long petals.
                    Shape::Leaf if pole => normal_matrix * local,
                    Shape::Leaf => normal_matrix * Vec3::new(x, 2. * y, z),
                    Shape::Taper { .. } => Vec3::ZERO,
                };
                mesh.normals.push(normal.to_array());
                mesh.uvs.push([0.; 2]);
                self.owners.push(joint);
            }
        }
        let part = match shape {
            Shape::Block => "block",
            Shape::Oval => "oval",
            Shape::Iris => "iris",
            Shape::Leaf => "leaf",
            Shape::Taper { .. } => "taper",
        };
        if matches!(shape, Shape::Oval) && joint < EYES && size >= 6. {
            self.ovals
                .push(Oval::new(first..mesh.positions.len(), center, basis, color));
        }
        self.close_loft(first, [sides, rows], part, smooth);
    }

    pub(super) fn pigment(&self, index: usize) -> Vec3 {
        PIGMENTS[index]
    }

    /// Sweep closed sections between two poles. Sample each ring by its
    /// index and angle, in the same winding order as the simpler shapes.
    pub(super) fn surface(
        &mut self,
        joint: usize,
        part: &str,
        [sides, rows]: [u32; 2],
        sample: impl Fn(u32, f32) -> (Vec3, Vec3),
    ) {
        let first = self.mesh.positions.len();
        for row in 0..=rows {
            let count = if row == 0 || row == rows { 1 } else { sides };
            for col in 0..count {
                let (point, color) = sample(row, TAU * col as f32 / sides as f32);
                self.mesh.positions.push(point.to_array());
                self.mesh.colors.push(color.extend(1.).to_array());
                self.mesh.normals.push([0.; 3]);
                self.mesh.uvs.push([0.; 2]);
                self.owners.push(joint);
            }
        }
        self.close_loft(first, [sides, rows], part, false);
        // Curved mirrored limbs and recessed cavities can traverse their
        // longitudinal path in opposite directions. Each closed piece has
        // one outward orientation regardless of the chosen control frame.
        // Existing outward-authored surfaces are untouched.
        let last = self.parts.last().expect("closed surface");
        let mut volume = 0_f64;
        let origin = Vec3::from_array(self.mesh.positions[first]);
        for tri in self.mesh.indices[last.indices.clone()].as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| Vec3::from_array(self.mesh.positions[i as usize]) - origin);
            volume += f64::from(a.dot((b - a).cross(c - a)));
        }
        if volume < 0. {
            let (triangles, _) = self.mesh.indices[last.indices.clone()].as_chunks_mut::<3>();
            for tri in triangles {
                tri.swap(1, 2);
            }
            for normal in &mut self.mesh.normals[last.vertices.clone()] {
                *normal = normal.map(|v| -v);
            }
        }
    }

    fn close_loft(&mut self, first: usize, [sides, rows]: [u32; 2], part: &str, smooth: bool) {
        let mesh = &mut self.mesh;
        let start = mesh.indices.len();
        let joint = self.owners[first];
        let ring = |row: u32, col: u32| first as u32 + 1 + (row - 1) * sides + col % sides;
        let position = |id: u32| Vec3::from_array(mesh.positions[id as usize]);
        let mut accumulate = |indices: &[u32], normal: Vec3| {
            let unit = normal.normalize_or_zero();
            for &id in indices {
                let n = &mut mesh.normals[id as usize];
                *n = (Vec3::from_array(*n) + unit).to_array();
            }
        };
        for col in 0..sides {
            mesh.indices
                .extend([first as u32, ring(1, col), ring(1, col + 1)]);
            for row in 1..rows - 1 {
                let a = ring(row, col);
                let b = ring(row + 1, col);
                let c = ring(row + 1, col + 1);
                let d = ring(row, col + 1);
                mesh.indices.extend([a, b, c, a, c, d]);
                if !smooth {
                    // Average the two faces before sharing their normal.
                    // A diagonal otherwise contributes twice on one side
                    // of a curved feather, cheek or petal.
                    let normal = (position(c) - position(a)).cross(position(d) - position(b));
                    accumulate(&[a, b, c, d], normal);
                }
            }
            let end = mesh.positions.len() as u32 - 1;
            let cap = [ring(rows - 1, col), end, ring(rows - 1, col + 1)];
            mesh.indices.extend(cap);
            if !smooth {
                for [a, b, c] in [[first as u32, ring(1, col), ring(1, col + 1)], cap] {
                    accumulate(
                        &[a, b, c],
                        (position(b) - position(a)).cross(position(c) - position(a)),
                    );
                }
            }
        }
        for normal in &mut mesh.normals[first..] {
            *normal = Vec3::from_array(*normal).normalize_or(Vec3::Y).to_array();
        }
        self.parts.push(Anatomy {
            name: format!("{joint}/{part}-{}", self.parts.len()),
            vertices: first..mesh.positions.len(),
            indices: start..mesh.indices.len(),
            material: 0,
        });
    }

    pub(super) fn ball(&mut self, joint: usize, color: usize, center: Point, radii: Point) {
        self.loft(
            joint,
            color,
            point(center),
            Mat3::from_diagonal(point(radii)),
            Shape::Oval,
        );
    }

    pub(super) fn block(&mut self, joint: usize, color: usize, center: Point, radii: Point) {
        self.loft(
            joint,
            color,
            point(center),
            Mat3::from_diagonal(point(radii)),
            Shape::Block,
        );
    }

    pub(super) fn tilt(
        &mut self,
        joint: usize,
        color: usize,
        center: Point,
        radii: Point,
        degrees: Point,
    ) {
        let [x, y, z] = degrees.map(|d| (d as f32).to_radians());
        let rotation =
            Quat::from_rotation_z(z) * Quat::from_rotation_y(y) * Quat::from_rotation_x(x);
        self.loft(
            joint,
            color,
            point(center),
            Mat3::from_quat(rotation) * Mat3::from_diagonal(point(radii)),
            Shape::Oval,
        );
    }

    pub(super) fn pair(&mut self, joint: usize, color: usize, [x, y, z]: Point, radii: Point) {
        let paired = matches!(joint, LEFT | LEFT_TIP | LEFT_FOOT | LEFT_HIND | CREST);
        self.ball(joint, color, [-x.abs(), y, z], radii);
        self.ball(joint + usize::from(paired), color, [x.abs(), y, z], radii);
    }

    pub(super) fn taper(
        &mut self,
        joint: usize,
        color: usize,
        from: Point,
        to: Point,
        base: i32,
        tip: i32,
    ) {
        let (center, axes) = segment(from, to, 1, 1);
        self.loft(
            joint,
            color,
            center,
            axes,
            Shape::Taper {
                base: base as f32,
                tip: tip as f32,
            },
        );
    }

    pub(super) fn leaf(
        &mut self,
        joint: usize,
        color: usize,
        from: Point,
        to: Point,
        width: i32,
        thickness: i32,
    ) {
        let (center, axes) = segment(from, to, width, thickness);
        self.loft(joint, color, center, axes, Shape::Leaf);
    }

    /// Socket and pupil are separate so the gaze moves inside the rim.
    pub(super) fn eye_joints(&mut self, parent: usize, y: i32, size: i32) -> (usize, usize) {
        let height = y as f32;
        let radius = size as f32;
        let index = self
            .eyes
            .iter()
            .position(|line| line.parent == parent && line.height == height)
            .unwrap_or_else(|| {
                self.eyes.push(EyeLine {
                    parent,
                    height,
                    radius,
                });
                self.eyes.len() - 1
            });
        let lid = EYES + index * EYE_TRACKS;
        (lid, lid + 1)
    }

    pub(super) fn eye(&mut self, parent: usize, [x, y, z]: Point, size: i32) {
        let (lid, joint) = self.eye_joints(parent, y, size);
        let r = size as f32;
        let center = point([x, y, z]);
        let start = self.mesh.positions.len();
        self.loft(
            lid,
            INK,
            center,
            Mat3::from_diagonal(Vec3::new(0.78, 1., 0.56) * r),
            Shape::Iris,
        );
        // An ink rim frames the iris. A lighter crescent below the pupil
        // picks up the local pigment under the shade of the upper eyelid.
        let tint = self.pigment(LIGHT).lerp(self.pigment(DARK), 0.22);
        let iris = tint.lerp(self.pigment(WHITE), 0.08) * 0.84;
        let rim = self.pigment(INK);
        for (rgba, &vertex) in self.mesh.colors[start..]
            .iter_mut()
            .zip(&self.mesh.positions[start..])
        {
            let p = (Vec3::from_array(vertex) - center) / r;
            let edge = ((p.z - 0.17) * 7.).clamp(0., 1.);
            let arc = (0.56 - 0.96 * p.y - 0.32 * p.x * p.x).clamp(0., 1.);
            let reflected = (1. - 5.5 * (p.y + 0.75 - 0.58 * p.x * p.x).abs()).max(0.);
            let pigment = iris.lerp(PIGMENTS[WHITE], 0.38 * reflected);
            rgba[..3].copy_from_slice(&rim.lerp(pigment, edge * arc).to_array());
        }
        self.loft(
            joint,
            INK,
            center + Vec3::new(0., 0.09, 0.43) * r,
            Mat3::from_diagonal(self.gaze.pupil() * r),
            Shape::Oval,
        );
        // Recess both catchlights under the iris when the eye shuts.
        self.loft(
            joint,
            WHITE,
            center + Vec3::new(-0.19, 0.35, 0.55) * r,
            Mat3::from_diagonal(Vec3::new(0.23, 0.28, 0.135) * r),
            Shape::Oval,
        );
        if size >= 5 {
            self.loft(
                joint,
                WHITE,
                center + Vec3::new(0.26, -0.31, 0.54) * r,
                Mat3::from_diagonal(Vec3::new(0.105, 0.12, 0.07) * r),
                Shape::Oval,
            );
        }
        self.upper_lid(lid + 2, center, r);
        self.gaze.shape(&mut self.mesh, start, center, r);
    }

    // Bend a tapered oval around the socket. The edge retains its own
    // curvature when the open eye contracts to a line during a blink.
    fn upper_lid(&mut self, joint: usize, center: Vec3, radius: f32) {
        let start = self.mesh.positions.len();
        let width = 0.86;
        let arc = Vec3::new(0., -0.58, -0.24);
        self.loft(
            joint,
            INK,
            center + Vec3::new(0., 0.86, 0.30) * radius,
            Mat3::from_cols(-Vec3::Y * 0.14, Vec3::X * width, Vec3::Z * 0.12) * radius,
            Shape::Oval,
        );
        for (point, normal) in self.mesh.positions[start..]
            .iter_mut()
            .zip(&mut self.mesh.normals[start..])
        {
            let p = Vec3::from_array(*point);
            let t = (p.x - center.x) / (width * radius);
            *point = (p + arc * (radius * t * t)).to_array();
            // Inverse transpose of the bend, a shear along the local X axis.
            let n = Vec3::from_array(*normal);
            *normal = (n - Vec3::X * (2. * t * n.dot(arc) / width))
                .normalize()
                .to_array();
        }
    }

    pub(super) fn eyes(&mut self, joint: usize, [x, y, z]: Point, spacing: i32, size: i32) {
        for side in [-1, 1] {
            self.eye(joint, [x + side * spacing, y, z], size);
        }
    }
}

fn segment(from: Point, to: Point, width: i32, thickness: i32) -> (Vec3, Mat3) {
    let axis = (point(to) - point(from)) * 0.5;
    let across = axis.cross(Vec3::Z).normalize_or(Vec3::X);
    let normal = across.cross(axis).normalize();
    let axes = Mat3::from_cols(across * width as f32, axis, normal * thickness as f32);
    (point(from) + axis, axes)
}
