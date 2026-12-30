use super::BattlePortrait;
use crate::human_idle::HumanIdle;
use crate::human_locomotion::{self, HumanLocomotion};
use crate::new_bark_actors::character_meshes::CharacterKind;
use crate::new_bark_actors::trainer_motion::{Challenge, Gesture, TrainerPose};
use crate::northstar_people::Model;
use crate::open_people;
use crystal_render_api::VisualBattleSide;

fn regional(source: &str) -> CharacterKind {
    CharacterKind::Northstar(Model::find(source).expect("regional human model"))
}

#[test]
fn portraits_select_trainers_by_model_identity() {
    for trainer in [
        "mn_leader_varel",
        "mn_rival_reed",
        "mn_trail_photographer",
        "mn_elite_fern",
        "mn_portrait_champion",
        "mn_timekeeper",
        "mn_portrait_city_cyclist_f",
        "mn_portrait_ice_operative",
    ] {
        assert!(
            BattlePortrait::for_kind(regional(trainer)).is_some(),
            "{trainer}"
        );
    }
    for source in [
        "mn_player_m",
        "mn_player_f",
        "mn_prof_tamarack",
        "mn_resident_teacher",
    ] {
        assert!(
            BattlePortrait::for_kind(regional(source)).is_none(),
            "{source}"
        );
    }
    assert!(BattlePortrait::for_kind(CharacterKind::Teacher).is_none());
}

#[test]
fn challenge_leads_with_the_drawn_hand_and_preserves_a_closed_guard() {
    let portrait = |source| {
        BattlePortrait::for_kind(regional(source)).expect("authored challenge pose")
    };
    let mut cue = Gesture {
        shoulder: -0.27,
        look: 0.25,
        shift: -0.023,
        ..Gesture::default()
    };
    let left = portrait("mn_leader_varel");
    let right = portrait("mn_leader_torven");
    assert_eq!(left.lead(), Some(0));
    assert_eq!(right.lead(), Some(1));
    left.direct(&mut cue);
    assert!(cue.shoulder < 0. && cue.look > 0. && cue.shift < 0.);
    right.direct(&mut cue);
    assert!(cue.shoulder > 0. && cue.look < 0. && cue.shift > 0.);

    let point = Challenge { extend: 1., drive: 1., ..Challenge::default() };
    let hands = right.targets(point);
    assert_eq!(hands[0], right.hands[0]);
    assert!(hands[1].z > right.hands[1].z + 0.2);
    for source in ["mn_trail_photographer", "mn_leader_norek", "mn_elite_flint"] {
        let pair = portrait(source);
        assert_eq!(pair.lead(), None);
        assert_eq!(pair.folded(), source == "mn_leader_norek");
        let [a, b] = pair.targets(point);
        if pair.folded() {
            assert_eq!([a, b], pair.hands);
        }
        let start = pair.hands[0] - pair.hands[1];
        assert!((a - b).distance(start) < 1e-6);
    }
}

#[test]
#[ignore = "requires the installed CC0 human rigs"]
fn signature_arms_follow_the_command_while_both_feet_remain_planted() {
    for source in [
        "mn_leader_varel",
        "mn_leader_avrin",
        "mn_leader_norek",
        "mn_elite_flint",
        "mn_rival_reed",
        "mn_trail_photographer",
        "mn_portrait_ice_agent",
        "mn_portrait_ice_enforcer",
        "mn_city_cyclist_f",
    ] {
        let kind = regional(source);
        let rig = open_people::get(crate::npc_appearance::look(kind).base).expect("human rig");
        let idle = HumanIdle::new(rig, kind);
        let gait = HumanLocomotion::for_character(rig, kind);
        let mut pose = rig.nodes.clone();
        let command = Some(TrainerPose::battle(VisualBattleSide::Enemy));
        idle.sample_field(rig, &gait, 0., command, &mut pose);
        let feet = [0, 1].map(|side| gait.sole_contacts(rig, &pose, side));
        let wrists = idle.arms.map(|arm| arm[2]);
        let start = wrists.map(|node| human_locomotion::world(rig, &pose, node).w_axis);
        if source == "mn_leader_varel" {
            assert!(
                start[0].x > 1.0 && start[1].x.abs() < 0.5,
                "whistle and extended arm"
            );
        }
        let mut moved = false;
        for frame in 1..=72 {
            idle.sample_field(rig, &gait, frame as f32 / 30., command, &mut pose);
            for (side, wrist) in wrists.into_iter().enumerate() {
                let now = human_locomotion::world(rig, &pose, wrist).w_axis;
                moved |= now.distance(start[side]) > 0.08;
                for (before, after) in feet[side]
                    .into_iter()
                    .zip(gait.sole_contacts(rig, &pose, side))
                {
                    assert!(
                        before.distance(after) < 0.001,
                        "sliding sole for {source} at {frame}"
                    );
                }
            }
            assert!(
                pose.iter().all(|part| part.rotation.is_normalized()),
                "bad joint for {source}"
            );
        }
        assert!(moved, "missing command for {source}");
    }
}
