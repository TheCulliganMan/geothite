//! Opening review uses local native checkpoints only, not a campaign run.
use super::{
    interior_life::{collision, fixture, load},
    minneapolis::capture,
    northstar_ice_lair::{choice, page},
    rochester_earned::try_battle,
    winona::{finish, finish_dialogue, press},
};
use crate::bevy_shell::mark_runtime_snapshot_dirty;
use crystal_core::{input::GameButton, world::map::Direction};

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK; three local starter previews and orchard pickup"]
fn first_hour_partner_cards_and_orchard_discovery() -> anyhow::Result<()> {
    let (root, r, _) = load();
    for (x, species) in [(6, "POUCHID"), (7, "KINDLIT"), (8, "BIRCHIT")] {
        let mut c = fixture(&root, &r, "MnWinonaFieldStation", (x, 4));
        for flag in ["EVENT_MN_HOME_INTRO", "EVENT_MN_TAMARACK_INTRO"] {
            c.shell
                .shell
                .session_mut()
                .state_mut()
                .flags
                .set_event_flag(flag, true)?;
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        press(&mut c, GameButton::Up);
        press(&mut c, GameButton::A);
        for _ in 0..64 {
            if c.snapshot()?.ui.active_pokemon_picture.as_deref() == Some(species) {
                break;
            }
            c.wait_frames(16)?;
        }
        assert_eq!(
            c.snapshot()?.ui.active_pokemon_picture.as_deref(),
            Some(species)
        );
        c = capture(
            c,
            "CRYSTAL_OPENING_ART",
            &format!("partner-preview-{}", species.to_lowercase()),
        )?;
        finish_dialogue(&mut c, true);
        assert!(c.snapshot()?.ui.pending_yes_no.is_some());
        c = capture(
            c,
            "CRYSTAL_OPENING_ART",
            &format!("partner-choice-{}", species.to_lowercase()),
        )?;
        choice(&mut c, false);
        finish(&mut c);
        assert!(c.snapshot()?.party.slots.is_empty());
        assert!(
            !c.shell
                .shell
                .session()
                .state()
                .flags
                .is_event_flag_set("EVENT_MN_STARTER_RECEIVED")?
        );
    }
    // The actual Great Ball at the orchard sapling is a side reward, never an
    // invented map pin or a required progression flag.
    let room = &r.data().maps["MnR01C00R00"];
    let site = room
        .events
        .bg_events
        .iter()
        .find(|e| e.script == "MN_HIDDEN_R01_PATH")
        .expect("orchard cache");
    let (x, y) = (site.x as i16, site.y as i16);
    let (at, facing) = [
        ((x - 1, y), Direction::Right),
        ((x + 1, y), Direction::Left),
        ((x, y - 1), Direction::Down),
        ((x, y + 1), Direction::Up),
    ]
    .into_iter()
    .find(|(at, _)| {
        collision(&r, room, *at) == Some("FLOOR")
            && room.objects.iter().all(|o| (o.x as i16, o.y as i16) != *at)
    })
    .expect("cache beside actual public floor");
    let mut c = fixture(&root, &r, &room.id, at);
    c.shell
        .shell
        .session_mut()
        .overworld_mut()
        .set_player_facing(facing);
    mark_runtime_snapshot_dirty(&mut c.shell);
    c = capture(c, "CRYSTAL_OPENING_ART", "orchard-discovery-before")?;
    let ball = &r.data().items["GREAT_BALL"];
    let before = c.shell.shell.session().state().bag.quantity(ball);
    press(&mut c, GameButton::A);
    c = capture(c, "CRYSTAL_OPENING_ART", "orchard-discovery-receipt")?;
    finish(&mut c);
    assert_eq!(
        c.shell.shell.session().state().bag.quantity(ball),
        before + 1
    );
    assert!(
        c.shell
            .shell
            .session()
            .state()
            .flags
            .is_event_flag_set("EVENT_MN_HIDDEN_R01_PATH")?
    );
    press(&mut c, GameButton::A);
    finish(&mut c);
    assert_eq!(
        c.shell.shell.session().state().bag.quantity(ball),
        before + 1
    );
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK; one real first-badge battle"]
fn first_hour_rochester_badge_payoff() -> anyhow::Result<()> {
    let (root, r, _) = load();
    let room = &r.data().maps["MnRochesterGym"];
    let leader = room
        .objects
        .iter()
        .find(|o| o.script == "MnRochesterGymLeader")
        .expect("first gym leader");
    let mut c = fixture(
        &root,
        &r,
        "MnRochesterGym",
        (leader.x as i16, leader.y as i16 + 1),
    );
    let state = c.shell.shell.session_mut().state_mut();
    assert!(state.storage.party.add_pokemon(r.data().create_pokemon(
        "POUCHID",
        40,
        Default::default()
    )?));
    state.sync_party_from_storage();
    for flag in [
        "EVENT_MN_N2_IVY_REPORT_SENT",
        "EVENT_MN_N2_TAMARACK_DEBRIEF",
        "EVENT_MN_DELIVERED_ROCHESTER_PARCEL",
        "EVENT_MN_JOSIE_BLUFF_WON",
        "EVENT_MN_GYM_1_TRAINER_1_DEFEATED",
        "EVENT_MN_GYM_1_TRAINER_2_DEFEATED",
    ] {
        state.flags.set_event_flag(flag, true)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    super::minnesota_gyms::interact(&mut c, &r, (leader.x, leader.y));
    page(&mut c, "MnRochesterGymLeaderSeenText");
    c = capture(c, "CRYSTAL_OPENING_ART", "first-gym-challenge")?;
    assert!(try_battle(
        &mut c,
        &r,
        "MN_GYM_1",
        "EVENT_MN_GYM_1_DEFEATED"
    ));
    finish(&mut c);
    assert!(c.shell.shell.session().state().badges.johto[0]);
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["TM_HEADBUTT"]),
        1
    );
    c = capture(c, "CRYSTAL_OPENING_ART", "first-gym-won")?;
    assert!(!c.shell.shell.session().state().badges.johto[1]);
    Ok(())
}
