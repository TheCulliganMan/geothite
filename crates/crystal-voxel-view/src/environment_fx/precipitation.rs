//! Snowflakes and rain share one bounded pool of depth-tested quads. A drop
//! travels along a world vector. Only its narrow face turns towards the lens.
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::{
    AlphaMode, Assets, Color, Handle, Image, Mat3, Quat, Resource, StandardMaterial, Transform,
    Vec2, Vec3,
};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crystal_render_api::{VisualTileSource, VisualWorldFrame};

use super::Kind;
use crate::battle_layout::BattleSceneLayout;
use crate::profile::{self, CellShape};
use crate::{TerrainRevisionCache, footing};

#[derive(Resource)]
pub(super) struct Paint {
    snow: Handle<StandardMaterial>,
    drop: Handle<StandardMaterial>,
    pub(super) spray: Handle<StandardMaterial>,
}

fn translucent(
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
    alpha: impl Fn(f32, f32) -> f32,
) -> Handle<StandardMaterial> {
    const SIDE: u32 = 32;
    let mut pixels = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let u = (x as f32 + 0.5) / SIDE as f32;
            let v = (y as f32 + 0.5) / SIDE as f32;
            let opacity = (255. * alpha(u, v).clamp(0., 1.)).round() as u8;
            pixels.extend_from_slice(&[198, 222, 244, opacity]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: SIDE,
            height: SIDE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::linear();
    materials.add(StandardMaterial {
        base_color_texture: Some(images.add(image)),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        ..Default::default()
    })
}

impl Paint {
    pub(super) fn new(
        snow: Handle<StandardMaterial>,
        images: &mut Assets<Image>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        let drop = translucent(images, materials, |u, v| {
            let width = 0.16 + 0.27 * v;
            let core = (1. - ((u - 0.5) / width).powi(2)).max(0.);
            core * core * v * ((1. - v) * 8.).min(1.) * 0.64
        });
        let spray = translucent(images, materials, |u, v| {
            let mut alpha = 0_f32;
            for (x, y, radius) in [(0.19, 0.44, 0.12), (0.57, 0.23, 0.09), (0.83, 0.61, 0.10)] {
                let distance = Vec2::new(u - x, v - y).length_squared();
                alpha = alpha.max(1. - distance / (radius * radius));
            }
            alpha * 0.53
        });
        Self { snow, drop, spray }
    }

    pub(super) fn illuminate(
        &self,
        materials: &mut Assets<StandardMaterial>,
        night: f32,
        opacity: f32,
    ) {
        // The quads are unlit so individual drops do not turn black when
        // edge-on to the sun. At night use the cool, weaker sky contribution.
        let base = Color::linear_rgba(
            1. - 0.56 * night,
            1. - 0.43 * night,
            1. - 0.23 * night,
            opacity,
        );
        for handle in [&self.snow, &self.drop, &self.spray] {
            if materials.get(handle).is_some_and(|paint| paint.base_color != base)
                && let Some(mut paint) = materials.get_mut(handle)
            {
                paint.base_color = base;
            }
        }
    }
}

/// The impact point stays fixed for a whole flight, even during a camera cut.
pub(super) struct Site<'surface> {
    pub(super) point: Vec3,
    scale: f32,
    contact: Option<&'surface VisualTileSource>,
}

pub(super) struct Ground<'a> {
    built: &'a VisualWorldFrame,
    heights: &'a [f32],
    origin: Vec3,
}

impl<'a> Ground<'a> {
    pub(super) fn new(frame: &VisualWorldFrame, cache: &'a TerrainRevisionCache) -> Option<Self> {
        Some(Self {
            built: cache.built_frame.as_ref()?,
            heights: &cache.built_footing_heights,
            origin: crate::retained_terrain_transform(frame, cache)?.translation,
        })
    }

    /// Follow the retained river surface through a camera or region change.
    /// A pending terrain revision may not yet contain the requested fall.
    pub(super) fn rapid(&self, point: Vec3) -> Option<Vec3> {
        let site = Site::field(point, 1., Some(self));
        crate::minnesota::rapids(site.contact?).then_some(site.point)
    }

    /// A flat, supported landing on this terrain revision, clear of water,
    /// walls and raised objects. The source point is in scene coordinates.
    pub(super) fn meadow(&self, point: Vec3) -> Option<Vec3> {
        use crate::profile::SolidKind;

        let site = Site::field(point, 1., Some(self));
        let shape = profile::shape_for_source(site.contact?);
        match shape {
            CellShape::Flat | CellShape::Cutout {
                solid: SolidKind::Flower | SolidKind::Grass | SolidKind::Tree, ..
            } => Some(site.point),
            _ => None,
        }
    }

    fn land(&self, site: &mut Site<'a>) {
        // A retained window can have another origin. Look up the landing in
        // the grid that owns the heights, never a pending streamed grid.
        let built = self.built;
        let local = site.point - self.origin;
        let foot = built.center + Vec2::new(local.x, -local.z);
        let Some(cell) = footing::tile_at_visual_point(built, foot) else {
            return;
        };
        let index = cell.y as usize * built.grid_size.x as usize + cell.x as usize;
        let Some(&height) = self.heights.get(index).filter(|h| h.is_finite()) else {
            return;
        };
        site.point.y = self.origin.y + height;
        site.contact = built.tiles.get(index)
            .filter(|tile| tile.column == cell.x && tile.row == cell.y)
            .map(|tile| &tile.source);
    }
}

impl<'surface> Site<'surface> {
    pub(super) fn field(point: Vec3, scale: f32, ground: Option<&Ground<'surface>>) -> Self {
        let mut site = Self {
            point,
            scale,
            contact: None,
        };
        if let Some(ground) = ground {
            ground.land(&mut site);
        }
        site
    }

    pub(super) fn arena(layout: &BattleSceneLayout, slot: usize) -> Self {
        let [a, b] = layout.origins;
        let span = (b - a).length().max(3.);
        // Scatter in a disk about the two stations. Permuting the radial
        // order keeps a light shower spread across the entire arena.
        let count = Kind::Precipitation.count();
        let fraction = ((slot * 97 % count) as f32 + 0.5) / count as f32;
        let (x, z) = (slot as f32 * 2.399_963).sin_cos();
        let offset = Vec3::new(x, 0., z) * (span * 1.54 * fraction.sqrt());
        Self {
            point: (a + b) * 0.5 + offset,
            scale: span / 60.,
            contact: None,
        }
    }

    /// Attenuate a particle before it gets close enough to cover a face.
    /// Keep the flight path in world space, including for first-person turns.
    pub(super) fn lens_gain(
        &self,
        center: Vec3,
        camera: &Transform,
        arena_distance: Option<f32>,
    ) -> f32 {
        let depth = (center - camera.translation).dot(*camera.forward());
        if let Some(distance) = arena_distance {
            let t = ((depth / distance.max(0.01) - 0.2) * 2.).clamp(0., 1.);
            return 0.70 * t * t * (3. - 2. * t);
        }
        let tiles = depth / (8. * self.scale).max(0.01);
        let near = ((tiles - 1.25) / 3.5).clamp(0., 1.);
        (tiles / 10.).clamp(0., 1.) * near
    }

    pub(super) fn pose<'a>(
        &self,
        paint: &'a Paint,
        slot: usize,
        seconds: f32,
        camera: Quat,
        storm: Vec2,
    ) -> Option<(Transform, &'a Handle<StandardMaterial>)> {
        let rain = storm.x > storm.y;
        let intensity = storm.max_element().clamp(0., 1.);
        let coverage = intensity * Kind::Precipitation.count() as f32 - slot as f32;
        let visibility = coverage.clamp(0., 1.);
        if visibility <= 0. {
            return None;
        }
        let (mut pose, material) = if rain {
            self.rain(paint, slot, seconds, camera, intensity)?
        } else {
            let flake = super::pose(Kind::Precipitation, slot, Vec3::ZERO, seconds, camera);
            (flake, &paint.snow)
        };
        pose.translation = self.point + pose.translation * self.scale;
        pose.scale *= self.scale * visibility;
        Some((pose, material))
    }

    fn rain<'a>(
        &self,
        paint: &'a Paint,
        slot: usize,
        seconds: f32,
        camera: Quat,
        intensity: f32,
    ) -> Option<(Transform, &'a Handle<StandardMaterial>)> {
        let seed = slot as f32 * 2.399_963;
        let cycle = seconds * (1.83 + 0.34 * seed.cos()) + seed;
        let phase = cycle.fract();
        let drift = seed + cycle.floor() * 4.17;
        let offset = Vec3::new(drift.sin(), 0., (drift * 1.34).cos()) * 2.75;
        let impact = 0.84;
        if phase >= impact {
            // Classify the surface only at impact. Water already has rings,
            // and a spray over an unproven ledge would hang in midair.
            if !self.contact.is_some_and(|tile| profile::shape_for_source(tile) == CellShape::Flat) {
                return None;
            }
            let age = (phase - impact) / (1. - impact);
            let arc = 4. * age * (1. - age);
            if arc <= 0. {
                return None;
            }
            let mut pose = Transform::from_translation(offset + Vec3::Y * (0.18 + 0.54 * arc));
            pose.rotation = camera;
            pose.scale = Vec3::new(0.7 + 2.3 * age, 1.2, 1.) * arc;
            return Some((pose, &paint.spray));
        }
        let fall = phase / impact;
        let gust = 0.14 + 0.10 * intensity + 0.04 * (seconds * 0.91 + seed.sin()).sin();
        let axis = Vec3::new(-gust, 1., gust * 0.58);
        let up = axis.normalize();
        let right = up.cross(camera * Vec3::Z).try_normalize()?;
        let length = (5.3 + 1.9 * seed.sin()) * (fall * 9.).min(1.);
        if length <= 0. {
            return None;
        }
        let height = (1. - fall) * (64. + 9. * seed.sin());
        let mut pose = Transform::from_translation(offset + axis * (height + length * 0.5));
        pose.rotation = Quat::from_mat3(&Mat3::from_cols(right, up, right.cross(up)));
        pose.scale = Vec3::new(0.83 + 0.24 * seed.cos(), length, 1.);
        Some((pose, &paint.drop))
    }
}
