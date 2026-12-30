//! Join two natural lake edges with a wet, rounded spit or a pocket of
//! gravel. A sector extends only into confirmed liquid quadrants. It
//! neither claims the surface nor changes the support used for traversal.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{IVec2, Vec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::shoreline::{self, Shoreline};
use super::{Edge, deck, granite, lake_margin, natural};
use crate::mesh::new_bark::{ledge_finish, meadow_noise};
use crate::mesh::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors};
use crate::minnesota::{self, habitat::Habitat};
use crate::profile::{CellShape, JUMP_LEDGE_HEIGHT, SOURCE_TILE_HEIGHT};

struct Turn {
    base: Vec3,
    axes: [Vec3; 2],
    lift: Vec3,
    pocket: bool,
    northern: bool,
    inlet: Option<[f32; 2]>,
}

fn inlet_arms(
    grid: &GridGeometry,
    start: usize,
    axes: [Vec3; 2],
    continues: impl Fn(usize, usize) -> bool,
) -> Option<[f32; 2]> {
    let extent = IVec2::new(grid.width as i32, grid.height as i32);
    let point = IVec2::new((start % grid.width) as i32, (start / grid.width) as i32);
    let along = axes.map(|v| {
        IVec2::new((v.x / grid.tile_width) as i32, (v.z / grid.tile_height) as i32)
    });
    let index = |p: IVec2| p.y as usize * grid.width + p.x as usize;
    let run = |k: usize| {
        let mut length = 1.;
        for i in 1..=2 {
            let a = point + along[k] * i;
            let b = a - along[1 - k];
            if a.min(b).min_element() < 0
                || a.max(b).cmpge(extent).any()
                || !continues(index(a), index(b))
            {
                break;
            }
            length += 0.96;
        }
        length
    };
    let arms = [run(0), run(1)];
    (arms[0] > 1. && arms[1] > 1.).then_some(arms)
}

impl Turn {
    // Both axes point toward liquid. Look along one quadrant for an inlet,
    // or around three for a point. Every ring winds the same way in XZ.
    fn rim(&self, t: f32, variation: f32) -> Vec3 {
        let angle = (if self.pocket { t } else { 3. * t - 1. }) * FRAC_PI_2;
        let (sin, cos) = angle.sin_cos();
        let ends = (t * 2. - 1.).abs();
        if let Some([a, b]) = self.inlet {
            // A concave shore joins both banks tangentially. With the
            // longest arms the diagonal reaches at most 0.91 cells per axis,
            // still short of the nearest swimming center at (1, 1).
            let weather = 1. + 0.06 * (angle * 3.3 + 9. * variation).sin() * (1. - ends);
            return (self.axes[0] * a * (1. - sin) + self.axes[1] * b * (1. - cos)) * weather;
        }
        let reach = if self.northern {
            // Broader spits continue the exposed margin through the bend.
            // Both ends remain inside the confirmed liquid quadrant.
            let middle = if self.pocket { 0.56 } else { 0.66 };
            middle + (0.94 - middle) * ends * ends
        } else if self.pocket {
            0.37 + 0.49 * ends * ends
        } else {
            0.42 + 0.43 * ends.powi(4)
        };
        let weathering = 0.94 + 0.10 * (angle * 3.3 + 9. * variation).sin();
        (self.axes[0] * cos + self.axes[1] * sin) * (reach * weathering)
    }

    fn beach(&self, mesh: &mut SurfaceMeshData, mineral: Vec3, seed: f32, snow: bool) {
        let crown = if snow { Vec3::new(0.78, 0.878, 0.944) } else { mineral * 1.22 };
        let wet = mineral * 0.49 + Vec3::new(0.012, 0.029, 0.041);
        let steps = if self.inlet.is_some() {
            12
        } else if self.pocket {
            8
        } else {
            16
        };
        let ring = |i: usize| {
            let t = i as f32 / steps as f32;
            let r = self.rim(t, seed);
            [
                self.base + self.lift * 1.024,
                self.base + r * 0.49 + self.lift * (0.96 + 0.06 * (seed + t * 17.).sin()),
                self.base + r * 0.87 + self.lift * (0.44 + 0.17 * (t * 32.).cos()),
                self.base + r - self.lift * 0.33,
            ]
        };
        let colors = [crown, crown * 0.94, wet, wet * 0.57];
        for i in (0..steps).step_by(2) {
            let a = ring(i);
            let q = [a[0], ring(i + 2)[1], ring(i + 1)[1], a[1]];
            let n = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or_zero();
            let ink = [crown, colors[1], colors[1], colors[1]];
            append_quad_colors(
                mesh,
                q.map(|v| v.to_array()),
                n.to_array(),
                [[0.; 2]; 4],
                ink.map(|rgb| rgb.extend(1.).to_array()),
            );
        }
        // At the end of each arc the sand can recede below the last
        // facet. Carry both exposed ends down below the waterline.
        for end in [0, steps] {
            let profile = ring(end);
            let foot = self.base.y - self.lift.y * 0.48;
            for k in 0..3 {
                let mut a = profile[k];
                let mut b = profile[k + 1];
                let mut ink = [colors[k], colors[k + 1], colors[3], colors[3]];
                if end == steps {
                    std::mem::swap(&mut a, &mut b);
                    ink.swap(0, 1);
                }
                let normal = (b - a).cross(Vec3::NEG_Y).normalize_or_zero();
                let wall = [a, b, Vec3::new(b.x, foot, b.z), Vec3::new(a.x, foot, a.z)];
                append_quad_colors(
                    mesh,
                    wall.map(|v| v.to_array()),
                    normal.to_array(),
                    [[0.; 2]; 4],
                    ink.map(|rgb| rgb.extend(1.).to_array()),
                );
            }
        }
        for i in 0..steps {
            let a = ring(i);
            let b = ring(i + 1);
            for k in 1..3 {
                let p = [a[k], b[k + 1], a[k + 1]];
                let q = [p[0], b[k], p[1], p[2]];
                let normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
                let ink = [k, k, k + 1, k + 1].map(|j| colors[j].extend(1.).to_array());
                append_quad_colors(mesh, q.map(|v| v.to_array()), normal.to_array(), [[0.; 2]; 4], ink);
            }
        }
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    grid: &GridGeometry,
) -> Shoreline {
    let width = grid.width;
    let mut shoreline = Shoreline::default();
    for row in 1..grid.height {
        for col in 1..width {
            let i = row * width + col;
            let ids = [i - width - 1, i - width, i, i - 1];
            let wet = ids.map(|j| shapes[j] == CellShape::Water);
            let count = wet.into_iter().filter(|&w| w).count();
            if count == 0 || count == 4 {
                continue;
            }
            let at = cells[i];
            let map = frame.scenery_map_at(at.column, at.row);
            let region = minnesota::chunk(map).unwrap_or(map);
            let fitted = shoreline::fit_region(region);
            if count == 2 && !fitted {
                continue;
            }
            let pocket = count == 1;
            let northern = lake_margin::northern(map);
            if !northern && !matches!(
                region,
                "MnBrainerd" | "MnDetroitLakes"
                    | "MnBemidji" | "MnMilleLacs" | "MnLakeItasca" | "MnLeechLake"
                    | "MnR03" | "MnR06" | "MnR07" | "MnR11" | "MnR18" | "MnR19"
            ) {
                continue;
            }
            let origin = frame.scenery_grid_origin_at(at.column, at.row);
            let cell = origin + IVec2::new(at.column as i32, at.row as i32);
            let eligible = |j: usize| {
                let tile = cells[j];
                let local = IVec2::new(tile.column as i32, tile.row as i32);
                if frame.scenery_map_at(tile.column, tile.row) != map
                    || tile.priority
                    || frame.scenery_grid_origin_at(tile.column, tile.row) != origin
                    || deck(map, origin + local)
                {
                    return false;
                }
                let claim = mesh.authored_cells[j];
                if shapes[j] == CellShape::Water {
                    claim.is_none() && !minnesota::rapids(&tile.source)
                } else {
                    natural(tile, shapes[j], claim)
                        || northern && crate::mesh::strata::dry_contact(tile, shapes[j], claim)
                }
            };
            let mut liquid = None;
            let mut bank = None;
            let valid = ids.into_iter().all(|j| {
                let height = mesh.footing_heights[j];
                let h = if shapes[j] == CellShape::Water { &mut liquid } else { &mut bank };
                eligible(j) && *h.get_or_insert(height) == height
            });
            let (Some(level), Some(dry)) = (liquid, bank) else { continue };
            let water = level + CellShape::Water.surface_height(grid.tile_height);
            // A raised beach can expose a full course of stone.
            // Follow the same footprint as the graded land above it.
            let graded = crate::mesh::terrace_regions::shore_rounding::graded(map, cell);
            let max_rise = if graded { 1.1 } else { 0.37 };
            if !valid || !(0.04..=max_rise).contains(&((dry - water) / grid.tile_height)) {
                continue;
            }
            if fitted {
                let chart = Vec2::from_array(minnesota::habitat::origin(map)).as_ivec2();
                shoreline.joint(grid, [col, row], cell + chart, wet, water);
            }
            if count == 2 {
                continue;
            }

            // A graded sand plot stands higher at its center than at
            // the water. Start the gravel at the actual shared corner,
            // preserving the support of the original plot and the water.
            let mut lip = dry - water;
            if graded && let Some(datum) = frame.terrace_datum.as_deref() {
                let step = grid.tile_height * JUMP_LEDGE_HEIGHT / SOURCE_TILE_HEIGHT;
                for (k, j) in ids.into_iter().enumerate() {
                    if wet[k] {
                        continue;
                    }
                    let tile = cells[j];
                    let local = IVec2::new(tile.column as i32, tile.row as i32);
                    let plot = frame.grid_origin + local - datum.origin;
                    if plot.min_element() < 0 || plot.as_uvec2().cmpge(datum.size).any() {
                        continue;
                    }
                    let index = plot.y as usize * datum.size.x as usize + plot.x as usize;
                    if let Some(h) = datum.levels.get(index) {
                        let drop = 0.5 * (h[0] + h[2]) - h[[2, 1, 0, 3][k]];
                        lip = lip.min(dry - water - step * drop);
                    }
                }
                lip = lip.max(0.065 * grid.tile_height);
            }
            let Some(corner) = wet.iter().position(|&w| w == pocket) else { continue };
            let [dx, dz] = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]][corner];
            let sign = if pocket { 1. } else { -1. };
            let mut axes = [
                Vec3::X * (grid.tile_width * dx * sign),
                Vec3::Z * (grid.tile_height * dz * sign),
            ];
            if dx * dz < 0. {
                axes.swap(0, 1);
            }
            // Follow each of the two actual shores out of the pocket.
            // A dock, cut, change of level or second corner stops that arm.
            let inlet = if northern && pocket {
                inlet_arms(grid, ids[corner], axes, |a, b| {
                    shapes[a] == CellShape::Water
                        && shapes[b] != CellShape::Water
                        && mesh.footing_heights[a] == level
                        && mesh.footing_heights[b] == dry
                        && eligible(a)
                        && eligible(b)
                })
            } else {
                None
            };
            let (x, _, z, _) = grid.bounds(col, row);
            let bend = Turn {
                base: Vec3::new(x, water, z),
                axes,
                lift: Vec3::Y * lip,
                pocket,
                northern,
                inlet,
            };
            let point = cell.as_vec2().to_array();
            let seed = meadow_noise(point[0] + 31., point[1] - 41.) + 0.5;
            let mut mineral = granite(Habitat::at(map, point), seed);
            if region == "MnR18" {
                mineral = mineral.lerp(Vec3::new(0.51, 0.39, 0.23), 0.46);
            }
            let snow = minnesota::frame_snow_cover(frame, map, point) > 0.45;
            let first = mesh.solid.positions.len();
            bend.beach(&mut mesh.solid, mineral, seed, snow);
            let axis = (axes[0] + axes[1]).normalize_or_zero() * grid.tile_height;
            let edge = Edge {
                origin: bend.base,
                along: Vec3::Y.cross(axis),
                out: axis,
                up: Vec3::Y * grid.tile_height,
                lip: lip / grid.tile_height,
                span: [-0.55, 0.55],
                rise: 0.,
            };
            for (side, t) in [0.274, 0.514, 0.737].into_iter().enumerate() {
                let v = (seed + t * 1.57).fract();
                let r = (if side == 1 { 0.188 } else { 0.106 }) * (0.83 + 0.42 * v);
                let cap = if snow { Vec3::new(0.79, 0.88, 0.94) } else { mineral * (1.11 + v * 0.34) };
                edge.stone(
                    &mut mesh.solid,
                    [(t - 0.5) * 0.87, 0.28 + v * 0.073],
                    [r, r * 0.96],
                    edge.lip * (0.58 + 0.41 * v) + r * 0.45,
                    v,
                    [mineral * 0.75, cap],
                );
            }
            let solid = &mut mesh.solid;
            for (p, uv) in solid.positions[first..].iter().zip(&mut solid.uvs[first..]) {
                *uv = ledge_finish::cliff_material_uv(*p, grid, origin.to_array());
            }
        }
    }
    shoreline
}
