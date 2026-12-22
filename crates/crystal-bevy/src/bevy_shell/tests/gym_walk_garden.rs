//! The Bemidji guide hands over CUT once and offers matchup advice between battles.
use super::super::mark_runtime_snapshot_dirty;
use super::badge_trails::load;
use super::interior_life::{fixture, talk};
use super::northstar_dialogue::{assert_authored_pages, canonical_pages};
use super::r10_gallery::continue_save;

#[test]
#[ignore = "requires Halls in MN_BADGE_TRAILS_PACK"]
fn gym_walk_garden_guide_remembers_each_keeper_and_hands_over_one_cut() {
    let (root, runtime) = load();
    let cut = &runtime.data().items["HM_CUT"];
    let gym = "MnBemidjiGym";
    let guide = (7, 17);
    let mut first = fixture(&root, &runtime, gym, (8, 17));
    assert_eq!(first.shell.shell.session().state().bag.quantity(cut), 0);
    let pages = talk(&mut first, guide);
    let gift = pages.find("MnGardenCutText").expect("actual Cut gift page");
    let fork = pages
        .find("MnGardenForkText")
        .expect("first matchup tip");
    assert!(gift < fork && pages.contains("HM CUT"), "{pages}");
    assert_authored_pages(&runtime, gym, &pages, "MnGardenCutText");
    assert_authored_pages(&runtime, gym, &pages, "MnGardenForkText");
    let advice = canonical_pages(&runtime, gym, "MnGardenForkText")
        .join(" ")
        .replace('\n', " ");
    for detail in ["ORLIS", "GRASS", "FLYING", "ZIZALITH"] {
        assert!(
            advice.contains(detail),
            "missing {detail:?} in {advice}"
        );
    }
    assert_eq!(first.shell.shell.session().state().bag.quantity(cut), 1);
    assert!(
        first
            .shell
            .shell
            .session()
            .state()
            .flags
            .is_event_flag_set("EVENT_MN_GYM_7_CUT_HM_RECEIVED")
            .expect("HM receipt")
    );
    let mut resumed = continue_save(root.clone(), runtime.clone(), &mut first);
    let again = talk(&mut resumed, guide);
    assert!(
        again.contains("MnGardenForkText") && !again.contains("MnGardenCutText"),
        "{again}"
    );
    assert_eq!(resumed.shell.shell.session().state().bag.quantity(cut), 1);

    const MOSLEN: &str = "EVENT_MN_GYM_7_TRAINER_1_DEFEATED";
    const ELVREN: &str = "EVENT_MN_GYM_7_TRAINER_2_DEFEATED";
    const BRINDEL: &str = "EVENT_MN_GYM_7_TRAINER_3_DEFEATED";
    const ORLIS: &str = "EVENT_MN_GYM_7_DEFEATED";
    let visits: &[(&[&str], &str, &str)] = &[
        (&[BRINDEL], "MnGardenForkText", "FLYING"),
        (&[MOSLEN], "MnGardenNorthText", "GHOST"),
        (&[ELVREN], "MnGardenWestText", "BURROOT"),
        (&[MOSLEN, ELVREN], "MnGardenBrindelText", "SYNTHESIS"),
        (&[MOSLEN, ELVREN, BRINDEL], "MnGardenLeaderText", "SURF"),
        (
            &[MOSLEN, ELVREN, BRINDEL, ORLIS],
            "MnGardenReturnText",
            "PINE BADGE",
        ),
    ];
    for &(wins, label, words) in visits {
        let mut c = fixture(&root, &runtime, gym, (8, 17));
        {
            let state = c.shell.shell.session_mut().state_mut();
            // A visitor who learned Cut elsewhere also skips the gift.
            assert!(
                state
                    .bag
                    .add_item(cut, 1)
                    .expect("prior HM in the TM pocket")
            );
            for flag in wins {
                state
                    .flags
                    .set_event_flag(flag, true)
                    .expect("fixture gym victory");
            }
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        let pages = talk(&mut c, guide);
        assert!(
            pages.contains(label) && pages.contains(words) && !pages.contains("MnGardenCutText"),
            "{wins:?}: {pages}"
        );
        assert_authored_pages(&runtime, gym, &pages, label);
        assert_eq!(c.shell.shell.session().state().bag.quantity(cut), 1);
        assert!(
            !c.shell
                .shell
                .session()
                .state()
                .flags
                .is_event_flag_set("EVENT_MN_GYM_7_CUT_HM_RECEIVED")
                .expect("no duplicate handoff")
        );
    }
}
