//! Apply the journey revisions to the Northstar cave release.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use crate::{CompiledGamePack, LoadedCompiledGamePack};

const MANIFEST: &str = "northstar-journey-v1";
const POLICY: &str = "data/northstar-save-compatibility.json";
const PARENT_ARCHIVES: [&str; 2] = [
    "5ddba99d75368ed4b2cfe970dfd73d1b18e4d58a419115965c142dfd7c846576",
    "014e413569ffb87b7a9a9b2c52051c2adb422bdf19c14d814e98b3ba05c02ef4",
];
const PARENT_CONTENT: [&str; 2] = [
    "0a9574093857797f220a91472c3a4f9360ca0c4ad903bcc57399cb04498f4ce9",
    "48187684e38ba6a6d1aa4b76c64208dc2f5202b6b3863087f39ddde82dbc2d09",
];

/// Builds both editions of the dialogue, gym and progression update.
/// The result includes compatibility for both parents and their approved saves.
///
/// # Errors
/// Rejects another parent, incompatible installed programs, invalid native pages
/// or an output that fails runtime pack validation.
pub fn build_northstar_journey_revision(
    raw_parent: &LoadedCompiledGamePack,
    hosted_parent: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let story: Value =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    build_pair(
        raw_parent,
        hosted_parent,
        [
            (PARENT_ARCHIVES[0], PARENT_CONTENT[0]),
            (PARENT_ARCHIVES[1], PARENT_CONTENT[1]),
        ],
        12,
        MANIFEST,
        |pack| {
            install_dialogue_section(pack, &story["journey_revision_dialogue"])?;
            crate::northstar_opening_flow::install(pack)?;
            crate::northstar_drill_rescue_flow::install(pack)?;
            crate::northstar_shelter_recovery::install(pack)?;
            crate::northstar_gym_challenges::install(pack, &story)
        },
    )
}

pub(crate) fn build_pair(
    raw_parent: &LoadedCompiledGamePack,
    hosted_parent: &LoadedCompiledGamePack,
    parent_identities: [(&str, &str); 2],
    previous_schema: u8,
    manifest: &str,
    install: impl Fn(&mut CompiledGamePack) -> Result<()>,
) -> Result<[CompiledGamePack; 2]> {
    let sources = [raw_parent, hosted_parent]
        .into_iter()
        .zip(parent_identities)
        .map(|(parent, (expected_archive, expected_content))| {
            let identity = parent.save_modpack_identity()?;
            let content_hash = parent.pack_content_hash()?;
            ensure!(
                identity.hash() == expected_archive && content_hash == expected_content,
                "unexpected Northstar parent for {manifest}"
            );
            Ok(json!({
                "modpack_id": identity.id(),
                "modpack_hash": identity.hash(),
                "content_hash": content_hash,
            }))
        })
        .collect::<Result<Vec<_>>>()?;
    let inherited = raw_parent
        .pack()
        .runtime_files
        .get(POLICY)
        .context("parent save policy")?;
    ensure!(
        hosted_parent.pack().runtime_files.get(POLICY) == Some(inherited),
        "parent save policies differ"
    );
    let inherited: Value = serde_json::from_slice(inherited)?;
    ensure!(
        inherited["schema_version"] == previous_schema,
        "unexpected parent save schema"
    );
    let policy = serde_json::to_vec(&json!({
        "schema_version": previous_schema + 1,
        "sources": sources,
        "inherited": inherited,
    }))?;

    let mut raw = raw_parent.pack().clone();
    install(&mut raw)?;
    raw.runtime_files.insert(POLICY.into(), policy.clone());
    raw.report.manifests.push(manifest.into());
    refresh_identity(&mut raw)?;

    let encounters = crate::build_all_pokemon_modpack(&raw)?;
    let battles = crate::build_default_battle_modpack(&encounters)?;
    let clock = crate::build_realtime_clock_modpack(&battles)?;
    let hosted = crate::build_player_customization_modpack(&clock)?;

    let mut expected = hosted_parent.pack().clone();
    install(&mut expected)?;
    expected.runtime_files.insert(POLICY.into(), policy);
    let parent_manifests = &raw_parent.pack().report.manifests;
    let hosted_tail = expected
        .report
        .manifests
        .strip_prefix(parent_manifests.as_slice());
    ensure!(
        hosted_tail.is_some()
            && hosted
                .report
                .manifests
                .strip_prefix(raw.report.manifests.as_slice())
                == hosted_tail,
        "unexpected hosted overlay order"
    );
    expected
        .report
        .manifests
        .clone_from(&hosted.report.manifests);
    refresh_identity(&mut expected)?;
    ensure!(
        hosted == expected,
        "hosted overlay changed other Northstar content"
    );
    Ok([raw, hosted])
}

pub(crate) fn install_dialogue_section(pack: &mut CompiledGamePack, texts: &Value) -> Result<()> {
    let programs = texts
        .as_object()
        .context("journey dialogue")?
        .iter()
        .map(|(map, labels)| {
            let labels = labels
                .as_object()
                .with_context(|| format!("journey dialogue for {map}"))?;
            Ok((map.clone(), labels.keys().cloned().collect()))
        })
        .collect::<Result<BTreeMap<String, Vec<String>>>>()?;
    ensure!(!programs.is_empty(), "empty journey dialogue selection");
    crate::northstar_dialogue_clarity::install_map_dialogue(pack, texts, &programs)
}

fn refresh_identity(pack: &mut CompiledGamePack) -> Result<()> {
    pack.identity = crate::derive_compiled_game_pack_identity_from_manifest(
        pack.format_version,
        &pack.data,
        &pack.audio_manifest,
        &pack.runtime_files,
        &pack.report,
    )?;
    crate::verify_compiled_game_pack_for_runtime(pack)
}
