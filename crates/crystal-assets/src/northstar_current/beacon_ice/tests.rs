//! Compare the compiled HQ rooms and inspect individual fixtures without a save.

use std::collections::{BTreeMap, BTreeSet};
use std::env;

use anyhow::{Context, Result, bail};
use crystal_core::world::map::{Direction, TilePosition};
use serde_json::Value;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::authored_route_surface::walking_map_distances;
use crate::authored_town_geometry::kind;
use crate::grand_marais_modpack::authoring::command;
use crate::{CompiledGamePack, MapModule, read_verified_compiled_game_pack};

#[test]
#[ignore = "requires matching CRYSTAL_BEACON_V3 and CRYSTAL_BEACON_TARGET archives"]
fn beacon_ice_preserves_routes_and_controls_and_exposes_evidence() -> Result<()> {
    let old = read_verified_compiled_game_pack(env::var_os("CRYSTAL_BEACON_V3").context("v3")?)?;
    let new = read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon target")?,
    )?;
    let story: Value =
        serde_json::from_str(include_str!("../../../../../planning/minnesota/story.json"))?;
    for (id, prop) in [
        ("MnIceCargoBasement", "Cargo"),
        ("MnIceOperations", "Operations"),
        ("MnIceMaintenance", "Maintenance"),
        ("MnIceRecords", "Records"),
        ("MnIceTransfer", "Transfer"),
        ("MnIceRelayFloor", "Relay"),
    ] {
        let before = &old.data.maps[id];
        let after = &new.data.maps[id];
        assert_eq!(before.attributes, after.attributes, "{id} geometry");
        assert_eq!(before.objects, after.objects, "{id} actors");
        assert_eq!(before.events.warps, after.events.warps, "{id} warps");
        assert_eq!(
            before.events.coord_events, after.events.coord_events,
            "{id} triggers"
        );
        assert_eq!(before.scenes, after.scenes, "{id} scenes");
        assert_eq!(
            before.map_script_section_commands, after.map_script_section_commands,
            "{id} callbacks"
        );
        assert_eq!(
            before.script_control_commands, after.script_control_commands,
            "{id} branches"
        );
        assert_eq!(
            before.script_block_changes, after.script_block_changes,
            "{id} switches"
        );
        for y in 0..before.attributes.height * 2 {
            for x in 0..before.attributes.width * 2 {
                assert_eq!(
                    kind(&old, before, [x, y])?,
                    kind(&new, after, [x, y])?,
                    "{id} at {x},{y}"
                );
            }
        }
        // Closed doors are in the layout. Their open tiles only appear in scripts.
        let bank = &before.attributes.tileset_name;
        for change in &before.script_block_changes {
            let key = format!("{:02x}", change.block_id);
            assert_eq!(
                old.data.tilesets[bank].collision[&key], new.data.tilesets[bank].collision[&key],
                "{id} switch block {key}"
            );
        }
        let script = format!("MnIceEvidence{prop}");
        check_programs(before, after, &story, &script)?;
        check_reads(&new, before, after, &script)?;
    }
    Ok(())
}

fn check_programs(
    before: &MapModule,
    after: &MapModule,
    story: &Value,
    script: &str,
) -> Result<()> {
    let id = &before.id;
    let text = format!("{script}Text");
    let mut expected = before.scripts.clone();
    for (label, raw) in story["beacon_dialogue"][id]
        .as_object()
        .context("HQ dialogue")?
    {
        assert!(
            before.script_text_bodies.contains_key(label),
            "{id}/{label}"
        );
        let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(raw.clone())?;
        expected.insert(label.clone(), authored_dialogue::compile(&pages)?);
    }
    let pages: Vec<AuthoredDialoguePage> =
        serde_json::from_value(story["beacon_ice_evidence"][id][&text].clone())?;
    expected.insert(text.clone(), authored_dialogue::compile(&pages)?);
    expected.insert(
        script.into(),
        Value::Array(vec![command("jumptext", &[&text])]),
    );
    assert!(after.script_text_bodies.contains_key(&text), "{id}/{text}");
    assert_eq!(after.scripts.len(), expected.len(), "{id} scripts");
    for (label, program) in expected {
        assert_eq!(after.scripts.get(&label), Some(&program), "{id}/{label}");
    }
    Ok(())
}

fn check_reads(
    pack: &CompiledGamePack,
    before: &MapModule,
    room: &MapModule,
    script: &str,
) -> Result<()> {
    let id = &room.id;
    let mut expected = BTreeMap::new();
    let panel = format!("{id}Panel");
    for event in &before.events.bg_events {
        assert_eq!(event.event_type, "BGEVENT_READ");
        let mut at = [event.x, event.y];
        if event.script.starts_with(&panel) {
            // The old prompt was on empty floor immediately east of the pad.
            assert_eq!(kind(pack, room, at)?, "FLOOR");
            at[0] -= 1;
            assert_eq!(kind(pack, room, at)?, "WARP_PANEL");
            assert!(room.events.warps.iter().any(|w| [w.x, w.y] == at));
            let from = TilePosition::new(event.x.try_into()?, event.y.try_into()?);
            let mut session = pack.data.overworld_session(id, from, 0)?;
            session.player.facing = Direction::Left;
            let hit = session
                .check_interaction_checked(1)?
                .context("transfer pad")?;
            assert_eq!(hit.script, event.script, "{id} at {at:?}");
        }
        expected.insert(at, event.script.as_str());
    }
    match id.as_str() {
        "MnIceCargoBasement" => {
            for at in [[22, 16], [23, 16], [22, 17]] {
                expected.insert(at, "MnNICEBreaker");
            }
        }
        "MnIceRelayFloor" => {
            expected.insert([21, 2], "MnNICEHolding");
        }
        _ => {}
    }
    let mut reads = BTreeMap::new();
    let mut evidence = Vec::new();
    for event in &room.events.bg_events {
        let at = [event.x, event.y];
        assert_eq!(event.event_type, "BGEVENT_READ", "{id} at {at:?}");
        assert!(
            reads.insert(at, event.script.as_str()).is_none(),
            "{id} overlap at {at:?}"
        );
        if event.script == script {
            assert_eq!(kind(pack, room, at)?, "WALL");
            assert!(
                expected.insert(at, script).is_none(),
                "{id} displaced a control at {at:?}"
            );
            evidence.push(at);
        }
    }
    assert_eq!(reads, expected, "{id} control faces");
    let &[a, b] = evidence.as_slice() else {
        bail!("{id} needs two evidence faces, found {evidence:?}");
    };
    assert_eq!(
        a[0].abs_diff(b[0]) + a[1].abs_diff(b[1]),
        1,
        "{id} evidence"
    );
    let floor = arrival_floor(pack, room)?;
    for at in evidence {
        check_facing(pack, room, at, script, &floor)?;
    }
    Ok(())
}

fn arrival_floor(pack: &CompiledGamePack, room: &MapModule) -> Result<BTreeSet<[u16; 2]>> {
    // Stand on a passive landing. Crossing an active ladder or pad leaves the room.
    let mut blocked: BTreeSet<_> = room.objects.iter().map(|o| [o.x, o.y]).collect();
    let mut arrivals = Vec::new();
    for warp in &room.events.warps {
        let at = [warp.x, warp.y];
        if kind(pack, room, at)? == "FLOOR" {
            arrivals.push(at);
        } else {
            blocked.insert(at);
        }
    }
    let mut floor = BTreeSet::new();
    for start in arrivals {
        if !floor.contains(&start) {
            floor.extend(walking_map_distances(pack, room, start, &blocked)?.into_keys());
        }
    }
    Ok(floor)
}

fn check_facing(
    pack: &CompiledGamePack,
    room: &MapModule,
    at: [u16; 2],
    script: &str,
    floor: &BTreeSet<[u16; 2]>,
) -> Result<()> {
    for facing in [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ] {
        let (dx, dy) = facing.delta();
        let from = TilePosition::new(i16::try_from(at[0])? - dx, i16::try_from(at[1])? - dy);
        let (Ok(x), Ok(y)) = (u16::try_from(from.x), u16::try_from(from.y)) else {
            continue;
        };
        if floor.contains(&[x, y]) {
            let mut session = pack.data.overworld_session(&room.id, from, 0)?;
            session.player.facing = facing;
            let hit = session.check_interaction_checked(1)?.context("evidence")?;
            assert_eq!(hit.script, script, "{} at {at:?}", room.id);
            return Ok(());
        }
    }
    bail!("{} has no accessible face for {script} at {at:?}", room.id)
}
