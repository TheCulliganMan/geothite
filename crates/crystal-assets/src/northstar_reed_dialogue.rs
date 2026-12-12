//! Reed's six encounters, the crew's two roll calls and the station rematch.

use anyhow::Result;

use crate::{CompiledGamePack, LoadedCompiledGamePack, northstar_journey_revision};

const GYMS: [(&str, &str); 2] = [
    (
        "5c3dafd004c78f97accb0f0d12d615e562aa031a4c2cd4d01c677bd3cd5d765e",
        "df9f206b7752a6e7af1fb98af75fde1466f95d8ef8087b7bf6c670bd0efd728f",
    ),
    (
        "b243c07c63c8a74e46f119c40266bb1f6d8d1563a5cb9a2769d2640ce6b92c64",
        "95d8a41a7ee19d777260f84ee023317bb1a15e07411fddd0b63fb501f87ec093",
    ),
];

const DIALOGUE: &str = include_str!("../../../planning/minnesota/revisions/reed-v01/dialogue.json");
const MANIFEST: &str = "northstar-reed-v1";

/// Revises Reed's story in both Gyms editions, preserving their checkpoint lineage.
///
/// # Errors
/// Returns an error for unrecognized archives, invalid native pages, conflicting
/// script owners or differences between the two hosted composition paths.
pub fn build_northstar_reed_dialogue(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let dialogue = serde_json::from_str(DIALOGUE)?;
    northstar_journey_revision::build_pair(standard, hosted, GYMS, 18, MANIFEST, |pack| {
        northstar_journey_revision::install_dialogue_section(pack, &dialogue)
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use anyhow::{Context, Result, ensure};
    use serde_json::Value;

    use crate::authored_dialogue::{self, AuthoredDialoguePage};

    type Scenes = BTreeMap<String, BTreeMap<String, Vec<AuthoredDialoguePage>>>;

    #[test]
    fn reed_pages_fit_and_keep_every_battle_outcome_and_choice() -> Result<()> {
        let scenes: Scenes = serde_json::from_str(super::DIALOGUE)?;
        for (map, labels) in &scenes {
            for (label, pages) in labels {
                authored_dialogue::compile(pages).with_context(|| format!("{map}/{label}"))?;
            }
        }
        // At the clinic and depot the battle result precedes a separate scene.
        for (map, victory, loss) in [
            (
                "MnWinonaFieldStation",
                "MnNSEReedWonText",
                "MnNSEReedLostText",
            ),
            (
                "MnRochesterPokecenter1F",
                "MnFlowReedClinicConcedesText",
                "MnArcRCBattleLostText",
            ),
            ("MnIceRelayFloor", "MnNICEReedWonText", "MnNICEReedLostText"),
            (
                "MnStPaulUnionDepot",
                "MnFlowReedDepotConcedesText",
                "MnArcSPBattleLostText",
            ),
            (
                "MnIronDrillCore",
                "MnNDrillReedWonText",
                "MnNDrillReedLostText",
            ),
            (
                "MnBoundaryIntake",
                "MnArcFinalWonText",
                "MnArcFinalBattleLostText",
            ),
            (
                "MnStCloudStation",
                "MnRefineReedWonText",
                "MnRefineReedLostText",
            ),
        ] {
            for label in [victory, loss] {
                ensure!(scenes[map].contains_key(label), "missing {map}/{label}");
            }
        }
        for label in [
            "MnNSEEggOfferText",
            "MnArcRCChallengeText",
            "MnArcRCAfterText",
            "MnMPCellReadyText",
            "MnBlueSlipAskText",
            "MnArcSPReadyText",
            "MnNSTPMinaReadyText",
            "MnCentralMinaCompareOfferText",
            "MnBlueRollAskText",
            "MnArcSCChoiceText",
            "MnRefineRadioOfferText",
            "MnArcLinkReadyText",
            "MnArcIntakeSeenText",
            "MnArcFinalReadyText",
            "MnBlueTapeAskText",
            "MnBlueTapeAskAirText",
            "MnBlueReplayText",
            "MnRefineReedOfferText",
        ] {
            let last_line = scenes
                .values()
                .find_map(|room| room.get(label))
                .and_then(|pages| pages.last())
                .and_then(|page| page.lines.last());
            ensure!(
                last_line.is_some_and(|line| line.ends_with('?')),
                "missing question {label}"
            );
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires CRYSTAL_REED_PARENT and CRYSTAL_REED_PACK"]
    fn reed_archive_changes_only_reviewed_text_and_release_metadata() -> Result<()> {
        let parent = std::env::var_os("CRYSTAL_REED_PARENT").context("Gyms archive")?;
        let output = std::env::var_os("CRYSTAL_REED_PACK").context("Reed archive")?;
        let old = crate::read_verified_compiled_game_pack(parent)?;
        let mut new = crate::read_verified_compiled_game_pack(output)?;
        let scenes: Scenes = serde_json::from_str(super::DIALOGUE)?;
        for (map, labels) in scenes {
            let before = &old.data.maps[&map];
            let room = new.data.maps.get_mut(&map).context("revised room")?;
            for (label, pages) in labels {
                let mut expected = authored_dialogue::compile(&pages)?;
                let original = &before.scripts[&label];
                let end = original
                    .as_array()
                    .and_then(|rows| rows.last())
                    .context("terminator")?;
                *expected
                    .as_array_mut()
                    .and_then(|rows| rows.last_mut())
                    .context("text")? = end.clone();
                ensure!(
                    expected != *original && room.scripts[&label] == expected,
                    "unrevised {map}/{label}"
                );
                if let Some(mirror) = new.data.map_scripts.get_mut(&label) {
                    ensure!(*mirror == expected, "split text differs at {label}");
                    mirror.clone_from(&old.data.map_scripts[&label]);
                }
                let parsed = crate::parse_script_text_bodies(
                    &map,
                    &BTreeMap::from([(label.clone(), expected)]),
                )?;
                ensure!(
                    room.script_text_bodies[&label] == parsed[&label],
                    "parsed {label}"
                );
                room.scripts.insert(label.clone(), original.clone());
                room.script_text_bodies
                    .insert(label.clone(), before.script_text_bodies[&label].clone());
            }
        }
        let policy = "data/northstar-save-compatibility.json";
        let lineage: Value = serde_json::from_slice(&new.runtime_files[policy])?;
        ensure!(
            lineage["inherited"] == serde_json::from_slice::<Value>(&old.runtime_files[policy])?
        );
        new.runtime_files
            .insert(policy.into(), old.runtime_files[policy].clone());
        new.report.manifests.retain(|name| name != super::MANIFEST);
        new.identity.clone_from(&old.identity);
        ensure!(old == new, "content changed outside Reed's dialogue");
        Ok(())
    }
}
