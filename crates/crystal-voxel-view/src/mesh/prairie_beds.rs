//! The raised beaches at Former Shores and the tilled earth at Field Margin.
//!
//! Each summit carries a level shell bed through changes in the slope
//! of the prairie. Fit the whole drawing before clipping it to the camera.
use std::sync::Arc;

use bevy::math::{IVec2, Vec2, Vec3};
use crystal_render_api::{FIELD_EARTH, SHELL_RIDGE, VisualTerraceDatum, VisualTile, VisualWorldFrame};

use super::new_bark::{lattice, meadow_noise, pebble};
use super::terrace_regions::TerraceSourceRegion;
use super::{GridGeometry, SurfaceMeshData, append_quad_colors, terrace_datum};
use crate::minnesota::frame_snow_cover;
use crate::profile::{JUMP_LEDGE_HEIGHT, SOURCE_TILE_HEIGHT};

const MAP: &str = "MnFormerShores";
const WIDTH: usize = 72;
const HEIGHT: usize = 56;

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn rise(drawing: &[bool], x: usize, z: usize) -> f32 {
    // A separable kernel over the shingle cells rounds the two shoulders
    // without filling the gaps in the survey path.
    let mut coverage = 0.;
    for (v, wz) in [1., 5., 5., 1.].into_iter().enumerate() {
        for (u, wx) in [1., 5., 5., 1.].into_iter().enumerate() {
            if drawing[(z + v - 2) * WIDTH + x + u - 2] {
                coverage += wx * wz;
            }
        }
    }
    let (x, z) = (x as f32, z as f32);
    let grit = meadow_noise(x * 0.53 + 7., z * 0.48);
    let shingle = ease(0.02, 0.83, coverage / 144. + 0.09 * grit);
    let hill = meadow_noise(x * 0.094, z * 0.14);
    let slope = 2.04 - 1.81 * ease(13., 43., z) + hill * 0.48;
    let crest = 3.32 - 1.24 * ease(22., 26., z) - 1.02 * ease(34., 39., z);
    // Pin the north connection, the eastern swale and the outlet to
    // their original datums. Never tilt a fishing pool or the cave sill.
    let into = ease(2., 14., x) * (1. - ease(49., 56., x));
    let out = ease(2., 14., z) * (1. - ease(43., 46., z));
    (slope + (crest - slope) * shingle) * into * out
}

/// Share the corner profile with actor support, paths, flowers and trees.
pub(super) fn fit(regions: &[TerraceSourceRegion], datum: &mut Option<Arc<VisualTerraceDatum>>) {
    let Some(data) = datum else { return };
    let Some(region) = regions.iter().find(|r| r.map == MAP) else { return };
    if region.cells.len() != WIDTH * HEIGHT {
        return;
    }
    let origin = region.cells[0].0;
    let mut drawing = vec![false; WIDTH * HEIGHT];
    let mut shells = 0;
    for (p, source, _) in &region.cells {
        if source.tileset_id.as_ref() != SHELL_RIDGE {
            continue;
        }
        let q = *p - origin;
        if q.x < 0 || q.y < 0 || q.x >= WIDTH as i32 || q.y >= HEIGHT as i32 {
            return;
        }
        drawing[q.y as usize * WIDTH + q.x as usize] = true;
        shells += usize::from(matches!(source.tile_index, 0xc1 | 0xc9 | 0xc6));
    }
    if shells != 3 {
        return;
    }
    let data = Arc::make_mut(data);
    let levels = Arc::make_mut(&mut data.levels);
    for z in 3..46 {
        for x in 3..56 {
            let lift = rise(&drawing, x, z) * SOURCE_TILE_HEIGHT / JUMP_LEDGE_HEIGHT;
            let corner = origin + IVec2::new(x as i32, z as i32) - data.origin;
            for (k, offset) in [IVec2::ZERO, IVec2::Y, IVec2::ONE, IVec2::X].into_iter().enumerate() {
                let q = corner - offset;
                if q.min_element() >= 0 && q.as_uvec2().cmplt(data.size).all() {
                    levels[q.y as usize * data.size.x as usize + q.x as usize][k] += lift;
                }
            }
        }
    }
}

struct Bed<'a> {
    frame: &'a VisualWorldFrame,
    grid: &'a GridGeometry,
}

impl Bed<'_> {
    // Join the plough marks across drawing boundaries in world space.
    // The dark cut and its upturned lip share vertices with one another.
    fn furrow(&self, out: &mut SurfaceMeshData, p: Vec2, at: IVec2) {
        let bands = [
            (-0.32, -0.021, Vec3::new(0.38, 0.18, 0.062)),
            (-0.11, 0.056, Vec3::new(0.45, 0.218, 0.096)),
            (0.023, 0.016, Vec3::new(0.139, 0.054, 0.023)),
            (0.125, 0.089, Vec3::new(0.305, 0.121, 0.049)),
            (0.29, -0.016, Vec3::new(0.466, 0.204, 0.072)),
        ];
        let sample = |i: usize, k: usize| {
            let (offset, height, color) = bands[k];
            let u = i as f32 * 0.25;
            let t = at.x as f32 + u;
            let noise = meadow_noise(t * 1.25, at.y as f32 * 0.64);
            let wave = 0.5 + 0.074 * (0.81 * t).cos() + 0.11 * (noise - 0.5);
            let depth = 0.31 + 0.86 * noise;
            let local = p + Vec2::new(u, wave + offset);
            let paint = (color * (0.86 + noise * 0.31)).extend(1.).to_array();
            (self.point(local, height * depth), paint)
        };
        for i in 0..4 {
            for k in 0..bands.len() - 1 {
                let q = [sample(i, k), sample(i, k + 1), sample(i + 1, k + 1), sample(i + 1, k)];
                let normal = (q[2].0 - q[0].0).cross(q[3].0 - q[1].0).normalize_or_zero();
                append_quad_colors(
                    out, q.map(|(p, _)| p.to_array()), normal.to_array(),
                    [crate::scenery_finish::ATLAS_PAINT_UV; 4], q.map(|(_, c)| c),
                );
            }
        }
    }

    // A cut through dark topsoil, lighter clay and a broken crust. Each
    // bank fits inside the west (blocked) half of one field-edge drawing.
    fn exposed_edge(&self, out: &mut SurfaceMeshData, origin: Vec2, grooved: bool, snow: f32) {
        let loam = Vec3::new(0.188, 0.071, 0.026);
        let clay = Vec3::new(0.47, 0.23, 0.098);
        let cap = Vec3::new(0.38, 0.155, 0.042).lerp(Vec3::new(0.74, 0.84, 0.95), snow);
        let strata = [
            (0.03, -0.06, loam), (0.13, 0.21, clay * 0.66), (0.19, 0.53, clay),
            (0.23, 0.64, loam), (0.35, 0.94, loam * 1.42), (0.58, 1.02, cap),
            (1.15, 0.92, cap * 1.13), (1.62, 0.60, cap), (1.97, -0.06, loam),
        ];
        let sample = |j: usize, k: usize| {
            let (x, y, pigment) = strata[k];
            let t = j as f32 / 32.;
            let z = 4. * t;
            let noise = lattice(j as i32, 6 + k as i32);
            let end = (4. * t * (1. - t)).sqrt();
            let groove = if grooved && k >= 3 && matches!(j, 6 | 11 | 16) { 1. } else { 0. };
            let p = origin + Vec2::new(
                1. + (x - 1.) * end * (0.89 + 0.118 * noise),
                z + (x - 0.5) * 0.23 * end,
            );
            let h = y * end * (0.81 + 0.21 * noise - 0.19 * groove) - (1. - end) * 0.11;
            let color = pigment * (0.87 + 0.18 * noise - 0.53 * groove);
            (self.point(p, h), color.extend(1.).to_array())
        };
        for j in 0..32 {
            for k in 0..strata.len() - 1 {
                let points = [sample(j, k), sample(j + 1, k), sample(j + 1, k + 1), sample(j, k + 1)];
                let n = (points[2].0 - points[0].0).cross(points[3].0 - points[1].0).normalize_or_zero();
                if n != Vec3::ZERO {
                    append_quad_colors(
                        out, points.map(|(p, _)| p.to_array()), n.to_array(),
                        [crate::scenery_finish::ATLAS_PAINT_UV; 4], points.map(|(_, c)| c),
                    );
                }
            }
            let grain = lattice(j as i32, 42);
            let p = origin + Vec2::new(0.1 + grain * 0.32, (j as f32 + 0.5) * 0.125);
            pebble(out, self.point(p, 0.), (0.06 + grain * 0.19) * self.grid.tile_width, grain * 6., clay);
        }
    }

    fn point(&self, p: Vec2, relief: f32) -> Vec3 {
        let g = self.grid;
        let q = self.frame.grid_origin.as_vec2() + p;
        let h = terrace_datum::sample(self.frame.terrace_datum.as_deref(), q).unwrap_or(0.);
        Vec3::new(
            g.origin_x + p.x * g.tile_width,
            (h * JUMP_LEDGE_HEIGHT / SOURCE_TILE_HEIGHT + relief) * g.tile_height,
            g.origin_z + p.y * g.tile_height,
        )
    }

    // Form the ridges of a valve from hinge to fluted edge. Anchor the thin
    // outside lip in the gravel. A second fragment marks the split outcrop.
    fn valve(
        &self,
        mesh: &mut SurfaceMeshData,
        center: Vec2,
        size: f32,
        turn: f32,
        tint: Vec3,
    ) {
        let axis = Vec2::from_angle(turn);
        let point = |i: usize, j: usize| {
            let u = i as f32 / 18.;
            let v = [0.022, 0.23, 0.52, 0.77, 0.94, 1.][j];
            let rib = (i % 2) as f32;
            let phi = (u - 0.5) * 2.32;
            let r = v * (0.97 + rib * 0.03);
            let radial = Vec2::new(phi.sin() * r * 0.91, phi.cos() * r - 0.54);
            let arch = (4. * u * (1. - u)).sqrt();
            let hump = (4_f32 * v * (1. - v)).sqrt();
            let lift = 0.034 + arch * hump * (0.235 + 0.045 * rib);
            let height = if j == 5 { -0.036 } else { lift };
            let light = [0.48, 0.82, 0.94, 0.88, 1.08, 0.58][j] + 0.085 * rib;
            let pos = self.point(center + axis.rotate(radial) * size, height * size);
            (pos, (tint * light).extend(1.).to_array())
        };
        for i in 0..18 {
            for j in 0..5 {
                let vertices = [
                    point(i, j),
                    point(i, j + 1),
                    point(i + 1, j + 1),
                    point(i + 1, j),
                ];
                let p = vertices.map(|v| v.0);
                let normal = (p[2] - p[0]).cross(p[3] - p[1]).normalize_or_zero();
                append_quad_colors(
                    mesh,
                    p.map(|v| v.to_array()),
                    normal.to_array(),
                    [[0.; 2]; 4],
                    vertices.map(|v| v.1),
                );
            }
        }
    }

    fn survey_shell(&self, out: &mut SurfaceMeshData, at: Vec2, glyph: u16) {
        let ivory = Vec3::new(0.92, 0.73, 0.44);
        let russet = Vec3::new(0.61, 0.31, 0.14);
        let p = at + Vec2::ONE;
        match glyph {
            0xc1 => self.valve(out, p, 0.85, -0.31, ivory),
            0xc9 => {
                self.valve(out, p + Vec2::new(0.32, -0.24), 0.59, 0.87, russet);
                self.valve(out, p - Vec2::new(0.21, -0.06), 0.63, -2.45, ivory);
            }
            0xc6 => self.valve(out, p, 0.78, 2.39, ivory.lerp(russet, 0.27)),
            _ => {}
        }
    }
}

/// Keep the shingle and exposed loam on the same surface as the trail.
/// Only surveyed sand cells can receive shells. Grass gaps remain open.
pub(super) fn finish(
    out: &mut SurfaceMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
) {
    let prairie = |name: &str| matches!(name, MAP | "MnFieldMargin");
    if !prairie(&frame.map_id)
        && !frame.source_regions.iter().any(|r| prairie(&r.map_id))
    {
        return;
    }
    let bed = Bed { frame, grid };
    let source = |i: usize| cells[i].source.tileset_id.as_ref();
    let snow = frame_snow_cover(frame, MAP, [35., 28.]);
    let field_snow = frame_snow_cover(frame, "MnFieldMargin", [28., 31.]);
    for (i, uv) in out.uvs.iter().enumerate() {
        let role = (-uv[1] / 10_000.).round() as i32;
        if !(65_000.0..69_000.).contains(&uv[0]) || !matches!(role, 6 | 7 | 9) {
            continue;
        }
        let [x, _, z] = out.positions[i];
        let p = Vec2::new(
            (x - grid.origin_x) / grid.tile_width,
            (z - grid.origin_z) / grid.tile_height,
        );
        // Both sides of a path/turf seam share a tint, even when a grass
        // panel and the sandy face use different subdivisions. Seed the
        // feathering with the source position, independent of material.
        let s = uv[0] - 66_000.;
        let t = uv[1] + 10_000. * role as f32;
        let wash = meadow_noise(s * 1.31, t * 1.53 + 3.);
        let ripple = meadow_noise(s * 3.82 - 7., t * 3.72);
        let skirt = 0.23 * wash + 0.09 * ripple;
        let tile = p.floor().as_ivec2();
        let mut weight = 0_f32;
        let mut soil = false;
        for y in tile.y - 1..=tile.y + 1 {
            for x in tile.x - 1..=tile.x + 1 {
                if x < 0 || y < 0 || x >= grid.width as i32 || y >= grid.height as i32 {
                    continue;
                }
                let bank = source(y as usize * grid.width + x as usize);
                if matches!(bank, SHELL_RIDGE | FIELD_EARTH) {
                    let d = p.distance(Vec2::new(x as f32 + 0.5, y as f32 + 0.5));
                    let influence = 1. - ease(0.24, 1.34, d - skirt);
                    if influence > weight {
                        weight = influence;
                        soil = bank == FIELD_EARTH;
                    }
                }
            }
        }
        if weight > 0. {
            let [r, g, b, alpha] = out.colors[i];
            let (ochre, strength) = if soil {
                (Vec3::new(0.398, 0.175, 0.068), 0.91 * (1. - field_snow))
            } else {
                (Vec3::new(0.63, 0.344, 0.136), 0.67 * (1. - snow))
            };
            let grit = meadow_noise(s * 0.43, t * 0.88);
            let tint = ochre * (0.91 + 0.32 * grit + 0.12 * wash + 0.08 * ripple);
            let color = Vec3::new(r, g, b).lerp(tint, weight * strength);
            out.colors[i] = color.extend(alpha).to_array();
        }
    }
    for (i, tile) in cells.iter().enumerate() {
        let bank = source(i);
        if !matches!(bank, SHELL_RIDGE | FIELD_EARTH) {
            continue;
        }
        let origin = Vec2::new(tile.column as f32, tile.row as f32);
        if bank == FIELD_EARTH {
            let at = frame.scenery_grid_origin_at(tile.column, tile.row) + origin.as_ivec2();
            if tile.source.tile_index == 0x3b && at.x % 4 == 0 && at.y % 4 == 0 {
                bed.exposed_edge(out, origin, at.y == 44, field_snow);
            }
            if tile.source.tile_index != 0x3b && field_snow < 0.8 {
                if at.y % 2 == 1 {
                    bed.furrow(out, origin, at);
                }
                for j in 0..3 {
                    let seed = lattice(at.x * 7 + j, at.y * 43);
                    let p = origin + Vec2::new(0.16 + 0.33 * j as f32, 0.13 + seed * 0.74);
                    pebble(
                        out,
                        bed.point(p, 0.),
                        grid.tile_width * (0.052 + 0.127 * seed),
                        seed * std::f32::consts::TAU,
                        Vec3::new(0.274, 0.129, 0.052) * (0.57 + seed),
                    );
                }
            }
            continue;
        }
        let glyph = tile.source.tile_index;
        if (0xc0..=0xcc).contains(&glyph) {
            bed.survey_shell(out, origin, glyph);
            continue;
        }
        let at = frame.scenery_grid_origin_at(tile.column, tile.row) + origin.as_ivec2();
        let hash = |k: i32| lattice(at.x * 13 + k, at.y * 37 - 3 * k);
        let rim = matches!(glyph, 0x2b..=0x2d | 0x4b..=0x4d);
        let count = if rim {
            2 + (hash(0) * 3.) as i32
        } else {
            (hash(9) * 2.4) as i32
        };
        for j in 0..count {
            let x = (j as f32 + 0.16 + 0.68 * hash(23 + j)) / count as f32;
            let p = origin + Vec2::new(x, 0.16 + 0.68 * hash(31 + j));
            let r = if rim {
                0.087 + 0.235 * hash(11 + j).powi(2)
            } else {
                0.05 + 0.09 * hash(14 + j)
            };
            let tint = Vec3::new(0.24, 0.17, 0.11).lerp(
                Vec3::new(0.74, 0.53, 0.31),
                hash(51 + j),
            );
            let mineral = tint.lerp(Vec3::new(0.79, 0.85, 0.92), snow * hash(68 + j));
            // Some shingle rolls off the crest. Carry smaller fragments
            // down onto the neighboring slope, following the same datum.
            if rim && r > 0.18 {
                let lee = Vec2::from_angle(hash(79 + j) * std::f32::consts::TAU);
                for chip in 0..3 {
                    let axis = lee * (r + 0.13 + 0.35 * hash(102 + j + chip));
                    let at = p + axis + lee.perp() * (hash(118 + j + chip) - 0.5) * 0.44;
                    let size = r * (0.24 + 0.34 * hash(120 + j + chip));
                    let tone = mineral * (0.89 + 0.35 * hash(133 + j + chip));
                    pebble(out, bed.point(at, 0.), grid.tile_width * size, chip as f32 * 2.25, tone);
                }
            }
            pebble(
                out,
                bed.point(p, -0.02 * r),
                grid.tile_width * r,
                5.9 * hash(18 + j),
                mineral,
            );
        }
        if rim && hash(91) < 0.124 && snow < 0.8 {
            bed.valve(
                out,
                origin + Vec2::splat(0.5),
                0.21,
                hash(11) * 6.,
                Vec3::new(0.84, 0.67, 0.44),
            );
        }
    }
}
