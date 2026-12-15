//! Check the printed pages and untouched content directly in the two archives.

use std::env;

use anyhow::{Context, Result};
use crystal_audio::synth;

use crate::authored_route_surface::walking_map_distances;
use crate::{minnesota_audio, northstar_score, read_verified_compiled_game_pack};

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn all_six_hosts_can_be_reached_from_their_own_doorways() -> Result<()> {
    let pack = read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_BEACON_TARGET").context("neighborhood archive")?,
    )?;
    for (id, label, entrance, approach) in [
        (
            "MnMinneapolisArtsStudio",
            "MN_MP_ARTSSTUDIO_HOST",
            [2, 6],
            [2, 5],
        ),
        (
            "MnMinneapolisMusicRoom",
            "MN_MP_MUSICROOM_HOST",
            [5, 12],
            [5, 5],
        ),
        ("MnStPaulBoatCoop", "MN_SPX_BOATCOOP_HOST", [3, 6], [5, 4]),
        (
            "MnStPaulCapitolLibrary",
            "MN_SPX_CAPITOLLIBRARY_HOST",
            [3, 10],
            [5, 4],
        ),
        (
            "MnDuluthBoatBuilder",
            "MN_DL_INTERIOR_BOAT_APPRENTICE",
            [8, 9],
            [10, 6],
        ),
        (
            "MnDuluthHarborHouse",
            "MnDuluthHarborHouse_MN_DULUTH_HARBOR_HOST",
            [3, 6],
            [1, 4],
        ),
    ] {
        let room = &pack.data().maps[id];
        assert!(
            room.events
                .warps
                .iter()
                .any(|warp| [warp.x, warp.y] == entrance)
        );
        let host = room
            .objects
            .iter()
            .find(|o| o.script == label)
            .context("host")?;
        let occupied = room.objects.iter().map(|o| [o.x, o.y]).collect();
        let distances = walking_map_distances(&pack, room, entrance, &occupied)?;
        assert!(
            distances.contains_key(&approach),
            "{id} approach {approach:?}"
        );
        assert_eq!(
            host.x.abs_diff(approach[0]) + host.y.abs_diff(approach[1]),
            1
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_V6 and CRYSTAL_BEACON_TARGET"]
fn field_revision_shortens_the_lab_and_checks_music_and_travel() -> Result<()> {
    let mut previous = read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_BEACON_V6").context("score archive")?,
    )?;
    let current = read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_BEACON_TARGET").context("new archive")?,
    )?;
    // Only the three trainer arrangements are rebuilt from the live score.
    // Reproduce their hashes, frame counts and loop ranges from this archive,
    // including when the source scores have since been edited.
    for tune in [
        northstar_score::JACKRABBIT,
        northstar_score::WHITECAPS,
        northstar_score::SWITCHBACK,
    ] {
        let asset = current
            .data()
            .audio
            .iter()
            .find(|a| a.id == tune.id)
            .context("battle theme")?;
        let midi = asset.midi_program.as_ref().context("battle program")?;
        let program = synth::decode_midi(&midi.midi_base64)?;
        let rendered = synth::render(&program, synth::SynthContext::cartridge()?)?;
        let start = rendered
            .loop_samples
            .get(&1)
            .context("battle loop")?
            .div_ceil(2);
        minnesota_audio::install(
            &mut previous,
            tune.id,
            &program,
            &rendered.downsample(),
            Some(start),
        )?;
    }
    assert!(previous.data().audio == current.data().audio);
    assert!(previous.compiled_audio() == current.compiled_audio());
    assert!(previous.data().wild_encounters == current.data().wild_encounters);
    assert_eq!(previous.data().maps.len(), current.data().maps.len());
    for (id, before) in &previous.data().maps {
        let after = &current.data().maps[id];
        assert_eq!(before.events.warps, after.events.warps, "{id}");
        assert_eq!(
            before.attributes.connections, after.attributes.connections,
            "{id}"
        );
        assert!(before.blocks == after.blocks, "changed geometry at {id}");
        if !id.starts_with("Mn") {
            assert!(before == after, "unexpected map change at {id}");
        }
    }
    let lab = &current.data().maps["MnWinonaFieldStation"];
    let mut pages = [0, 0];
    let mut after = false;
    for row in lab.scripts["MnNSEReedEncounter"]
        .as_array()
        .context("Reed scene")?
    {
        if row["command"] == "startbattle" {
            after = true;
        } else if row["command"] == "writetext" {
            let label = row["args"][0].as_str().context("Reed dialogue")?;
            pages[usize::from(after)] += lab.script_text_bodies[label]
                .commands
                .iter()
                .filter(|op| matches!(op.command.as_str(), "text" | "para"))
                .count();
        }
    }
    assert!(
        after && (1..=13).contains(&pages[0]) && (1..=7).contains(&pages[1]),
        "{pages:?}"
    );
    Ok(())
}
