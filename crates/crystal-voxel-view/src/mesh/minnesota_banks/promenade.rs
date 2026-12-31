//! Fittings on the river side of the Saint Paul canal walk and the
//! St. Cloud café bank. Coordinates are local eight-pixel source cells.
use std::f32::consts::TAU;

use bevy::math::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use crate::mesh::{GridGeometry, SurfaceMeshData, TerrainMeshData, freshwater, modeled_exteriors::kanto_craft};
use crate::{city_lights, minnesota, profile::CellShape};

type Paint = [f32; 3];
const ENAMEL: Paint = [0.019, 0.095, 0.115];
const BRASS: Paint = [0.89, 0.43, 0.071];
const CREAM: Paint = [1., 0.81, 0.44];
const MASONRY: Paint = [0.42, 0.31, 0.24];
const GERANIUM: Paint = [0.94, 0.035, 0.086];
const BLUE: Paint = [0.038, 0.32, 0.64];
const MINT: Paint = [0.02, 0.51, 0.35];

struct Work<'a> {
    surface: &'a mut SurfaceMeshData,
    origin: Vec3,
    unit: f32,
}

impl Work<'_> {
    fn box_at(&mut self, center: Vec3, size: Vec3, color: Paint) {
        let a = self.origin + (center - size * 0.5) * self.unit;
        let b = self.origin + (center + size * 0.5) * self.unit;
        kanto_craft::block(
            self.surface,
            [a.x, b.x, a.y, b.y, a.z, b.z],
            self.unit * 0.018,
            color,
            -1.,
            self.unit,
        );
    }

    // Narrow hanging wires, turned finials and tapered ceramic pots.
    fn spindle(&mut self, a: Vec3, b: Vec3, r: f32, s: f32, color: Paint) {
        let axis = (b - a).normalize();
        let u = axis.any_orthonormal_vector();
        let v = axis.cross(u);
        let ring = |i: usize| {
            let t = TAU * i as f32 / 6.;
            let d = u * t.cos() + v * t.sin();
            [
                self.origin + (a + d * r) * self.unit,
                self.origin + (b + d * s) * self.unit,
            ]
        };
        let mid = self.origin + (a + b) * (self.unit * 0.5);
        let mut last = ring(0);
        for i in 1..=6 {
            let next = ring(i);
            kanto_craft::face(
                self.surface,
                vec![last[0], next[0], next[1], last[1]],
                mid,
                color,
                -1.,
                self.unit,
            );
            last = next;
        }
    }

    fn bloom(&mut self, center: Vec3, seed: f32, color: Paint) {
        let start = self.surface.positions.len();
        let unit = self.unit;
        let c = self.origin + center * unit;
        let up = Vec3::Y * unit;
        for i in 0..6 {
            let t = seed + i as f32 * TAU / 6.;
            let d = Vec3::new(t.cos(), 0., t.sin()) * unit;
            let w = Vec3::Y.cross(d);
            super::super::leaf(
                self.surface,
                c - up * 0.08,
                c + d * 0.22 - up * 0.03,
                w * 0.068,
                [0.016, 0.13, 0.032, 1.],
                [0.18, 0.41, 0.04, 1.],
            );
            super::super::leaf(
                self.surface,
                c,
                c + d * 0.142 + up * 0.085,
                w * 0.075,
                [color[0] * 0.7, color[1], color[2], 1.],
                [color[0], color[1] + 0.09, color[2] + 0.10, 1.],
            );
        }
        let end = self.surface.positions.len();
        self.surface.uvs[start..end].fill([86100., 0.021]);
        self.spindle(center, center + Vec3::Y * 0.086, 0.061, 0.008, BRASS);
    }

    fn basket(&mut self, at: Vec3, winter: bool) {
        let up = Vec3::Y;
        self.spindle(at - up * 0.43, at, 0.28, 0.5, [0.53, 0.14, 0.059]);
        self.spindle(at - up * 0.12, at - up * 0.065, 0.48, 0.51, BRASS);
        self.spindle(at - up * 0.062, at + up * 0.025, 0.52, 0.52, ENAMEL);
        self.spindle(
            at,
            at + up * 0.045,
            0.51,
            0.001,
            if winter {
                [0.73, 0.85, 0.94]
            } else {
                [0.053, 0.023, 0.01]
            },
        );
        for i in 0..9 {
            let t = i as f32 * TAU / 9.;
            let d = Vec3::new(t.cos(), 0., t.sin());
            if i % 3 == 0 {
                self.spindle(at + d * 0.47, at + up * 0.89, 0.012, 0.014, ENAMEL);
            }
            if winter {
                continue;
            }
            self.bloom(
                at + d * 0.37 + up * (0.08 + 0.05 * t.sin()),
                t,
                [GERANIUM, [0.95, 0.49, 0.08], [0.67, 0.13, 0.54]][i % 3],
            );
            if i % 2 == 0 {
                let top = at + d * 0.52;
                for j in 0..(3 + i % 4) {
                    let c = top + d * 0.044 - up * (j as f32 * 0.108);
                    let tangent = up.cross(d) * if j % 2 == 0 { 0.15 } else { -0.15 };
                    super::super::leaf(
                        self.surface,
                        self.origin + c * self.unit,
                        self.origin + (c + tangent - up * 0.20) * self.unit,
                        (tangent + up * 0.09) * self.unit * 0.48,
                        [0.015, 0.12, 0.047, 1.],
                        [0.22, 0.48, 0.067, 1.],
                    );
                }
            }
        }
        if !winter {
            self.bloom(at + up * 0.18, 0.4, CREAM);
        }
    }

    fn lamp(&mut self, h: f32, winter: bool) {
        let y = Vec3::Y;
        for (a, b, r, s, paint) in [
            (-0.2, 0.53, 0.26, 0.20, ENAMEL),
            (0.53, 0.62, 0.22, 0.22, BRASS),
            (0.62, h, 0.113, 0.075, ENAMEL),
            (h - 0.15, h, 0.12, 0.23, BRASS),
            (h + 0.51, h + 0.59, 0.37, 0.37, ENAMEL),
            (h + 0.59, h + 0.84, 0.37, 0.04, ENAMEL),
            (h + 0.81, h + 0.96, 0.078, 0.005, BRASS),
        ] {
            self.spindle(y * a, y * b, r, s, paint);
        }
        let first = self.surface.positions.len();
        self.spindle(y * h, y * (h + 0.51), 0.21, 0.30, CREAM);
        let last = self.surface.positions.len();
        city_lights::mark_window(self.surface, first..last, first, false);
        for k in 0..6 {
            let t = TAU * k as f32 / 6.;
            let dir = Vec3::new(t.cos(), 0., t.sin());
            self.spindle(
                y * h + dir * 0.21,
                y * (h + 0.51) + dir * 0.30,
                0.024,
                0.024,
                ENAMEL,
            );
        }
        let arm = y * (h - 0.37);
        self.spindle(arm, arm + Vec3::X * 0.94, 0.045, 0.045, ENAMEL);
        self.spindle(arm - y * 0.48, arm + Vec3::X * 0.58, 0.026, 0.026, BRASS);
        self.basket(arm + Vec3::X * 0.82 - y * 0.89, winter);
    }

    fn garland(&mut self, span: f32, height: f32) {
        let point = |t: f32| Vec3::new(span * t, height - 0.72 * 4. * t * (1. - t), 0.);
        let count = (span / 0.87).round() as usize;
        for i in 0..count {
            let sample = |u: f32| point((i as f32 + u) / count as f32);
            self.spindle(sample(0.), sample(1.), 0.021, 0.021, ENAMEL);
            let mid = sample(0.5);
            if i % 2 == 0 {
                let tip = mid - Vec3::Y * 0.18;
                self.spindle(mid, tip, 0.033, 0.053, ENAMEL);
                let first = self.surface.positions.len();
                self.spindle(tip, tip - Vec3::Y * 0.105, 0.055, 0.12, CREAM);
                self.spindle(
                    tip - Vec3::Y * 0.105,
                    tip - Vec3::Y * 0.235,
                    0.12,
                    0.01,
                    CREAM,
                );
                let end = self.surface.positions.len();
                city_lights::mark_window(self.surface, first..end, first, false);
            } else {
                let flag = [sample(0.10), sample(0.90), mid - Vec3::Y * 0.81];
                let tint = [BLUE, GERANIUM, BRASS, MINT][(i / 2) % 4];
                for side in [-1., 1.] {
                    let start = self.surface.positions.len();
                    kanto_craft::face(
                        self.surface,
                        flag.map(|v| self.origin + v * self.unit).to_vec(),
                        self.origin + (mid + Vec3::Z * side) * self.unit,
                        tint,
                        -1.,
                        self.unit,
                    );
                    for k in start..self.surface.positions.len() {
                        let y = (self.surface.positions[k][1] - self.origin.y) / self.unit;
                        self.surface.uvs[k] = [86754., if y < mid.y - 0.52 { 1. } else { 0. }];
                    }
                }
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
) {
    let relevant = |map: &str| {
        matches!(
            map,
            "MnStPaul" | "MnStCloud" | "MnBemidji" | "MnMinneapolis"
        )
    };
    if !relevant(&frame.map_id) && !frame.source_regions.iter().any(|r| relevant(&r.map_id)) {
        return;
    }
    // Work on the first wet row only. The gap under each garland remains open.
    let mut last: Option<(&str, IVec2, Vec3)> = None;
    for (i, t) in cells.iter().enumerate() {
        if shapes[i] != CellShape::Water || t.priority || mesh.authored_cells[i].is_some() {
            continue;
        }
        let map = frame.scenery_map_at(t.column, t.row);
        if !relevant(map) {
            continue;
        }
        let p = frame.scenery_grid_origin_at(t.column, t.row)
            + IVec2::new(t.column as i32, t.row as i32);
        let (start, spacing, sign) = match (map, p.x, p.y) {
            ("MnStPaul", 20..=35, 100..=105) => (21, 7, 1),
            ("MnStCloud", 52..=76, 32..=35) => (54, 9, 1),
            ("MnMinneapolis", 62..=77, 78..=82) => (64, 10, 1),
            ("MnBemidji", 56..=78, 65..=80) => (60, 10, -1),
            _ => continue,
        };
        let Some(bank) = i
            .checked_add_signed(-(sign as isize) * grid.width as isize)
            .filter(|&j| j < cells.len())
        else {
            continue;
        };
        let b = cells[bank];
        if shapes[bank] == CellShape::Water || frame.scenery_map_at(b.column, b.row) != map {
            continue;
        }
        let (w, e, n, s) = grid.bounds(i % grid.width, i / grid.width);
        let unit = grid.tile_height;
        let wet = mesh.footing_heights[i] + CellShape::Water.surface_height(unit);
        let origin = Vec3::new((w + e) * 0.5, wet, (n + s) * 0.5);
        let winter = minnesota::frame_snow_cover(frame, map, p.as_vec2().to_array()) >= 0.5;
        let slot = (p.x - start).rem_euclid(spacing);
        if !winter && matches!(slot, 1 | 2 | 5) {
            let seed = if slot == 1 {
                0.83
            } else if slot == 2 {
                0.24
            } else {
                0.67
            };
            freshwater::pads(&mut mesh.solid, origin, unit * 1.47, seed);
        }
        if slot != 0 || map == "MnBemidji" {
            continue;
        }
        let crest = (mesh.footing_heights[bank] - wet).clamp(0., unit * 1.6);
        let foot = origin - Vec3::Z * (sign as f32 * 0.49 * unit) + Vec3::Y * crest;
        let mut kit = Work {
            surface: &mut mesh.solid,
            origin: foot,
            unit,
        };
        kit.box_at(Vec3::Y * (-0.83), Vec3::new(0.78, 1.80, 0.72), MASONRY);
        kit.box_at(
            Vec3::Y * 0.09,
            Vec3::new(0.90, 0.17, 0.84),
            [0.70, 0.54, 0.38],
        );
        let h = if map == "MnStPaul" { 4.85 } else { 4.25 };
        kit.lamp(h, winter);
        if let Some((owner, prev, base)) = last {
            if owner == map
                && p - prev == IVec2::new(spacing, 0)
                && (foot.y - base.y).abs() < 0.08 * unit
            {
                kit.origin = base;
                kit.garland((foot.x - base.x) / unit, h - 0.23);
            }
        }
        last = Some((map, p, foot));
    }
}
