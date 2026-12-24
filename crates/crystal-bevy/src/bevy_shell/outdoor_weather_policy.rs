//! Moving regional fronts and shared local showers along Minnesota's snowlines.
use crystal_core::northstar::weather::{Region, Season, Sky, Weather as Front};
use crystal_core::systems::time::{DEFAULT_RTC_ANCHOR, TimeState, compute_day_count};

use super::inland_winter_render;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Weather {
    pub rain: f32,
    pub snow: f32,
}

const WINDOW_SECONDS: u32 = 90;
const WINDOWS_PER_CYCLE: u32 = 3600 / WINDOW_SECONDS;
const FADE_SECONDS: u32 = 12;

fn wet_window(window: u32) -> bool {
    // One shower per cycle. Reserve the last window for clear skies so
    // showers cannot join across cycles, including at midnight.
    let cycle = window / WINDOWS_PER_CYCLE;
    let mut seed = 1_664_525u32.wrapping_add(cycle.wrapping_mul(1_013_904_223));
    seed ^= seed >> 16;
    seed = seed.wrapping_mul(0x7feb_352d);
    seed ^= seed >> 15;
    window % WINDOWS_PER_CYCLE == seed % (WINDOWS_PER_CYCLE - 1)
}

fn rain(time: &TimeState) -> f32 {
    // Center a window on the hour. Connected maps and synchronized players
    // share the same showers without consuming gameplay RNG.
    let second = u32::from(time.registers.hours) * 3600
        + u32::from(time.registers.minutes) * 60
        + u32::from(time.registers.seconds)
        + WINDOW_SECONDS / 2;
    let days = u32::from(compute_day_count(DEFAULT_RTC_ANCHOR, time.current_date));
    let window = days * (86_400 / WINDOW_SECONDS) + second / WINDOW_SECONDS;
    let current = f32::from(u8::from(wet_window(window)));
    let previous = f32::from(u8::from(wet_window(window.saturating_sub(1))));
    let blend = ((second % WINDOW_SECONDS) as f32 / FADE_SECONDS as f32).min(1.0);
    previous + (current - previous) * blend
}

fn snow_cover(map: &str, tileset: &str, tile_x: i16, tile_y: i16) -> f32 {
    // The lake preserve stays green even beside snowy inland routes. Keep this
    // explicit so a shared winter art alias cannot enable snowfall here.
    if map.starts_with("MnBoundarySafari")
        || matches!(map, "MnBoundaryWaters" | "MnPreservePineEntry")
    {
        return 0.0;
    }
    // These names are historical art aliases, not permission to freeze Superior.
    if map.starts_with("MnR11C") || matches!(map, "MnGrandMarais" | "MnMaraisCedarApproach") {
        return 0.0;
    }
    if map == "MnElyShorePass" {
        // The authored pass has a real inland-to-coast snowline within one map.
        return ((8.0 - f32::from(tile_x)) / 4.0).clamp(0.0, 1.0);
    }
    if map.starts_with("MnR20C01R") && tileset == "mn_tamarack_thaw" {
        // Both clipped eastern chunks share the same eastward melt zone.
        // The preserve approach is fully green before the actual map seam.
        return ((38.0 - f32::from(tile_x)) / 24.0).clamp(0.0, 1.0);
    }
    if tileset == "mn_iron_descent_thaw" {
        let route_x = match map {
            "MnR10C00R00" => Some(f32::from(tile_x)),
            "MnR10C01R00" => Some(64.0 + f32::from(tile_x)),
            _ => None,
        };
        if let Some(x) = route_x {
            return ((64.0 - x) / 34.0).clamp(0.0, 1.0);
        }
    }
    if tileset == "mn_headwaters_thaw" && matches!(map, "MnR08C00R01" | "MnR08C01R01") {
        // Northern chunks are fully snowy. Both southern portages thaw along
        // the same route Y, reaching ordinary green before the Leech seam.
        return ((80.0 - (48.0 + f32::from(tile_y))) / 26.0).clamp(0.0, 1.0);
    }
    if tileset == "mn_itasca_thaw" && matches!(map, "MnR14C00R00" | "MnR14C00R01") {
        // Both western chunks share the young river's broad westward thaw.
        // Itasca is green before its real gatehouse/connection approach.
        return ((f32::from(tile_x) - 34.0) / 24.0).clamp(0.0, 1.0);
    }
    if matches!(
        tileset,
        "mn_ely_snow"
            | "mn_international_falls"
            | "mn_winter_outdoor"
            | "mn_winter_gunflint"
            | "mn_outdoor_winter_stairs"
    ) || inland_winter_render::source(tileset).is_some()
        || map.starts_with("MnR13C") && tileset == "mn_winter_north_shore"
    {
        1.0
    } else {
        0.0
    }
}

enum Exposure {
    Inland,
    Shore,
    Snowbelt,
}

fn precipitation(sky: Sky, shower: f32, exposure: Exposure) -> Weather {
    let snow = match exposure {
        Exposure::Inland => sky.weather.snowing(),
        Exposure::Shore => false,
        Exposure::Snowbelt => sky.season == Season::Winter,
    };
    let intensity = match sky.weather {
        Front::Storm => 1.0,
        Front::Rain => 0.52 + 0.48 * shower,
        Front::Mist => 0.28 * shower,
        Front::Snow if snow => 1.0,
        Front::Flurries if snow => 0.6,
        Front::Snow => 0.42 + 0.58 * shower,
        Front::Aurora => 0.0,
        _ => shower,
    };
    if snow {
        Weather {
            rain: 0.0,
            snow: intensity,
        }
    } else {
        Weather {
            rain: intensity,
            snow: 0.0,
        }
    }
}

pub(super) fn sample(
    map: &str,
    tileset: &str,
    environment: &str,
    tile_x: i16,
    tile_y: i16,
    time: &TimeState,
) -> Weather {
    if !map.starts_with("Mn") || !matches!(environment, "TOWN" | "ROUTE") {
        return Weather::default();
    }
    // The two ends of a pass can see the same front at different hours.
    let zone = match (map, tileset) {
        ("MnR10C00R00" | "MnR10C01R00", "mn_iron_descent_thaw") => "MnDuluth",
        ("MnElyShorePass" | "MnMaraisCedarApproach", _) => "MnGrandMarais",
        ("MnR20C01R00" | "MnR20C01R01", "mn_tamarack_thaw")
        | ("MnPreservePineEntry", _) => "MnBoundaryWaters",
        _ => map,
    };
    let shower = rain(time);
    let sky = Sky::at(time, zone);
    let exposure = if zone.starts_with("MnBoundarySafari")
        || zone == "MnBoundaryWaters"
        || sky.region == Region::Superior
    {
        Exposure::Shore
    } else {
        Exposure::Inland
    };
    let lowland = precipitation(sky, shower, exposure);
    let cover = snow_cover(map, tileset, tile_x, tile_y);
    if cover == 0.0 {
        return lowland;
    }
    // Snow on the ground only changes the kind of precipitation. Clear
    // weather stays clear all the way across the snowline.
    let inland_sky = if map.starts_with("MnR08C") || map == "MnStillrootGrove" {
        Sky::at(time, "MnBemidji")
    } else if map != zone {
        Sky::at(time, map)
    } else {
        sky
    };
    let inland = precipitation(inland_sky, shower, Exposure::Snowbelt);
    Weather {
        rain: inland.rain * cover + lowland.rain * (1.0 - cover),
        snow: inland.snow * cover + lowland.snow * (1.0 - cover),
    }
}

#[cfg(test)]
mod tests {
    use super::{FADE_SECONDS, WINDOW_SECONDS, WINDOWS_PER_CYCLE, Weather, rain, sample, wet_window};
    use crystal_core::northstar::weather::{Sky, Weather as Front};
    use crystal_core::systems::time::{GameDate, TimeState};

    fn summer() -> TimeState {
        let mut time = TimeState::default();
        time.current_date = GameDate::new(2026, 7, 12);
        time
    }

    fn winter_fronts() -> impl Iterator<Item = TimeState> {
        [12, 1, 2].into_iter().flat_map(|month| {
            (1..=28).flat_map(move |day| {
                [4, 10, 16, 22].into_iter().map(move |hour| {
                    let mut time = TimeState::default();
                    time.current_date = GameDate::new(2026, month, day);
                    time.registers.hours = hour;
                    time
                })
            })
        })
    }

    fn assert_blend(at: Weather, inland: Weather, town: Weather, fraction: f32) {
        let blend = |a: f32, b: f32| a * fraction + b * (1.0 - fraction);
        assert!((at.snow - blend(inland.snow, town.snow)).abs() <= f32::EPSILON);
        assert!((at.rain - blend(inland.rain, town.rain)).abs() <= f32::EPSILON);
    }

    #[test]
    fn showers_have_a_dry_break_and_fade_in_both_directions() {
        let mut time = TimeState::default();
        for cycle in 0..(86_400 / WINDOW_SECONDS / WINDOWS_PER_CYCLE) {
            let start = cycle * WINDOWS_PER_CYCLE;
            let mut showers = 0;
            for window in start..start + WINDOWS_PER_CYCLE {
                if wet_window(window) {
                    showers += 1;
                    assert!(!wet_window(window + 1));
                }
            }
            assert_eq!(showers, 1);
        }
        let shower = (1..=WINDOWS_PER_CYCLE * 2)
            .find(|&window| wet_window(window))
            .expect("a shower in the first two cycles");
        let start = shower * WINDOW_SECONDS - WINDOW_SECONDS / 2;
        for (offset, expected) in [
            (0, 0.0),
            (FADE_SECONDS / 2, 0.5),
            (FADE_SECONDS, 1.0),
            (WINDOW_SECONDS, 1.0),
            (WINDOW_SECONDS + FADE_SECONDS / 2, 0.5),
            (WINDOW_SECONDS + FADE_SECONDS, 0.0),
        ] {
            let second = start + offset;
            time.registers.hours = (second / 3600) as u8;
            time.registers.minutes = (second / 60 % 60) as u8;
            time.registers.seconds = (second % 60) as u8;
            assert_eq!(rain(&time), expected, "{offset}s after shower onset");
        }
    }

    #[test]
    fn midnight_keeps_the_previous_weather() {
        let mut time = TimeState::default();
        time.current_date = GameDate::new(2026, 10, 31);
        time.registers.hours = 23;
        time.registers.minutes = 59;
        time.registers.seconds = 59;
        let before = rain(&time);
        time.current_date = GameDate::new(2026, 11, 1);
        time.registers.hours = 0;
        time.registers.minutes = 0;
        time.registers.seconds = 0;
        assert_eq!(rain(&time), before);
    }

    #[test]
    fn summer_fronts_reach_the_cities_and_then_superior() {
        let mut time = summer();
        let mut changed = false;
        let mut dry = false;
        let mut wet = false;
        for (month, day) in (4..=10).flat_map(|month| (1..=28).map(move |day| (month, day))) {
            time.current_date = GameDate::new(2026, month, day);
            // Sample in daylight to keep night auroras and dawn mist out of
            // the comparison. Brief showers still follow their own clock.
            time.registers.hours = 12;
            let west = Sky::at(&time, "MnMankato").weather;
            changed |= west != Sky::at(&time, "MnGrandMarais").weather;
            for (map, hour) in [("MnMankato", 12), ("MnMinneapolis", 14), ("MnGrandMarais", 16)] {
                time.registers.hours = hour;
                assert_eq!(Sky::at(&time, map).weather, west, "{map} on {month}/{day}");
                for minute in 0..10 {
                    time.registers.minutes = minute;
                    let weather = sample(map, "mn_city", "TOWN", 20, 0, &time);
                    assert_eq!(weather.snow, 0.0);
                    match west {
                        Front::Storm => assert_eq!(weather.rain, 1.0),
                        Front::Rain => assert!((0.52..=1.0).contains(&weather.rain)),
                        _ => assert_eq!(weather.rain, rain(&time)),
                    }
                    wet |= west.wet() && weather.rain > 0.5;
                    dry |= weather.rain == 0.0;
                    if map == "MnMinneapolis" {
                        assert_eq!(weather, sample("MnR05C00R00", "mn_headwaters", "ROUTE", 1, 0, &time));
                    }
                }
            }
        }
        assert!(changed && wet && dry);
    }

    #[test]
    fn indoors_original_regions_and_coastal_snow_are_excluded() {
        let time = summer();
        for (map, tileset, environment) in [
            ("MnElyPokecenter1F", "mn_ely_snow", "INDOOR"),
            ("MnR12Cave1F", "cave", "CAVE"),
            ("GoldenrodCity", "johto", "TOWN"),
        ] {
            assert_eq!(
                sample(map, tileset, environment, 0, 0, &time),
                Default::default()
            );
        }
        for map in ["MnR11C00R00", "MnGrandMarais", "MnMaraisCedarApproach"] {
            assert_eq!(
                sample(map, "mn_winter_outdoor", "ROUTE", 0, 0, &time).snow,
                0.0
            );
        }
        assert_eq!(
            sample("MnEly", "mn_ely_snow", "TOWN", 10, 0, &time).snow,
            0.0
        );
        assert_eq!(
            sample(
                "MnElyShorePass",
                "mn_winter_north_shore",
                "ROUTE",
                0,
                0,
                &time
            )
            .snow,
            0.0
        );
        assert_eq!(
            sample(
                "MnElyShorePass",
                "mn_winter_north_shore",
                "ROUTE",
                12,
                0,
                &time
            )
            .snow,
            0.0
        );
    }

    #[test]
    fn boundary_waters_and_safari_keep_rain_without_snow() {
        let mut converted = false;
        for time in winter_fronts() {
            let warm = sample("MnBoundaryWaters", "mn_boundary_waters", "TOWN", 0, 0, &time);
            assert_eq!(warm.snow, 0.0);
            match Sky::at(&time, "MnBoundaryWaters").weather {
                Front::Snow => {
                    assert!(warm.rain >= 0.42);
                    converted = true;
                }
                Front::Flurries => assert_eq!(warm.rain, rain(&time)),
                _ => {}
            }
            for map in [
                "MnBoundaryWaters",
                "MnBoundarySafariC00R00",
                "MnBoundarySafariC01R01",
                "MnPreservePineEntry",
            ] {
                for tileset in [
                    "mn_boundary_waters",
                    "mn_winter_outdoor",
                    "mn_winter_gunflint",
                ] {
                    assert_eq!(sample(map, tileset, "ROUTE", 0, 0, &time), warm);
                }
            }
        }
        assert!(converted, "the preserve must turn winter snow fronts into rain");
    }

    #[test]
    fn inland_belt_stays_dry_between_fronts_and_showers() {
        let mut time = summer();
        for hour in 0..24 {
            time.registers.hours = hour;
            time.registers.minutes = 1;
            for (map, tileset) in [
                ("MnBemidji", "mn_winter_bemidji"),
                ("MnBemidjiNorthwoods", "mn_winter_bemidji_northwoods"),
                ("MnGrandRapids", "mn_winter_grand_rapids"),
                ("MnR09C00R00", "mn_winter_iron_range"),
                ("MnR17C00R00", "mn_winter_border_pines"),
                ("MnR17C00R02", "mn_winter_border_pines_south"),
            ] {
                let inland = sample(map, tileset, "ROUTE", 4, 0, &time);
                assert_eq!(inland.snow, 0.0, "{map}");
                assert_eq!(inland, sample(map, "mn_outdoor", "ROUTE", 4, 0, &time));
                assert_eq!(
                    sample(map, tileset, "INDOOR", 4, 0, &time),
                    Default::default()
                );
                for green in [
                    "MnBoundaryWaters",
                    "MnBoundarySafariC00R00",
                    "MnPreservePineEntry",
                    "MnR11C00R00",
                    "MnGrandMarais",
                    "MnMaraisCedarApproach",
                ] {
                    let local = sample(green, "mn_outdoor", "ROUTE", 4, 0, &time);
                    assert_eq!(local.snow, 0.0);
                    assert_eq!(sample(green, tileset, "ROUTE", 4, 0, &time), local);
                }
            }
            assert_eq!(
                sample("MnBemidji", "mn_winter_bemidji_extra", "TOWN", 0, 0, &time),
                sample("MnBemidji", "mn_outdoor", "TOWN", 0, 0, &time)
            );
        }
    }

    #[test]
    fn winter_fronts_blend_down_to_each_pass_destination() {
        let mut winter = false;
        for time in winter_fronts() {
            for (map, alias, start, middle, end, destination) in [
                ("MnR08C00R01", "mn_headwaters_thaw", [0, 0], [0, 19], [0, 47], "MnLeechLake"),
                ("MnR14C00R00", "mn_itasca_thaw", [63, 0], [46, 0], [0, 0], "MnLakeItasca"),
                ("MnR20C01R00", "mn_tamarack_thaw", [0, 0], [26, 0], [63, 0], "MnBoundaryWaters"),
                ("MnElyShorePass", "mn_winter_north_shore", [0, 0], [6, 0], [12, 0], "MnGrandMarais"),
            ] {
                let town = sample(destination, "mn_outdoor", "TOWN", 0, 0, &time);
                let pass = |[x, y]: [i16; 2]| sample(map, alias, "ROUTE", x, y, &time);
                assert_eq!(pass(end), town, "{destination} in winter");
                assert_blend(pass(middle), pass(start), town, 0.5);
                winter |= town.snow > 0.0;
                if matches!(destination, "MnGrandMarais" | "MnBoundaryWaters") {
                    assert_eq!(town.snow, 0.0);
                }
            }
        }
        assert!(winter, "seasonal snow must reach the inland trails");
    }

    #[test]
    fn tamarack_thaws_within_both_eastern_chunks_and_matches_the_real_seams() {
        let mut time = summer();
        for hour in 0..24 {
            time.registers.hours = hour;
            time.registers.minutes = 1;
            let preserve = sample(
                "MnBoundaryWaters",
                "mn_boundary_safari",
                "ROUTE",
                0,
                0,
                &time,
            );
            let west = sample("MnR20C00R00", "mn_winter_tamarack", "ROUTE", 63, 0, &time);
            assert_eq!(west.snow, 0.0);
            for x in 0..64 {
                let north = sample("MnR20C01R00", "mn_tamarack_thaw", "ROUTE", x, 0, &time);
                let south = sample("MnR20C01R01", "mn_tamarack_thaw", "ROUTE", x, 0, &time);
                assert_eq!(north, south, "vertical seam at x{x}");
                if x <= 14 {
                    assert_eq!(north, west);
                }
                if x >= 38 {
                    assert_eq!(north, preserve);
                }
                assert_blend(north, west, preserve, ((38.0 - f32::from(x)) / 24.0).clamp(0.0, 1.0));
            }
            for alias in ["mn_winter_tamarack", "mn_tamarack_thaw"] {
                assert_eq!(
                    sample("MnBoundaryWaters", alias, "ROUTE", 0, 0, &time),
                    preserve
                );
                assert_eq!(
                    sample("MnBoundarySafariC00R00", alias, "ROUTE", 0, 0, &time),
                    preserve
                );
            }
        }
    }

    #[test]
    fn iron_descent_thaws_before_its_green_superior_chunk() {
        let mut time = summer();
        for hour in 0..24 {
            time.registers.hours = hour;
            time.registers.minutes = 1;
            let cold = sample(
                "MnGrandRapids",
                "mn_winter_grand_rapids",
                "TOWN",
                0,
                0,
                &time,
            );
            let coast = sample("MnDuluth", "mn_duluth", "TOWN", 0, 0, &time);
            assert_eq!(
                sample("MnR10C00R00", "mn_iron_descent_thaw", "ROUTE", 0, 0, &time),
                cold
            );
            let mut previous = 1.0;
            for x in 0..96 {
                let (map, local_x) = if x < 64 {
                    ("MnR10C00R00", x)
                } else {
                    ("MnR10C01R00", x - 64)
                };
                let weather = sample(map, "mn_iron_descent_thaw", "ROUTE", local_x, 0, &time);
                assert!(weather.snow <= previous);
                previous = weather.snow;
                if x <= 30 {
                    assert_eq!(weather, cold);
                }
                if x >= 64 {
                    assert_eq!(weather, coast);
                }
                assert_blend(weather, cold, coast, ((64.0 - f32::from(x)) / 34.0).clamp(0.0, 1.0));
                assert_eq!(
                    sample(map, "mn_iron_descent_thaw", "CAVE", local_x, 0, &time),
                    Default::default()
                );
            }
            for map in [
                "MnBoundaryWaters",
                "MnBoundarySafariC00R00",
                "MnGrandMarais",
                "MnR11C00R00",
            ] {
                assert_eq!(
                    sample(map, "mn_iron_descent_thaw", "ROUTE", 0, 0, &time),
                    sample(map, "mn_outdoor", "ROUTE", 0, 0, &time)
                );
            }
        }
    }

    #[test]
    fn headwaters_thaws_southward_across_both_lake_portages() {
        let mut time = summer();
        for hour in 0..24 {
            time.registers.hours = hour;
            time.registers.minutes = 7;
            let warm = sample("MnLeechLake", "mn_leech_lake", "TOWN", 0, 0, &time);
            let bemidji = sample("MnBemidji", "mn_winter_bemidji", "TOWN", 0, 0, &time);
            for (map, alias) in [
                ("MnR08C00R00", "mn_winter_headwaters_stairs"),
                ("MnR08C01R00", "mn_winter_headwaters"),
            ] {
                assert_eq!(sample(map, alias, "ROUTE", 0, 47, &time), bemidji);
            }
            for local_y in [0, 6, 19, 32, 47] {
                let west = sample(
                    "MnR08C00R01",
                    "mn_headwaters_thaw",
                    "ROUTE",
                    63,
                    local_y,
                    &time,
                );
                let east = sample(
                    "MnR08C01R01",
                    "mn_headwaters_thaw",
                    "ROUTE",
                    0,
                    local_y,
                    &time,
                );
                assert_eq!(west, east, "same latitude on either bank");
                if local_y <= 6 {
                    assert_eq!(west, bemidji);
                }
                if local_y >= 32 {
                    assert_eq!(west, warm);
                }
                assert_blend(west, bemidji, warm, ((32.0 - f32::from(local_y)) / 26.0).clamp(0.0, 1.0));
                assert_eq!(
                    sample(
                        "MnR08C00R01",
                        "mn_headwaters_thaw",
                        "CAVE",
                        0,
                        local_y,
                        &time
                    ),
                    Default::default()
                );
            }
            for map in [
                "MnBoundaryWaters",
                "MnBoundarySafariC00R00",
                "MnGrandMarais",
                "MnR11C00R00",
            ] {
                assert_eq!(
                    sample(map, "mn_winter_headwaters", "ROUTE", 0, 0, &time),
                    sample(map, "mn_outdoor", "ROUTE", 0, 0, &time)
                );
            }
        }
    }

    #[test]
    fn itasca_thaws_westward_without_a_weather_jump_at_the_eastern_chunk_seam() {
        let mut time = summer();
        for hour in 0..24 {
            time.registers.hours = hour;
            time.registers.minutes = 7;
            let warm = sample("MnLakeItasca", "mn_headwaters", "TOWN", 0, 0, &time);
            let snowy = sample("MnBemidji", "mn_winter_bemidji", "TOWN", 0, 0, &time);
            for y in [0, 15, 47] {
                for x in [0, 34, 46, 58, 63] {
                    let north = sample("MnR14C00R00", "mn_itasca_thaw", "ROUTE", x, y, &time);
                    let south = sample("MnR14C00R01", "mn_itasca_thaw", "ROUTE", x, y, &time);
                    assert_eq!(north, south);
                    if x <= 34 {
                        assert_eq!(north, warm);
                    }
                    if x >= 58 {
                        assert_eq!(north, snowy);
                    }
                    assert_blend(north, snowy, warm, ((f32::from(x) - 34.0) / 24.0).clamp(0.0, 1.0));
                }
                for map in ["MnR14C01R00", "MnR14C01R01"] {
                    assert_eq!(
                        sample(map, "mn_winter_itasca_trail", "ROUTE", 0, y, &time),
                        snowy
                    );
                }
            }
            assert_eq!(
                sample("MnItascaGatehouse", "mn_itasca_thaw", "GATE", 60, 0, &time),
                Default::default()
            );
            for map in [
                "MnBoundaryWaters",
                "MnBoundarySafariC00R00",
                "MnGrandMarais",
                "MnR11C00R00",
            ] {
                assert_eq!(
                    sample(map, "mn_winter_itasca_trail", "ROUTE", 63, 0, &time),
                    sample(map, "mn_outdoor", "ROUTE", 63, 0, &time)
                );
            }
        }
    }
}
