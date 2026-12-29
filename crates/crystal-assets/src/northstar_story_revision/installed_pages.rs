//! Reviewed prose-only publication on the already installed 2801 campaign.
//! Never replay old faction teams, roster patches, badges or scene composers.
use super::{CompiledGamePack, MANIFEST, Revision, apply_installed_pages};
use crate::authored_dialogue::{self, AuthoredDialoguePage};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const ABSENT: &str = include_str!(
    "../../../../planning/minnesota/revisions/installed-story-preserve-badges-v01/reviewed-absent-labels.json"
);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReviewedGroup {
    reason: String,
    source: String,
    labels: Vec<String>,
}

fn reviewed() -> Result<BTreeMap<String, String>> {
    let groups: Vec<ReviewedGroup> = serde_json::from_str(ABSENT)?;
    let mut labels = BTreeMap::new();
    for group in groups {
        ensure!(
            !group.reason.is_empty() && !group.source.is_empty(),
            "absent dialogue needs source evidence"
        );
        let why = format!("{} [{}]", group.reason, group.source);
        for key in group.labels {
            ensure!(
                key.split_once('/')
                    .is_some_and(|(m, l)| m.starts_with("Mn") && !l.is_empty()),
                "invalid reviewed label {key}"
            );
            ensure!(
                labels.insert(key.clone(), why.clone()).is_none(),
                "duplicate reviewed label {key}"
            );
        }
    }
    Ok(labels)
}

fn mark(value: &Value, wanted: &BTreeSet<String>, found: &mut BTreeSet<String>) {
    match value {
        Value::String(s) if wanted.contains(s) => {
            found.insert(s.clone());
        }
        Value::Array(rows) => {
            for row in rows {
                mark(row, wanted, found);
            }
        }
        Value::Object(rows) => {
            for (key, row) in rows {
                if wanted.contains(key) {
                    found.insert(key.clone());
                }
                mark(row, wanted, found);
            }
        }
        _ => {}
    }
}

// Do not accept a retired label if any map (including otherwise unreachable
// script branches), global program or installed event still names it. A
// split-payload copy also counts as a live reference, not just map-local keys.
fn references(pack: &CompiledGamePack, wanted: &BTreeSet<String>) -> Result<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    for (key, value) in &pack.data.map_scripts {
        if wanted.contains(key) {
            found.insert(key.clone());
        }
        mark(value, wanted, &mut found);
    }
    for map in pack.data.maps.values() {
        for (key, value) in &map.scripts {
            if wanted.contains(key) {
                found.insert(key.clone());
            }
            mark(value, wanted, &mut found);
        }
        for value in [
            serde_json::to_value(&map.objects)?,
            serde_json::to_value(&map.events)?,
            serde_json::to_value(&map.scenes)?,
            serde_json::to_value(&map.map_script_section_commands)?,
            serde_json::to_value(&map.map_event_section_commands)?,
        ] {
            mark(&value, wanted, &mut found);
        }
    }
    Ok(found)
}

fn review_absences(
    deferred: &[String],
    allow: &BTreeMap<String, String>,
    found_before: &BTreeSet<String>,
    found_after: &BTreeSet<String>,
) -> Result<Vec<String>> {
    let mut accepted = Vec::new();
    for key in deferred {
        let (_, label) = key.split_once('/').context("deferred map/label")?;
        let why = allow
            .get(key)
            .with_context(|| format!("unreviewed deferred dialogue {key}"))?;
        ensure!(
            !found_before.contains(label) && !found_after.contains(label),
            "reviewed absent dialogue is still defined or referenced: {key}"
        );
        accepted.push(format!("{key}: {why}"));
    }
    Ok(accepted)
}

fn verify_badges(pack: &CompiledGamePack) -> Result<()> {
    let root = pack
        .data
        .maps
        .get("MnLeagueLobby")
        .context("installed League lobby")?
        .scripts
        .get("MnElyRegister")
        .and_then(Value::as_array)
        .context("eight-badge registration")?;
    let badges: Vec<_> = root
        .iter()
        .filter(|row| row["command"] == "checkflag")
        .filter_map(|row| row["args"][0].as_str())
        .collect();
    ensure!(
        badges.as_slice() == &crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS[..8],
        "installed registrar must still check all eight badges in order"
    );
    Ok(())
}

fn verify_only_pages(
    base: &CompiledGamePack,
    pack: &CompiledGamePack,
    texts: &Value,
) -> Result<()> {
    // Exact equality of the complete non-map catalogs includes every party,
    // moves/PP/held item/AI, encounter/grant/flag ID, fishing rate and map split
    // geometry. No whitelist of fields that could accidentally omit ecology.
    let mut data = pack.data.clone();
    data.maps.clone_from(&base.data.maps);
    data.map_scripts.clone_from(&base.data.map_scripts);
    ensure!(
        data == base.data
            && pack.report == base.report
            && pack.runtime_files == base.runtime_files
            && pack.compiled_audio == base.compiled_audio
            && pack.audio_manifest == base.audio_manifest
            && pack.audio_compression == base.audio_compression
            && pack.format_version == base.format_version,
        "installed prose changed a protected catalog"
    );
    drop(data);
    ensure!(
        pack.data.maps.len() == base.data.maps.len(),
        "installed map set changed"
    );
    let mut mirrors = base.data.map_scripts.clone();
    for (name, before) in &base.data.maps {
        let actual = pack.data.maps.get(name).context("retained map")?;
        let mut expected = before.clone();
        let mut visited = false;
        if let Some(rows) = texts[name].as_object() {
            for (label, pages) in rows {
                let Some(old) = before.scripts.get(label) else {
                    continue;
                };
                let previous = old.as_array().context("plain source dialogue")?;
                let terminal = previous.last().context("source dialogue terminator")?;
                ensure!(
                    matches!(terminal["command"].as_str(), Some("done" | "prompt"))
                        && previous[..previous.len() - 1].iter().all(|row| matches!(
                            row["command"].as_str(),
                            Some("text" | "line" | "para" | "cont")
                        )),
                    "non-page script {name}/{label}"
                );
                let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(pages.clone())?;
                let mut replacement = authored_dialogue::compile(&pages)?;
                *replacement
                    .as_array_mut()
                    .and_then(|r| r.last_mut())
                    .context("authored page terminator")? = terminal.clone();
                if let Some(mirror) = mirrors.get_mut(label) {
                    *mirror = replacement.clone();
                }
                expected.scripts.insert(label.clone(), replacement);
                visited = true;
            }
        }
        if visited {
            expected.script_text_commands =
                crate::parse_script_text_commands(name, &expected.scripts)?;
            expected.script_text_bodies = crate::parse_script_text_bodies(name, &expected.scripts)?;
        }
        ensure!(
            &expected == actual,
            "installed map control, movement, event, geometry or unrelated script changed: {name}"
        );
    }
    ensure!(
        mirrors == pack.data.map_scripts,
        "global script mirror changed outside reviewed pages"
    );
    verify_badges(base)?;
    verify_badges(pack)?;
    Ok(())
}

/// Refresh existing native pages only; preserve every badge check, all actual
/// scene/trigger/receipt commands and all gameplay catalogs exactly. This
/// intentionally does not rerun historical staging helpers on a completed
/// installed campaign. The list of individually reviewed absent historical
/// labels is returned as an explicit receipt, never created or silently skipped.
///
/// # Errors
/// Rejects invalid authored/native data, missing or still-live deferred labels,
/// non-page or shared conflicting text, and any unrelated pack mutation.
pub fn refresh_installed_northstar_story_preserve_badges(
    base: &CompiledGamePack,
    source: &str,
) -> Result<(CompiledGamePack, Vec<String>)> {
    crate::verify_compiled_game_pack_for_runtime(base)?;
    crate::verify_northstar_publication_geometry(base)?;
    crate::validate_compact_superior_geography(base)?;
    let root: Value = serde_json::from_str(source)?;
    let texts = &root["dialogue_overhaul"]["texts"];
    let revision: Revision = serde_json::from_value(root["dialogue_overhaul"].clone())?;
    ensure!(
        revision.schema_version == 1 && revision.id == MANIFEST,
        "unsupported installed dialogue revision"
    );
    let mut pack = base.clone();
    let deferred = apply_installed_pages(base, &mut pack, revision, texts)?;
    let allow = reviewed()?;
    for key in &deferred {
        let (map, _) = key.split_once('/').context("deferred map/label")?;
        ensure!(
            base.data.maps.contains_key(map) && pack.data.maps.contains_key(map),
            "missing map is not a reviewed absent page: {key}"
        );
    }
    let wanted: BTreeSet<_> = deferred
        .iter()
        .filter_map(|key| key.split_once('/').map(|(_, label)| label.to_owned()))
        .collect();
    let accepted = review_absences(
        &deferred,
        &allow,
        &references(base, &wanted)?,
        &references(&pack, &wanted)?,
    )?;
    verify_only_pages(base, &pack, texts)?;
    pack.identity = crate::derive_compiled_game_pack_identity_from_manifest(
        pack.format_version,
        &pack.data,
        &pack.audio_manifest,
        &pack.runtime_files,
        &pack.report,
    )?;
    crate::verify_compiled_game_pack_for_runtime(&pack)?;
    Ok((pack, accepted))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reviewed_absences_reject_unknown_or_still_referenced_labels() -> Result<()> {
        let allow = reviewed()?;
        assert_eq!(allow.len(), 89);
        let key = "MnGrandRapids/MnGrandRapidsEastCheckEvidenceText".to_owned();
        let label = "MnGrandRapidsEastCheckEvidenceText".to_owned();
        let none = BTreeSet::new();
        let mut found = BTreeSet::new();
        mark(
            &serde_json::json!([{"command":"writetext","args":[label.clone()]}]),
            &BTreeSet::from([label.clone()]),
            &mut found,
        );
        assert_eq!(found, BTreeSet::from([label]));
        assert!(review_absences(&[key.clone()], &allow, &found, &none).is_err());
        assert!(review_absences(&[key.clone()], &allow, &none, &found).is_err());
        assert_eq!(review_absences(&[key], &allow, &none, &none)?.len(), 1);
        assert!(
            review_absences(
                &["MnGrandRapids/UnreviewedText".into()],
                &allow,
                &none,
                &none
            )
            .is_err()
        );
        Ok(())
    }

    #[test]
    #[ignore = "requires reviewed raw2801 pack in CRYSTAL_INSTALLED_STORY_RAW_PARENT"]
    fn installed_prose_preserves_every_badge_control_and_native_catalog() -> Result<()> {
        let path = std::env::var_os("CRYSTAL_INSTALLED_STORY_RAW_PARENT")
            .context("installed raw parent")?;
        let before = crate::read_verified_compiled_game_pack(std::path::PathBuf::from(path))?;
        let source = include_str!("../../../../planning/minnesota/story.json");
        let root: Value = serde_json::from_str(source)?;
        // An exact reviewed alias cannot be ignored once any real source or
        // global script references it again, even if that branch is dormant.
        {
            let key = "MnGrandRapids/MnGrandRapidsEastCheckEvidenceText".to_owned();
            let label = "MnGrandRapidsEastCheckEvidenceText".to_owned();
            let words = BTreeSet::from([label.clone()]);
            let mut probe = before.clone();
            let body = serde_json::json!([{"command":"writetext","args":[label]}]);
            probe
                .data
                .maps
                .get_mut("MnGrandRapids")
                .context("Grand Rapids")?
                .scripts
                .insert("InstalledReviewProbe".into(), body.clone());
            assert!(
                review_absences(
                    &[key.clone()],
                    &reviewed()?,
                    &references(&probe, &words)?,
                    &BTreeSet::new()
                )
                .is_err()
            );
            probe
                .data
                .maps
                .get_mut("MnGrandRapids")
                .unwrap()
                .scripts
                .remove("InstalledReviewProbe");
            probe
                .data
                .map_scripts
                .insert("InstalledReviewProbe".into(), body);
            assert!(
                review_absences(
                    &[key],
                    &reviewed()?,
                    &references(&probe, &words)?,
                    &BTreeSet::new()
                )
                .is_err()
            );
        }
        let (after, accepted) = refresh_installed_northstar_story_preserve_badges(&before, source)?;
        assert_eq!(accepted.len(), 89);
        assert_ne!(before.identity()?, after.identity()?);
        verify_only_pages(&before, &after, &root["dialogue_overhaul"]["texts"])?;
        verify_badges(&after)?;
        assert_eq!(before.data.trainers, after.data.trainers);
        assert_eq!(before.data.fishing, after.data.fishing);
        assert_eq!(before.data.wild_encounters, after.data.wild_encounters);
        assert_eq!(
            before.data.story_event_script_constants,
            after.data.story_event_script_constants
        );
        Ok(())
    }
}
