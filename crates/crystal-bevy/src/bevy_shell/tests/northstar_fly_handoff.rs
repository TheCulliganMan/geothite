//! Focused native flight receipt/return checks; never a campaign traversal.
use super::{
    interior_life::{fixture, load, talk},
    minneapolis::capture,
    northstar_ice_lair::choice,
    winona::{finish, press},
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
    for yes in [false, true] {
        let mut c = fixture(&root, &r, "MnBoundaryWatersSurveyShelter", (3, 4));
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
        press(&mut c, GameButton::Up);
        press(&mut c, GameButton::A);
        if yes {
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
