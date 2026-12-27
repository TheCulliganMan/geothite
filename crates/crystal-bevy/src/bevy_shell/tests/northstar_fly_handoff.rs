//! Focused native flight receipt/return checks; never a campaign traversal.
use super::{
    interior_life::{collision, fixture, load, talk},
    minneapolis::capture,
    northstar_ice_lair::choice,
    winona::{finish, finish_dialogue, press},
};
use crate::bevy_shell::{RuntimeBadgeRegion, mark_runtime_snapshot_dirty};
use crystal_core::input::GameButton;

#[test]
#[ignore = "needs published CRYSTAL_INTERIOR_PACK"]
fn northstar_fly_receipt_and_return() -> anyhow::Result<()> {
    let (root, r, _) = load();
    let hm = &r.data().items["HM_FLY"];
    let gym = &r.data().maps["MnStCloudGym"];
    let script = gym.scripts["MnStCloudGymLeader"].as_array().unwrap();
    // Both the real post-win edge and the old defeated-player edge use the same gift.
    assert_eq!(script[2]["args"][0], "MnQFlySavenGift");
    assert_eq!(script[18]["args"][0], "MnQFlySavenGift");
    for wind in [false, true] {
        let mut c = fixture(&root, &r, "MnStCloudGym", (4, 3));
        if wind {
            c.shell.shell.award_badge(RuntimeBadgeRegion::Johto, 4)?;
        }
        let state = c.shell.shell.session_mut().state_mut();
        state
            .flags
            .set_event_flag("EVENT_MN_GYM_5_DEFEATED", true)?;
        // Explicit legacy checkpoint; native talking input, not grants from test code.
        assert_eq!(state.bag.quantity(hm), 0);
        mark_runtime_snapshot_dirty(&mut c.shell);
        let _ = talk(&mut c, (4, 2));
        assert_eq!(
            c.shell.shell.session().state().bag.quantity(hm),
            u16::from(wind)
        );
        let _ = talk(&mut c, (4, 2));
        assert_eq!(
            c.shell.shell.session().state().bag.quantity(hm),
            u16::from(wind)
        );
    }
    // Distinct checkpoint after restoring the basin, deliberately no flying party.
    let room = &r.data().maps["MnBoundaryWatersSurveyShelter"];
    let assistant = room
        .objects
        .iter()
        .find(|o| o.script == "MN_BOUNDARY_SURVEY_ASSISTANT")
        .expect("actual restored Cedar assistant");
    let (x, y) = (assistant.x as i16, assistant.y as i16);
    let (start, facing) = [
        ((x + 1, y), GameButton::Left),
        ((x - 1, y), GameButton::Right),
        ((x, y - 1), GameButton::Down),
        ((x, y + 1), GameButton::Up),
    ]
    .into_iter()
    .find(|(tile, _)| {
        collision(&r, room, *tile) == Some("FLOOR")
            && room
                .objects
                .iter()
                .all(|o| (o.x as i16, o.y as i16) != *tile)
            && room
                .events
                .warps
                .iter()
                .all(|w| (w.x as i16, w.y as i16) != *tile)
    })
    .expect("assistant needs an actual unobstructed talking square");
    println!("Cedar assistant at ({x},{y}), native approach {start:?}, facing {facing:?}");
    for yes in [false, true] {
        let mut c = fixture(&root, &r, "MnBoundaryWatersSurveyShelter", start);
        for i in 0..7 {
            c.shell.shell.award_badge(RuntimeBadgeRegion::Johto, i)?;
        }
        c.shell
            .shell
            .session_mut()
            .state_mut()
            .flags
            .set_event_flag("EVENT_MN_SURVEY_RESTORED", true)?;
        c.shell
            .shell
            .set_script_flag_for_smoke("ENGINE_FLYPOINT_MN_DULUTH")?;
        mark_runtime_snapshot_dirty(&mut c.shell);
        press(&mut c, facing);
        press(&mut c, GameButton::A);
        if yes {
            finish_dialogue(&mut c, true);
            c = capture(c, "CRYSTAL_FLY_ART", "cedar-return-shuttle")?;
        }
        choice(&mut c, yes);
        finish(&mut c);
        let snap = c.snapshot()?;
        assert_eq!(
            snap.overworld.map_name,
            if yes {
                "MnDuluth"
            } else {
                "MnBoundaryWatersSurveyShelter"
            }
        );
    }
    Ok(())
}
