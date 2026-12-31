//! Minnesota dome controls. Keep the shared light direction and the actual
//! horizon color so the sky meets the same fog as the terrain.
use bevy::prelude::{Vec2, Vec3, Vec4};
use crystal_render_api::{VisualActorId, VisualWorldFrame};

use super::SkyMaterial;
use crate::{footing, minnesota};

// Use the same eight walking squares as the connected-map lighting blend.
const TRANSITION_WIDTH: f32 = 16.0;

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn twilight(second: u32) -> f32 {
    let hour = (second % 86_400) as f32 / 3600.;
    let morning = smooth((hour - 4.) / 2.) * smooth((9. - hour) / 3.);
    let evening = smooth((hour - 15.) / 3.) * smooth((20. - hour) / 2.);
    morning + evening
}

// Relief is a continuous channel across connections, like cloud and snow.
fn climate(frame: &VisualWorldFrame, map: &str, point: Vec2) -> Vec4 {
    let snow = minnesota::frame_snow_cover(frame, map, point.to_array());
    // The North Shore has land to the northwest and open water to the
    // southeast. Inland lakes keep their enclosing ring of forest.
    let sawtooth = match minnesota::chunk(map).unwrap_or(map) {
        "MnR11" | "MnDevilsKettle" | "MnGrandMarais" | "MnMaraisCedarApproach" => 1.,
        "MnDuluth" => 0.58,
        _ => 0.,
    };
    landscape(map, point, snow).extend(sawtooth)
}

pub(super) fn landscape(map: &str, point: Vec2, snow: f32) -> Vec3 {
    use minnesota::habitat::Habitat;
    let relief = match Habitat::at(map, point.to_array()) {
        Habitat::Prairie => 0.12,
        Habitat::Fen | Habitat::Bottomland => 0.24,
        Habitat::Town if map == "MnWinona" => 1.08,
        Habitat::Town => 0.31,
        Habitat::Thicket => 0.43,
        Habitat::Lakes | Habitat::Pine | Habitat::Tamarack => 0.63,
        Habitat::Granite | Habitat::Iron | Habitat::Bluffs => 1.08,
        Habitat::Superior => 0.83,
    };
    Vec3::new(snow, if minnesota::shore(map) { 1. } else { 0. }, relief)
}

// Use the player's world foot rather than the camera. Looking across a lake
// must not change the weather. Source rectangles are expressed in atlas cells.
// Blend the distant silhouettes with the same weights as the local climate.
// No landmark or collision geometry is added to the connected maps.
fn skyline(map: &str) -> Vec4 {
    match map {
        "MnMinneapolis" => Vec4::X,
        "MnStPaul" => Vec4::Y,
        "MnStCloud" => Vec4::Z,
        "MnBemidji" => Vec4::W,
        _ => Vec4::ZERO,
    }
}

fn dome(frame: &VisualWorldFrame) -> (Vec4, Vec4) {
    let midpoint = frame.grid_origin.as_vec2() + frame.grid_size.as_vec2() * 0.5;
    let foot = frame
        .actors
        .iter()
        .find(|actor| actor.id == VisualActorId::Player)
        .map_or(frame.view_center, |actor| {
            footing::actor_ground_point(frame, actor)
        });
    let offset = (foot - frame.center) / frame.tile_size * Vec2::new(1., -1.);
    let point = if offset.is_finite() {
        midpoint + offset
    } else {
        midpoint
    };
    let mut total = 0.;
    let mut weather = Vec4::ZERO;
    let mut profile = Vec4::ZERO;
    for region in frame.source_regions.iter() {
        if region.size.x == 0 || region.size.y == 0 {
            continue;
        }
        let origin = region.origin.as_vec2();
        let nearest = point.clamp(origin, origin + region.size.as_vec2());
        let weight = smooth(1. - nearest.distance(point) / TRANSITION_WIDTH);
        if weight > 0. {
            weather += climate(frame, &region.map_id, nearest - origin) * weight;
            profile += skyline(&region.map_id) * weight;
            total += weight;
        }
    }
    if total > 0. {
        (weather / total, profile / total)
    } else {
        (climate(frame, &frame.map_id, point), skyline(&frame.map_id))
    }
}

pub(crate) fn weather(frame: &VisualWorldFrame) -> Vec3 {
    dome(frame).0.truncate()
}

pub(super) fn shore_dip(down: f32, shore: f32) -> f32 {
    shore * (down * 0.53 - 0.058).clamp(0., 0.28)
}

pub(super) fn apply(sky: &mut SkyMaterial, frame: &VisualWorldFrame, second: u32) {
    let (view, profile) = dome(frame);
    sky.skyline = profile;
    apply_landscape(sky, view.truncate(), second);
    sky.center.z = view.w;
}

pub(super) fn apply_landscape(sky: &mut SkyMaterial, weather: Vec3, second: u32) {
    // These channels are spare on the opaque dome.
    sky.sun.w = 1.;
    sky.zenith.w = twilight(second);
    sky.horizon.w = weather.x;
    sky.cloud.w = weather.y;
    sky.center.w = weather.z;
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{IVec2, UVec2, Vec2, Vec3};
    use crystal_render_api::{VisualSourceRegion, VisualWorldFrame};

    use super::{apply, shore_dip, twilight, weather};

    #[test]
    fn inland_profiles_range_from_grassland_to_bluffs_without_gaining_lake_water() {
        let plains = super::climate(&VisualWorldFrame::default(), "MnMoorhead", Vec2::ZERO);
        let pine = super::climate(&VisualWorldFrame::default(), "MnR08C00R00", Vec2::ZERO);
        let bluffs = super::climate(&VisualWorldFrame::default(), "MnR01C00R00", Vec2::ZERO);
        assert!(plains.z < pine.z && pine.z < bluffs.z);
        assert_eq!(plains.y + pine.y + bluffs.y, 0.);
        assert_eq!(super::climate(&VisualWorldFrame::default(), "MnDuluth", Vec2::ZERO).y, 1.);
    }

    #[test]
    fn elevated_rig_lowers_the_horizon_by_the_blended_landscape_weight() {
        assert_eq!(shore_dip(0.8, 0.), 0.);
        assert_eq!(shore_dip(-0.2, 1.), 0.);
        assert_eq!(shore_dip(0., 1.), 0.);
        let dip = shore_dip(26_f32.to_radians().sin(), 1.);
        assert!((0.16..0.19).contains(&dip));
        assert_eq!(shore_dip(26_f32.to_radians().sin(), 0.5), dip / 2.);
        assert_eq!(shore_dip(1., 1.), 0.28);
    }

    #[test]
    fn twilight_tracks_the_two_light_stops_and_wraps_at_midnight() {
        for (hour, amount) in [
            (0, 0.),
            (4, 0.),
            (6, 1.),
            (9, 0.),
            (15, 0.),
            (18, 1.),
            (20, 0.),
            (24, 0.),
        ] {
            assert_eq!(twilight(hour * 3600), amount);
        }
        for second in 1..=86_400 {
            assert!((twilight(second) - twilight(second - 1)).abs() < 0.00022);
        }
    }

    #[test]
    fn sky_uses_the_authored_snow_line_and_preserves_the_scene_light() {
        let second = 18 * 3600;
        let base = super::super::material(second, false);
        let mut sky = base.clone();
        let mut frame = VisualWorldFrame {
            map_id: "MnElyShorePass".into(),
            tile_size: Vec2::ONE,
            ..Default::default()
        };
        frame.view_center = Vec2::new(12., 0.);
        apply(&mut sky, &frame, second);
        assert_eq!(sky.horizon.w, 0.5);
        assert_eq!(sky.sun.w, 1.);
        assert_eq!(sky.sun.truncate(), base.sun.truncate());
        assert_eq!(sky.horizon.truncate(), base.horizon.truncate());
        assert_eq!(sky.parameters, base.parameters);
        assert_eq!(sky.center.w, weather(&frame).z);
        frame.view_center.x = 16.;
        assert_eq!(weather(&frame).truncate(), Vec2::ZERO);
        frame.view_center.x = 8.;
        assert_eq!(weather(&frame).truncate(), Vec2::X);
    }

    #[test]
    fn shore_and_winter_blend_in_both_directions() {
        for offset in [0, -40] {
            let mut frame = VisualWorldFrame {
                tile_size: Vec2::ONE,
                source_regions: vec![
                    VisualSourceRegion {
                        map_id: "MnEly".into(),
                        origin: IVec2::new(offset, 0),
                        size: UVec2::splat(40),
                    },
                    VisualSourceRegion {
                        map_id: "MnDuluth".into(),
                        origin: IVec2::new(40 + offset, 0),
                        size: UVec2::splat(40),
                    },
                ]
                .into(),
                ..Default::default()
            };
            frame.view_center = Vec2::new((40 + offset) as f32, -12.);
            assert_eq!(weather(&frame).truncate(), Vec2::splat(0.5));
            frame.view_center.x -= 16.;
            assert_eq!(weather(&frame).truncate(), Vec2::X);
            frame.view_center.x += 32.;
            assert_eq!(weather(&frame).truncate(), Vec2::Y);
        }
    }
}
