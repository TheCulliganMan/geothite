//! A regional forecast shared by the field, camera and fishing. Fronts move
//! from the prairie toward Superior over a six-hour block of the trainer's RTC.
use crate::systems::time::{BellSeason, GameDate, TimeState};

// Percent of six-hour fronts with fresh snow, including light flurries.
const WINTER_PRECIPITATION: u32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Weather {
    Fair,
    Rain,
    Storm,
    Snow,
    Mist,
    Aurora,
    Wind,
    Flurries,
}

impl Weather {
    pub fn name(self) -> &'static str {
        match self {
            Self::Fair => "CLEAR",
            Self::Rain => "RAIN",
            Self::Storm => "THUNDER",
            Self::Snow => "SNOW",
            Self::Mist => "FOG",
            Self::Aurora => "AURORA",
            Self::Wind => "BREEZY",
            Self::Flurries => "FLURRIES",
        }
    }

    pub fn wet(self) -> bool {
        matches!(self, Self::Rain | Self::Storm)
    }
    pub fn snowing(self) -> bool {
        matches!(self, Self::Snow | Self::Flurries)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Region {
    River,
    Prairie,
    Cities,
    Lakes,
    Pines,
    Superior,
    Range,
    Boundary,
}

impl Region {
    /// Regions in the order used by photo landscapes and keepsake bits.
    pub const ALL: [Self; 8] = [
        Self::River,
        Self::Prairie,
        Self::Cities,
        Self::Lakes,
        Self::Pines,
        Self::Superior,
        Self::Range,
        Self::Boundary,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::River => "RIVER BLUFFS",
            Self::Prairie => "PRAIRIE",
            Self::Cities => "TWIN CITIES",
            Self::Lakes => "LAKE COUNTRY",
            Self::Pines => "NORTHWOODS",
            Self::Superior => "SUPERIOR",
            Self::Range => "IRON RANGE",
            Self::Boundary => "BOUNDARY",
        }
    }

    pub fn of(map: &str) -> Self {
        let contains = |names: &[&str]| names.iter().any(|s| map.contains(s));
        let route = map
            .strip_prefix("MnRoute")
            .or_else(|| map.strip_prefix("MnR"))
            .and_then(|s| s.get(..2))
            .and_then(|n| n.parse::<u8>().ok())
            .unwrap_or(0);
        if contains(&["Boundary", "Ely", "Soudan", "League", "Quetico", "InternationalFalls"])
            || matches!(route, 13 | 17 | 19 | 20)
        {
            Self::Boundary
        } else if contains(&[
            "Duluth",
            "Superior",
            "GrandMarais",
            "Harbor",
            "SplitRock",
            "NorthShore",
            "Mothlight",
        ]) || matches!(route, 11 | 12)
        {
            Self::Superior
        } else if contains(&[
            "Iron",
            "Hibbing",
            "Range",
            "Virginia",
            "Mesabi",
            "GrandRapids",
        ]) || matches!(route, 9 | 10)
        {
            Self::Range
        } else if contains(&["Bemidji", "Itasca", "Forest", "Pine"]) || route == 14 {
            Self::Pines
        } else if contains(&[
            "StCloud",
            "Brainerd",
            "Detroit",
            "Lake",
            "Alexandria",
            "Staples",
            "MilleLacs",
        ]) || matches!(route, 6..=8 | 15 | 18)
        {
            Self::Lakes
        } else if contains(&["Minneapolis", "StPaul", "Fair", "Twin"]) || (4..=5).contains(&route) {
            Self::Cities
        } else if contains(&[
            "Mankato",
            "Prairie",
            "Pipestone",
            "NewUlm",
            "Moorhead",
            "FormerShores",
        ]) || matches!(route, 2..=3 | 16)
        {
            Self::Prairie
        } else {
            Self::River
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sky {
    pub region: Region,
    pub season: Season,
    pub weather: Weather,
    pub hour: u8,
    /// Number of recent snow fronts still on the ground across Minnesota.
    pub depth: u8,
}

impl Sky {
    pub fn at(time: &TimeState, map: &str) -> Self {
        Self::hours_ahead(time, Region::of(map), 0)
    }

    /// Predict regional conditions at the trainer's current minute, without
    /// advancing the RTC or running field events. Zero hours means right now.
    pub fn hours_ahead(time: &TimeState, region: Region, hours: u8) -> Self {
        let hour = u16::from(time.registers.hours) + u16::from(hours);
        let date = if hour < 24 {
            time.current_date
        } else {
            time.current_date.days_later(hour / 24)
        };
        let mut sky = Self::regional(date, (hour % 24) as u8, region);
        // Keep the real front and hour. Snow lasts even through a dry spell,
        // and a thaw clears March's residual snow.
        match time.bell_season {
            Some(BellSeason::Winter) => {
                sky.season = Season::Winter;
                sky.depth = sky.depth.max(1);
                if sky.weather.wet() {
                    sky.weather = Weather::Snow;
                }
            }
            Some(BellSeason::Summer) => {
                sky.season = Season::Summer;
                sky.depth = 0;
                if sky.weather.snowing() {
                    sky.weather = Weather::Rain;
                }
            }
            None => {}
        }
        sky
    }

    fn regional(date: GameDate, hour: u8, region: Region) -> Self {
        let season = match date.month {
            3..=5 => Season::Spring,
            6..=8 => Season::Summer,
            9..=11 => Season::Autumn,
            _ => Season::Winter,
        };
        let northern = matches!(
            region,
            Region::Pines | Region::Range | Region::Boundary | Region::Superior
        );
        let delay = match region {
            Region::Prairie => 0,
            Region::Superior | Region::Boundary => 4,
            _ => 2,
        };
        let clock = super::day_index(date) * 24 + u32::from(hour);
        let front = (clock - delay) / 6;
        let roll = |n: u32| {
            let mut x = n.wrapping_mul(0x9e37_79b9);
            x ^= x >> 16;
            x = x.wrapping_mul(0x85eb_ca6b);
            (x ^ (x >> 13)) % 100
        };
        let chance = roll(front);
        let winter = season == Season::Winter;
        let night = !(5..20).contains(&hour);
        let weather = match chance {
            0..=1 if winter => Weather::Snow,
            _ if winter && chance < WINTER_PRECIPITATION => Weather::Flurries,
            0 if season != Season::Autumn => Weather::Storm,
            0..=2 => Weather::Rain,
            24..=28 if hour < 9 => Weather::Mist,
            35..=39 if night && northern => Weather::Aurora,
            58..=61 => Weather::Wind,
            _ => Weather::Fair,
        };
        // A front reaches the prairie first and Superior four hours later.
        // Dress the connected landscape together, from first snowfall until
        // three dry fronts have passed the eastern shore. Reconstruct this
        // from the clock on Continue, without recording weather in a save.
        let depth = if winter || (date.month == 3 && date.day == 1) {
            let mut oldest = (clock - 4) / 6 - 3;
            let mut newest = clock / 6;
            let midnight = (clock - u32::from(hour)) / 6;
            if date.month == 12 && date.day == 1 {
                oldest = oldest.max(midnight - 1);
            } else if !winter {
                newest = midnight - 1;
            }
            (oldest..=newest)
                .filter(|&n| roll(n) < WINTER_PRECIPITATION)
                .count() as u8
        } else {
            0
        };
        Self {
            region,
            season,
            weather,
            hour,
            depth,
        }
    }

    pub fn night(self) -> bool {
        !(5..20).contains(&self.hour)
    }

    /// Types especially active under this sky. The local slot table always
    /// decides eligibility, including the time of day.
    pub fn active_types(self) -> [&'static str; 2] {
        match self.weather {
            Weather::Rain => ["WATER", "GRASS"],
            Weather::Storm => ["ELECTRIC", "WATER"],
            Weather::Mist => ["GHOST", "PSYCHIC"],
            Weather::Aurora => ["FAIRY", "PSYCHIC"],
            Weather::Wind => ["FLYING", "BUG"],
            Weather::Snow | Weather::Flurries => ["ICE", "STEEL"],
            Weather::Fair => match self.season {
                Season::Spring => ["GRASS", "BUG"],
                Season::Summer => ["FIRE", "FIGHTING"],
                Season::Autumn => ["GROUND", "ROCK"],
                Season::Winter => ["ICE", "DARK"],
            },
        }
    }

    /// Only sheltered inland water is eligible for the through-ice activity.
    pub fn frozen(self) -> bool {
        self.season == Season::Winter
            && !matches!(
                self.region,
                Region::Superior | Region::River | Region::Cities
            )
    }

    pub fn season_name(self) -> &'static str {
        match self.season {
            Season::Spring => "SPRING",
            Season::Summer => "SUMMER",
            Season::Autumn => "FALL",
            Season::Winter => "WINTER",
        }
    }
}

#[cfg(test)]
mod bell_tests {
    use super::{BellSeason, GameDate, Region, Season, Sky, TimeState};

    #[test]
    fn bell_covers_all_regions_across_midnight_without_moving_the_clock() {
        let mut time = TimeState::new(GameDate::new(2026, 7, 1));
        time.update_server_datetime(GameDate::new(2026, 7, 15), 23, 40, 0);
        let original = time.clone();
        time.bell_season = Some(BellSeason::Winter);
        for region in Region::ALL {
            let sky = Sky::hours_ahead(&time, region, 2);
            assert_eq!(sky.season, Season::Winter);
            assert!(sky.depth > 0 && !sky.weather.wet());
        }
        time.bell_season = None;
        assert_eq!(time, original);
        time.bell_season = Some(BellSeason::Summer);
        time.update_server_datetime(GameDate::new(2027, 1, 1), 0, 0, 0);
        let sky = Sky::at(&time, "MnBemidji");
        assert_eq!(sky.season, Season::Summer);
        assert_eq!(sky.depth, 0);
        assert!(!sky.weather.snowing());
        assert_eq!(time.current_date.month, 1);
        assert_eq!(time.landscape_date().month, 7);
    }
}
