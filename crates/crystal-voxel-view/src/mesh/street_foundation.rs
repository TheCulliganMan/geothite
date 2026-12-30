//! The street stays visible under cutaway walls. Continue the actual town
//! course around the sill, then use larger, shaded stones under the floor.
use super::{Color, GridGeometry, GroundMaterial, Palette, city_paving, mix};
use crate::mesh::{TerrainMeshData, append_quad_colors, append_solid_quad, new_bark};
use crate::minnesota::SnowLine;

pub(in crate::mesh) struct Foundation {
    palette: Option<Palette>,
    snow: SnowLine,
    origin: [i32; 2],
    material: GroundMaterial,
    stone: Option<Color>,
}

impl Foundation {
    pub(in crate::mesh) fn new(
        owner: &str,
        origin: [i32; 2],
        ground: Option<bool>,
        material: GroundMaterial,
    ) -> Self {
        Self {
            palette: Palette::for_ground(owner, ground),
            snow: SnowLine::for_ground(ground, owner),
            origin,
            material,
            stone: None,
        }
    }

    /// Keep the two native medical-district aprons and their original tints.
    pub(in crate::mesh) fn stone(mut self, tint: Color) -> Self {
        self.stone = Some(tint);
        self
    }

    /// Rectangles are in visual cells. The whole bed remains at the street's
    /// zero datum and is excluded from the building's reveal range.
    pub(in crate::mesh) fn lay(
        &self,
        mesh: &mut TerrainMeshData,
        grid: &GridGeometry,
        [left, top, width, depth]: [usize; 4],
    ) {
        let out = &mut mesh.solid;
        for y in 0..depth {
            for x in 0..width {
                let (w, e, n, s) = grid.bounds(left + x, top + y);
                let quad = [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]];
                let cell = [
                    self.origin[0] + (left + x) as i32,
                    self.origin[1] + (top + y) as i32,
                ];
                let point = cell.map(|v| v as f32 + 0.5);
                let frost = self.snow.cover(point) * 0.78;
                let first = out.positions.len();
                let inside = x.min(width - x - 1).min(y).min(depth - y - 1);
                // Cutaways on large public buildings can reveal a whole
                // forecourt. Mark the wall line with two inset courses
                // and continue the street's running bond across the bed.
                let court = width >= 12 && depth >= 12 && inside > 0;
                let stone = self.stone.or_else(|| {
                    // The smaller storefronts have room for one border
                    // around the flagstones. Leave planted lots as turf.
                    if !court && width >= 8 && depth >= 8 && inside > 0
                        && self.material != GroundMaterial::Lawn
                    {
                        return Some(if inside == 1 {
                            [0.37, 0.32, 0.26]
                        } else {
                            [0.52, 0.48, 0.41]
                        });
                    }
                    court.then_some(match inside {
                        1 => [0.28, 0.40, 0.41],
                        2 => [0.68, 0.52, 0.31],
                        _ => [0.45, 0.41, 0.37],
                    })
                });
                if let Some(tint) = stone {
                    city_paving::append(out, quad, grid, self.origin, GroundMaterial::Path, 0);
                    let cover = if self.stone.is_some() { frost } else { 0. };
                    for color in &mut out.colors[first..] {
                        for c in 0..3 {
                            let warm = color[c] * tint[c] / [0.72, 0.69, 0.60][c];
                            color[c] = warm * (1. - cover) + [0.79, 0.86, 0.92][c] * cover;
                        }
                    }
                    continue;
                }

                let edge = inside == 0 || y + 2 == depth;
                let paved = edge && self.palette.is_some_and(|palette| {
                    palette.course(out, quad, grid, self.origin, self.material, None)
                });
                if self.material == GroundMaterial::Lawn && !paved {
                    // Carry the surrounding turf over the exposed corners
                    // of small shops, including its map-stable blade detail.
                    let points = [[0., 0.], [0., 1.], [1., 1.], [1., 0.]]
                        .map(|[dx, dz]| [cell[0] as f32 + dx, cell[1] as f32 + dz]);
                    append_quad_colors(
                        out,
                        quad,
                        [0., 1., 0.],
                        points.map(|[x, z]| [66_000. + x, -90_000. + z]),
                        points.map(|p| new_bark::lawn_vertex(self.palette, p)),
                    );
                } else if !paved {
                    let seed = cell[0].wrapping_mul(83) ^ cell[1].wrapping_mul(197);
                    let grain = (seed.rem_euclid(17) as f32 - 8.) * 0.003;
                    let pigment = self.palette.map_or([0.453, 0.381, 0.32], |palette| {
                        palette.pigment(self.material, point, grain)
                    });
                    let stone = mix(pigment, [0.79, 0.86, 0.92], frost * 0.34);
                    let [r, g, b] = stone.map(|v| v * (1. + grain));
                    append_solid_quad(out, quad, [0., 1., 0.], [r, g, b, 1.]);
                }
                // Contact darkening is continuous at the joints and does
                // not move when the same parcel enters a connected view.
                for (v, color) in out.positions[first..].iter().zip(&mut out.colors[first..]) {
                    let u = x as f32 + (v[0] - w) / grid.tile_width;
                    let v = y as f32 + (v[2] - n) / grid.tile_height;
                    let inset = u.min(width as f32 - u).min(v).min(depth as f32 - v);
                    let shade = 1. - 0.26 * (inset / 1.57).clamp(0., 1.);
                    for channel in &mut color[..3] {
                        *channel *= shade;
                    }
                }
            }
        }
    }
}
