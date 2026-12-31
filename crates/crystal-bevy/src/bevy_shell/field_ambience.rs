//! Environmental sound follows the presented 3D field. It never participates
//! in the script audio queue, which waits for finite effects to complete.

#[cfg(not(test))]
mod playback;

use bevy::prelude::Vec2;
use crystal_render_api::{
    CanopyStage, VisualOutdoorWeather, VisualSkyFront, VisualWorldClock, VisualWorldLighting,
};
use crystal_voxel_view::FieldSurroundings;

#[cfg(not(test))]
pub(super) fn install(app: &mut bevy::prelude::App) {
    playback::install(app);
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Mix {
    wind: f32,
    birds: f32,
    crickets: f32,
    rain: f32,
    cave: f32,
    waves: f32,
    flow: f32,
    waves_pan: f32,
    flow_pan: f32,
}

impl Mix {
    fn for_field(
        nearby: FieldSurroundings,
        weather: VisualOutdoorWeather,
        clock: VisualWorldClock,
        lighting: VisualWorldLighting,
        camera_right: Vec2,
    ) -> Self {
        if !nearby.outdoors && !nearby.cave {
            return Self::default();
        }

        // Keep both shores audible even when the nearest water is entirely
        // to one side. In mono the listener's right vector is zero.
        let pan = |direction: Vec2| 0.65 * direction.dot(camera_right).clamp(-1.0, 1.0);
        let mut mix = Self {
            flow: 0.10 * nearby.water + 0.18 * nearby.rapids,
            flow_pan: pan(nearby
                .water_direction
                .lerp(nearby.rapids_direction, nearby.rapids)),
            ..Self::default()
        };
        if nearby.cave {
            mix.cave = 0.13;
            return mix;
        }
        mix.waves = 0.16 * nearby.water * (1.0 - nearby.rapids);
        mix.waves_pan = pan(nearby.water_direction);

        let precipitation = weather.intensity.unwrap_or_default();
        let rain = precipitation.x;
        let snow = precipitation.y;
        let gusts = match weather.front {
            Some(VisualSkyFront::Storm | VisualSkyFront::Wind) => 1.0,
            _ => snow.max(rain * 0.35),
        };
        mix.rain = 0.20 * rain;
        mix.wind = (0.07 + 0.12 * gusts) * (1.0 - 0.35 * nearby.trees);

        // Follow the sky's dawn and dusk, including idle clock changes.
        let hour = clock.minute_of_day.map_or_else(
            || match lighting {
                VisualWorldLighting::Morning => 6.0,
                VisualWorldLighting::Day => 12.0,
                VisualWorldLighting::Night | VisualWorldLighting::Dark => 0.0,
            },
            |minute| f32::from(minute) / 60.0,
        );
        let daylight = ((hour - 4.0).min(20.0 - hour) * 0.5).clamp(0.0, 1.0);
        let dawn = (1.0 - (hour - 6.0).abs() / 3.0).max(0.0);
        let calm = (1.0 - rain.max(snow)) * (1.0 - 0.45 * gusts);
        let cold = weather.snow_ground == Some(true) || weather.canopy.stage == CanopyStage::Bare;
        let birds = (0.025 + 0.09 * nearby.trees) * (1.0 + 0.45 * dawn);
        mix.birds = birds * daylight * calm * if cold { 0.25 } else { 1.0 };
        if !cold {
            mix.crickets =
                (0.045 + 0.05 * nearby.trees.max(nearby.water)) * (1.0 - daylight) * calm;
        }
        mix
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_follows_the_camera_and_centers_in_mono() {
        let shore = FieldSurroundings {
            outdoors: true,
            water: 1.0,
            water_direction: Vec2::X,
            ..Default::default()
        };
        let listen = |field, right| {
            Mix::for_field(
                field,
                Default::default(),
                Default::default(),
                VisualWorldLighting::Day,
                right,
            )
        };
        let east = listen(shore, Vec2::X);
        let west = listen(shore, Vec2::NEG_X);
        assert!(east.waves_pan > 0.0 && east.flow_pan > 0.0);
        assert_eq!(east.waves_pan, -west.waves_pan);
        assert_eq!(listen(shore, Vec2::ZERO).flow_pan, 0.0);
        let falls = listen(
            FieldSurroundings {
                rapids: 1.0,
                ..shore
            },
            Vec2::X,
        );
        assert!(falls.flow > east.flow && falls.waves < east.waves);
    }

    #[test]
    fn weather_and_wildlife_stay_outside() {
        let woods = FieldSurroundings {
            outdoors: true,
            trees: 1.0,
            ..Default::default()
        };
        let listen = |field, weather, hour: u16| {
            let clock = VisualWorldClock {
                minute_of_day: Some(hour * 60),
                ..Default::default()
            };
            Mix::for_field(field, weather, clock, VisualWorldLighting::Day, Vec2::ZERO)
        };
        let clear = VisualOutdoorWeather::default();
        let wet = VisualOutdoorWeather {
            intensity: Some(Vec2::X),
            ..clear
        };
        let winter = VisualOutdoorWeather {
            snow_ground: Some(true),
            ..clear
        };
        assert!(listen(woods, clear, 6).birds > listen(woods, clear, 12).birds);
        assert!(listen(woods, clear, 22).crickets > 0.0);
        assert_eq!(listen(woods, winter, 22).crickets, 0.0);
        assert!(listen(woods, wet, 12).rain > 0.0);
        assert_eq!(listen(woods, wet, 12).birds, 0.0);
        assert_eq!(
            listen(FieldSurroundings::default(), wet, 12),
            Mix::default()
        );
        let cave = FieldSurroundings {
            cave: true,
            water: 0.8,
            ..Default::default()
        };
        let underground = listen(cave, wet, 12);
        assert!(underground.cave > 0.0 && underground.flow > 0.0);
        assert_eq!(underground.rain, 0.0);
    }
}
