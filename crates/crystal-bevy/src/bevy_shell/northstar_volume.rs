//! Solid models for the opening's native LCD. The camera looks along -Z, so
//! each Y slice can be rasterized independently with one scanline of depth.
//! Poses sample the same volume, including the hole through Kettlurk's chest.

use image::{Rgba, RgbaImage};

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(super) enum View {
    #[default]
    Classic,
    Modeled,
}

impl View {
    pub(super) fn selected(enabled: bool) -> Self {
        if enabled {
            Self::Modeled
        } else {
            Self::Classic
        }
    }
}

/// Half-thickness in source cells and the outward normal of the rounded skin.
#[derive(Clone, Copy)]
pub(super) struct Section {
    radius: f32,
    normal: [f32; 3],
}

/// Fit a rounded solid to the occupied cells, with separate cross sections
/// for limbs and open space. A padded chamfer transform visits each cell twice.
pub(super) fn sections(
    width: usize,
    height: usize,
    occupied: impl Fn(usize) -> bool,
) -> Vec<Section> {
    let stride = width + 2;
    let mut depth = vec![0.0_f32; stride * (height + 2)];
    let index = |i: usize| i + stride + 1 + 2 * (i / width);
    for i in 0..width * height {
        if occupied(i) {
            let p = index(i);
            depth[p] = (depth[p - 1].min(depth[p - stride]) + 1.0)
                .min(depth[p - stride - 1].min(depth[p - stride + 1]) + std::f32::consts::SQRT_2);
        }
    }
    for i in (0..width * height).rev() {
        let p = index(i);
        depth[p] = depth[p]
            .min(depth[p + 1].min(depth[p + stride]) + 1.0)
            .min(depth[p + stride - 1].min(depth[p + stride + 1]) + std::f32::consts::SQRT_2);
    }
    for z in &mut depth {
        if *z > 0.0 {
            *z = (1.0 + (*z - 1.0) * 6.0).sqrt();
        }
    }
    (0..width * height)
        .map(|i| {
            let p = index(i);
            let dx = (depth[p - 1] - depth[p + 1]) * 0.5;
            let dy = (depth[p - stride] - depth[p + stride]) * 0.5;
            let nz = (1.0 + dx * dx + dy * dy).sqrt().recip();
            Section {
                radius: depth[p],
                normal: [dx * nz, dy * nz, nz],
            }
        })
        .collect()
}

#[derive(Clone, Copy)]
pub(super) struct Camera {
    center: f32,
    sin: f32,
    cos: f32,
    size: i32,
    ink: Option<[u8; 3]>,
}

impl Camera {
    pub(super) fn new(center: i32, yaw: f32, size: i32) -> Self {
        let (sin, cos) = yaw.sin_cos();
        Self {
            center: center as f32,
            sin,
            cos,
            size,
            ink: None,
        }
    }

    fn project(self, x: f32, z: f32) -> (f32, f32) {
        (
            self.center + x * self.cos + z * self.sin,
            z * self.cos - x * self.sin,
        )
    }

    fn light(self, color: Rgba<u8>, normal: [f32; 3]) -> Rgba<u8> {
        let [nx, ny, nz] = normal;
        if let Some(ink) = self.ink {
            // The downward-facing strip has one cooler shade per fill.
            // Keep the original outlines and eyes solid at every angle.
            let [r, g, b, a] = color.0;
            if ny < 0.57 || [r, g, b] == ink {
                return color;
            }
            let shade = |v: u8, scale: u16| ((u16::from(v) * scale + 8) / 16) as u8;
            return Rgba([shade(r, 13), shade(g, 12), shade(b, 15), a]);
        }
        // Cold overhead key and blue bounce on the recessed edges.
        let x = nx * self.cos + nz * self.sin;
        let z = nz * self.cos - nx * self.sin;
        let key = (-0.58 * x - 0.70 * ny + 0.41 * z).max(0.0);
        let factor = 0.69 + 0.55 * key;
        let glint = ((key - 0.84).max(0.0) * 255.0).min(f32::from(color[1]) * 0.33);
        let [r, g, b, a] = color.0;
        Rgba([
            (f32::from(r) * factor + glint) as u8,
            (f32::from(g) * factor + glint) as u8,
            (f32::from(b) * (factor + 0.13 * (1.0 - key)) + glint) as u8,
            a,
        ])
    }
}

pub(super) struct Scanline<'a> {
    pixels: &'a mut [u8],
    width: usize,
    camera: Camera,
    depth: [f32; 160],
    y: i32,
}

impl<'a> Scanline<'a> {
    pub(super) fn new(image: &'a mut RgbaImage, camera: Camera, y: i32) -> Self {
        let width = image.width() as usize;
        Self::from_rgba(image, width, camera, y)
    }

    fn from_rgba(pixels: &'a mut [u8], width: usize, camera: Camera, y: i32) -> Self {
        Self {
            pixels,
            width,
            camera,
            depth: [f32::NEG_INFINITY; 160],
            y,
        }
    }

    fn put(&mut self, x: i32, color: Rgba<u8>, rows: i32) {
        let start = self.y.max(0) as usize;
        let end = (self.y + rows).max(0) as usize;
        for y in start..end.min(self.pixels.len() / (self.width * 4)) {
            let i = 4 * (y * self.width + x as usize);
            self.pixels[i..i + 4].copy_from_slice(&color.0);
        }
    }

    pub(super) fn paint(&mut self, x: i32, color: Rgba<u8>) {
        for col in x.max(0)..(x + self.camera.size).min(self.width as i32) {
            self.put(col, color, self.camera.size);
        }
    }

    pub(super) fn draw(&mut self, x: f32, section: Section, color: Rgba<u8>) {
        let camera = self.camera;
        let left = x - camera.center;
        let right = left + camera.size as f32;
        let z = section.radius * camera.size as f32;
        let a = camera.project(left, z);
        let b = camera.project(right, z);
        self.face(a, b, camera.light(color, section.normal));
        // Only the camera-facing lateral wall can contribute. Adjacent
        // thicker sections occlude this face through the same Z buffer.
        if camera.sin > 0.0 {
            self.face(
                camera.project(left, -z),
                a,
                camera.light(color, [-1.0, 0.0, 0.0]),
            );
        } else if camera.sin < 0.0 {
            self.face(
                b,
                camera.project(right, -z),
                camera.light(color, [1.0, 0.0, 0.0]),
            );
        }
    }

    fn face(&mut self, a: (f32, f32), b: (f32, f32), color: Rgba<u8>) {
        let origin = (self.camera.center as i32 - 80).max(0);
        let start = (a.0.round() as i32).max(origin);
        let end = (b.0.round() as i32)
            .min(origin + self.depth.len() as i32)
            .min(self.width as i32);
        if start >= end {
            return;
        }
        let slope = (b.1 - a.1) / (b.0 - a.0);
        for x in start..end {
            let z = a.1 + (x as f32 + 0.5 - a.0) * slope;
            let d = (x - origin) as usize;
            if z > self.depth[d] {
                self.depth[d] = z;
                self.put(x, color, 1);
            }
        }
    }
}

/// An immutable model for one authored runner pose or introduction portrait.
pub(super) struct Model {
    rows: Vec<Vec<(i32, Section, Rgba<u8>)>>,
    width: i32,
    ink: Option<[u8; 3]>,
}

impl Model {
    pub(super) fn new(width: usize, pixels: &[u8]) -> Self {
        let height = pixels.len() / (4 * width);
        let solids = sections(width, height, |i| pixels[i * 4 + 3] != 0);
        let rows = solids
            .chunks_exact(width)
            .enumerate()
            .map(|(y, row)| {
                let mut cells = Vec::new();
                for (x, &section) in row.iter().enumerate() {
                    if section.radius > 0.0 {
                        let i = (y * width + x) * 4;
                        let color = Rgba([pixels[i], pixels[i + 1], pixels[i + 2], 255]);
                        cells.push((x as i32, section, color));
                    }
                }
                cells
            })
            .collect();
        Self {
            rows,
            width: width as i32,
            ink: None,
        }
    }

    /// Use two-tone cel shading with a protected line color on this model.
    pub(super) fn with_ink(mut self, ink: [u8; 3]) -> Self {
        self.ink = Some(ink);
        self
    }

    pub(super) fn draw(&self, image: &mut RgbaImage, left: i32, top: i32, yaw: f32) {
        let width = image.width() as usize;
        self.draw_rgba(image, width, left, top, yaw);
    }

    /// Render directly into an existing RGBA8 LCD or portrait surface. Yaw
    /// is measured in radians about the portrait's center, facing forward.
    pub(super) fn draw_rgba(&self, target: &mut [u8], width: usize, left: i32, top: i32, yaw: f32) {
        self.draw_pose(target, width, [left, top], yaw, 0.0);
    }

    /// The head can turn independently. Fade that extra turn through the
    /// shoulders so the hands follow and the feet remain planted.
    pub(super) fn draw_pose(
        &self,
        target: &mut [u8],
        width: usize,
        [left, top]: [i32; 2],
        yaw: f32,
        twist: f32,
    ) {
        let center = left + self.width / 2;
        let base = Camera::new(center, yaw, 1);
        for (y, row) in self.rows.iter().enumerate() {
            if !row.is_empty() {
                let mut camera = if twist == 0.0 {
                    base
                } else {
                    let t = (1.45 - 1.9 * y as f32 / self.rows.len() as f32).clamp(0.0, 1.0);
                    Camera::new(center, yaw + twist * t * t * (3.0 - 2.0 * t), 1)
                };
                camera.ink = self.ink;
                let mut line = Scanline::from_rgba(target, width, camera, top + y as i32);
                for &(x, section, color) in row {
                    line.draw((left + x) as f32, section, color);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inked_model_keeps_lines_and_uses_one_lower_shade() {
        let ink = Rgba([17, 14, 25, 255]);
        let fill = Rgba([239, 189, 99, 255]);
        let source = RgbaImage::from_fn(13, 13, |x, y| {
            if x == 0 || x == 12 || y == 0 || y == 12 {
                ink
            } else {
                fill
            }
        });
        let mut frame = RgbaImage::new(13, 13);
        Model::new(13, &source)
            .with_ink([ink[0], ink[1], ink[2]])
            .draw(&mut frame, 0, 0, 0.065);
        let shade = *frame.get_pixel(6, 11);
        assert_eq!(*frame.get_pixel(6, 1), fill);
        assert!(ink[0] < shade[0] && shade[0] < fill[0]);
        for (&base, &paint) in source.pixels().zip(frame.pixels()) {
            assert!(paint == base || (base == fill && paint == shade));
        }
    }

    #[test]
    fn northstar_modeled_volume_preserves_holes_and_exposes_sides() {
        let shape = sections(21, 21, |i| {
            let radius = (i % 21).abs_diff(10).max((i / 21).abs_diff(10));
            (3..=9).contains(&radius)
        });
        let at = |x: usize| shape[210 + x].radius;
        assert_eq!(at(10), 0.0);
        assert!(at(4) > at(1) && at(1) > 0.0);
        let mut image = RgbaImage::new(40, 1);
        let mut line = Scanline::new(&mut image, Camera::new(20, 0.6, 1), 0);
        line.draw(20.0, shape[214], Rgba([90, 200, 180, 255]));
        let visible: Vec<_> = image.pixels().filter(|p| p[3] != 0).collect();
        assert!(visible.len() > 3, "a single front cell exposes its flank");
        assert_ne!(visible.first(), visible.last(), "side and front normals");
    }

    #[test]
    fn northstar_modeled_depth_test_is_order_independent() {
        let mut source = RgbaImage::new(17, 17);
        for x in 1..16 {
            for y in 1..16 {
                source.put_pixel(x, y, Rgba([(x * 15) as u8, (y * 15) as u8, 120, 255]));
            }
        }
        let mut model = Model::new(17, &source);
        let mut forward = RgbaImage::new(17, 17);
        let mut reversed = RgbaImage::new(17, 17);
        model.draw(&mut forward, -3, -2, -0.39);
        for row in &mut model.rows {
            row.reverse();
        }
        model.draw(&mut reversed, -3, -2, -0.39);
        assert_eq!(forward, reversed);
        assert!(forward.pixels().filter(|p| p[3] == 255).count() > 130);
    }
}
