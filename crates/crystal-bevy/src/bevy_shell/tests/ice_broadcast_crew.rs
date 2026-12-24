//! Independent battle checkpoints. The transmitter still needs the player's
//! decision at the microphone after Bell loses.
use crystal_core::input::GameButton::{A, Up};
use crystal_core::models::Dv;
use crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS;
use crystal_runtime::RuntimeBattleKind;

use super::super::mark_runtime_snapshot_dirty;
use super::northstar_ice_lair::{event, page, save, talk, walk};
use super::{interior_life, minneapolis, rochester_earned, winona};

const GUARD: &str = "EVENT_MN_RADIO_ICE_GUARD";
const TECH: &str = "EVENT_MN_RADIO_ICE_TECH";
const BELL: &str = "EVENT_MN_RADIO_ICE_BELL";
const CLEAR: &str = "EVENT_MN_RADIO_ICE_CLEAR";
const PROGRESS: &[&str] = &[
    "EVENT_MN_RADIO_ICE_ALERT",
    GUARD,
    TECH,
    "EVENT_MN_RADIO_ICE_FIRST",
    "EVENT_MN_RADIO_ICE_SECOND",
    "EVENT_MN_RADIO_ICE_TUNED",
    "EVENT_MN_RADIO_ICE_FEED",
];

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK and CRYSTAL_NORTHSTAR_EVENTS_SAVE_DIR"]
fn ice_broadcast_crew_blackout_retry_and_three_persistent_wins() -> anyhow::Result<()> {
    let (root, runtime, _) = interior_life::load();
    for (map, stand, name, won, prior, levels, losing) in [
        (
            "MnIceLineRoom",
            (9, 13),
            "DAX",
            GUARD,
            1,
            &[35, 36][..],
            true,
        ),
        (
            "MnIceLineRoom",
            (9, 13),
            "DAX",
            GUARD,
            1,
            &[35, 36][..],
            false,
        ),
        ("MnIceStudio", (5, 9), "TOVA", TECH, 2, &[36, 37][..], false),
        (
            "MnIceTransmitter",
            (9, 8),
            "BELL",
            BELL,
            7,
            &[36, 37, 38, 39][..],
            false,
        ),
    ] {
        let mut c = interior_life::fixture(&root, &runtime, map, stand);
        let mut lead = if losing {
            runtime.data().create_pokemon("CROOKIT", 5, Dv::default())?
        } else {
            runtime
                .data()
                .create_pokemon("BOREALYNX", 100, Dv::default())?
        };
        if losing {
            lead.hp = 1;
        }
        let state = c.shell.shell.session_mut().state_mut();
        state.last_spawn_map_constant = Some("MN_ST_PAUL_POKECENTER_1F".into());
        for progress in [
            "EVENT_MN_LIGHTHOUSE_SIGNAL",
            "EVENT_MN_RADIO_ICE_PASS",
            "EVENT_MN_RADIO_ICE_ROOK",
            "EVENT_MN_RADIO_ICE_POWER",
            "EVENT_MN_COURIER_DEFEATED",
            "EVENT_MN_REED_STPAUL_DEFEATED",
            "EVENT_MN_DEEP_BORE_MANIFEST_READ",
            "EVENT_MN_REED_WORKER_RELEASED",
        ] {
            state.flags.set_event_flag(progress, true)?;
        }
        assert!(state.storage.party.add_pokemon(lead));
        state.sync_party_from_storage();
        for (index, badge) in BADGE_ENGINE_FLAGS.iter().take(7).enumerate() {
            state.badges.johto[index] = true;
            state.flags.set_engine_flag(badge, true)?;
            state
                .flags
                .set_event_flag(&format!("EVENT_MN_GYM_{}_DEFEATED", index + 1), true)?;
        }
        if won == BELL {
            for f in ["EVENT_MN_RADIO_ICE_TOKEN", "EVENT_MN_RADIO_ICE_TRAIN"] {
                state.flags.set_event_flag(f, true)?;
            }
        }
        for flag in &PROGRESS[..prior] {
            state.flags.set_event_flag(flag, true)?;
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        let id = format!("MN_RADIO_{name}");
        let portrait = format!("mn_ice_{}", name.to_ascii_lowercase());
        let visible = |c: &mut super::super::VisibleShellController| {
            c.snapshot()
                .expect("radio room")
                .visible_objects
                .iter()
                .any(|o| o.object_identifier.as_deref() == Some(id.as_str()))
        };
        assert!(visible(&mut c) && !event(&c, won));
        talk(&mut c, Up);
        page(&mut c, &format!("MnRadio{name}SeenText"));
        for _ in 0..48 {
            if c.snapshot()?.battle.is_some() {
                break;
            }
            winona::press(&mut c, A);
        }
        c.wait_frames(60)?;
        let battle = c.snapshot()?.battle.expect("trainer introduction");
        assert!(
            matches!(&battle.kind, RuntimeBattleKind::Trainer { trainer_id, .. }
            if trainer_id == &id)
        );
        assert_eq!(battle.trainer_portrait.as_deref(), Some(portrait.as_str()));
        assert!(battle.trainer_portrait_visible);
        assert_eq!(
            battle
                .enemy_party
                .iter()
                .map(|p| p.level)
                .collect::<Vec<_>>(),
            levels
        );
        assert!(!event(&c, won));
        if !losing {
            c = minneapolis::capture(c, "CRYSTAL_RADIO_ART", &portrait)?;
        }
        assert_eq!(
            rochester_earned::try_battle(&mut c, &runtime, &id, won),
            !losing
        );
        let stage = if losing {
            "radio-blackout"
        } else {
            portrait.as_str()
        };
        let mut loaded = save(&mut c, &root, &runtime, stage);
        assert!(PROGRESS[..prior].iter().all(|flag| event(&loaded, flag)));
        assert_eq!(event(&loaded, won), !losing);
        assert!(!event(&loaded, CLEAR));
        if losing {
            let after = loaded.snapshot()?;
            assert_eq!(after.overworld.map_name, "MnStPaulPokecenter1F");
            assert!(after.party.slots[0].pokemon.hp > 0);
            // Return on the failed save, with no edits to the team or flags.
            interior_life::walk(&mut loaded, &runtime, (3, 7));
            winona::at(&mut loaded, "MnStPaul", (13, 42));
            walk(&mut loaded, &runtime, (8, 8));
            winona::travel(&mut loaded, Up, "MnStPaulUnionDepot", (15, 21));
            walk(&mut loaded, &runtime, (4, 12));
            super::ice_broadcast::main_lift(&mut loaded, &runtime);
            walk(&mut loaded, &runtime, stand);
            assert!(visible(&mut loaded));
            talk(&mut loaded, Up);
            page(&mut loaded, "MnRadioDAXSeenText");
            assert!(!event(&loaded, won));
        } else {
            winona::at(&mut loaded, map, stand);
            assert_eq!(visible(&mut loaded), won == TECH);
        }
    }
    Ok(())
}
