//! Fictional Northstar organizations. Display names are not map, actor, script,
//! or save identifiers. The current external pack keeps its original identity.
use std::collections::BTreeMap;

use anyhow::{Context, Result};

use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::GameDataSet;

/// A public room caption for a regional organization, independent of its
/// stable native map key.
pub fn organization_room_name(map: &str) -> Option<&'static str> {
    match map {
        "MnMinneapolisGrainExchange" => Some("Minneapolis Millstone Exchange"),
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
        ("MnMinneapolisGrainExchange", "MN_MP_GRAINEXCHANGE_HOST") => {
            Some("Millstone Exchange Host")
        }
        ("MnMinneapolisGrainExchange", "MN_MP_INTERIOR_GRAIN_CLERK") => {
            Some("Millstone Exchange Clerk")
        }
        ("MnDuluthBoatClub1F", "MN_DULUTH_X_BOATCLUB_F1_HOST") => {
            Some("Keelwing Dock Steward")
        }
        ("MnDuluthBoatClub2F", "MN_DULUTH_X_BOATCLUB_F2_HOST") => {
            Some("Keelwing Rowing Coach")
        }
        _ => None,
    }
}

/// These are text bodies in the verified Basin edition, not replacement
/// programs: preserve everything from reward scripts to return visits.
const TEXT: &[(&str, &str, &[&str])] = &[
    (
        "MnStateFairgrounds",
        "MnFairCareQuestionText",
        &[
            "A BERRY for a",
            "good answer on",
            "our Sprout Guild",
            "care quiz!",
            "The judge calls",
            "your number.",
            "Your partner sits",
            "down in the ring.",
            "Do you stop to",
            "check on them?",
        ],
    ),
    (
        "MnStateFairgrounds",
        "MnFairFourHGuideText",
        &[
            "Our Sprout Guild",
            "judge saw us on",
            "that bench. I said",
            "we were resting",
            "our partners. She",
            "said it counted.",
        ],
    ),
    (
        "MnStateFairgrounds",
        "MnFairFourHGuideVisit0Text",
        &[
            "We saved a spot",
            "for our judge",
            "on the bench. She",
            "let us take turns",
            "asking how SHE was",
            "doing.",
        ],
    ),
    (
        "MnStateFairgrounds",
        "MnFairBerryProjectWelcomeText",
        &["I grew these for", "my Sprout Guild", "garden project!"],
    ),
    (
        "MnStateFairgrounds",
        "MnFairMazeGuest033Text",
        &[
            "The Sprout Guild",
            "kids worked hard.",
            "Watch how they",
            "lead an OATLET.",
        ],
    ),
    (
        "MnMinneapolis",
        "MN_MP_GRAINEXCHANGE_SIGNText",
        &["MILLSTONE EXCHANGE"],
    ),
    (
        "MnMinneapolis",
        "MN_MP_NORTH_LOOP_VENDORText",
        &[
            "The co-op west of",
            "here gave us the",
            "paper. The PRINT",
            "SHOP did the rest.",
            "ICE OUT!",
            "Need a street map?",
            "MILLSTONE EXCHANGE",
            "is east of here.",
        ],
    ),
    (
        "MnMinneapolisPrintShop",
        "MnMPExpansionPrintTakeMissingText",
        &[
            "The mill door on",
            "our map is a wall!",
            "Ask at MILLSTONE",
            "EXCHANGE which",
            "door to mark. Take",
            "the upper bridge",
            "west. Bring FLOWER",
            "MAIL in your PACK",
            "for a test print.",
            "Lost your sheet?",
            "ST PAUL's FAIR",
            "ANNEX sells more.",
        ],
    ),
    (
        "MnDuluthBoatClub1F",
        "MN_DULUTH_X_BOATCLUB_F1_HOSTText",
        &[
            "Welcome to the",
            "KEELWING CLUB!",
            "Ask SULO for a",
            "practice bout.",
            "One more cast,",
            "he says.",
            "JOTLET's keeping",
            "count. Thirty!",
        ],
    ),
    (
        "MnDuluthBoatClub2F",
        "MN_DULUTH_X_BOATCLUB_F2_HOSTText",
        &[
            "Our Keelwing crew",
            "keeps lucky oars.",
            "Tap the barometer.",
            "LOOBIT dives.",
            "Skipper calls it",
            "luck.",
            "Then he taps it.",
        ],
    ),
];

impl GameDataSet {
    /// Materialize fictional names after the regional map and talk overlays.
    /// This replaces only native dialogue body commands and their compiled
    /// mirrors; no geometry, flags, actor identity, or behaviors change.
    ///
    /// # Errors
    /// Returns an error if a revised native text body does not fit the printer
    /// or the compiled text index cannot be refreshed.
    pub fn materialize_fictional_organizations(&mut self) -> Result<()> {
        for &(map, label, lines) in TEXT {
            let Some(room) = self.maps.get_mut(map) else {
                continue;
            };
            let Some(original) = room.scripts.get(label) else {
                continue;
            };
            let pages = lines
                .chunks(2)
                .map(|pair| AuthoredDialoguePage {
                    lines: pair.iter().map(|line| (*line).to_owned()).collect(),
                })
                .collect::<Vec<_>>();
            let mut revised = compile(&pages).with_context(|| format!("{map}/{label}"))?;
            // Preserve original prompt ownership where a page is followed by
            // a native menu or a further script-controlled text operation.
            if let Some(last) = original.as_array().and_then(|ops| ops.last())
                && last["command"] == "prompt"
            {
                *revised.as_array_mut().and_then(|ops| ops.last_mut())
                    .context("text terminator")? = last.clone();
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
