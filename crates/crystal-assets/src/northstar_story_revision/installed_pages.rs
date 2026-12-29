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

// A baked change must not disable a newer prose overlay merely because the
// original text fingerprint no longer matches. Use the same ordered authored
// inputs and exact source hash as the three installed Minnesota talk passes.
// These are page-only overlaps; labels outside the baked revision retain their
// existing raw program and the runtime applies its usual gates unchanged.
fn fingerprint(map: &str, label: &str, body: &Value) -> Result<String> {
    use sha2::{Digest, Sha256};
    let isolated = BTreeMap::from([(label.to_owned(), body.clone())]);
    let parsed = crate::parse_script_text_bodies(map, &isolated)?;
    let text = parsed.get(label).context("plain page fingerprint")?;
    let mut hash = Sha256::new();
    for command in &text.commands {
        hash.update(&command.command);
        for arg in &command.args {
            hash.update(arg);
        }
        hash.update([0]);
    }
    Ok(format!("{:x}", hash.finalize()))
}

fn page_body(pages: &Value, terminal: &Value) -> Result<Value> {
    let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(pages.clone())?;
    let mut body = authored_dialogue::compile(&pages)?;
    *body
        .as_array_mut()
        .and_then(|r| r.last_mut())
        .context("authored page terminator")? = terminal.clone();
    Ok(body)
}

type Talk = BTreeMap<String, BTreeMap<String, (String, Value)>>;

fn runtime_talk_layers(root: &Value) -> Result<[Talk; 3]> {
    let mut roads: Talk = serde_json::from_value(root["regional_talk"].clone())?;
    let inherited: BTreeMap<String, BTreeMap<String, (String, Vec<String>)>> =
        serde_json::from_value(root["inherited_talk"].clone())?;
    for (map, labels) in inherited {
        let room = roads.entry(map.clone()).or_default();
        for (label, (hash, paths)) in labels {
            let mut pages = Vec::new();
            for path in paths {
                let rows = root
                    .pointer(&path)
                    .and_then(Value::as_array)
                    .with_context(|| {
                        format!("missing inherited dialogue {map}/{label} at {path}")
                    })?;
                pages.extend(rows.iter().cloned());
            }
            ensure!(
                room.insert(label.clone(), (hash, Value::Array(pages)))
                    .is_none(),
                "duplicate inherited dialogue {map}/{label}"
            );
        }
    }
    // Runtime catalog invokes the regional talk pass, then fair gate, then
    // boundary landing. Later character/scene overlays do not fingerprint
    // these plain text preimages and are not duplicated in the baked pack.
    Ok([
        roads,
        serde_json::from_value(root["fair_gate_dialogue"].clone())?,
        serde_json::from_value(root["boundary_directions"].clone())?,
    ])
}

fn apply_talk_to_body(
    layers: &[Talk; 3],
    map: &str,
    label: &str,
    original: &Value,
) -> Result<(Value, Option<Value>)> {
    let mut body = original.clone();
    let mut chosen = None;
    for layer in layers {
        let Some((expected, pages)) = layer.get(map).and_then(|room| room.get(label)) else {
            continue;
        };
        if fingerprint(map, label, &body)? == *expected {
            let terminal = body
                .as_array()
                .and_then(|rows| rows.last())
                .context("plain text terminator")?;
            body = page_body(pages, terminal)?;
            chosen = Some(pages.clone());
        }
    }
    Ok((body, chosen))
}

fn effective_revision(base: &CompiledGamePack, root: &Value) -> Result<(Value, usize)> {
    let layers = runtime_talk_layers(root)?;
    let mut revision = root["dialogue_overhaul"].clone();
    let mut matched = 0;
    for (map, rows) in revision["texts"]
        .as_object_mut()
        .context("installed dialogue maps")?
    {
        let Some(room) = base.data.maps.get(map) else {
            continue;
        };
        for (label, pages) in rows.as_object_mut().context("installed dialogue rows")? {
            if !layers
                .iter()
                .any(|layer| layer.get(map).is_some_and(|room| room.contains_key(label)))
            {
                continue;
            }
            let Some(raw) = room.scripts.get(label) else {
                continue;
            };
            let terminal = raw
                .as_array()
                .and_then(|rows| rows.last())
                .context("native dialogue terminator")?;
            let (runtime, chosen) = apply_talk_to_body(&layers, map, label, raw)?;
            let effective = if let Some(new_pages) = chosen {
                matched += 1;
                *pages = new_pages;
                runtime
            } else {
                page_body(pages, terminal)?
            };
            // Reapplying the runtime's real fingerprint overlays to the
            // already baked body must not create a different conversation.
            let (again, _) = apply_talk_to_body(&layers, map, label, &effective)?;
            ensure!(
                again == effective,
                "non-idempotent runtime dialogue precedence {map}/{label}"
            );
        }
    }
    Ok((revision, matched))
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
    let (effective, matched) = effective_revision(base, &root)?;
    let texts = &effective["texts"];
    let revision: Revision = serde_json::from_value(effective.clone())?;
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
    eprintln!("Installed dialogue preserves {matched} matching native runtime talk fingerprints");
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

    /// A runtime/data-only source successor may reuse the exact previous
    /// verified bytes only if the real page author and all hosted overlays
    /// independently reproduce the same complete decoded artifacts.
    #[test]
    #[ignore = "requires three explicitly selected verified raw2801/authored/hosted artifacts"]
    fn installed_author_and_hosted_overlays_reproduce_verified_084829_pack() -> Result<()> {
        use sha2::{Digest, Sha256};
        use std::{fs::File, io::Read, path::PathBuf};
        let verified = |var: &str, expected: &str| -> Result<CompiledGamePack> {
            let path = PathBuf::from(std::env::var_os(var).with_context(|| format!("explicit {var}"))?);
            let mut file = File::open(&path)?;
            let mut hash = Sha256::new();
            let mut buf = [0u8; 65536];
            loop {
                let n = file.read(&mut buf)?;
                if n == 0 { break; }
                hash.update(&buf[..n]);
            }
            let actual = format!("{:x}", hash.finalize());
            assert_eq!(actual, expected, "{var}: exact prior artifact bytes");
            eprintln!("verified {var} SHA256 {actual}");
            crate::read_verified_compiled_game_pack(path)
        };
        let source = include_str!("../../../../planning/minnesota/story.json");
        assert_eq!(format!("{:x}", Sha256::digest(source.replace("\r\n", "\n").as_bytes())),
            "11e371d87035bf118132e9fccfe631bc07f2dbee80ea2438d9bf1b2c9b6e9d49",
            "only this unchanged story author may reuse the verified output");
        let parent = verified("CRYSTAL_INSTALLED_STORY_RAW_PARENT",
            "e682f4473626b5c0062e7886bb6f4dd5a749506da226191bbaf5bc1e210d88e5")?;
        let expected_raw = verified("CRYSTAL_REUSE_AUTHORED_RAW",
            "a468d92dc1e94c8f202f068b9b8d4340c4dc510307489ab92c548bb298234ce2")?;
        let expected_hosted = verified("CRYSTAL_REUSE_AUTHORED_HOSTED",
            "a9685fe3794d917f3b258bfd9f159ebb2449d45878b6628eb39e2b26884fe9dd")?;
        let (raw, accepted) = refresh_installed_northstar_story_preserve_badges(&parent, source)?;
        assert_eq!(accepted.len(), 89);
        verify_badges(&raw)?;
        ensure!(raw == expected_raw,
            "in-memory installed-page author output diverged: fresh {} prior {}; rebuild/review required",
            raw.identity()?.content_hash, expected_raw.identity()?.content_hash);
        let all = crate::build_all_pokemon_modpack(&raw)?;
        let battles = crate::build_default_battle_modpack(&all)?;
        let clock = crate::build_realtime_clock_modpack(&battles)?;
        let hosted = crate::build_player_customization_modpack(&clock)?;
        ensure!(hosted == expected_hosted,
            "in-memory hosted four-overlay output diverged: fresh {} prior {}; rebuild/review required",
            hosted.identity()?.content_hash, expected_hosted.identity()?.content_hash);
        assert_eq!(hosted.identity()?.content_hash,
            "557626e5494dc3df5628cf2e044205772da230406d2ef8698caf3766e090cdf8");
        eprintln!("ALL COMPLETE DECODED RAW/HOSTED DATA, IDENTITY, MANIFESTS AND FILES MATCH PREVIOUS VERIFIED ARTIFACTS; no writes");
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
        let (effective, matched) = effective_revision(&before, &root)?;
        assert_eq!(matched, 891);
        verify_only_pages(&before, &after, &effective["texts"])?;
        // Independent raw CBOR fingerprints of actual player-facing overlaps.
        for (map, label, expected, words) in [
            (
                "MnMinneapolisDispatcherHouse",
                "MN_MP_RESCUED_DISPATCHERText",
                "cf6fbe4477f2e97e5a62d1dd5bb2c8e6a6a14e697decd379ffa0eb4b6735aede",
                "Show the courier first.",
            ),
            (
                "MnStPaulUnionDepot",
                "MnNSTPMinaQuestText",
                "0a409ed5277241f44d89e3c1f9110541d1d2a28d81ec322cd3231f4188ca858a",
                "ROUTE 5 runs north",
            ),
            (
                "MnStPaulUnionDepot",
                "MnCentralMinaCompareGivenText",
                "a59c1d66276151d9bb40713b325b006b50a1b00b6410eb44847f8d566a67c728",
                "there are two of us.",
            ),
            (
                "MnBrainerd",
                "MN_BRAINERD_GYM_SIGNText",
                "cc479170fa348c08c1007efe465e3edf0bb81143157d7fb6c67cd916734a2db0",
                "Then win again or bring the red float in.",
            ),
            (
                "MnLakeItasca",
                "MN_ITASCA_WEST_CLOSEDText",
                "4fd2508d91b3e50195ecb125fca890f0b2e524ada1e60ddc5d5c95734d19b2de",
                "West on ROUTE 19.",
            ),
        ] {
            assert_eq!(
                fingerprint(map, label, &before.data.maps[map].scripts[label])?,
                expected
            );
            let rows: Vec<Vec<String>> =
                serde_json::from_value(effective["texts"][map][label].clone())?;
            assert!(
                rows.concat().join(" ").contains(words),
                "effective {map}/{label}"
            );
        }
        // Exercise the actual runtime entry points on isolated copies, not
        // just the fingerprint model. The fair/boundary passes have geometry
        // predicates and may supersede a page only on the real current world.
        let layers = runtime_talk_layers(&root)?;
        let mut matched_keys = Vec::new();
        for (map, labels) in effective["texts"].as_object().context("effective maps")? {
            for label in labels.as_object().context("effective labels")?.keys() {
                let Some(body) = before.data.maps[map].scripts.get(label) else {
                    continue;
                };
                if layers
                    .iter()
                    .any(|layer| layer.get(map).is_some_and(|r| r.contains_key(label)))
                    && apply_talk_to_body(&layers, map, label, body)?.1.is_some()
                {
                    matched_keys.push((map.clone(), label.clone()));
                }
            }
        }
        assert_eq!(matched_keys.len(), 891);
        let materialized = |pack: &CompiledGamePack| -> Result<Vec<Option<Value>>> {
            let mut data = pack.data.clone();
            data.materialize_minnesota_talk()?;
            data.materialize_st_paul_fair_gate()?;
            data.materialize_boundary_landing()?;
            assert!(
                data.maps.contains_key("MnBoundaryVisitorCenter"),
                "actual boundary overlay ran"
            );
            assert!(
                !data.maps["MnStateFairgrounds"]
                    .attributes
                    .connections
                    .iter()
                    .any(|edge| edge.target_map == "MnR05C00R02"),
                "actual Fair Gate 5 overlay ran"
            );
            Ok(matched_keys
                .iter()
                .map(|(map, label)| data.maps[map].scripts.get(label).cloned())
                .collect())
        };
        let previous_runtime = materialized(&before)?;
        let authored_runtime = materialized(&after)?;
        for ((map, label), (expected, actual)) in matched_keys
            .iter()
            .zip(previous_runtime.iter().zip(&authored_runtime))
        {
            assert_eq!(
                expected, actual,
                "effective runtime prose changed {map}/{label}"
            );
        }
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
