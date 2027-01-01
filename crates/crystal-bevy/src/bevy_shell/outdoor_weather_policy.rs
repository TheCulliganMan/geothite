//! Minnesota's moving fronts and short, synchronized local showers.
use crystal_core::northstar::weather::{Region, Season, Sky, Weather as Front};
use crystal_core::systems::time::{DEFAULT_RTC_ANCHOR, TimeState, compute_day_count};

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

/// Only these appearance changes require rebuilding the retained field.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(super) enum Ground {
    Green,
    Spring,
    EarlyFall,
    LateFall,
    Snow,
}

impl Ground {
    pub(super) fn at(map: &str, time: &TimeState) -> Self {
        if !map.starts_with("Mn") {
            return Self::Green;
        }
        // Stillroot is a secluded post-League sanctuary whose frost never thaws.
        // Ordinary outdoor lakes and connected trails keep the live regional climate.
        if map == "MnStillrootGrove" || snow_cover(time) {
            return Self::Snow;
        }
        match time.landscape_date().month {
            3..=5 => Self::Spring,
            9 => Self::EarlyFall,
            10..=11 => Self::LateFall,
            _ => Self::Green,
        }
    }
}

/// The same clock-derived ground state applies to all connected outdoor sources.
/// A passing local shower is too short to change the landscape.
pub(super) fn snow_cover(time: &TimeState) -> bool {
    Sky::hours_ahead(time, Region::Superior, 0).depth > 0
}

/// Clouds, precipitation and battle backgrounds use one local forecast.
pub(super) fn sky(map: &str, time: &TimeState) -> Sky {
    // The cedar approach and preserve entrance share their destination's
    // forecast even though their names don't contain the region name.
    let zone = match map {
        "MnStillrootGrove" => "MnR08C00R00",
        "MnMaraisCedarApproach" => "MnGrandMarais",
        "MnPreservePineEntry" => "MnBoundaryWaters",
        "MnBlueClayHollow" | "MnCedarHollow" => "MnTallTaleTrail",
        "MnRootHollow" => "MnLayeredFen",
        "MnWillowInlet" => "MnMississippiLowerWoodsC01R00",
        _ => map,
    };
    let mut sky = Sky::at(time, zone);
    if map == "MnStillrootGrove" {
        sky.season = Season::Winter;
        sky.depth = sky.depth.max(1);
        sky.weather = match sky.weather {
            Front::Rain => Front::Flurries,
            Front::Storm => Front::Snow,
            weather => weather,
        };
    }
    sky
}

pub(super) fn sample(map: &str, environment: &str, time: &TimeState) -> Weather {
    if !map.starts_with("Mn") || !matches!(environment, "TOWN" | "ROUTE" | "FOREST") {
        return Weather::default();
    }
    let sky = sky(map, time);
    let intensity = match sky.weather {
        Front::Storm | Front::Snow => 1.0,
        Front::Flurries => 0.6,
        Front::Rain => 0.52 + 0.48 * rain(time),
        Front::Mist => 0.28 * rain(time),
        Front::Aurora => 0.0,
        _ => rain(time),
    };
    if sky.season == Season::Winter {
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

#[cfg(test)]
mod tests {
    use super::{
        FADE_SECONDS, WINDOW_SECONDS, WINDOWS_PER_CYCLE, Weather, rain, sample, snow_cover,
        wet_window,
    };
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
            for (map, hour) in [
                ("MnMankato", 12),
                ("MnMinneapolis", 14),
                ("MnGrandMarais", 16),
            ] {
                time.registers.hours = hour;
                assert_eq!(Sky::at(&time, map).weather, west, "{map} on {month}/{day}");
                for minute in 0..10 {
                    time.registers.minutes = minute;
                    let weather = sample(map, "TOWN", &time);
                    assert_eq!(weather.snow, 0.0);
                    match west {
                        Front::Storm => assert_eq!(weather.rain, 1.0),
                        Front::Rain => assert!((0.52..=1.0).contains(&weather.rain)),
                        _ => assert_eq!(weather.rain, rain(&time)),
                    }
                    wet |= west.wet() && weather.rain > 0.5;
                    dry |= weather.rain == 0.0;
                    if map == "MnMinneapolis" {
                        assert_eq!(weather, sample("MnR05C00R00", "ROUTE", &time));
                    }
                }
            }
        }
        assert!(changed && wet && dry);
    }

    #[test]
    fn stillroot_has_permanent_frost_without_freezing_route_eight() {
        let mut time = summer();
        for month in 1..=12 {
            time.current_date = GameDate::new(2026, month, 12);
            for hour in [0, 6, 12, 18] {
                time.registers.hours = hour;
                assert_eq!(
                    super::Ground::at("MnStillrootGrove", &time),
                    super::Ground::Snow
                );
                let sky = super::sky("MnStillrootGrove", &time);
                assert_eq!(sky.season, super::Season::Winter);
                assert!(sky.depth > 0);
                assert_eq!(sample("MnStillrootGrove", "FOREST", &time).rain, 0.0);
                if month == 7 {
                    assert_eq!(
                        super::Ground::at("MnR08C00R00", &time),
                        super::Ground::Green
                    );
                }
            }
        }
    }

    #[test]
    fn precipitation_is_outdoors_only() {
        for time in winter_fronts() {
            for (map, environment) in [
                ("MnElyPokecenter1F", "INDOOR"),
                ("MnR12Cave1F", "CAVE"),
                ("GoldenrodCity", "TOWN"),
            ] {
                assert_eq!(sample(map, environment, &time), Weather::default());
            }
        }
    }

    #[test]
    fn northern_trails_share_falling_snow_and_keep_cover_after_the_front() {
        let mut falling = false;
        let mut settled = false;
        let mut thawed = false;
        for time in winter_fronts() {
            let covered = snow_cover(&time);
            let coast = sample("MnGrandMarais", "TOWN", &time);
            assert_eq!(coast.rain, 0.0);
            assert_eq!(
                sample("MnR10C00R00", "ROUTE", &time),
                sample("MnR10C01R00", "ROUTE", &time),
            );
            for map in [
                "MnMaraisCedarApproach",
                "MnElyShorePass",
                "MnR13C00R00",
                "MnEly",
                "MnBoundaryWaters",
                "MnBoundarySafariC00R00",
                "MnPreservePineEntry",
            ] {
                assert_eq!(sample(map, "ROUTE", &time), coast, "{map}");
            }
            for region in crystal_core::northstar::weather::Region::ALL {
                let sky = Sky::hours_ahead(&time, region, 0);
                assert_eq!(sky.depth > 0, covered);
                if sky.weather.snowing() {
                    assert!(covered);
                    assert!(Sky::hours_ahead(&time, region, 18).depth > 0);
                    falling = true;
                }
            }
            settled |= covered && coast.snow == 0.0;
            thawed |= !covered && coast.snow == 0.0;
        }
        assert!(falling && settled && thawed);
    }
}
