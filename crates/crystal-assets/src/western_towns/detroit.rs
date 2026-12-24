//! A fish can take the angler's lure before the player even meets him.
//! The pier contest and the ranger's spring map both lead to the winter class.

use anyhow::{Context, Result, ensure};
use crystal_core::world::fishing::FishingGroup;
use serde_json::json;

use super::{BITE, PIER, Scripts, text};
use crate::GameDataSet;
use crate::trainer_rematches::command as c;

const TOWN: &str = "MnDetroitLakes";
const CABIN: &str = "MnDetroitLakesCanoeCabin";
const ANGLER: &str = "MN_DETROIT_DOCK_ANGLER";
const HOST: &str = "MN_DETROIT_CANOE_HOST";
const PAID: &str = "EVENT_MN_DETROIT_TACKLE";
const NOTES: &str = "EVENT_MN_LAKE_OBSERVATIONS_REWARDED";

pub(super) fn install(data: &mut GameDataSet) -> Result<()> {
    if data.fishing.groups.contains_key(PIER)
        || !data
            .maps
            .get(TOWN)
            .is_some_and(|m| m.scripts.contains_key(ANGLER))
        || !data
            .maps
            .get(CABIN)
            .is_some_and(|m| m.scripts.contains_key(HOST))
    {
        return Ok(());
    }
    let local = data.detroit_lakes_fishing()?;
    data.fishing.groups.insert(PIER.into(), local);
    data.maps
        .get_mut(TOWN)
        .context(TOWN)?
        .attributes
        .fishing_group = Some(PIER.into());
    data.map_attributes
        .get_mut(TOWN)
        .context("Detroit header")?
        .fishing_group = Some(PIER.into());
    pier(data)?;
    lessons(data)
}

impl GameDataSet {
    /// Return the same local rod slots to the Shores client and the Pokédex
    /// location exporter. Leave the original shared pond table unchanged.
    ///
    /// # Errors
    /// Returns an error if the source pond, slots or local species are absent.
    pub fn detroit_lakes_fishing(&self) -> Result<FishingGroup> {
        let data = self;
        // Keep every time slot, all three rods and the original pond species.
        // SCUTLET and CHORIP each had duplicate slots. CHORIP remains available
        // on the first two rods. Other towns still use the shared pond.
        let original = data
            .map_fishing_group(TOWN)?
            .context("Detroit Lakes pond")?;
        let mut local = data
            .fishing
            .groups
            .get(original)
            .context("pond tables")?
            .clone();
        if original == PIER {
            return Ok(local);
        }
        local.source_index = data
            .fishing
            .groups
            .values()
            .map(|g| g.source_index)
            .max()
            .context("fishing groups")?
            .checked_add(1)
            .context("fishing group overflow")?;
        local.bite_threshold = 192;
        for (rod, index, before, species, level) in [
            ("OLD_ROD", 0, "SCUTLET", "JIGLET", 10),
            ("GOOD_ROD", 0, "CHORIP", "TROLLURE", 24),
            ("SUPER_ROD", 3, "CHORIP", "CRAPPELLER", 40),
        ] {
            let slot = local
                .rod_tables
                .get_mut(rod)
                .and_then(|table| table.slots.get_mut(index))
                .context("pier rod slot")?;
            ensure!(
                slot.time_group.is_none()
                    && slot.species.as_deref() == Some(before)
                    && data.minnesota_dex_members().any(|member| member == species),
                "unexpected Detroit Lakes {rod} encounter"
            );
            slot.species = Some(species.into());
            slot.level = level;
        }
        Ok(local)
    }
}

fn pier(data: &mut GameDataSet) -> Result<()> {
    let mut s = Scripts::new();
    text(
        &mut s,
        "MN_DETROIT_TOWN_SIGNText",
        &[
            "DETROIT LAKES",
            "CITY BEACH SOUTH",
            "First bite wins!",
            "Ask on the pier.",
        ],
    )?;
    text(
        &mut s,
        "MN_DETROIT_BEACH_SIGNText",
        &[
            "CITY BEACH",
            "CANOE at low bank.",
            "Hook one here.",
            "See the angler",
            "on the pier for",
            "3 LURE BALLS!",
        ],
    )?;
    text(
        &mut s,
        "MN_DETROIT_DOCK_ANGLERText",
        &[
            "See that rock?",
            "I fish ON it now.",
            "Last spring I had",
            "to cast OVER it!",
            "One bite earns",
            "3 LURE BALLS!",
        ],
    )?;
    text(
        &mut s,
        "MN_DETROIT_DOCK_ANGLERVisit0Text",
        &[
            "See that leaf",
            "swim upwind?",
            "That's the spring!",
            "Cast right here.",
            "One bite earns",
            "3 LURE BALLS!",
        ],
    )?;
    text(
        &mut s,
        "MnDetroitSpringText",
        &[
            "My old seat's",
            "underwater again!",
            "A JIGLET has the",
            "rock to itself.",
            "One bite earns",
            "3 LURE BALLS!",
        ],
    )?;
    text(
        &mut s,
        "MnPierPrizeText",
        &[
            "I felt that bite",
            "through my boots!",
            "Here you go!",
            "3 LURE BALLS!",
            "Try ICE BEAM at",
            "the CANOE CABIN!",
        ],
    )?;
    text(
        &mut s,
        "MnPierFullText",
        &[
            "I'll hold your",
            "3 LURE BALLS.",
            "Make room in the",
            "BALL pocket.",
        ],
    )?;
    text(
        &mut s,
        "MnPierReturnText",
        &[
            "An OLD ROD gets",
            "a JIGLET.",
            "A GOOD ROD gets",
            "its big brother!",
            "A SUPER ROD?",
            "Hold on tight!",
        ],
    )?;
    s.insert(
        ANGLER.into(),
        json!([
            c("checkevent", &[PAID]),
            c("iftrue", &["MnPierReturn"]),
            c("checkevent", &[BITE]),
            c("iftrue", &["MnPierPrize"]),
            c("checkevent", &["EVENT_MN_SURVEY_RESTORED"]),
            c("iftrue", &["MnDetroitSpring"]),
            c("checkevent", &[NOTES]),
            c("iftrue", &["MN_DETROIT_DOCK_ANGLERVisit0"]),
            c("jumptextfaceplayer", &["MN_DETROIT_DOCK_ANGLERText"])
        ]),
    );
    s.insert(
        "MnPierPrize".into(),
        json!([
            c("faceplayer", &[]),
            c("giveitem", &["LURE_BALL", "3"]),
            c("iffalse", &["MnPierFull"]),
            c("setevent", &[PAID]),
            c("jumptext", &["MnPierPrizeText"])
        ]),
    );
    s.insert(
        "MnPierFull".into(),
        json!([c("jumptext", &["MnPierFullText"])]),
    );
    s.insert(
        "MnPierReturn".into(),
        json!([c("jumptextfaceplayer", &["MnPierReturnText"])]),
    );
    data.install_town_scripts(TOWN, s)
}

fn lessons(data: &mut GameDataSet) -> Result<()> {
    let mut s = Scripts::new();
    text(
        &mut s,
        "MN_DETROIT_CANOE_HOSTText",
        &[
            "Put in at the",
            "low beach.",
            "Hook a fish here",
            "or help the ranger",
            "map the spring.",
            "I'll teach your",
            "POKEMON ICE BEAM!",
        ],
    )?;
    text(
        &mut s,
        "MnPierIceAskText",
        &[
            "In winter I fish",
            "through the ice.",
            "My partner seals",
            "the hole for me!",
            "Teach ICE BEAM",
            "for free?",
        ],
    )?;
    text(
        &mut s,
        "MN_DETROIT_CANOE_HOSTVisit0Text",
        &[
            "The ranger turned",
            "that arrow around!",
            "So YOU found",
            "the spring!",
            "Teach ICE BEAM",
            "for free?",
        ],
    )?;
    text(
        &mut s,
        "MnPierBloomText",
        &[
            "SOL named a",
            "THAWBONNET BLOOM.",
            "It's a natural",
            "for ICE BEAM!",
            "Ask at MOORHEAD",
            "POKEMON CENTER.",
        ],
    )?;
    text(
        &mut s,
        "MnPierIceDoneText",
        &["Nice shot!", "Next time, let me", "reel in first!"],
    )?;
    s.insert(
        HOST.into(),
        json!([
            c("checkevent", &[NOTES]),
            c("iftrue", &["MN_DETROIT_CANOE_HOSTVisit0"]),
            c("checkevent", &[BITE]),
            c("iftrue", &["MnPierIce"]),
            c("jumptextfaceplayer", &["MN_DETROIT_CANOE_HOSTText"])
        ]),
    );
    for (branch, offer) in [
        ("MnPierIce", "MnPierIceAskText"),
        (
            "MN_DETROIT_CANOE_HOSTVisit0",
            "MN_DETROIT_CANOE_HOSTVisit0Text",
        ),
    ] {
        s.insert(
            branch.into(),
            json!([
                c("faceplayer", &[]),
                c("opentext", &[]),
                c("writetext", &[offer]),
                c("sjump", &["MnPierTeach"])
            ]),
        );
    }
    s.insert(
        "MnPierTeach".into(),
        json!([
            c("yesorno", &[]),
            c("iffalse", &["MnPierTalk"]),
            c("closetext", &[]),
            c("setval", &["3"]),
            c("special", &["MoveTutor"]),
            c("ifnotequal", &["0", "MnPierClose"]),
            c("jumptext", &["MnPierIceDoneText"])
        ]),
    );
    s.insert("MnPierClose".into(), json!([c("end", &[])]));
    s.insert(
        "MnPierTalk".into(),
        json!([c("closetext", &[]), c("jumptext", &["MnPierBloomText"])]),
    );
    data.install_town_scripts(CABIN, s)
}
