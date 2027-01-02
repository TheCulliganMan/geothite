//! Local cutaway for four stations and encounters without a safe two-body
//! shot. Keep the original map grid and its art, opening the camera side
//! of the scene only in this private presentation mesh.
use std::sync::Arc;

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::{
    AlphaMode, Assets, ChildOf, Commands, Entity, Handle, Image, Mesh, Mesh3d, MeshMaterial3d,
    Quat, StandardMaterial, Transform, Vec2, Vec3, Vec4, Visibility,
};
use crystal_render_api::{
    VisualBattleEnvironment as Environment, VisualBattleField, VisualWorldFrame,
};

use super::{BATTLE_LAYER, BattleArena, BattleScene, diorama, stage_material, vertex_lit_colors};
use crate::VoxelMaterial;
use crate::live_profiles::{Document, LiveProfiles};
use crate::mesh::{self, SurfaceMeshData, TerrainImageSamples};
use crate::scenery_surfaces::SceneryTexture;

// One core tile contains two source cells in each direction. Use the same
// world scale as the retained field, and the four-station contact datum.
const CELL: f32 = 2.0;
const FLOOR: f32 = 0.075;

pub(super) struct Input {
    grid: Arc<VisualWorldFrame>,
    focus: Vec2,
    samples: TerrainImageSamples,
    profiles: Arc<Document>,
}

pub(super) struct Surfaces {
    grid: Arc<VisualWorldFrame>,
    water: crate::water_surface::PreparedImages,
    center: Vec2,
    solid: Option<Mesh>,
    props: Vec<(Mesh, Arc<SceneryTexture>)>,
}

impl Input {
    pub(super) fn capture(
        field: &VisualBattleField,
        images: &Assets<Image>,
        profiles: Option<&LiveProfiles>,
    ) -> Self {
        let (origin, grid) = field
            .source
            .as_ref()
            .expect("selected field has a source grid");
        Self {
            grid: grid.clone(),
            focus: (origin.core_tile * 2 - grid.grid_origin).as_vec2() + Vec2::ONE,
            samples: TerrainImageSamples::capture(grid, images),
            profiles: profiles
                .map_or_else(|| LiveProfiles::default().document, |p| p.document.clone()),
        }
    }

    pub(super) fn build(self, stage: BattleArena, vertex_lighting: bool) -> (Mesh, Surfaces) {
        let grid = &self.grid;
        let mut terrain =
            mesh::build_instanced_terrain_mesh_with_profiles(grid, &self.samples, &self.profiles)
                .unwrap_or_else(|error| {
                    // Even an unsupported relief drawing retains its exact local atlas.
                    bevy::log::warn!("Battle relief for {} unavailable: {error:?}", grid.map_id);
                    Default::default()
                });
        let shot = Shot::compose(grid, self.focus, stage.doubles, &terrain.footing_heights);
        let finish = |mut data: SurfaceMeshData| {
            if vertex_lighting {
                data.colors = vertex_lit_colors(&data, Quat::IDENTITY);
            }
            data.into_mesh()
        };
        let mut painted = SurfaceMeshData::default();
        let mut solid = SurfaceMeshData::default();
        // A roof, storefront or wall facing the camera should leave as a
        // unit. Cutting these at the near plane leaves floating upper floors.
        terrain.solid.cutaway_ranges.extend(
            terrain
                .rigid_buildings
                .iter()
                .map(|building| building.vertices.clone()),
        );
        terrain.textured.cutaway_ranges.extend(
            terrain
                .rigid_paint
                .iter()
                .map(|building| building.vertices.clone()),
        );
        shot.append(&mut painted, &terrain.textured, Vec3::ZERO);
        shot.append(&mut painted, &terrain.animated_textured, Vec3::ZERO);
        shot.append(&mut solid, &terrain.solid, Vec3::ZERO);
        shot.append(&mut solid, &terrain.animated_solid, Vec3::ZERO);
        shot.append(&mut solid, &terrain.cave_enclosure, Vec3::ZERO);
        for group in terrain.tree_instances.drain(..) {
            for origin in group.origins {
                let offset = Vec3::from_array(origin);
                if !group
                    .mesh
                    .positions
                    .iter()
                    .any(|&p| shot.obstructs(shot.point(Vec3::from_array(p) + offset)))
                {
                    shot.append(&mut solid, &group.mesh, offset);
                }
            }
        }
        let mut props = Vec::new();
        for part in terrain.scenery {
            let mut mesh = SurfaceMeshData::default();
            shot.append(&mut mesh, &part.mesh, Vec3::ZERO);
            if !mesh.indices.is_empty() {
                props.push((finish(mesh), part.texture));
            }
        }
        shot.backing(
            &mut painted,
            grid.grid_size.as_vec2(),
            &terrain.footing_heights,
        );
        if crate::minnesota::outdoors(&grid.map_id)
            && !crate::minnesota::shore(&grid.map_id)
            && !matches!(stage.environment, Environment::Cave | Environment::Interior)
        {
            let env = if grid.snow_ground == Some(true) {
                Environment::Ice
            } else {
                stage.environment
            };
            let distance = grid.grid_size.as_vec2() * (CELL * 0.5);
            let far = (shot.rotation * -shot.center * shot.scale).dot(shot.back)
                + (shot.rotation.inverse() * shot.back)
                    .abs()
                    .dot(Vec3::new(distance.x, 0., distance.y));
            diorama::horizon(&mut solid, env, far, stage.doubles);
        }
        let mut water = crate::water_surface::PreparedImages::for_frame(grid);
        if let Some(shore) = &mut water.shore {
            shot.orient_shore(shore);
        }
        let center = shot.point(Vec3::ZERO);
        let surfaces = Surfaces {
            grid: self.grid,
            water,
            center: Vec2::new(center.x, center.z) / CELL,
            solid: (!solid.indices.is_empty()).then(|| finish(solid)),
            props,
        };
        (finish(painted), surfaces)
    }
}

struct Shot {
    rotation: Quat,
    center: Vec3,
    scale: f32,
    back: Vec3,
    right: Vec3,
    depth: f32,
}

impl Shot {
    fn compose(grid: &VisualWorldFrame, focus: Vec2, doubles: bool, heights: &[f32]) -> Self {
        let size = grid.grid_size.as_vec2();
        let cell = grid.tile_size.x;
        let index = focus.y as usize * grid.grid_size.x as usize + focus.x as usize;
        let support = heights.get(index).copied().unwrap_or_default();
        let yaw = if doubles { 0. } else { 7.8_f32.atan2(11.6) };
        let lens = Quat::from_rotation_y(yaw);
        let right = lens * Vec3::X;
        let back = lens * Vec3::NEG_Z;
        // Face into the neighborhood at route ends. Prefer the illustrated
        // north wall when the room offers equally good sightlines.
        let mut best = f32::NEG_INFINITY;
        let mut turn = 0.;
        let margin = (size * 0.5).min(Vec2::splat(5.));
        let center = focus.clamp(margin, size - margin);
        let depth = if doubles { 5.8 } else { 3.6 };
        for quarter in 0..4 {
            let angle = quarter as f32 * std::f32::consts::FRAC_PI_2;
            let rotation = Quat::from_rotation_y(angle);
            let mut score = 0.;
            for x in -5..=5 {
                for z in -12..=4 {
                    let p = rotation * Vec3::new(x as f32, 0., z as f32);
                    let sample = center + Vec2::new(p.x, p.z);
                    if sample.cmplt(Vec2::ZERO).any() || sample.cmpge(size).any() {
                        continue;
                    }
                    let i = sample.y as usize * grid.grid_size.x as usize + sample.x as usize;
                    let delta = heights.get(i).map_or(0., |h| (h - support).abs());
                    if z < -5 {
                        // Favor a deep view into the route over looking off
                        // the end of a map at a crossing or gate.
                        score += 0.3;
                    } else if z < -2 {
                        score += if delta > 0.1 * cell { 2. } else { 1. };
                    } else if delta < 0.05 * cell {
                        score += 1.;
                    }
                }
            }
            if score > best {
                best = score;
                turn = angle;
            }
        }
        let offset = (center - size * 0.5) * cell;
        Self {
            rotation: Quat::from_rotation_y(yaw - turn),
            center: Vec3::new(offset.x, support, offset.y),
            scale: CELL / cell,
            right,
            back,
            depth,
        }
    }

    fn point(&self, p: Vec3) -> Vec3 {
        self.rotation * ((p - self.center) * self.scale) + Vec3::Y * FLOOR
    }

    // The pool mask uses the original UVs. The distance field, however,
    // is sampled in world space. Orient it with the private terrain mesh.
    fn orient_shore(&self, image: &mut Image) {
        let size = image.size();
        let Some(bytes) = &mut image.data else { return };
        let center = size.as_vec2() * 0.5;
        let inverse = self.rotation.inverse();
        let source = bytes.clone();
        for (index, pixel) in bytes.chunks_exact_mut(4).enumerate() {
            let p = Vec2::new(
                (index as u32 % size.x) as f32,
                (index as u32 / size.x) as f32,
            ) + Vec2::splat(0.5)
                - center;
            let q = inverse * Vec3::new(p.x, 0., p.y);
            let sample = center + Vec2::new(q.x, q.z);
            if sample.cmplt(Vec2::ZERO).any() || sample.cmpge(size.as_vec2()).any() {
                pixel.copy_from_slice(&[255, 255, 128, 128]);
            } else {
                let i = (sample.y as usize * size.x as usize + sample.x as usize) * 4;
                pixel.copy_from_slice(&source[i..i + 4]);
            }
        }
    }

    fn obstructs(&self, p: Vec3) -> bool {
        let depth = p.dot(self.back);
        depth < self.depth
            && p.dot(self.right).abs() < 10.5 + (-depth).max(0.) * 0.35
            && p.y > FLOOR + 0.18
    }

    fn append(&self, out: &mut SurfaceMeshData, source: &SurfaceMeshData, origin: Vec3) {
        if source.indices.is_empty() {
            return;
        }
        let mut hidden = vec![false; source.positions.len()];
        for range in &source.cutaway_ranges {
            if source.positions[range.clone()]
                .iter()
                .any(|&p| self.obstructs(self.point(Vec3::from_array(p) + origin)))
            {
                hidden[range.clone()].fill(true);
            }
        }
        let mut remap = vec![u32::MAX; source.positions.len()];
        for face in source.indices.chunks_exact(3) {
            let indices = [face[0] as usize, face[1] as usize, face[2] as usize];
            if indices.iter().any(|&i| hidden[i]) {
                continue;
            }
            let points =
                indices.map(|i| self.point(Vec3::from_array(source.positions[i]) + origin));
            if points.iter().any(|&p| self.obstructs(p)) {
                continue;
            }
            for (i, mut p) in indices.into_iter().zip(points) {
                if remap[i] == u32::MAX {
                    // Keep the layer order of path markings, grass and floor
                    // decals even where the lane flattens under the shadows.
                    if p.dot(self.back) < self.depth
                        && p.dot(self.right).abs() < 10.5
                        && (p.y - FLOOR).abs() < 0.2
                    {
                        p.y = FLOOR + (p.y - FLOOR) * 0.04;
                    }
                    remap[i] = out.positions.len() as u32;
                    out.positions.push(p.to_array());
                    out.normals
                        .push((self.rotation * Vec3::from_array(source.normals[i])).to_array());
                    out.colors.push(source.colors[i]);
                    out.uvs.push(source.uvs[i]);
                }
                out.indices.push(remap[i]);
            }
        }
    }

    // Expose the actual corresponding map pixels wherever a cutaway wall
    // or a lower terrace left the lane without a floor. Keep the surface
    // below the modeled floor and contact shadows to avoid depth fighting.
    fn backing(&self, mesh: &mut SurfaceMeshData, size: Vec2, heights: &[f32]) {
        // Descend behind the lane so the backing cannot pave over a lower
        // river, ravine or sunken courtyard in the background.
        let lowest = heights.iter().copied().fold(self.center.y, f32::min);
        let drop = (self.center.y - lowest) * self.scale;
        let base = mesh.positions.len() as u32;
        let steps = if drop > 0. {
            size.as_uvec2()
        } else {
            bevy::math::UVec2::ONE
        };
        let width = steps.x + 1;
        for row in 0..=steps.y {
            for column in 0..=steps.x {
                let uv = Vec2::new(column as f32, row as f32) / steps.as_vec2();
                let at = (uv - Vec2::splat(0.5)) * size * (CELL / self.scale);
                let mut p = self.point(Vec3::new(at.x, self.center.y, at.y));
                p.y -= 0.012 + drop * ((p.dot(self.back) - self.depth) / CELL).clamp(0., 1.);
                mesh.positions.push(p.to_array());
                mesh.normals.push(Vec3::Y.to_array());
                mesh.uvs.push(uv.to_array());
                mesh.colors.push([0.84, 0.86, 0.88, 1.]);
                if row < steps.y && column < steps.x {
                    let i = base + row * width + column;
                    mesh.indices
                        .extend([i, i + width, i + width + 1, i, i + width + 1, i + 1]);
                }
            }
        }
    }
}

fn material(atlas: Handle<Image>, unlit: bool) -> VoxelMaterial {
    stage_material(StandardMaterial {
        base_color_texture: Some(atlas),
        perceptual_roughness: 0.94,
        reflectance: 0.12,
        alpha_mode: AlphaMode::Mask(0.5),
        unlit,
        ..Default::default()
    })
}

impl Surfaces {
    pub(super) fn painted_material(
        &mut self,
        images: &mut Assets<Image>,
        unlit: bool,
        scale: f32,
    ) -> VoxelMaterial {
        let grid = &self.grid;
        let Some(mask) = self.water.mask.take() else {
            return material(grid.map_texture.clone(), unlit);
        };
        // The generic stage material bypasses water optics entirely. Keep
        // the field's own source mask, depth colors and soft shore contacts.
        let mut surface = crate::textured_terrain_material(grid.map_texture.clone());
        let ext = &mut surface.extension;
        let mode = crate::cave_water::registration(grid).x;
        let pivot = grid.grid_origin.as_vec2() + grid.grid_size.as_vec2() * 0.5 - self.center;
        ext.water_enabled = Vec4::new(
            mode,
            CELL * scale,
            pivot.x * CELL * scale,
            pivot.y * CELL * scale,
        );
        ext.water_mask = Some(images.add(mask));
        ext.water_shore = self.water.shore.take().map(|shore| images.add(shore));
        ext.water_bounds = crate::water_surface::bounds(grid);
        ext.water_style = crate::water_surface::style(grid);
        if let Some([deep, foam]) = crate::cave_water::native_palette(grid, images) {
            ext.water_deep = deep;
            ext.water_foam = foam;
        }
        surface
    }

    pub(super) fn spawn(
        self,
        root: Entity,
        commands: &mut Commands,
        scene: &mut BattleScene,
        meshes: &mut Assets<Mesh>,
        images: &mut Assets<Image>,
        materials: &mut Assets<VoxelMaterial>,
    ) {
        let mut spawn = |mesh: Mesh, handle: Handle<VoxelMaterial>| {
            commands.spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(handle),
                Transform::IDENTITY,
                Visibility::Inherited,
                RenderLayers::layer(BATTLE_LAYER),
                ChildOf(root),
            ));
        };
        if let Some(mesh) = self.solid {
            spawn(mesh, scene.surface_material.clone());
        }
        for (mesh, art) in self.props {
            let mut surface = material(images.add(art.image()), scene.vertex_lighting);
            surface.base.alpha_mode = art.alpha_mode();
            if art.double_sided {
                surface.base.cull_mode = None;
                surface.base.double_sided = true;
            }
            let handle = materials.add(surface);
            scene.field_materials.push(handle.clone());
            spawn(mesh, handle);
        }
    }
}
