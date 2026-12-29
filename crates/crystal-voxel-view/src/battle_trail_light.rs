//! Secondary light from the visible marks of a Minnesota move. No independent
//! time source, inferred hits or flashes. A held source pose holds the light.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::{
    Color, Commands, Component, DetectChangesMut, PointLight, Query, Res, Transform, Vec3,
    Visibility,
};
use crystal_render_api::BattleFlashMode;

use super::{
    BATTLE_LAYER, BattleRenderQuality, BattleScene, BattleSceneLayout, BattleViewStatus,
    ELEMENTS, element_color,
};

#[derive(Default)]
struct Sample {
    position: Vec3,
    color: Vec3,
    weight: f32,
}

/// Blend each mark between two soft sources along the attack axis so the
/// reflected color follows a volley and never jumps at the centre line.
#[derive(Default)]
pub(super) struct Spill([Sample; 2]);

impl Spill {
    pub(super) fn include(&mut self, pose: Transform, color: usize, layout: &BattleSceneLayout) {
        let energy = match ELEMENTS[color] {
            "ELECTRIC" | "FIRE" => 1.,
            "PSYCHIC" | "FAIRY" => 0.67,
            "POISON" | "ICE" => 0.47,
            "WATER" | "GRASS" => 0.21,
            _ => return,
        };
        let [r, g, b, _] = element_color(ELEMENTS[color]);
        let rgb = Vec3::new(r, g, b);
        let axis = layout.hit_anchors[1] - layout.hit_anchors[0];
        let along = (pose.translation - layout.hit_anchors[0]).dot(axis)
            / axis.length_squared().max(0.001);
        let u = ((along - 0.2) / 0.6).clamp(0., 1.);
        let size = pose.scale.abs();
        let area = (size.y * (size.x + size.z) * 0.5).min(0.072);
        for (light, part) in self.0.iter_mut().zip([1. - u, u]) {
            let weight = energy * area * part;
            light.position += pose.translation * weight;
            light.color += rgb * weight;
            light.weight += weight;
        }
    }
}

#[derive(Component)]
pub(super) struct Bounce(usize);

pub(super) fn setup(mut commands: Commands) {
    for slot in 0..2 {
        commands.spawn((
            Bounce(slot),
            PointLight {
                range: 4.8,
                radius: 0.54,
                intensity: 0.,
                shadow_maps_enabled: false,
                ..PointLight::default()
            },
            Transform::IDENTITY,
            Visibility::Hidden,
            RenderLayers::layer(BATTLE_LAYER),
        ));
    }
}

pub(super) fn sync(
    scene: Res<BattleScene>,
    status: Res<BattleViewStatus>,
    flash: Res<BattleFlashMode>,
    mut lights: Query<(&Bounce, &mut PointLight, &mut Transform, &mut Visibility)>,
) {
    let enabled = status.active && !scene.software_renderer && !scene.vertex_lighting
        && scene.quality == BattleRenderQuality::Native && *flash == BattleFlashMode::Full;
    for (slot, mut lamp, mut pose, mut visible) in &mut lights {
        let sample = &scene.spill.0[slot.0];
        if !enabled || sample.weight < 0.0001 {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        }
        let position = sample.position / sample.weight + Vec3::Y * 0.19;
        let rgb = (sample.color / sample.weight).lerp(Vec3::ONE, 0.12);
        let color = Color::srgb_from_array(rgb.to_array());
        let intensity = 16_000. * sample.weight / (sample.weight + 0.16);
        if lamp.color != color {
            lamp.color = color;
        }
        if lamp.intensity != intensity {
            lamp.intensity = intensity;
        }
        pose.set_if_neq(Transform::from_translation(position));
        visible.set_if_neq(Visibility::Visible);
    }
}
