//! Static interior light in source-cell space. A room gets one temporary
//! lattice, shared by the painted floor, its inlays and the solid joinery.
//! Only RGB goes into the terrain buffers. Moving models use the sources.

use bevy::prelude::{Vec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::Placement;
use crate::city_lights::Emitter;
use crate::mesh::{GridGeometry, SurfaceMeshData, TerrainMeshData};

#[path = "minnesota_interiors.rs"]
mod minnesota_interiors;
#[path = "room_light_sources.rs"]
mod sources;
#[cfg(test)]
#[path = "room_light_tests.rs"]
mod tests;

// Floor, worktop and upper wall. Sampling each separately lets a single
// window project at a different depth onto a table than onto the boards.
const STEP: f32 = 1.25;
type Column = [Vec3; 3];

struct Room {
    width: usize,
    height: usize,
    origin: Vec3,
    scale: Vec3,
    light: Vec<Column>,
    blockers: Vec<f32>,
    windows: bool,
    fixtures: Vec<Emitter>,
}

impl Room {
    fn new(frame: &VisualWorldFrame, g: &GridGeometry) -> Option<Self> {
        let size = frame.source_map_size_core_tiles?;
        // Never treat a moving crop as the boundary of a room. Bound the
        // scratch allocation independently of dimensions in custom packs.
        if size.min_element() == 0 || size.max_element() > 64 {
            return None;
        }
        let width = size.x as usize * 2;
        let height = size.y as usize * 2;
        let west = usize::try_from(frame.grid_origin.x.checked_neg()?).ok()?;
        let north = usize::try_from(frame.grid_origin.y.checked_neg()?).ok()?;
        if west + width > g.width || north + height > g.height {
            return None;
        }
        let (x, _, z, _) = g.bounds(west, north);
        Some(Self {
            width,
            height,
            origin: Vec3::new(x, 0., z),
            scale: Vec3::new(g.tile_width, g.tile_height, g.tile_height).recip(),
            light: vec![[Vec3::ZERO; 3]; (width + 1) * (height + 1)],
            blockers: Vec::new(),
            windows: false,
            fixtures: Vec::new(),
        })
    }

    fn local(&self, point: [f32; 3]) -> Vec3 {
        (Vec3::from_array(point) - self.origin) * self.scale
    }

    fn fixture_center(&self, center: Vec2, height: f32) -> Vec3 {
        self.origin + Vec3::new(center.x, height, center.y) / self.scale
    }

    // Project the upper faces of actual furniture and the bottoms of wall
    // panels onto a half-cell height field. Thin legs and moldings share a
    // sample with the furniture above them instead of stacking darkness.
    fn project(&self, surface: &SurfaceMeshData, heights: &mut [f32]) {
        let stride = self.width * 2 + 1;
        for face in surface.indices.as_chunks::<3>().0 {
            let [a, b, c] = face.map(|i| self.local(surface.positions[i as usize]));
            let high = a.max(b).max(c);
            if high.y < 0.28 || high.x < -0.25 || high.z < -0.25 {
                continue;
            }
            let low = a.min(b).min(c);
            if low.y > 0.25 && (low.y > 3. || surface.normals[face[0] as usize][1] < 0.65) {
                continue;
            }
            let x0 = (low.x * 2.).round() as usize;
            let x1 = ((high.x * 2.).round() as usize).min(self.width * 2);
            let z0 = (low.z * 2.).round() as usize;
            let z1 = ((high.z * 2.).round() as usize).min(self.height * 2);
            // Broad raised floors are receivers, not pieces of furniture.
            if x0 > x1 || z0 > z1 || (x1 - x0 > 16 && z1 - z0 > 16) {
                continue;
            }
            for z in z0..=z1 {
                for h in &mut heights[z * stride + x0..=z * stride + x1] {
                    *h = h.max(high.y);
                }
            }
        }
    }

    fn contact(&mut self, mesh: &TerrainMeshData) {
        let stride = self.width * 2 + 1;
        let mut heights = vec![0.; stride * (self.height * 2 + 1)];
        self.project(&mesh.solid, &mut heights);
        self.project(&mesh.textured, &mut heights);
        // A tight contact and a wider penumbra. The two tent kernels share
        // one pass at each 8px boundary, independent of the vertex count.
        for (i, column) in self.light.iter_mut().enumerate() {
            let x = i % (self.width + 1) * 2;
            let z = i / (self.width + 1) * 2;
            let mut shadow = 0.;
            for row in z.saturating_sub(3)..=(z + 3).min(2 * self.height) {
                let dz = z.abs_diff(row);
                for col in x.saturating_sub(3)..=(x + 3).min(2 * self.width) {
                    let dx = x.abs_diff(col);
                    let wide = (4 - dx) * (4 - dz);
                    let near = 2_usize.saturating_sub(dx) * 2_usize.saturating_sub(dz);
                    let weight = 0.56 * near as f32 / 16. + 0.44 * wide as f32 / 256.;
                    shadow += weight * heights[row * stride + col].min(1.);
                }
            }
            let shade = Vec3::new(0.64, 0.55, 0.42) * shadow;
            column[0] -= shade;
            column[1] -= shade * 0.14;
        }
        self.blockers = heights;
    }

    fn illuminate(&mut self, center: Vec2, radius: f32, light: impl Fn(Vec3, &LightPath) -> Vec3) {
        let first = (center - radius).floor();
        let last = (center + radius).ceil();
        let path = LightPath {
            center,
            heights: &self.blockers,
            stride: self.width * 2 + 1,
        };
        for z in first.y as usize..=(last.y as usize).min(self.height) {
            for x in first.x as usize..=(last.x as usize).min(self.width) {
                let column = &mut self.light[z * (self.width + 1) + x];
                for (i, value) in column.iter_mut().enumerate() {
                    let point = Vec3::new(
                        x as f32 - center.x,
                        i as f32 * STEP,
                        z as f32 - center.y,
                    );
                    *value += light(point, &path);
                }
            }
        }
    }

    fn finish(&mut self) {
        // Keep room for the warm sun patches and cool reflected skylight.
        // Rooms without glazing retain the original ambient exposure.
        let ambient = if self.windows {
            Vec3::new(0.77, 0.81, 0.91)
        } else {
            Vec3::ONE
        };
        for light in self.light.iter_mut().flatten() {
            *light = (ambient + *light).clamp(Vec3::splat(0.38), Vec3::splat(1.78));
        }
    }

    fn sample(&self, p: Vec3) -> Vec3 {
        let x = p.x.clamp(0., self.width as f32);
        let z = p.z.clamp(0., self.height as f32);
        let y = (p.y / STEP).clamp(0., 2.);
        let col = (x as usize).min(self.width - 1);
        let row = (z as usize).min(self.height - 1);
        let level = (y as usize).min(1);
        let index = row * (self.width + 1) + col;
        let at = |i: usize| {
            let c = self.light[i];
            c[level].lerp(c[level + 1], y - level as f32)
        };
        let across = |i| at(i).lerp(at(i + 1), x - col as f32);
        across(index).lerp(across(index + self.width + 1), z - row as f32)
    }

    fn paint(&self, surface: &mut SurfaceMeshData) {
        for (&point, [r, g, b, _]) in surface.positions.iter().zip(&mut surface.colors) {
            let gain = self.sample(self.local(point));
            *r *= gain.x;
            *g *= gain.y;
            *b *= gain.z;
        }
    }
}

// Trace only the direct component. Interpolate clearance at the *receiver*
// height, so the top of a desk can catch sun while its far side stays cool.
// Reuse the existing contact field for the lifetime of this one room bake.
struct LightPath<'a> {
    center: Vec2,
    heights: &'a [f32],
    stride: usize,
}

impl LightPath<'_> {
    fn visibility(&self, point: Vec3, emitter: Vec3) -> f32 {
        let ray = emitter - point;
        let span = Vec2::new(ray.x, ray.z).length();
        if span <= 1.5 || self.heights.is_empty() {
            return 1.;
        }
        // Skip the receiving footprint and the luminous fixture itself.
        // A blocker far from the receiver casts a softer, wider penumbra.
        let mut obscured = 0_f32;
        let mut distance = 0.75;
        while distance < span - 0.75 {
            let sample = point + ray * (distance / span);
            let cell = ((self.center + Vec2::new(sample.x, sample.z)) * 2.).round();
            if cell.min_element() >= 0. && cell.x < self.stride as f32
                && let Some(&height) = self.heights.get(cell.y as usize * self.stride + cell.x as usize)
            {
                let spread = 0.22 + 0.095 * distance;
                let cover = ((height - sample.y - 0.08) / spread).clamp(0., 1.);
                obscured = obscured.max(cover);
                if obscured >= 1. {
                    break;
                }
            }
            distance += 0.5;
        }
        1. - obscured * obscured * (3. - 2. * obscured)
    }
}

pub(in crate::mesh) fn bake(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    placements: &[Placement],
) {
    let Some(first) = cells.first() else { return };
    if !frame.map_id.starts_with("Mn")
        || !crate::interior::has_room_perimeter(&frame.map_id, &first.source.tileset_id)
        || cells.len() != grid.width * grid.height
    {
        return;
    }
    let Some(mut room) = Room::new(frame, grid) else {
        return;
    };
    room.contact(mesh);
    sources::add(&mut room, mesh, frame, cells, grid, placements);
    minnesota_interiors::finish(&mut room, mesh, frame, &first.source.tileset_id);
    room.finish();
    room.paint(&mut mesh.solid);
    room.paint(&mut mesh.textured);
    mesh.room_lights.extend(room.fixtures);
}
