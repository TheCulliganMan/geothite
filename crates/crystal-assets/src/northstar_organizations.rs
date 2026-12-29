//! Fictional Northstar organizations. Display names are not map, actor, script,
//! or save identifiers. The current external pack keeps its original identity.
use std::collections::BTreeMap;

use anyhow::Result;

use crate::runtime_script_authoring::{preserve_prompt, scene_pages};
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
const TEXT: &[(&str, &str)] = &[
    ("MnStateFairgrounds", "MnFairCareQuestionText"),
    ("MnStateFairgrounds", "MnFairFourHGuideText"),
    ("MnStateFairgrounds", "MnFairFourHGuideVisit0Text"),
    ("MnStateFairgrounds", "MnFairBerryProjectWelcomeText"),
    ("MnStateFairgrounds", "MnFairMazeGuest033Text"),
    ("MnMinneapolis", "MN_MP_GRAINEXCHANGE_SIGNText"),
    ("MnMinneapolis", "MN_MP_NORTH_LOOP_VENDORText"),
    ("MnMinneapolisPrintShop", "MnMPExpansionPrintTakeMissingText"),
    ("MnDuluthBoatClub1F", "MN_DULUTH_X_BOATCLUB_F1_HOSTText"),
    ("MnDuluthBoatClub2F", "MN_DULUTH_X_BOATCLUB_F2_HOSTText"),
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
        for &(map, label) in TEXT {
            let Some(room) = self.maps.get_mut(map) else {
                continue;
            };
            let Some(original) = room.scripts.get(label) else {
                continue;
            };
            let mut revised = scene_pages(label)?;
            preserve_prompt(original, &mut revised)?;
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
