//! Short, reversible conversations. Only a deliberate interaction advances a
//! scene. The save, party stats, RNG and the world's clock are never changed.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use super::Identity;
use crate::core::models::Pokemon;

static MOMENTS: LazyLock<BTreeMap<String, [String; 2]>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../../planning/minnesota/pokemon/follower-moments.json"
    ))
    .expect("validated two-part Minnesota follower scenes")
});

pub(super) struct Reaction {
    pub(super) emote: &'static str,
    pub(super) text: &'static str,
    pub(super) vocal: bool,
}

fn speak(emote: &'static str, text: &'static str) -> Reaction {
    Reaction {
        emote,
        text,
        vocal: true,
    }
}

fn quiet(emote: &'static str, text: &'static str) -> Reaction {
    Reaction {
        emote,
        text,
        vocal: false,
    }
}

#[derive(Default)]
pub(super) struct Memory {
    lead: Option<Identity>,
    map: String,
    turn: u8,
    visits: u8,
    resting: bool,
}

impl Memory {
    pub(super) fn reply(&mut self, lead: &Pokemon, map: &str, time: &str) -> Reaction {
        let identity = Identity::from(lead);
        if self.lead != Some(identity) {
            *self = Self {
                lead: Some(identity),
                ..Self::default()
            };
        }
        if let Some(rest) = check_in(lead, self.resting) {
            self.resting = !self.resting;
            return rest;
        }
        self.resting = false;
        let place = local_scene(map);
        if self.map != map {
            let arrived = !self.map.is_empty();
            self.map.clear();
            self.map.push_str(map);
            self.turn = 0;
            if arrived && let Some(scene) = place {
                return scene;
            }
        }
        let turn = self.turn;
        self.turn = (turn + 1) % 6;
        let signature = MOMENTS.get(&lead.species.id);
        match turn {
            0 => match signature {
                Some(lines) => speak("EMOTE_HAPPY", &lines[0]),
                None => trick(&lead.species.type1),
            },
            1 => match signature {
                Some(lines) => quiet("EMOTE_HEART", &lines[1]),
                None => friendship(lead.happiness),
            },
            2 => place.unwrap_or_else(|| daylight(time)),
            3 if signature.is_some() => friendship(lead.happiness),
            3 => play(lead.dvs.speed),
            4 if signature.is_some() => {
                let kind = if self.visits.is_multiple_of(2) {
                    &lead.species.type1
                } else {
                    &lead.species.type2
                };
                trick(kind)
            }
            4 if lead.species.type2 != lead.species.type1 => trick(&lead.species.type2),
            4 => play(lead.dvs.speed.wrapping_add(1)),
            _ => {
                self.visits = self.visits.wrapping_add(1);
                if place.is_some() {
                    daylight(time)
                } else {
                    play(lead.dvs.attack.wrapping_add(self.visits))
                }
            }
        }
    }
}

fn check_in(lead: &Pokemon, again: bool) -> Option<Reaction> {
    if lead.is_egg {
        return Some(if again {
            quiet("EMOTE_QUESTION", "Tap tap... Was\nthat from inside?")
        } else {
            quiet("EMOTE_HEART", "The EGG rocks in\nyour palms.")
        });
    }
    let (emote, text) = if lead.hp == 0 {
        ("EMOTE_SLEEP", "You stop to let\nit rest awhile.")
    } else {
        match lead.status.as_deref() {
            Some("SLEEP") => ("EMOTE_SLEEP", "Still asleep. One\ntiny snore..."),
            Some("FREEZE") => ("EMOTE_SAD", "Frost clings to\nits still body."),
            Some("BURN") => ("EMOTE_SAD", "It guards a small\nburn from touch."),
            Some("PARALYSIS") => ("EMOTE_BOLT", "A shiver cuts its\nstep short."),
            Some("POISON" | "BAD_POISON" | "TOXIC") => {
                ("EMOTE_SAD", "It looks queasy.\nYou slow down.")
            }
            _ if lead.hp <= lead.max_hp / 4 => ("EMOTE_SAD", "It leans on you\nto catch a breath."),
            _ => return None,
        }
    };
    Some(if again {
        quiet("EMOTE_HEART", "You sit together\nfor a moment.")
    } else {
        quiet(emote, text)
    })
}

fn friendship(happiness: u8) -> Reaction {
    match happiness {
        0..=49 => quiet("EMOTE_QUESTION", "You give it room.\nIt inches closer."),
        50..=119 => speak("EMOTE_HAPPY", "You try its call.\nIt corrects you!"),
        120..=199 => speak("EMOTE_HAPPY", "It waits for your\nhalf of a duet."),
        200..=249 => quiet("EMOTE_HEART", "Your hand finds\nits favorite spot."),
        _ => quiet("EMOTE_HEART", "Eyes closed, it\nknows your step."),
    }
}

fn daylight(time: &str) -> Reaction {
    match time {
        "morning" => quiet("EMOTE_SLEEP", "One long yawn.\nNow you yawn too."),
        "night" => quiet("EMOTE_HEART", "It hums a tune\nsoft as a whisper."),
        _ => speak("EMOTE_HAPPY", "A stretch, then a\nrace to your side!"),
    }
}

fn play(seed: u8) -> Reaction {
    match seed % 4 {
        0 => quiet("EMOTE_QUESTION", "You tilt left.\nIt tilts right."),
        1 => speak("EMOTE_SHOCK", "You both sneeze\nat the same time!"),
        2 => quiet("EMOTE_HEART", "It saved you the\nlast little bow."),
        _ => speak("EMOTE_HAPPY", "You clap twice.\nIt adds a third!"),
    }
}

fn trick(kind: &str) -> Reaction {
    let text = match kind {
        "BUG" => "Its buzz changes\nwith your whistle.",
        "DARK" => "A soft tap. Wrong\nside again!",
        "DRAGON" => "A mighty roar...\ninto your sleeve.",
        "ELECTRIC" => return speak("EMOTE_BOLT", "Your hair stands\nup. It approves!"),
        "FAIRY" => "A wink leaves a\nspark on your lip.",
        "FIGHTING" => "You square up.\nIt bows first.",
        "FIRE" => "It warms the tips\nof your fingers.",
        "FLYING" => "A breeze lifts\nyour collar.",
        "GHOST" => "Your shadow waves\nbefore you do.",
        "GRASS" => "You catch a hint\nof cut grass.",
        "GROUND" => "Dust swirls into\ntwo little rings.",
        "ICE" => "A snowflake lands\non your tongue!",
        "POISON" => "A violet bubble\npops. Squeak!",
        "PSYCHIC" => "It knows which\nhand. Every time.",
        "ROCK" => "You tap a stone.\nIt taps in key.",
        "STEEL" => "Your zipper rings\nlike a tiny bell.",
        "WATER" => "A bead of water\nrolls up your arm!",
        _ => "Your step, its\nstep. In sync!",
    };
    speak("EMOTE_HAPPY", text)
}

fn local_scene(map: &str) -> Option<Reaction> {
    let (emote, text) = match map {
        "MnWinonaHome2F" => ("EMOTE_SLEEP", "It picks a corner\nof your bed."),
        "MnWinonaHome1F" => ("EMOTE_HEART", "It knows the way\nto the kitchen!"),
        "MnWinonaFieldStation" => ("EMOTE_QUESTION", "It peers over the\nedge of the desk."),
        "MnWinona" => ("EMOTE_HAPPY", "It echoes a call\nfrom the bluffs."),
        "MnRochester" => ("EMOTE_HAPPY", "It steps around\neach paving seam."),
        "MnMankato" => ("EMOTE_QUESTION", "Two river scents.\nWhich way first?"),
        "MnMinneapolis" => ("EMOTE_HAPPY", "It keeps time to\nthe mill's hum."),
        "MnMinneapolisMusicRoom" => ("EMOTE_HAPPY", "Your little duet\nhas an echo here!"),
        "MnStPaul" => ("EMOTE_QUESTION", "It studies the\ndome, head tilted."),
        "MnStPaulUnionDepot"
        | "MnStaplesStation"
        | "MnStCloudStation"
        | "MnWinonaStation"
        | "MnDetroitLakesStation" => ("EMOTE_SHOCK", "Was that a train?\nNo, just its cry!"),
        "MnStPaulWestSeventhBakery" => ("EMOTE_HEART", "One sniff. Now it\nwon't budge."),
        "MnStateFairgrounds" => ("EMOTE_HAPPY", "It spots a snack\non a stick!"),
        "MnStPaulFairExhibitionHall" => ("EMOTE_HEART", "It poses for a\nblue ribbon."),
        "MnStCloud" => ("EMOTE_HAPPY", "It taps a speck\nof pink granite."),
        "MnMoorhead" => ("EMOTE_SHOCK", "The prairie wind\nruffles your pack."),
        "MnDetroitLakes" => ("EMOTE_FISH", "A silver flash!\nIt scans the lake."),
        "MnBrainerd" => ("EMOTE_HAPPY", "It shakes sand\nout of your shoe."),
        "MnBemidji" => ("EMOTE_QUESTION", "It compares your\ntracks to an ox's."),
        "MnLakeItasca" => ("EMOTE_HEART", "One tiny ripple\nheads for home."),
        "MnGrandRapids" => ("EMOTE_HAPPY", "A pine cone rolls.\nIt rolls it back."),
        "MnDuluth" => ("EMOTE_SHOCK", "It answers the\nharbor horn!"),
        "MnDuluthBoatBuilder" => ("EMOTE_QUESTION", "A curl of cedar\nfits like a crown."),
        "MnGrandMarais" => ("EMOTE_HAPPY", "It hunts a stone\nas round as yours."),
        "MnGrandMaraisLighthouse" => ("EMOTE_SHOCK", "It tries to blink\nlike the beacon."),
        "MnNorthShorePieShop" => ("EMOTE_HEART", "A berry smell.\nTwo hungry looks."),
        "MnEly" => ("EMOTE_HAPPY", "It follows a loon\ncall note by note."),
        "MnInternationalFalls" | "MnRainyRiverIcefields" => {
            ("EMOTE_SHOCK", "Your breath meets\nin one white puff.")
        }
        "MnRainyRiverWarmingHut" => ("EMOTE_SLEEP", "A quiet thaw.\nIts eyes droop."),
        "MnBoundaryWaters" => ("EMOTE_FISH", "A fish jumps. It\ncounts the rings."),
        "MnBoundaryRootBeerCabin" => ("EMOTE_HAPPY", "It copies the pop\nof a bottle cap."),
        "MnBoundaryIntake" => ("EMOTE_QUESTION", "It pauses to hear\nthe water below."),
        _ if map.starts_with("Mn") && map.contains("Pokecenter") => {
            ("EMOTE_HEART", "It knows that\nhealing chime!")
        }
        _ => return None,
    };
    Some(speak(emote, text))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use serde_json::Value;

    use super::*;
    use crate::core::models::{BaseStats, Dv, PokemonSpecies};

    fn partner(id: &str) -> Pokemon {
        let species = PokemonSpecies::new_for_tests(id, BaseStats::new(40, 40, 40, 40, 40, 40));
        Pokemon::new_for_tests(species, 8, Dv::default())
    }

    fn check_page(text: &str) {
        let lines: Vec<_> = text.split('\n').collect();
        assert_eq!(lines.len(), 2, "{text}");
        for line in lines {
            assert!((1..=18).contains(&line.len()), "{line}");
            assert!(
                line.bytes()
                    .all(|ch| ch.is_ascii_alphanumeric() || b" .,!?'-".contains(&ch)),
                "{line}"
            );
            assert_eq!(line, line.trim());
        }
    }

    #[test]
    fn companion_has_two_unique_native_pages_for_each_active_minnesota_species() {
        let roster: Value = serde_json::from_str(include_str!(
            "../../../../../planning/minnesota/pokemon/roster.json"
        ))
        .expect("roster");
        let curation: Value = serde_json::from_str(include_str!(
            "../../../../../planning/minnesota/pokemon/roster-curation.json"
        ))
        .expect("curation");
        let retired = |key: &str, id: &Value| {
            curation[key]
                .as_array()
                .expect("retired IDs")
                .iter()
                .any(|row| row["id"] == *id)
        };
        let mut pages = BTreeSet::new();
        for family in roster["families"].as_array().expect("families") {
            if retired("retired_families", &family["id"]) {
                continue;
            }
            for member in family["members"].as_array().expect("species") {
                if retired("removed_evolutions", &member["id"]) {
                    continue;
                }
                let id = member["name"].as_str().expect("name").to_ascii_uppercase();
                let lead = partner(&id);
                let mut memory = Memory::default();
                for page in &MOMENTS[&id] {
                    check_page(page);
                    assert!(pages.insert(page), "duplicate page for {id}: {page}");
                    assert_eq!(memory.reply(&lead, "MnWinona", "day").text, page);
                }
            }
        }
        assert_eq!(pages.len(), 2 * MOMENTS.len());
        assert_eq!(
            MOMENTS.len(),
            curation["active_species_count"].as_u64().expect("count") as usize
        );
    }

    #[test]
    fn companion_remembers_places_and_responds_to_friendship_and_time() {
        let mut memory = Memory::default();
        let mut lead = partner("KINDLIT");
        lead.happiness = 255;
        let first = memory.reply(&lead, "MnWinona", "morning");
        assert!(first.vocal);
        let second = memory.reply(&lead, "MnWinona", "morning");
        assert_ne!(first.text, second.text);
        assert_eq!(
            memory.reply(&lead, "MnWinona", "day").text,
            local_scene("MnWinona").expect("home").text
        );
        assert_eq!(memory.reply(&lead, "MnWinona", "day").emote, "EMOTE_HEART");
        assert_eq!(
            memory.reply(&lead, "MnDuluth", "day").text,
            local_scene("MnDuluth").expect("harbor").text
        );
        assert_ne!(daylight("morning").text, daylight("night").text);
        assert_ne!(friendship(255).text, friendship(12).text);
        for kind in [
            "FIRE", "WATER", "GRASS", "ELECTRIC", "STEEL", "FAIRY", "PSYCHIC", "ROCK", "FLYING",
            "POISON", "DARK", "FIGHTING", "BUG", "ICE", "GHOST", "GROUND", "DRAGON", "NORMAL",
        ] {
            check_page(trick(kind).text);
        }
    }

    #[test]
    fn companion_does_not_reveal_eggs_or_play_a_cry_for_a_resting_partner() {
        let mut lead = partner("BIRCHIT");
        let mut memory = Memory::default();
        lead.is_egg = true;
        let egg = memory.reply(&lead, "MnLakeItasca", "morning");
        assert!(egg.text.contains("EGG") && !egg.vocal);
        lead.is_egg = false;
        for status in ["SLEEP", "BURN", "FREEZE", "PARALYSIS", "POISON"] {
            lead.status = Some(status.into());
            let response = memory.reply(&lead, "MnDuluth", "day");
            check_page(response.text);
            assert!(!response.vocal);
        }
        lead.status = None;
        lead.hp = 1;
        assert!(!memory.reply(&lead, "MnDuluth", "day").vocal);
        lead.hp = lead.max_hp;
        assert_eq!(
            memory.reply(&lead, "MnDuluth", "day").text,
            MOMENTS["BIRCHIT"][0]
        );
    }
}
