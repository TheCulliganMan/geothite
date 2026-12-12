//! Listening notes for the Minnesota scores and map credits from the loaded pack.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, ensure};
use crystal_assets::{GameDataSet, ModpackAudioKind};
use serde_json::{Value, json};

use crate::catalog;

struct Theme {
    id: &'static str,
    name: &'static str,
    place: &'static str,
    section: &'static str,
    note: &'static str,
}

// In album order. The score files in src/minnesota_music supply the titles
// and musical details. Only tracks actually present in the pack are listed.
const THEMES: &[Theme] = &[
    Theme {
        id: "MUSIC_MN_SCREEN_DOOR",
        name: "Screen Door Morning",
        place: "Homes & farmhouses",
        section: "MN · Interiors",
        note: "Two knocks open the tune. The reply leads into a gentle swing in 6/8.",
    },
    Theme {
        id: "MUSIC_MN_WINDOWS_AT_DAWN",
        name: "Windows at Dawn",
        place: "Rochester",
        section: "MN · Towns",
        note: "The voices overlap in a waltz, then one plays three notes against the other’s two.",
    },
    Theme {
        id: "MUSIC_MN_CAPITOL_STEPS",
        name: "Capitol Steps",
        place: "St. Paul interiors",
        section: "MN · Interiors",
        note: "The parade turns to a minor key. One voice follows the other a few steps behind.",
    },
    Theme {
        id: "MUSIC_MN_THIRD_SHIFT",
        name: "Third Shift",
        place: "Ore works & drill site",
        section: "MN · Landmarks",
        note: "Three blows signal the lift’s descent. Count the machinery in groups of 3, 3, 2, 2 and 2.",
    },
    Theme {
        id: "MUSIC_MN_FIVE_SKIPS",
        name: "Five Skips",
        place: "Detroit Lakes & the shore",
        section: "MN · Towns",
        note: "Each pair of notes skips a little lower. The five beats fall into groups of three and two.",
    },
    Theme {
        id: "MUSIC_MN_CROWN_OF_WINTER",
        name: "Crown of Winter",
        place: "Elite Four rooms",
        section: "MN · Interiors",
        note: "Listen for the leap in the opening call and the bells climbing a half step at a time.",
    },
    Theme {
        id: "MUSIC_MN_MIDWAY",
        name: "One More Ride",
        place: "Grandstand, food hall & Game Corner",
        section: "MN · Fair",
        note: "The fiddle drops three steps as the reed climbs to meet it. Later they trade places.",
    },
    Theme {
        id: "MUSIC_MN_FIRST_MILE",
        name: "The First Mile",
        place: "Mississippi & Driftless region",
        section: "MN · Landmarks",
        note: "Three falling notes drift across the beat. A higher voice answers as the bass descends.",
    },
    Theme {
        id: "MUSIC_MN_LIFT_BRIDGE",
        name: "Lift Bridge Shuffle",
        place: "Duluth waterfront",
        section: "MN · Interiors",
        note: "A boat sounds one long call and two short ones. The bridge answers over a walking bass.",
    },
    Theme {
        id: "MUSIC_MN_NORTHWIND",
        name: "Lights Beyond the Pines",
        place: "Ely & Boundary Waters",
        section: "MN · Landmarks",
        note: "A high call echoes in a lower register. On the return, the echo comes first.",
    },
    Theme {
        id: "MUSIC_MN_GREEN_LINE",
        name: "Green Line Express",
        place: "Rail stations",
        section: "MN · Travel",
        note: "The train’s door chime becomes the hook. Listen for it stretching into a longer melody.",
    },
];

/// List the Northstar soundtrack in album order. The pack also holds classic
/// music for other regions. An audio asset alone does not put it in Northstar.
///
/// Returns an error for duplicate regional music IDs or a missing soundtrack.
pub(super) fn entries(data: &GameDataSet) -> Result<Vec<Value>> {
    let mut locations: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for (name, map) in &data.maps {
        if name.starts_with("Mn")
            && let Some(id) = map.attributes.music.as_deref()
        {
            locations.entry(id).or_default().insert(map_title(name));
        }
    }

    let mut music = Vec::new();
    let mut seen = BTreeSet::new();
    for asset in &data.audio {
        let id = asset.id.as_str();
        if asset.kind != ModpackAudioKind::Music {
            continue;
        }
        ensure!(seen.insert(id), "duplicate music ID {id}");
        let track = catalog::tracks().enumerate().find(|(_, t)| t.cue.id == id);
        if !in_northstar(
            id,
            locations.contains_key(id),
            data.runtime_title_screen.title_music.as_deref(),
            track.map(|(_, track)| track.section),
        ) {
            continue;
        }
        let places = locations.remove(id).unwrap_or_default();
        let fallback;
        let (order, name, group, place, note) = if let Some((index, t)) = track {
            (index, t.title, t.section, t.place, t.note)
        } else if let Some((index, t)) = THEMES.iter().enumerate().find(|(_, t)| t.id == id) {
            (
                catalog::tracks().count() + index,
                t.name,
                t.section,
                t.place,
                t.note,
            )
        } else {
            let order = catalog::tracks().count() + THEMES.len();
            fallback = title_case(id.trim_start_matches("MUSIC_MN_"));
            (order, fallback.as_str(), "MN · Other", "Minnesota", "")
        };
        let entry = json!({
            "id": id,
            "kind": "music",
            "name": name,
            "group": group,
            "place": place,
            "note": note,
            "locations": places,
        });
        music.push(((order, id), entry));
    }
    ensure!(!music.is_empty(), "no Northstar music in this pack");
    music.sort_unstable_by_key(|(key, _)| *key);
    Ok(music.into_iter().map(|(_, entry)| entry).collect())
}

// Battles, travel and victories are selected at runtime, without map credits.
fn in_northstar(id: &str, on_map: bool, title: Option<&str>, section: Option<&str>) -> bool {
    id.starts_with("MUSIC_MN_")
        && (on_map
            || title == Some(id)
            || matches!(
                section,
                Some("MN · Battles" | "MN · Travel" | "MN · Victory")
            ))
}

pub(super) fn map_title(key: &str) -> String {
    // Map constants sometimes abbreviate the city. Use the full map key for search.
    let mut name = key.strip_prefix("Mn").unwrap_or(key);
    if let Some((area, tile)) = name.rsplit_once('C')
        && let Some((column, row)) = tile.split_once('R')
        && column.parse::<u16>().is_ok()
        && row.parse::<u16>().is_ok()
    {
        name = area;
    }
    match name {
        "LeagueChampion" => return "Champion’s Room".to_owned(),
        "BoundarySafari" => return "Boundary Waters Safari".to_owned(),
        "MinneapolisCornerHome" => return "Minneapolis Game Corner".to_owned(),
        _ => {}
    }
    let mut words = String::new();
    if let Some(road) = name.strip_prefix('R')
        && let Some(number) = road.get(..2).and_then(|s| s.parse::<u8>().ok())
    {
        words = format!("MINNESOTA_ROUTE_{number}");
        name = &road[2..];
    }
    // Split off the floor before splitting words. The F in R01Farmhouse
    // starts a word, while the one in Cave1F belongs to the floor.
    let mut floor = "";
    if let Some(prefix) = name.strip_suffix('F') {
        let stem = prefix.trim_end_matches(|c: char| c.is_ascii_digit());
        if stem.len() < prefix.len() {
            let length = stem.trim_end_matches('B').len();
            (name, floor) = name.split_at(length);
        }
    }
    for c in name.chars() {
        if !words.is_empty() && (c.is_ascii_uppercase() || c.is_ascii_digit()) {
            words.push('_');
        }
        words.push(c.to_ascii_uppercase());
    }
    let mut title = title_case(&words);
    if title.starts_with("Ice ") {
        title.replace_range(..3, "ICE");
    }
    if !floor.is_empty() {
        title.push(' ');
        title.push_str(floor);
    }
    title
}

pub(super) fn title_case(key: &str) -> String {
    let mut title = String::new();
    for word in key.split('_').filter(|s| !s.is_empty()) {
        if !title.is_empty() {
            title.push(' ');
        }
        match word {
            "OF" => title.push_str("of"),
            "ST" => title.push_str("St."),
            "MT" => title.push_str("Mt."),
            "POKEMON" => title.push_str("Pokémon"),
            "POKECENTER" => title.push_str("Pokémon Center"),
            "POKEMANIAC" => title.push_str("Pokémaniac"),
            "RYANS" => title.push_str("Ryan’s"),
            "DEVILS" => title.push_str("Devil’s"),
            "CAFE" => title.push_str("Café"),
            "COOP" => title.push_str("Co-op"),
            "PC" | "TM" | "EXP" => title.push_str(word),
            w if w.ends_with('F') && w.bytes().any(|b| b.is_ascii_digit()) => title.push_str(w),
            _ => {
                let mut letters = word.chars();
                if let Some(first) = letters.next() {
                    title.push(first);
                    title.push_str(&letters.as_str().to_ascii_lowercase());
                }
            }
        }
    }
    title
}

#[cfg(test)]
mod tests {
    use super::{catalog, in_northstar, map_title};

    #[test]
    fn regional_music_must_be_in_use() {
        let active = |id: &str, on_map| {
            let section = catalog::tracks()
                .find(|t| t.cue.id == id)
                .map(|t| t.section);
            in_northstar(id, on_map, Some("MUSIC_MN_HEADWATERS"), section)
        };
        assert!(active("MUSIC_MN_HEADWATERS", false));
        assert!(active("MUSIC_MN_FOUR_FRONTS", false));
        assert!(active("MUSIC_MN_FOLLOWING_WAKES", false));
        assert!(active("MUSIC_MN_CLEARING", false));
        assert!(active("MUSIC_MN_GREEN_LINE", true));
        assert!(!active("MUSIC_MN_GREEN_LINE", false));
        assert!(!active("MUSIC_MN_POSTCARDS", false));
        assert!(!active("MUSIC_NATIONAL_PARK", true));
        assert!(!active("MUSIC_JOHTO_TRAINER_BATTLE", false));
    }

    #[test]
    fn keeps_display_names_readable() {
        assert_eq!(map_title("MnR01C00R00"), "Minnesota Route 1");
        assert_eq!(map_title("MnStPaul"), "St. Paul");
        assert_eq!(map_title("MnLeagueChampion"), "Champion’s Room");
        assert_eq!(map_title("MnR10Cave1F"), "Minnesota Route 10 Cave 1F");
        assert_eq!(map_title("MnR01Farmhouse"), "Minnesota Route 1 Farmhouse");
        assert_eq!(map_title("MnVoyageursIceB1F"), "Voyageurs Ice B1F");
        assert_eq!(map_title("MnIceRelayFloor"), "ICE Relay Floor");
        assert_eq!(
            map_title("MnGrandMaraisFieldStation"),
            "Grand Marais Field Station"
        );
    }
}
