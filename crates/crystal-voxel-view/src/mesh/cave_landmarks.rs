//! Landmarks are mounted on the south face of a complete ceiling block.
//! Coordinates are the midpoint of that edge in movement squares. They
//! follow the local geography, including the separate branches of a room.
use bevy::math::Vec3;
use crystal_render_api::{VisualTile, VisualWorldFrame};
mod ore_native;
mod outcrops;
mod passage;

use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, cave_formations, cave_reliefs, new_bark,
};

#[derive(Clone, Copy)]
pub(super) enum Feature {
    Calcite,
    Ice,
    Lantern,
    Fungus,
}

pub(crate) const LIGHT_REACH_SQUARED: f32 = 56.;

// Keep the model light on the open side of the exact wall mount. Larger
// mineral curtains and fungi wrap a wider band of the walking surface.
fn model_light(center: Vec3, normal: Vec3, feature: Feature, unit: f32) -> crate::city_lights::Emitter {
    let (width, height) = match feature {
        Feature::Lantern => (0.92, 1.15),
        Feature::Calcite | Feature::Ice => (1.61, 1.96),
        Feature::Fungus => (1.62, 0.94),
    };
    crate::city_lights::Emitter::pane(center * unit, normal, width * unit * 0.5, height * unit * 0.5)
}

struct Chamber {
    bedrock: Vec3,
    dust: Vec3,
    light: Vec3,
    feature: Feature,
    sites: &'static [(i32, i32)],
    ore_gallery: bool,
}

fn chamber(map: &str) -> Option<Chamber> {
    use Feature::{Calcite, Fungus, Ice, Lantern};
    let (bedrock, dust, light, feature, sites): (_, _, _, _, &'static [_]) = match map {
        // Warm pale limestone through the two Driftless rooms.
        "MnR01Cave1F" => (
            0x554066,
            0xc89e8c,
            0xffbd6a,
            Calcite,
            &[
                (7, 14),
                (15, 6),
                (21, 4),
                (23, 20),
                (31, 10),
                (41, 6),
                (43, 16),
            ],
        ),
        "MnDriftlessLampGallery" => (
            0x49365f,
            0xb78b80,
            0xff9946,
            Lantern,
            &[(13, 4), (7, 12), (21, 14), (13, 18)],
        ),
        "MnR03Cave1F" => (
            0x344966,
            0x9290a5,
            0x4fead3,
            Fungus,
            &[
                (5, 14),
                (13, 12),
                (21, 14),
                (23, 6),
                (35, 6),
                (29, 16),
                (37, 18),
            ],
        ),
        "MnR05RockCut" => (
            0x754457,
            0xd39b85,
            0xff9861,
            Calcite,
            &[(5, 22), (9, 14), (11, 6), (19, 8)],
        ),
        // Lamp color changes at each junction. The green sump return is
        // visible from the pressure line, amber marks the haulage deck.
        "MnR09Cave1F" => (
            0x684054,
            0xba8b83,
            0xffae50,
            Lantern,
            &[(3, 14), (7, 2), (13, 2), (21, 4), (27, 6)],
        ),
        "MnIronDrillApproach" => (
            0x583346,
            0xb37f74,
            0xff803a,
            Lantern,
            &[(5, 14), (11, 20), (21, 16), (11, 8), (15, 2), (21, 2)],
        ),
        "MnIronHaulage" => (
            0x533843,
            0xb59281,
            0xffad3e,
            Lantern,
            &[
                (5, 2),
                (11, 2),
                (17, 2),
                (23, 10),
                (27, 8),
                (31, 2),
                (37, 2),
                (43, 2),
            ],
        ),
        "MnIronVentilation" => (
            0x3b4059,
            0x9492a4,
            0x75cbff,
            Lantern,
            &[(5, 2), (13, 2), (13, 12), (17, 14), (19, 22), (25, 8)],
        ),
        "MnIronSump" => (
            0x314852,
            0x859e9a,
            0x52ffc3,
            Lantern,
            &[(7, 2), (13, 6), (21, 4), (27, 4), (21, 12), (27, 16)],
        ),
        "MnIronPumpGallery" => (
            0x414260,
            0x9794ae,
            0xffdb76,
            Lantern,
            &[
                (5, 2),
                (11, 2),
                (17, 8),
                (25, 8),
                (31, 2),
                (37, 2),
                (13, 14),
                (29, 12),
            ],
        ),
        "MnIronDrillCore" => (
            0x5e303f,
            0xb98880,
            0xff582b,
            Lantern,
            &[
                (7, 24),
                (15, 24),
                (5, 12),
                (9, 6),
                (15, 2),
                (21, 2),
                (23, 10),
            ],
        ),
        // Exact upper iron gallery inlays now come from the native cell
        // source, not arbitrary amber crystals / wood-like column motifs.
        "MnR10Cave1F" => (0x703446, 0xb96c56, 0x60edc1, Calcite, &[]),
        "MnR10CaveB1F" => (
            0x633947,
            0xb47d5b,
            0xffb247,
            Lantern,
            &[(13, 2), (23, 2), (27, 2), (35, 6), (5, 16), (19, 20), (31, 20), (5, 24)],
        ),
        "MnR12Cave1F" => (
            0x303f67,
            0x8a9abc,
            0x48ecff,
            Calcite,
            &[(5, 2), (13, 2), (17, 6), (23, 4), (31, 4)],
        ),
        "MnR13Cave1F" => (
            0x354e54,
            0x97a693,
            0xa6ff60,
            Fungus,
            &[(5, 20), (9, 14), (5, 10), (15, 6)],
        ),
        "MnR13CaveB1F" => (
            0x244d51,
            0x93ad91,
            0x5ce2ba,
            Fungus,
            &[(7, 2), (17, 2), (21, 4), (27, 6), (3, 10), (5, 20), (13, 22)],
        ),
        "MnR17Cave1F" => (
            0x503d62,
            0xa892af,
            0xe099ff,
            Fungus,
            &[(5, 24), (7, 20), (11, 8), (17, 6), (31, 8)],
        ),
        "MnR17CaveB1F" => (
            0x47365d,
            0xa28eb2,
            0xce96fc,
            Calcite,
            &[(7, 2), (17, 2), (25, 4), (33, 4), (11, 8), (3, 20), (29, 20), (15, 24)],
        ),
        "MnR17CaveB2F" => (
            0x385780,
            0x9fbfdf,
            0x75e9e2,
            Ice,
            &[(25, 2), (29, 2), (23, 4), (5, 10), (13, 10), (19, 10), (9, 12)],
        ),
        "MnR20CaveB1F" => (
            0x454780,
            0xa2a8e3,
            0xb1a6ff,
            Ice,
            &[(9, 2), (17, 2), (21, 2), (5, 4), (31, 4), (9, 8), (17, 8), (25, 8)],
        ),
        "MnR20Cave1F" => (
            0x3f3864,
            0x988dbe,
            0x9482ff,
            Calcite,
            &[
                (3, 14),
                (9, 6),
                (13, 4),
                (21, 2),
                (27, 10),
                (31, 4),
                (37, 6),
                (45, 8),
                (47, 14),
            ],
        ),
        "MnInnerBasin" => (
            0x294560,
            0x83a5b4,
            0x58ffdd,
            Calcite,
            &[
                (3, 24),
                (9, 16),
                (17, 12),
                (25, 12),
                (35, 12),
                (19, 2),
                (25, 2),
            ],
        ),
        "MnSuperiorIceCave1F" => (
            0x34616e,
            0x9cc2d0,
            0x81eff2,
            Ice,
            &[(5, 2), (11, 2), (17, 2), (23, 2), (13, 6), (5, 12), (21, 12), (7, 16)],
        ),
        "MnSuperiorIceCaveB1F" => (
            0x224a72,
            0x75a9ca,
            0x81e6ff,
            Ice,
            &[(7, 2), (15, 2), (21, 2), (23, 4), (9, 10), (15, 12), (21, 12), (17, 16)],
        ),
        "MnVoyageursIce1F" => (
            0x497cba,
            0xb1d9f0,
            0x80faff,
            Ice,
            &[
                (3, 2),
                (9, 2),
                (13, 8),
                (17, 14),
                (23, 14),
                (29, 10),
                (35, 4),
            ],
        ),
        "MnVoyageursIceB1F" => (
            0x374c9e,
            0x94b3eb,
            0x74ffca,
            Ice,
            &[
                (7, 2),
                (13, 6),
                (19, 6),
                (23, 6),
                (5, 14),
                (21, 16),
                (27, 14),
            ],
        ),
        _ => return None,
    };
    let linear = |rgb: u32| {
        let [_, r, g, b] = rgb.to_be_bytes();
        Vec3::from_array([r, g, b].map(|c| bevy::color::Srgba::gamma_function(f32::from(c) / 255.)))
    };
    Some(Chamber {
        bedrock: linear(bedrock),
        dust: linear(dust),
        light: linear(light),
        feature,
        sites,
        ore_gallery: map == crystal_core::northstar::ore_cave_source::ROOM,
    })
}

/// Linear light reflected from the local mineral, lichen or lamp onto water.
pub(crate) fn reflected_light(map: &str) -> Option<Vec3> {
    chamber(map).map(|room| room.light)
}

// Bake a soft contact shadow into the mineral paint. Cast from the actual
// room boundary, never from actors, camera cutaways, or the viewport edge.
// Sampling at shared corners keeps adjacent pieces of bank continuous.
struct WallShade<'a> {
    grid: &'a GridGeometry,
    corners: Vec<f32>,
    solid: Vec<bool>,
}

impl<'a> WallShade<'a> {
    fn new(g: &'a GridGeometry, claims: &[Option<&str>]) -> Self {
        let stride = g.width + 1;
        let mut corners = vec![0_f32; stride * (g.height + 1)];
        let rock = Some("cave:exterior-rock");
        for (i, &claim) in claims.iter().enumerate() {
            if claim != rock {
                continue;
            }
            let x = i % g.width;
            let z = i / g.width;
            if (x == 0 || claims[i - 1] == rock)
                && (x + 1 == g.width || claims[i + 1] == rock)
                && (z == 0 || claims[i - g.width] == rock)
                && (z + 1 == g.height || claims[i + g.width] == rock)
            {
                continue;
            }
            for row in z.saturating_sub(2)..=(z + 3).min(g.height) {
                for col in x.saturating_sub(2)..=(x + 3).min(g.width) {
                    let dx = col as f32 - x as f32 - 0.5;
                    let dz = row as f32 - z as f32 - 0.5;
                    let falloff = (1. - (dx * dx + dz * dz) * 0.10).max(0.);
                    let corner = &mut corners[row * stride + col];
                    *corner = corner.max(falloff * falloff);
                }
            }
        }
        let solid = claims.iter().map(|&claim| claim == rock).collect();
        Self { grid: g, corners, solid }
    }

    /// A narrow light can spill along a wall but cannot cross a second
    /// solid wall into another corridor. Sample between the two sockets,
    /// leaving the sculpted overhang at each endpoint out of the test.
    fn transmission(&self, point: Vec3, ray: Vec3) -> f32 {
        let span = ray.x.abs().max(ray.z.abs());
        if span <= 1.55 {
            return 1.;
        }
        let g = self.grid;
        let count = (span * 1.37).ceil() as usize;
        for i in 1..count {
            let p = point + ray * (i as f32 / count as f32);
            let u = (p.x * g.tile_height - g.origin_x) / g.tile_width;
            let v = p.z - g.origin_z / g.tile_height;
            if u < 0. || v < 0. || u >= g.width as f32 || v >= g.height as f32 {
                continue;
            }
            if self.solid[v as usize * g.width + u as usize] {
                return 0.075;
            }
        }
        1.
    }

    fn sample(&self, [x, _, z]: [f32; 3]) -> f32 {
        let g = self.grid;
        let u = (x - g.origin_x) / g.tile_width;
        let v = (z - g.origin_z) / g.tile_height;
        if u < 0. || v < 0. || u > g.width as f32 || v > g.height as f32 {
            return 0.;
        }
        let stride = g.width + 1;
        let x = (u as usize).min(g.width - 1);
        let y = (v as usize).min(g.height - 1);
        let edge = |row: usize| {
            let a = row * stride + x;
            self.corners[a] + (self.corners[a + 1] - self.corners[a]) * (u - x as f32)
        };
        let near = edge(y);
        near + (edge(y + 1) - near) * (v - y as f32)
    }
}

fn paint(surface: &mut SurfaceMeshData, room: &Chamber, lights: &[Vec3], shade: &WallShade) {
    let unit = shade.grid.tile_height;
    for (i, uv) in surface.uvs.iter().enumerate() {
        if uv[0] < 90000. {
            continue;
        }
        let kind = (uv[1] / 100000.).round() as i32;
        let p = Vec3::from_array(surface.positions[i]) / unit;
        let normal = Vec3::from_array(surface.normals[i]);
        let color = &mut surface.colors[i];
        let source = Vec3::new(color[0], color[1], color[2]);
        // Use the same source-space field across a wall, its outer cap and
        // the exposed banks. No camera, actor or animation state enters it.
        let x = (uv[0] - 100000.) / unit;
        let z = (uv[1] - kind as f32 * 100000.) / unit;
        let base = match kind {
            2 | 3 | 10 => {
                let strata = new_bark::meadow_noise(x * 0.19, z * 0.19);
                // Keep broad mineral inclusions here. Only the surface
                // shader resolves individual beds on the folded wall.
                let layer = new_bark::meadow_noise(
                    x * 0.28 + p.y * 0.17 + 43.,
                    z * 0.31 - p.y * 0.26,
                );
                let seam = ((layer + strata * 0.57) * 2.4).clamp(0., 1.);
                let face = 0.70 + 0.32 * normal.y + 0.21 * normal.z - 0.14 * normal.x;
                let depth = (p.y * 0.55).clamp(0.25, 1.);
                let crest = ((p.y - 3.) * 0.42).clamp(0., 1.);
                let mineral = room.bedrock.lerp(room.dust, 0.11 + 0.24 * seam);
                let cap = if kind == 3 {
                    room.dust * 0.86
                } else {
                    room.bedrock * 0.46
                };
                mineral.lerp(cap, crest) * face * depth * (1. + strata * 0.54)
            }
            4 | 5 | 12 => {
                // Keep the dust lane legible between two banks. Reserve
                // deep shade for the drop below it, even in narrow cuts.
                let silt = new_bark::meadow_noise(x * 0.24, z * 0.24);
                let brightness = if p.y < -0.001 {
                    0.45
                } else if p.y < 0.25 {
                    0.88
                } else {
                    1.
                };
                let shoulder = ((p.y - 0.8) * 0.86).clamp(0., 0.65);
                room.dust.lerp(room.bedrock, shoulder)
                    * brightness
                    * (0.87 + silt * 0.26)
                    * (0.54 + normal.y.max(0.) * 0.46)
            }
            6 | 7 | 9 | 14 => {
                let facet = 0.45 + normal.y * 0.45 + 0.18 * normal.z - 0.1 * normal.x;
                room.bedrock.lerp(room.dust, 0.38) * facet.max(0.25)
            }
            8 => {
                // Long pale striations follow the diagonal grain in the
                // sliding art, including the scored entry strip.
                let ripple = new_bark::meadow_noise(x * 0.45, z * 0.45);
                let streak = (x * 1.36 + z * 0.84 + ripple * 1.1).sin();
                room.bedrock
                    .lerp(room.light, 0.50 + 0.10 * streak + 0.14 * ripple)
                    + Vec3::splat((streak - 0.90).max(0.) * 0.84)
            }
            _ => continue,
        };
        let balance = match kind {
            5 => 0.47,
            8 => 0.42,
            4 | 12 => 0.075,
            _ => 0.19,
        };
        let mut pigment = base.lerp(source, balance);
        if matches!(kind, 5 | 8) {
            // Keep the common frost sample from ice_ground on both sides
            // of a stop. In the open the two surfaces keep separate hues.
            let rime = ((source.x - 0.317) * 14.).clamp(0., 1.)
                * ((source.y - 0.405) * 6.9).clamp(0., 1.);
            let lip = source * Vec3::new(1.11, 1.004, 1.10) + room.light * 0.116;
            pigment = pigment.lerp(lip, rime);
        }
        if matches!(kind, 4 | 5 | 8 | 12) {
            let contact = shade.sample(surface.positions[i]);
            let strength = if matches!(kind, 5 | 8) { 0.33 } else { 0.46 };
            let edge = strength * contact;
            let reflected = room.bedrock * room.dust * 0.32;
            pigment = pigment.lerp(reflected, edge);
        } else if matches!(kind, 2 | 3 | 10) && p.y > 3. {
            // A low silhouette of catch light along the lip. Unexposed
            // stone recedes to a cool silhouette beyond the room boundary.
            let lip = shade.sample(surface.positions[i]);
            let top = ((p.y - 3.) * 0.58).min(1.) * normal.y.max(0.);
            let loss = if kind == 3 { 0.35 } else { 0.72 };
            pigment *= 1. - loss * top * (1. - lip);
            pigment += room.dust * (lip * lip * top * 0.066);
        }
        for &light in lights {
            let ray = light - p;
            let d = ray.length_squared();
            if d < LIGHT_REACH_SQUARED {
                let diffuse = (ray.dot(normal) / (d + 0.25).sqrt()).max(0.);
                let reach = (1. - d / LIGHT_REACH_SQUARED).powi(2) * shade.transmission(p, ray);
                let spill = reach * (0.21 + 1.09 * diffuse) / (1. + 0.21 * d);
                let scatter = room.light * (Vec3::splat(0.24) + 1.12 * base);
                let highlight = room.light.lerp(Vec3::ONE, 0.28) * reach
                    * (0.096 + 0.21 * diffuse) / (1. + 0.56 * d);
                pigment += scatter * spill + highlight;
            }
        }
        color[..3].copy_from_slice(&pigment.to_array());
    }
}

// The Lamp Gallery shaft sits flush against the north edge of a spur.
// Slope the solid roof away from its handles so the shaft is visible from
// the east approach before the trainer reaches the cutaway.
fn shaft_sightline(mesh: &mut TerrainMeshData, frame: &VisualWorldFrame, g: &GridGeometry) {
    let x = 42 - frame.grid_origin.x;
    let z = 20 - frame.grid_origin.y;
    if x < 0 || z < 2 || x + 2 > g.width as i32 || z >= g.height as i32 {
        return;
    }
    let i = z as usize * g.width + x as usize;
    if !(0..2).all(|j| {
        mesh.authored_cells[i + j] == Some("cave:exterior-rock")
            && mesh.authored_cells[i + j - g.width] == Some("dungeon:cave-floor-hatch")
    }) {
        return;
    }
    let (west, _, north, _) = g.bounds(x as usize, z as usize);
    let center = west + g.tile_width;
    for p in &mut mesh.cave_enclosure.positions {
        let across = ((p[0] - center) / g.tile_width).abs();
        let depth = (p[2] - north) / g.tile_height;
        if across < 4. && (-0.8..7.).contains(&depth) {
            let t = ((across - 1.6) / 2.4).max(depth / 7.).clamp(0., 1.);
            let lip = 0.45 * g.tile_height;
            p[1] -= (p[1] - lip).max(0.) * (1. - t * t * (3. - 2. * t));
        }
    }
}

pub(super) fn finish(mesh: &mut TerrainMeshData, frame: &VisualWorldFrame,
    cells: &[&VisualTile], g: &GridGeometry) {
    let Some(room) = chamber(&frame.map_id) else {
        return;
    };
    if frame.map_id.as_ref() == "MnR01Cave1F" {
        shaft_sightline(mesh, frame, g);
    }
    let unit = g.tile_height;
    let mut lights = if room.ore_gallery {
        ore_native::append(mesh,frame,cells,g)
    } else {
        outcrops::append(mesh, frame, cells, g, &room);
        passage::append(&mut mesh.solid, frame, cells, g);
        cave_reliefs::append(mesh, frame, g, room.light);
        Vec::with_capacity(room.sites.len())
    };
    for &(x, y) in room.sites {
        let col = 2 * x - frame.grid_origin.x;
        let row = 2 * y - frame.grid_origin.y;
        if col < 2 || row < 4 || col + 2 > g.width as i32 || row >= g.height as i32 {
            continue;
        }
        // Source-authenticated ceiling only. A different revision may have
        // a path, scripted gate or water at this location.
        let index = (row as usize - 1) * g.width + col as usize;
        if !(index - 2..index + 2).all(|i| mesh.authored_cells[i] == Some("cave:exterior-rock"))
            || mesh.authored_cells[index + g.width] == Some("cave:exterior-rock")
        {
            continue;
        }
        let (west, _, north, _) = g.bounds(col as usize, row as usize);
        let attachment = Vec3::new(west / unit, 0., north / unit);
        let seed = (x + 5 * y).rem_euclid(7) as f32 / 7.;
        let light = cave_formations::append(
            &mut mesh.solid,
            attachment,
            unit,
            &frame.map_id,
            room.feature,
            room.light,
            seed,
        );
        if let Some(light) = light {
            lights.push(light);
            mesh.room_lights.push(model_light(light, Vec3::Z, room.feature, unit));
        }
    }
    let shade = WallShade::new(g, &mesh.authored_cells);
    for surface in [
        &mut mesh.solid,
        &mut mesh.textured,
        &mut mesh.cave_enclosure,
    ] {
        paint(surface, &room, &lights, &shade);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limestone_path_remains_lighter_than_a_drop_beside_the_wall() {
        let g = GridGeometry {
            width: 2,
            height: 1,
            origin_x: 0.,
            origin_z: 0.,
            tile_width: 8.,
            tile_height: 8.,
        };
        let room = chamber("MnR01Cave1F").expect("Driftless limestone");
        let shade = WallShade::new(&g, &[Some("cave:exterior-rock"), None]);
        let mut surface = SurfaceMeshData {
            positions: vec![[8., 0., 4.], [8., -1., 4.]],
            normals: vec![[0., 1., 0.]; 2],
            uvs: vec![[100008., 400004.]; 2],
            colors: vec![[0.1, 0.1, 0.1, 1.]; 2],
            ..Default::default()
        };
        paint(&mut surface, &room, &[], &shade);
        for channel in 0..3 {
            assert!(surface.colors[0][channel] > surface.colors[1][channel] * 1.5);
        }
    }

    #[test]
    fn wall_shadow_follows_the_solid_boundary_and_falls_off_by_the_second_step() {
        let g = GridGeometry {
            width: 5,
            height: 2,
            origin_x: -8.,
            origin_z: -8.,
            tile_width: 8.,
            tile_height: 8.,
        };
        let mut cells = [None; 10];
        cells[0] = Some("cave:exterior-rock");
        cells[5] = cells[0];
        let shade = WallShade::new(&g, &cells);
        let at = |x| shade.sample([x, 0., 0.]);
        assert!(at(0.) > 0.85 && at(0.) > at(4.) && at(4.) > at(8.));
        assert!(at(8.) > at(16.) && at(16.) > at(24.));
        assert_eq!(at(24.), 0.);
        assert_eq!(at(32.), 0.);
        assert_eq!(at(-16.), 0.);
        assert_eq!(WallShade::new(&g, &[None; 10]).sample([0.; 3]), 0.);
    }

    #[test]
    fn gallery_spur_exposes_the_live_shaft_without_lowering_other_rock() {
        let grid = GridGeometry {
            width: 4,
            height: 4,
            origin_x: 0.,
            origin_z: 0.,
            tile_width: 8.,
            tile_height: 8.,
        };
        let frame = VisualWorldFrame {
            map_id: "MnR01Cave1F".into(),
            grid_origin: IVec2::new(40, 18),
            ..Default::default()
        };
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; 16],
            ..Default::default()
        };
        let points = vec![
            [24., 40., 16.],
            [24., 0., 16.],
            [24., 40., 80.],
            [80., 40., 16.],
        ];
        mesh.cave_enclosure.positions.clone_from(&points);
        mesh.authored_cells[10..12].fill(Some("cave:exterior-rock"));
        shaft_sightline(&mut mesh, &frame, &grid);
        assert_eq!(mesh.cave_enclosure.positions, points);
        mesh.authored_cells[6..8].fill(Some("dungeon:cave-floor-hatch"));
        shaft_sightline(&mut mesh, &frame, &grid);
        assert!((3.5..3.7).contains(&mesh.cave_enclosure.positions[0][1]));
        assert_eq!(mesh.cave_enclosure.positions[1..], points[1..]);
    }
    use bevy::math::IVec2;

    #[test]
    fn every_room_mounts_solid_details_only_on_confirmed_rock() {
        let grid = GridGeometry {
            width: 4,
            height: 5,
            origin_x: -16.,
            origin_z: -16.,
            tile_width: 8.,
            tile_height: 8.,
        };
        for map in [
            "MnR01Cave1F",
            "MnDriftlessLampGallery",
            "MnR03Cave1F",
            "MnR05RockCut",
            "MnR09Cave1F",
            "MnIronDrillApproach",
            "MnIronHaulage",
            "MnIronVentilation",
            "MnIronSump",
            "MnIronPumpGallery",
            "MnIronDrillCore",
            "MnR12Cave1F",
            "MnR13Cave1F",
            "MnR17Cave1F",
            "MnR20Cave1F",
            "MnInnerBasin",
            "MnVoyageursIce1F",
            "MnVoyageursIceB1F",
        ] {
            let room = chamber(map).expect("room palette");
            let (x, y) = room.sites[0];
            let frame = VisualWorldFrame {
                map_id: map.into(),
                grid_origin: IVec2::new(x * 2 - 2, y * 2 - 4),
                ..Default::default()
            };
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 20],
                footing_heights: vec![6.; 20],
                ..Default::default()
            };
            mesh.authored_cells[..15].fill(Some("cave:exterior-rock"));
            finish(&mut mesh, &frame, &[], &grid);
            assert!(mesh.solid.positions.is_empty(), "{map} partial block");
            mesh.authored_cells[15] = Some("cave:exterior-rock");
            finish(&mut mesh, &frame, &[], &grid);
            let detail = &mesh.solid;
            assert_eq!(detail.cutaway_ranges.len(), 1, "{map}");
            assert!(!detail.indices.is_empty(), "{map}");
            assert!(detail.positions.iter().flatten().all(|v| v.is_finite()));
            assert!(detail.normals.iter().flatten().all(|v| v.is_finite()));
            assert!(
                detail
                    .indices
                    .iter()
                    .all(|&i| (i as usize) < detail.positions.len())
            );
            assert_eq!(mesh.footing_heights, vec![6.; 20]);
        }
        assert!(chamber("UnionCave1F").is_none());
    }
}
