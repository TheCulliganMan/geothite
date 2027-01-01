//! Fictional Northstar organizations. Display names are not map, actor, script,
//! or save identifiers. The current external pack keeps its original identity.
use std::collections::BTreeMap;

use anyhow::Result;

use crate::GameDataSet;
use crate::runtime_script_authoring::{preserve_prompt, scene_pages};

pub(crate) const PUFFLARE_POP_NAME: &str = "PUFFLARE POP";
pub(crate) const PUFFLARE_POP_DESCRIPTION: &str = "Spicy corn spiral.\nRestores 30 HP.";

/// A public room caption for a regional organization, independent of its
/// stable native map key.
pub fn organization_room_name(map: &str) -> Option<&'static str> {
    match map {
        "MnRochesterMobilityLab" => Some("Rochester Pokémon Hospital"),
        "MnMinneapolisGrainExchange" => Some("Minneapolis Millstone Exchange"),
        "MnWcnMoorheadGrainExchange" => Some("Moorhead Oatlet Exchange"),
        "MnDuluthBoatClub1F" => Some("Duluth Keelwing Rowing Club 1F"),
        "MnDuluthBoatClub2F" => Some("Duluth Keelwing Rowing Club 2F"),
        "MnStPaulFairQuizPavilion" => Some("St. Paul Sprout Guild Quiz Pavilion"),
        _ => None,
    }
}

/// A public actor caption for an organization member. Keep the underlying
/// script key available for the Guide's technical cross-references.
pub fn organization_actor_name(map: &str, script: &str) -> Option<&'static str> {
    match (map, script) {
        ("MnStateFairgrounds", "MnFairFourHMember") => Some("Sprout Guild Member"),
        ("MnStateFairgrounds", "MnFairFourHGuide") => Some("Sprout Guild Guide"),
        ("MnStateFairgrounds", "MnFairCareHost") => Some("Sprout Guild Care Host"),
        ("MnStateFairgrounds", "MnFairBerryProject") => Some("Sprout Guild Grower"),
        ("MnStPaulFairQuizPavilion", "MN_SPX_QUIZ_HOST") => Some("Sprout Guild Quiz Host"),
        ("MnStPaulFairQuizPavilion", "MN_NEIGHBOR_ST_PAUL_QUIZ_KID") => {
            Some("Sprout Guild Contestant")
        }
        ("MnWcnMoorheadGrainExchange", "MnWcnMoorheadGrainExchangeTalk0") => {
            Some("Oatlet Exchange Clerk")
        }
        ("MnWcnMoorheadGrainExchange", "MnWcnMoorheadGrainExchangeTalk1") => {
            Some("Oatlet Exchange Researcher")
        }
        ("MnMinneapolisGrainExchange", "MN_MP_GRAINEXCHANGE_HOST") => {
            Some("Millstone Exchange Host")
        }
        ("MnMinneapolisGrainExchange", "MN_MP_INTERIOR_GRAIN_CLERK") => {
            Some("Millstone Exchange Clerk")
        }
        ("MnMinneapolisGrainExchange", "MN_MP_GRAIN_EXCHANGE_BUYER") => {
            Some("Millstone Exchange Buyer")
        }
        ("MnMinneapolisGrainExchange", "MN_MP_GRAIN_EXCHANGE_SAMPLER") => {
            Some("Millstone Exchange Sampler")
        }
        ("MnDuluthBoatClub1F", "MN_DULUTH_X_BOATCLUB_F1_HOST") => {
            Some("Keelwing Dock Steward")
        }
        ("MnDuluthBoatClub2F", "MN_DULUTH_X_BOATCLUB_F2_HOST") => {
            Some("Keelwing Rowing Coach")
        }
        ("MnDuluthBoatClub2F", "MN_DL_INTERIOR_SAIL_MENDER") => Some("Keelwing Sail Mender"),
        _ => None,
    }
}

// Some fair editions use a separate introduction, others go straight to
// the question. Replace only the bodies present in the loaded edition.
const TEXT: &[(&str, &str)] = &[
    ("MnStateFairgrounds", "MnFairCareHostText"),
    ("MnStateFairgrounds", "MnFairCareQuestionText"),
    ("MnStateFairgrounds", "MnFairCornVendorWelcomeText"),
    ("MnStateFairgrounds", "MnFairFourHGuideText"),
    ("MnStateFairgrounds", "MnFairFourHGuideVisit0Text"),
    ("MnStateFairgrounds", "MnFairBerryProjectWelcomeText"),
    ("MnStateFairgrounds", "MnFairMazeGuest033Text"),
    ("MnStateFairgrounds", "MnFairMazeGuest100Text"),
    ("MnMinneapolis", "MN_MP_GRAINEXCHANGE_SIGNText"),
    ("MnMinneapolis", "MN_MP_SUPPLYCOOP_SIGNText"),
    ("MnRochester", "MnRCClinicSignText"),
    ("MnWinona", "MnWClinicSignText"),
];

// Older editions have different print-shop requirements and club activities.
const BASIN_TEXT: &[(&str, &str)] = &[
    ("MnMinneapolis", "MN_MP_NORTH_LOOP_VENDORText"),
    ("MnMinneapolisPrintShop", "MnMPExpansionPrintTakeMissingText"),
    ("MnDuluthBoatClub1F", "MN_DULUTH_X_BOATCLUB_F1_HOSTText"),
    ("MnDuluthBoatClub2F", "MN_DULUTH_X_BOATCLUB_F2_HOSTText"),
];

// Keep older editions' directions, prizes and page breaks. The short name
// fits even where the street vendor has other words on the same line.
pub(crate) fn legacy_line(label: &str, line: &str) -> Option<String> {
    match label {
        "MnFairMidwaySignText" if line.contains("MIGHTY MIDWAY") => {
            return Some(line.replace("MIGHTY MIDWAY", "RIBBON MIDWAY"));
        }
        "MnMPExpansionPrintTakeMissingText" if line.contains("Ask at the GRAIN") => {
            return Some(line.replace("Ask at the GRAIN", "Ask at MILLSTONE"));
        }
        "MnMPExpansionPrintTakeMissingText" | "MN_MP_NORTH_LOOP_VENDORText"
            if line.contains("GRAIN EXCHANGE") =>
        {
            return Some(line.replace("GRAIN EXCHANGE", "MILLSTONE"));
        }
        _ => {}
    }

    // The club name can stand alone, including at the end of a page.
    // Match a whole word so a sign like PAVILIONS is left intact.
    if !line.contains("Lions") && !line.contains("LIONS") && !line.contains("lions") {
        return None;
    }
    let mut revised = String::with_capacity(line.len());
    for part in line.split_inclusive(|c: char| !c.is_ascii_alphanumeric()) {
        let word = part.trim_end_matches(|c: char| !c.is_ascii_alphanumeric());
        revised.push_str(match word {
            "Lions" => "Larks",
            "LIONS" => "LARKS",
            "lions" => "larks",
            _ => word,
        });
        revised.push_str(&part[word.len()..]);
    }
    (revised != line).then_some(revised)
}

impl GameDataSet {
    /// Materialize fictional names after the regional map and talk overlays.
    /// Use Basin directions only for packs with the Basin story installed.
    /// Keep shop stock, inventory IDs and all event programs intact.
    ///
    /// # Errors
    /// Returns an error if a revised native text body does not fit the printer
    /// or the compiled text index cannot be refreshed.
    pub fn materialize_fictional_organizations(&mut self, basin: bool) -> Result<()> {
        if let Some(item) = self.items.get_mut("FAIR_PRONTO_PUP") {
            item.name = PUFFLARE_POP_NAME.into();
            item.description = PUFFLARE_POP_DESCRIPTION.into();
        }
        let extra = if basin { BASIN_TEXT } else { &[] };
        for &(map, label) in TEXT.iter().chain(extra) {
            if matches!(label, "MnFairCornVendorWelcomeText" | "MnFairMazeGuest100Text")
                && !self.items.contains_key("FAIR_PRONTO_PUP")
            {
                continue;
            }
            let Some(room) = self.maps.get_mut(map) else {
                continue;
            };
            let Some(original) = room.scripts.get(label) else {
                continue;
            };
            let mut revised = scene_pages(label)?;
            preserve_prompt(original, &mut revised)?;
            if &revised == original {
                continue;
            }
            if self.map_scripts.get(label) == Some(original) {
                self.map_scripts.insert(label.to_owned(), revised.clone());
            }
            let scripts = BTreeMap::from([(label.to_owned(), revised)]);
            room.script_text_bodies.extend(crate::parse_script_text_bodies(map, &scripts)?);
            room.scripts.extend(scripts);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::legacy_line;

    #[test]
    fn club_names_can_end_a_line_or_stand_alone() {
        assert_eq!(legacy_line("Sign", "\"LIONS\"").as_deref(), Some("\"LARKS\""));
        assert_eq!(legacy_line("Talk", "The Lions' tent").as_deref(), Some("The Larks' tent"));
        assert_eq!(legacy_line("Sign", "PAVILIONS"), None);
        assert_eq!(legacy_line("Talk", "dandelions"), None);
    }
}
