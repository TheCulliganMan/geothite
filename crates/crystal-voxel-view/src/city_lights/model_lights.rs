//! The terrain integrates its own panes and lamps. Moving StandardMaterial
//! meshes use Bevy's clustered lights at the same retained world positions.
use std::f32::consts::PI;

use bevy::camera::visibility::RenderLayers;
use bevy::ecs::system::SystemParam;
use bevy::light::{PointLight, RectLight};
use bevy::prelude::{
    Color, Commands, Component, DetectChangesMut, Query, Res, Transform, Vec2, Vec3, Visibility,
};
use bevy::render::renderer::RenderAdapterInfo;

use super::{Emitter, material_sync::Lighting};
use crate::render_quality::{self, Quality};

const COUNT: usize = 8;

pub(super) enum Sources<'a> {
    Off,
    Shared(&'a Lighting),
    Baked(&'a [Emitter], Vec3),
    Cave(&'a [Emitter], Vec3, Vec3),
}

#[derive(Component)]
struct Slot(usize);

pub(super) fn setup(mut commands: Commands, adapter: Option<Res<RenderAdapterInfo>>) {
    if !matches!(render_quality::effective(adapter.as_deref()), Quality::High | Quality::Balanced) {
        return;
    }
    // Each slot uses either a finite pane or a small lamp. Keeping the two
    // shapes resident avoids replacing components as the nearest source changes.
    for i in 0..COUNT {
        let slot = || (
            Slot(i),
            Transform::IDENTITY,
            Visibility::Hidden,
            RenderLayers::layer(crate::VOXEL_RENDER_LAYER),
        );
        commands.spawn((slot(), RectLight::default()));
        commands.spawn((slot(), PointLight {
            shadow_maps_enabled: false,
            ..PointLight::default()
        }));
    }
}

#[derive(Clone, Copy)]
enum Shape {
    Pane { normal: Vec3, size: Vec2 },
    Bulb,
}

#[derive(Clone, Copy)]
struct Sample {
    origin: Vec3,
    color: Vec3,
    range: f32,
    shape: Shape,
    distance: f32,
}

impl Sample {
    fn window(pane: Emitter, color: Vec3, range: f32) -> Self {
        Self {
            origin: pane.position.truncate(),
            color,
            range,
            shape: Shape::Pane {
                normal: pane.direction.truncate(),
                size: Vec2::new(pane.position.w, pane.direction.w) * 2.,
            },
            distance: 0.,
        }
    }

    fn room(source: Emitter, offset: Vec3, tile: f32, relief: bool) -> Self {
        let mut sample = Self {
            origin: source.position.truncate() + offset,
            color: source.direction.truncate(),
            range: source.position.w,
            shape: Shape::Bulb,
            distance: 0.,
        };
        if relief && source.direction.w > 1.5 {
            // Manor glass and link-room panels share the terrain's south face.
            let extent = if source.direction.w < 2.5 {
                Vec2::new(2.4, 1.9)
            } else {
                Vec2::new(3.3, 0.88)
            };
            sample.shape = Shape::Pane { normal: Vec3::Z, size: extent * tile };
        } else if !relief && source.direction.w > 0. {
            sample = Self::window(source, Vec3::new(1., 0.86, 0.64), 11. * tile);
            sample.origin += offset;
        }
        sample
    }
}

impl Sources<'_> {
    fn nearby(self, tile: f32, focus: Vec3) -> [Option<Sample>; COUNT + 1] {
        let mut nearest: [Option<Sample>; COUNT + 1] = [None; COUNT + 1];
        let mut add = |mut candidate: Sample| {
            candidate.distance = candidate.origin.distance(focus);
            if candidate.distance >= tile * 17. || candidate.range <= 0. {
                return;
            }
            for entry in &mut nearest {
                let Some(other) = entry else {
                    *entry = Some(candidate);
                    return;
                };
                if candidate.distance < other.distance {
                    std::mem::swap(other, &mut candidate);
                }
            }
        };
        match self {
            Self::Off => {}
            Self::Cave(fixtures, offset, color) => {
                let range = crate::mesh::cave_landmarks::LIGHT_REACH_SQUARED.sqrt() * tile;
                for &fixture in fixtures {
                    let mut sample = Sample::window(fixture, color, range);
                    sample.origin += offset;
                    add(sample);
                }
            }
            Self::Baked(fixtures, offset) => {
                for &fixture in fixtures {
                    add(Sample::room(fixture, offset, tile, false));
                }
            }
            Self::Shared(light) => {
                for i in 0..light.night.y as usize {
                    if light.positions[i].w <= 0. {
                        continue;
                    }
                    let source = Emitter {
                        position: light.positions[i],
                        direction: light.directions[i],
                    };
                    if light.night.z > 0. {
                        add(Sample::room(source, Vec3::ZERO, tile, true));
                    } else {
                        let warm = Vec3::new(1., 0.59, 0.26);
                        let amber = Vec3::new(1., 0.51, 0.18);
                        let tint = warm.lerp(amber, light.night.w) * light.night.x;
                        let reach = 96. + 2. * source.position.w.max(source.direction.w);
                        add(Sample::window(source, tint, reach));
                    }
                }
            }
        }
        nearest
    }
}

#[derive(SystemParam)]
pub(crate) struct Lights<'w, 's> {
    slots: Query<'w, 's, (
        &'static Slot,
        Option<&'static mut RectLight>,
        Option<&'static mut PointLight>,
        &'static mut Transform,
        &'static mut Visibility,
    )>,
}

impl Lights<'_, '_> {
    pub(super) fn update(&mut self, tile: f32, player: Vec3, sources: Sources<'_>) {
        if self.slots.is_empty() {
            return;
        }
        let tile = tile.max(0.01);
        let nearby = sources.nearby(tile, player + Vec3::Y * tile);
        // The next candidate sets the outer fade. Two panes exchanging the
        // last slot therefore meet at zero, even on a dense shop frontage.
        let limit = nearby[COUNT].map_or(tile * 17., |sample| sample.distance);
        for (slot, panel, bulb, mut pose, mut visible) in &mut self.slots {
            let Some(sample) = nearby[slot.0] else {
                visible.set_if_neq(Visibility::Hidden);
                continue;
            };
            let t = ((limit - sample.distance) / (tile * 1.8)).clamp(0., 1.);
            let weight = t * t * (3. - 2. * t);
            let tint = sample.color * weight;
            let color = Color::linear_rgb(tint.x, tint.y, tint.z);
            let origin = Transform::from_translation(sample.origin);
            match (sample.shape, panel, bulb) {
                (Shape::Pane { normal, size }, Some(mut light), _) => {
                    // Constant radiance as the authored opening changes size.
                    let intensity = 590. * PI * size.x * size.y;
                    if light.color != color || light.width != size.x || light.height != size.y
                        || light.range != sample.range || light.intensity != intensity
                    {
                        *light = RectLight {
                            color, intensity, width: size.x, height: size.y, range: sample.range,
                        };
                    }
                    pose.set_if_neq(origin.looking_to(normal, Vec3::Y));
                }
                (Shape::Bulb, _, Some(mut light)) => {
                    let radius = (0.13 * sample.range).min(0.6 * tile);
                    let intensity = 4. * PI * 225. * (0.22 * sample.range).min(tile).powi(2);
                    if light.color != color || light.radius != radius || light.range != sample.range
                        || light.intensity != intensity
                    {
                        light.color = color;
                        light.radius = radius;
                        light.range = sample.range;
                        light.intensity = intensity;
                    }
                    pose.set_if_neq(origin);
                }
                _ => {
                    visible.set_if_neq(Visibility::Hidden);
                    continue;
                }
            }
            visible.set_if_neq(Visibility::Visible);
        }
    }
}
