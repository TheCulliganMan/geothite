//! Aldercrest's two apparitions physically accompany each recovered clue,
//! then reunite at the attic boat. The old quest receipts remain canonical.
use std::collections::BTreeMap;

use crate::runtime_script_authoring::text;

use super::{Context, GameDataSet, Result, Value, c, edit, ensure, floor, put, say, scene_text};

const GLOVE: &str = "EVENT_MN_DULUTH_NELL_MITTEN";
const KEY: &str = "EVENT_MN_DULUTH_NELL_KEY";

// The hosted parent can already contain the ship and manor. Refresh their
// existing lines without reinstalling fixtures, encounters or prize scripts.
fn refresh_dialogue(
    room: &mut crate::MapModule,
    pages: &BTreeMap<String, Value>,
    required: &[&str],
) -> Result<()> {
    for &label in required {
        ensure!(room.scripts.contains_key(label) && pages.contains_key(label),
            "missing manor text {label}");
    }
    for (label, text) in &mut room.scripts {
        if let Some(page) = pages.get(label) {
            text.clone_from(page);
        }
    }
    Ok(())
}

pub(super) fn install(data: &mut GameDataSet) -> Result<()> {
    let pages: BTreeMap<String, Value> = serde_json::from_slice(include_bytes!(concat!(
        env!("OUT_DIR"),
        "/duluth_visits.json"
    )))?;
    for map in ["MnDuluthOreDeck", "MnDuluthOreHold", "MnDuluthOreBridge", "MnDuluthOreMess"] {
        let Some(room) = data.maps.get(map) else { continue };
        if room.scripts.iter().any(|(key, old)| pages.get(key).is_some_and(|new| new != old)) {
            edit(data, map, |_, room| refresh_dialogue(room, &pages, &[]))?;
        }
    }
    for (
        map,
        fixture,
        receipt,
        repeat,
        body,
        actor,
        callback,
        anchor,
        step,
        face,
        end_face,
        movement,
        voice,
    ) in [
        (
            "MnDuluthManorHall",
            "MnManorOrgan",
            GLOVE,
            "MnManorKeys",
            "MnManorOrganText",
            "MnManorHallSpirit",
            "MnManorHallObjects",
            (8, 6),
            (9, 6),
            "UP",
            "RIGHT",
            "MnManorIonaGlide",
            "MnManorIonaEchoText",
        ),
        (
            "MnDuluthManorGallery",
            "MnManorModel",
            KEY,
            "MnManorWheel",
            "MnManorModelText",
            "MnManorGallerySpirit",
            "MnManorGalleryObjects",
            (16, 5),
            (15, 5),
            "DOWN",
            "LEFT",
            "MnManorMarenGlide",
            "MnManorMarenEchoText",
        ),
    ] {
        edit(data, map, |data, room| {
            ensure!(
                room.attributes.width == 13
                    && room.attributes.height == 10
                    && room.objects.iter().any(|o| o.script == actor)
                    && room.events.bg_events.iter().any(|e| e.script == fixture)
                    && floor(data, room, anchor.0, anchor.1)
                    && floor(data, room, step.0, step.1),
                "native Aldercrest apparition route changed: {map}"
            );
            // Neither destination is adjacent to a clue face, so the
            // player cannot stand in the apparition's scripted stride.
            ensure!(
                !room
                    .events
                    .bg_events
                    .iter()
                    .filter(|e| e.script == fixture)
                    .any(|e| [anchor, step]
                        .into_iter()
                        .any(|p| p.0.abs_diff(e.x) + p.1.abs_diff(e.y) <= 1)),
                "apparition could overlap the reader"
            );
            let original = room
                .scripts
                .get(fixture)
                .and_then(Value::as_array)
                .context("original keepsake script")?;
            ensure!(
                original.iter().any(|v| v == &c("setevent", &[receipt])),
                "old keepsake receipt absent"
            );
            refresh_dialogue(
                room,
                &pages,
                if map == "MnDuluthManorHall" {
                    &["MnManorArrivalText"]
                } else {
                    &["MnManorGalleryArrivalText"]
                },
            )?;
            scene_text(room, voice)?;
            let mut scene = vec![
                c("checkevent", &[receipt]),
                c("iftrue", &[repeat]),
                c("setevent", &[receipt]),
            ];
            // Keep the original visible clue page as the first response
            // to A, then the unexpected spirit visibly materializes
            // within a few tiles of the actual organ/model.
            scene.extend(say(body));
            scene.extend([
                c("playsound", &["SFX_HEAL_BELL"]),
                c("waitsfx", &[]),
                c("disappear", &[actor]),
                c(
                    "moveobject",
                    &[actor, &anchor.0.to_string(), &anchor.1.to_string()],
                ),
                c("appear", &[actor]),
                c("turnobject", &[actor, face]),
                c("cry", &["MITWIST"]),
                c("waitsfx", &[]),
                c("pause", &["12"]),
                c("setlasttalked", &[actor]),
            ]);
            scene.extend(say(voice));
            scene.extend([
                c("applymovement", &[actor, movement]),
                c("turnobject", &[actor, end_face]),
                c("pause", &["18"]),
                c("disappear", &[actor]),
                c("end", &[]),
            ]);
            put(room, fixture, scene);
            put(
                room,
                movement,
                vec![c("step", &[end_face]), c("step_end", &[])],
            );
            // Once each local keepsake is collected the apparition has
            // departed THAT floor. Old saves and reentry never replay it.
            let hide = format!("{callback}Hide");
            let cb = room
                .scripts
                .get_mut(callback)
                .and_then(Value::as_array_mut)
                .context("old spirit object callback")?;
            let at = cb
                .iter()
                .position(|r| r == &c("appear", &[actor]))
                .context("old local spirit appearance")?;
            cb.splice(at..at, [c("checkevent", &[receipt]), c("iftrue", &[&hide])]);
            Ok(())
        })?;
    }
    // The living keeper is a useful fallback when a visitor loses their way.
    // Report the remaining action from the real keepsake receipts, not a
    // static list of items they may already have found. The original claim
    // and resolved branches still win before any unfinished hint.
    edit(data, "MnDuluthManorHall", |_, room| {
        ensure!(room.scripts.get("MnManorKeeper").and_then(Value::as_array).map(Vec::as_slice)
            == Some([
                c("checkevent", &["EVENT_MN_DULUTH_NELL_TAG"]),
                c("iftrue", &["MnManorAfter"]),
                c("checkevent", &["EVENT_MN_DULUTH_NELL_REUNITED"]),
                c("iftrue", &["MnManorAfter"]),
                c("jumptextfaceplayer", &["MnManorKeeperText"]),
            ].as_slice()), "original keeper hint changed");
        put(room, "MnManorKeeper", vec![
            c("checkevent", &["EVENT_MN_DULUTH_NELL_TAG"]),
            c("iftrue", &["MnManorAfter"]),
            c("checkevent", &["EVENT_MN_DULUTH_NELL_REUNITED"]),
            c("iftrue", &["MnManorAfter"]),
            c("checkevent", &[GLOVE]),
            c("iftrue", &["MnManorKeeperHasMitten"]),
            c("checkevent", &[KEY]),
            c("iftrue", &["MnManorKeeperOnlyKey"]),
            c("jumptextfaceplayer", &["MnManorKeeperText"]),
        ]);
        put(room, "MnManorKeeperHasMitten", vec![
            c("checkevent", &[KEY]),
            c("iftrue", &["MnManorKeeperReady"]),
            c("jumptextfaceplayer", &["MnManorKeeperOnlyMittenText"]),
        ]);
        for (script,label,lines) in [
            ("MnManorKeeperOnlyKey", "MnManorKeeperOnlyKeyText", &[
                "You have the brass key! Find IONA's red mitten in the northwest pipe organ on this floor.",
                "Then go up the east stairs to the gallery, and up its west stairs to the attic.",
            ][..]),
            ("MnManorKeeperReady", "MnManorKeeperReadyText", &[
                "Both keepsakes! Go up the east stairs to the gallery, then up its west stairs to the attic.",
                "Face the toy boat's lock and press A. See what MAREN hid there!",
            ][..]),
        ] {
            text(room,label,lines);
            put(room,script,vec![c("jumptextfaceplayer", &[label])]);
        }
        text(room,"MnManorKeeperOnlyMittenText",&[
            "You found IONA's mitten! Go up the east stairs to the gallery. Search the model ship at its east end for the brass key.",
            "Then take the gallery's west stairs up to the attic.",
        ]);
        Ok(())
    })?;
    edit(data, "MnDuluthManorAttic", |_, room| {
        refresh_dialogue(
            room,
            &pages,
            &[
                "MnManorAtticArrivalText",
                "MnManorBoatSpiritText",
                "MnManorColdText",
                "MnManorWindText",
                "MnManorFinaleText",
            ],
        )?;
        // The attic can be reached before either keepsake. Give its first
        // unavoidable arrival scene the same exact return directions as the
        // locked boat, while the player is still beside the only staircase.
        // Keep the original receipt and completed-state guards intact.
        for (branch, label) in [
            ("MnManorCold", "MnManorColdText"),
            ("MnManorWind", "MnManorWindText"),
        ] {
            ensure!(
                room.scripts.get(branch).and_then(Value::as_array).map(Vec::as_slice)
                    == Some([c("jumptext", &[label])].as_slice()),
                "existing attic refusal changed: {branch}"
            );
        }
        let arrival = room
            .scripts
            .get_mut("MnManorAtticArrival")
            .and_then(Value::as_array_mut)
            .context("canonical attic arrival")?;
        ensure!(
            arrival.as_slice()
                == [
                    c("checkevent", &["EVENT_MN_DULUTH_NELL_TAG"]),
                    c("iftrue", &["MnManorEnd"]),
                    c("checkevent", &["EVENT_MN_DULUTH_NELL_REUNITED"]),
                    c("iftrue", &["MnManorEnd"]),
                    c("checkevent", &["EVENT_MN_DULUTH_NELL_ATTIC"]),
                    c("iftrue", &["MnManorEnd"]),
                    c("opentext", &[]),
                    c("writetext", &["MnManorAtticArrivalText"]),
                    c("waitbutton", &[]),
                    c("closetext", &[]),
                    c("setevent", &["EVENT_MN_DULUTH_NELL_ATTIC"]),
                    c("end", &[]),
                ],
            "existing attic arrival changed"
        );
        let end = arrival.len() - 1;
        arrival.splice(
            end..end,
            [
                c("checkevent", &[GLOVE]),
                c("iffalse", &["MnManorCold"]),
                c("checkevent", &[KEY]),
                c("iffalse", &["MnManorWind"]),
            ],
        );
        // The companion at the toy boat is also a real interactable ghost.
        // Its old static request for IONA's mitten is misleading after the
        // player found it. Reuse the existing missing-keepsake branches,
        // including their exact stair directions, for either attic spirit.
        ensure!(room.scripts.get("MnManorBoatSpirit").and_then(Value::as_array).map(Vec::as_slice)
            == Some([c("jumptextfaceplayer", &["MnManorBoatSpiritText"])].as_slice()),
            "actual attic companion dialogue changed");
        put(room, "MnManorBoatSpirit", vec![
            c("checkevent", &[GLOVE]), c("iffalse", &["MnManorCold"]),
            c("checkevent", &[KEY]), c("iffalse", &["MnManorWind"]),
            c("jumptextfaceplayer", &["MnManorBoatSpiritText"]),
        ]);
        let rows = room
            .scripts
            .get_mut("MnManorToy")
            .and_then(Value::as_array_mut)
            .context("canonical boat finale")?;
        let first = rows
            .iter()
            .position(|r| {
                r == &c(
                    "applymovement",
                    &["MnManorAtticSpirit", "MnManorSpiritApproach"],
                )
            })
            .context("existing reunited spirits")?;
        rows.splice(
            first..first,
            [c("playsound", &["SFX_HEAL_BELL"]), c("waitsfx", &[])],
        );
        let last = rows
            .iter()
            .position(|r| r == &c("disappear", &["MnManorAtticSpirit"]))
            .context("existing spirit departure")?;
        rows.splice(
            last..last,
            [
                c("turnobject", &["MnManorBoatSpirit", "RIGHT"]),
                c("turnobject", &["MnManorAtticSpirit", "LEFT"]),
                c("cry", &["MITWIST"]),
                c("waitsfx", &[]),
                c("pause", &["20"]),
            ],
        );
        // The original RESOLVED/TAG receipts and retryable Spell Tag remain
        // unchanged. No other encounters or gates are touched.
        Ok(())
    })
}
