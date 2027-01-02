//! Outdoor battles can outlive the published field, including on a restored
//! save. Follow the final camera and the same light sample as the stage.
use bevy::color::ColorToComponents;
use bevy::prelude::{
    Assets, Color, Component, DetectChangesMut, MeshMaterial3d, Query, Res, ResMut, Transform, Vec2,
    Vec3, Visibility, With, Without,
};
use crystal_render_api::{
    BattleLocationFrame, VisualBattleEnvironment, VisualBattleFrame, VisualOutdoorWeather,
};

use super::{SkyMaterial, northstar};
use crate::{ReducedMotion, north_light};

/// Only the main arena camera has this component. An absent clock keeps the
/// clear color for fixed-palette stages, source presentations and interiors.
#[derive(Component, Default, PartialEq)]
pub(crate) struct BattleSky {
    pub(crate) second: Option<u32>,
    pub(crate) landscape: Vec3,
    horizon: Color,
    fade: Vec2,
}

#[derive(Component)]
pub(super) struct BattleDome;

impl BattleSky {
    /// Keep transparent weather inside the same source-palette transition
    /// as the opaque sky. A full flash or blackout obscures all the drops.
    pub(crate) fn weather_opacity(&self) -> f32 {
        (1. - self.fade.x) * (1. - self.fade.y)
    }

    pub(crate) fn outdoor(
        frame: &VisualBattleFrame,
        location: Option<&BattleLocationFrame>,
        snow_ground: Option<bool>,
        second: u32,
        horizon: Color,
        fade: Vec2,
    ) -> Self {
        // Battle evidence uses 16-pixel movement squares. Habitat boundaries
        // use the same 8-pixel source cells as the overworld.
        let point = location
            .and_then(|location| location.location.as_ref())
            .filter(|place| place.source.map_id == frame.map_id)
            .map(|place| place.source.core_tile)
            .or_else(|| frame.field.map(|origin| origin.core_tile))
            .map_or(Vec2::ZERO, |tile| tile.as_vec2() * 2. + Vec2::ONE);
        let snow = if frame.map_id.as_ref() == "MnRainyRiverIcefields" {
            // This map can defer a phase change while the player is on ice.
            f32::from(u8::from(frame.environment == VisualBattleEnvironment::Ice))
        } else if frame.environment == VisualBattleEnvironment::Ice {
            1.
        } else {
            crate::minnesota::SnowLine::for_ground(snow_ground, &frame.map_id)
                .cover(point.to_array())
        };
        let mut landscape = northstar::landscape(&frame.map_id, point, snow);
        if frame.frontier == Some(crystal_render_api::VisualFrontierVenue::Lighthouse) {
            // A remote registration can be several routes inland.
            landscape = Vec3::new(0., 1., 0.83);
        }
        Self {
            second: Some(second),
            landscape,
            horizon,
            fade,
        }
    }
}

pub(super) fn sync(
    weather: Option<Res<VisualOutdoorWeather>>,
    reduced: Option<Res<ReducedMotion>>,
    cameras: Query<(&BattleSky, &Transform)>,
    mut domes: Query<
        (&mut Transform, &mut Visibility, &MeshMaterial3d<SkyMaterial>),
        (With<BattleDome>, Without<BattleSky>),
    >,
    mut materials: ResMut<Assets<SkyMaterial>>,
) {
    let Ok((mut transform, mut visibility, handle)) = domes.single_mut() else {
        return;
    };
    let Ok((view, camera)) = cameras.single() else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let Some(second) = view.second else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };

    visibility.set_if_neq(Visibility::Visible);
    // A reverse-Z dome writes clear depth. Only the ray direction matters.
    // Scale the shared field sphere to the much smaller arena frustum.
    transform.set_if_neq(
        Transform::from_translation(camera.translation).with_scale(Vec3::splat(0.01)),
    );
    let mut sky = super::material(second, reduced.as_deref().is_some_and(|r| r.0));
    northstar::apply_landscape(&mut sky, view.landscape, second);
    sky.sun = north_light::direction(second)
        .normalize()
        .extend(super::sky_marker(weather.as_deref()));
    sky.horizon = view.horizon.to_linear().to_vec4().truncate().extend(sky.horizon.w);
    sky.center.x = view.fade.x;
    sky.center.y = view.fade.y;
    // Keep a fixed skyline during attack sweeps. The camera is free to
    // tilt past it without dragging the ridges up and down with the lens.
    super::update_material(&mut materials, handle, sky);
}
