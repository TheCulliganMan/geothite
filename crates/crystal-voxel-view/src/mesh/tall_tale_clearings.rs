//! Small field clues on the woodcutters' trail and in the hidden woods.
//! Work in pixels relative to each actual blocked plot. The loose log is
//! absent as soon as the map replaces its block with the open path.

mod camp;
mod winter;

use std::f32::consts::TAU;

use bevy::math::Vec3;
use crystal_render_api::minnesota_places::stillroot;
use crystal_render_api::{VisualTile, VisualWorldFrame, WOODLAND_CLUE};

use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors};
use crate::foliage::Tree;
use crate::minnesota::frame_snow_cover;
use crate::profile::SOURCE_TILE_HEIGHT;
use crate::scenery_finish::ATLAS_PAINT_UV;

fn radial(angle: f32) -> Vec3 {
    Vec3::new(angle.cos(), 0., angle.sin())
}

struct Clearing<'a> {
    mesh: &'a mut SurfaceMeshData,
    anchor: Vec3,
    scale: Vec3,
    snow: f32,
}

impl Clearing<'_> {
    fn face(&mut self, mut p: [Vec3; 4], outward: Vec3, mut colors: [Vec3; 4], uv: [f32; 2]) {
        let mut n = ((p[2] - p[0]) * self.scale)
            .cross((p[3] - p[1]) * self.scale)
            .normalize_or_zero();
        if n == Vec3::ZERO {
            return;
        }
        if n.dot(outward) < 0. {
            p.swap(1, 3);
            colors.swap(1, 3);
            n = -n;
        }
        append_quad_colors(
            self.mesh,
            p.map(|point| (self.anchor + point * self.scale).to_array()),
            n.to_array(),
            [uv; 4],
            colors.map(|color| color.extend(1.).to_array()),
        );
    }

    // A split hoof pressed into a small patch of wet clay. The sloped,
    // broken lip catches daylight without a marker or emissive material.
    fn print(&mut self) {
        let mud = Vec3::new(0.137, 0.105, 0.068);
        let shade = Vec3::new(0.019, 0.045, 0.059);
        let clay =
            Vec3::new(0.109, 0.271, 0.327).lerp(Vec3::new(0.49, 0.604, 0.732), self.snow * 0.64);
        for side in [-1., 1.] {
            let p = Vec3::new(8. + side * 3.22, 0.18, 8. - side * 0.69);
            let edge = |i: i32| {
                let a = i as f32 * TAU / 20.;
                let (s, c) = a.sin_cos();
                let x = c * (2.87 + s * 0.58) + side * s * 0.61;
                Vec3::new(x, 0., s * 5.46) * (1. + 0.059 * (a * 5.2).sin())
            };
            for i in 0..20 {
                let a = edge(i);
                let b = edge(i + 1);
                let lip = p + Vec3::Y * (0.59 + 0.12 * side);
                self.face(
                    [p, p + a * 0.72, p + b * 0.72, p],
                    Vec3::Y,
                    [shade, clay * 0.64, clay * 0.64, shade],
                    ATLAS_PAINT_UV,
                );
                self.face(
                    [p + a * 0.72, lip + a, lip + b, p + b * 0.72],
                    Vec3::Y,
                    [shade, clay, clay, shade],
                    ATLAS_PAINT_UV,
                );
                self.face(
                    [p + a * 1.27, lip + a, lip + b, p + b * 1.27],
                    Vec3::Y,
                    [mud, clay, clay, mud],
                    ATLAS_PAINT_UV,
                );
            }
        }
    }

    fn clue(&mut self, block: u16) {
        let point = Vec3::new;
        match block {
            0x81 => self.print(),
            0x82 => {
                self.bole(point(1., 3.6, 9.), point(31., 4., 8.), 4., false);
                self.bole(point(3., 8., 7.), point(27., 8., 5.), 3.5, false);
            }
            0x83 => {
                self.bole(point(8., -0.78, 8.), point(8., 14., 7.), 6., true);
                let tree = if self.snow > 0.5 {
                    Tree::SnowSpruce
                } else {
                    Tree::Spruce
                };
                let root = self.anchor + point(24., 0., 8.) * self.scale;
                let r = 6.4 * self.scale.x;
                let cell = [24, 8];
                tree.append(
                    self.mesh,
                    [root.x - r, root.x + r, root.z - r, root.z + r],
                    root.y,
                    19. * self.scale.y / tree.height(cell),
                    cell,
                    [false; 4],
                );
            }
            0x84 => self.bole(point(1., 5., 7.), point(31., 5.8, 9.), 5.8, false),
            0x85 => self.bole(point(8., -1., 8.), point(9., 12., 7.), 6.1, true),
            _ => {}
        }
    }
}

pub(super) fn finish(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    let grove = frame.map_id.as_ref() == "MnStillrootGrove";
    if !grove
        && !matches!(
            frame.map_id.as_ref(),
            "MnTallTaleTrail" | "MnBlueClayHollow" | "MnCedarHollow"
        )
    {
        return;
    }
    let scale = Vec3::new(g.tile_width, g.tile_height, g.tile_height) / SOURCE_TILE_HEIGHT;
    let snow = frame_snow_cover(frame, frame.map_id.as_ref(), [22., 24.]);
    for (i, t) in cells.iter().enumerate() {
        let s = &t.source;
        if s.tileset_id.as_ref() != WOODLAND_CLUE
            || !matches!(
                (s.metatile_id, s.tile_index),
                (0x0a, 0x2b)
                    | (0x81, 0xc4)
                    | (0x82, 0xc8)
                    | (0x83, 0xd0)
                    | (0x84, 0xd4)
                    | (0x85, 0xdc)
            )
        {
            continue;
        }
        let (w, _, n, _) = g.bounds(t.column as usize, t.row as usize);
        let height = mesh.footing_heights[i];
        let base = if height.is_finite() { height } else { 0. };
        let mut clue = Clearing {
            mesh: &mut mesh.solid,
            anchor: Vec3::new(w, base, n),
            scale,
            snow,
        };
        if grove {
            let x = frame.grid_origin.x + t.column as i32;
            let y = frame.grid_origin.y + t.row as i32;
            if let Some(kind) = stillroot::stone(x, y) {
                clue.stone(kind);
            }
        } else {
            clue.clue(s.metatile_id);
        }
    }
    if grove {
        winter::trail(mesh, frame.grid_origin, g, scale);
    }
}
