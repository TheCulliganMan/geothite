//! Small windrows on actual, supported ground beneath nearby trees.
//! They share the airborne leaf meshes and stay put under reduced motion.

use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use crystal_render_api::{CanopySeason, VisualPlayerTraversal, VisualWorldFrame};

use super::falling_leaves::{self, SUMMER};
use super::precipitation::Ground;
use super::{Emitters, RenderLayers, TerrainCacheKey, VOXEL_RENDER_LAYER};
use crate::foliage::calendar::{self, Leaf};
use crate::mesh::SurfaceMeshData;

mod scatter;

#[derive(Default)]
pub(super) struct Batch {
    material: Option<Handle<StandardMaterial>>,
    entity: Option<Entity>,
    frame: Option<TerrainCacheKey>,
    grove: Option<TerrainCacheKey>,
    sites: Vec<Vec3>,
    offset: Vec3,
    season: CanopySeason,
}

#[derive(SystemParam)]
pub(super) struct Drifts<'w, 's> {
    commands: Commands<'w, 's>,
    meshes: ResMut<'w, Assets<Mesh>>,
    batch: Local<'s, Batch>,
    loose: Local<'s, scatter::Scatter>,
    traversal: Option<Res<'w, VisualPlayerTraversal>>,
}

impl Drifts<'_, '_> {
    pub(super) fn clear(&mut self) {
        self.loose.clear(&mut self.commands);
        self.remove_bed();
    }

    fn remove_bed(&mut self) {
        if let Some(entity) = self.batch.entity.take() {
            self.commands.entity(entity).despawn();
        }
        self.batch.sites.clear();
    }

    pub(super) fn stir(
        &mut self,
        frame: &VisualWorldFrame,
        ground: &Ground<'_>,
        active: bool,
        dt: f32,
    ) {
        let traversal = self.traversal.as_deref().filter(|_| active);
        self.loose.advance(&mut self.commands, frame, ground, self.batch.offset, traversal, dt);
    }

    pub(super) fn place(
        &mut self,
        frame: &VisualWorldFrame,
        emitters: &Emitters,
        ground: &Ground<'_>,
        offset: Vec3,
        season: CanopySeason,
        palette: &falling_leaves::Palette,
        materials: &mut Assets<StandardMaterial>,
    ) {
        let sites = &emitters.visible[0];
        if sites.is_empty() {
            self.clear();
            return;
        }
        let retained = self.batch.frame == emitters.key
            && self.batch.grove == emitters.grove_key
            && self.batch.season == season;
        if retained && self.batch.sites == *sites {
            if self.batch.offset != offset {
                if let Some(entity) = self.batch.entity {
                    self.commands.entity(entity).insert(Transform::from_translation(offset));
                }
                self.batch.offset = offset;
            }
            return;
        }

        if retained {
            self.remove_bed();
        } else {
            self.clear();
        }
        let batch = &mut *self.batch;
        batch.frame.clone_from(&emitters.key);
        batch.grove.clone_from(&emitters.grove_key);
        batch.sites.extend_from_slice(sites);
        batch.offset = offset;
        batch.season = season;
        let swatches = calendar::paint(season);
        let mut leaves = Leaf::ALL.map(|_| None);
        let tile = frame.tile_size.min_element();
        let mut mesh = SurfaceMeshData::default();
        for &root in sites {
            let Some(site) = emitters.leaf_sites.get(&root.to_array().map(f32::to_bits)) else {
                continue;
            };
            let slot = site.leaf as usize;
            let ink = swatches[slot];
            let bloom = site.blossom(season);
            if !bloom && ink.w <= 0.04 {
                continue;
            }
            let leaf = leaves[slot].get_or_insert_with(|| {
                if bloom { falling_leaves::petal() } else { falling_leaves::shape(site.leaf) }
            });
            let seed = site.seed;
            let count = if bloom { 18 } else { (ink.w * 17.0).round() as u32 };
            let drift = Vec3::new(0.72 + 0.38 * seed.cos(), 0., -0.34 + 0.46 * seed.sin());
            for i in 0..count {
                let turn = seed + i as f32 * 2.399_963;
                let (s, c) = turn.sin_cos();
                let reach = (0.31 + 1.03 * (turn * 1.837).sin().abs())
                    * if bloom { 0.82 } else { 1. };
                let sample = root + (drift + Vec3::new(c, 0., s) * reach) * tile;
                let Some(point) = ground.meadow(sample + offset) else {
                    continue;
                };
                let mut local = point - offset;
                if (local.y - root.y).abs() > tile * 0.48 {
                    continue;
                }
                // The paper-thin lamina sits just above its own terrace.
                let size = tile * (0.137 + 0.046 * s) * if bloom { 0.75 } else { 1. };
                local.y += size * (0.093 + 0.021 * c);
                if i % 6 == 1 {
                    self.loose.keep(
                        &mut self.commands,
                        (root.to_array().map(f32::to_bits), i),
                        local,
                        3.71 * turn,
                        size,
                        palette.pair(site.leaf),
                    );
                    continue;
                }
                let rgb = if bloom {
                    falling_leaves::PETAL * (0.91 + 0.09 * c)
                } else {
                    calendar::tint(SUMMER[slot] * (0.96 + 0.24 * c), ink)
                };
                press(&mut mesh, leaf, local, size, 3.71 * turn, rgb);
            }
        }
        self.loose.trim(&mut self.commands);
        if mesh.positions.is_empty() {
            return;
        }
        let material = batch.material.get_or_insert_with(|| {
            materials.add(StandardMaterial {
                double_sided: true,
                cull_mode: None,
                perceptual_roughness: 0.93,
                ..default()
            })
        });
        batch.entity = Some(self.commands.spawn((
            Mesh3d(self.meshes.add(mesh.into_mesh())),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(offset),
            RenderLayers::layer(VOXEL_RENDER_LAYER),
            NotShadowCaster,
        )).id());
    }
}

fn press(
    mesh: &mut SurfaceMeshData,
    leaf: &SurfaceMeshData,
    at: Vec3,
    size: f32,
    angle: f32,
    rgb: Vec3,
) {
    let base = mesh.positions.len() as u32;
    let yaw = Quat::from_rotation_y(angle);
    let fold = Vec3::new(1., 0.32, 1.);
    for ((&p, &n), &paint) in leaf.positions.iter().zip(&leaf.normals).zip(&leaf.colors) {
        mesh.positions.push((at + yaw * (Vec3::from_array(p) * fold) * size).to_array());
        mesh.normals.push((yaw * (Vec3::from_array(n) / fold).normalize()).to_array());
        let tint = Vec4::from_array(paint).truncate() * rgb;
        mesh.colors.push(tint.extend(1.).to_array());
        mesh.uvs.push([0.; 2]);
    }
    mesh.indices.extend(leaf.indices.iter().map(|&i| base + i));
}
