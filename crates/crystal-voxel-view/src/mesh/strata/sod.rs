//! Grass and soil meeting a stone walk. Draw the soft part on the
//! existing stone surface so it follows a sloped or fractured cap exactly.

use bevy::math::{IVec2, Vec2, Vec3};

use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, outdoor_mountains};

#[derive(Default)]
pub(super) struct Margin {
    turf: Vec<f32>,
    dust: Vec<f32>,
    drift: Vec<f32>,
}

impl Margin {
    /// Deposit only the material touching this edge. Keep the two fields
    /// separate so a path can wind around the corner of a grassy shelf.
    pub(super) fn join(
        &mut self,
        g: &GridGeometry,
        cell: IVec2,
        out: IVec2,
        turf: Option<f32>,
        spread: f32,
        snow: f32,
    ) {
        let stride = g.width + 1;
        let a = cell + out.max(IVec2::ZERO);
        let b = cell + IVec2::ONE + out.min(IVec2::ZERO);
        let deposit = |corners: &mut Vec<f32>, amount: f32, strength: f32, reach: f32| {
            if amount <= 0. {
                return;
            }
            if corners.is_empty() {
                corners.resize((g.height + 1) * stride, 0.);
            }
            let index = |v: IVec2| v.y as usize * stride + v.x as usize;
            for p in [a, b] {
                corners[index(p)] = corners[index(p)].max(strength * amount);
                // Stop at the inner edge of this same stone. Each arm
                // of an inside turn contributes to their shared corner.
                let inner = index(p - out);
                corners[inner] = corners[inner].max(reach * amount);
            }
        };
        if let Some(weight) = turf {
            deposit(&mut self.turf, 1. - snow, weight, spread);
        } else {
            deposit(&mut self.dust, 1. - snow, 1., 0.36 * spread);
        }
        // The crust on a worn trail blows farther than loose dirt.
        deposit(&mut self.drift, snow, 1., 0.23 + 0.73 * spread);
    }

    fn weights(&self, g: &GridGeometry, p: [f32; 3]) -> [f32; 3] {
        let cell = Vec2::new(
            (p[0] - g.origin_x) / g.tile_width,
            (p[2] - g.origin_z) / g.tile_height,
        );
        [&self.turf, &self.dust, &self.drift].map(|field| {
            if field.is_empty() {
                0.
            } else {
                outdoor_mountains::sample_grid(field, g, cell)
            }
        })
    }

    // Match the exposed soil field at the opposite side of each join.
    // Tagging stops at the verified lawn and trail meshes. Flowers,
    // blades, objects, sidewalks and the snow layer keep their own inks.
    fn ground(&self, surface: &mut SurfaceMeshData, g: &GridGeometry) {
        for (i, uv) in surface.uvs.iter().enumerate() {
            if !(65_000.0..69_000.0).contains(&uv[0]) {
                continue;
            }
            let role = (-uv[1] / 10_000.).round();
            if role != 9. && role != 6. {
                continue;
            }
            let color = &mut surface.colors[i];
            // Use the actual snow cover at the join. Sand and grey
            // aggregate can be as pale as the edge of a drift.
            let [grass, path, snow] = self.weights(g, surface.positions[i]);
            let amount = grass.max(path);
            if amount.max(snow) <= 0. {
                continue;
            }
            let moss = Vec3::new(0.126, 0.272, 0.119);
            let clay = Vec3::new(0.51, 0.37, 0.214);
            let mix = ((path - grass + 0.66) / 1.08).clamp(0., 1.);
            let bed = moss.lerp(clay, mix * mix * (3. - 2. * mix));
            let old = Vec3::new(color[0], color[1], color[2]);
            let pigment = old.lerp(bed, amount * amount * (3. - 2. * amount));
            let ice = Vec3::new(0.70, 0.818, 0.935);
            let drift = pigment.lerp(ice, snow * snow * (3. - 2. * snow) * 0.91);
            color[..3].copy_from_slice(&drift.to_array());
        }
    }

    // At a turn, the stone just touching the tip of a grass patch
    // can have no shared edge of its own. Join its two shoulders at
    // that corner. Record the additions first so they never propagate
    // along a path or around a second bend.
    fn turn_corners(&mut self, g: &GridGeometry) {
        if self.turf.is_empty() {
            return;
        }
        let stride = g.width + 1;
        let mut tips = Vec::new();
        for z in 1..g.height {
            for x in 1..g.width {
                let i = z * stride + x;
                if self.turf[i] >= 0.91 || self.dust.get(i).is_some_and(|&v| v > 0.55) {
                    continue;
                }
                let across = self.turf[i - 1].max(self.turf[i + 1]);
                let along = self.turf[i - stride].max(self.turf[i + stride]);
                let cover = across.min(along);
                if cover >= 0.91 {
                    tips.push((i, cover));
                }
            }
        }
        for (i, cover) in tips {
            self.turf[i] = cover;
        }
    }

    pub(super) fn paint(mut self, mesh: &mut TerrainMeshData, g: &GridGeometry) {
        let Some(ranges) = &mesh.mineral_cap_ranges else { return };
        if self.turf.is_empty() && self.dust.is_empty() && self.drift.is_empty() {
            return;
        }
        self.turn_corners(g);
        self.ground(&mut mesh.solid, g);
        for i in ranges.iter().flat_map(|r| r.clone()) {
            let uv = mesh.solid.uvs[i];
            let color = &mut mesh.solid.colors[i];
            // In the registered rock material positive green is snow.
            // Bare stone can instead carry a negative sod weight. Keep
            // snow intact, including mixed vertices at the melt line.
            if uv[0] >= -9_000. || uv[1] >= -70_000. || color[2] <= 0. {
                continue;
            }
            let [grass, dust, snow] = self.weights(g, mesh.solid.positions[i]);
            let crust = if color[1] > 0. { snow } else { dust };
            if grass.max(crust) <= 0. {
                continue;
            }
            if color[1] <= 0. {
                color[1] = -grass;
            }
            if crust > 0. && color[0] >= 0.61 {
                color[0] = 1. + crust;
            }
            // The tiny vertical return below a walking lip is buried
            // under the lawn. Let the cap meet the level turf without
            // the white highlight of a separate exposed rock edge.
            let blend = ((grass.max(crust) - 0.56) / 0.4).clamp(0., 1.);
            if blend > 0. {
                let normal = Vec3::from_array(mesh.solid.normals[i]);
                let weight = 0.91 * blend * blend * (3. - 2. * blend);
                mesh.solid.normals[i] = normal.lerp(Vec3::Y, weight).normalize_or_zero().to_array();
            }
        }
    }
}
