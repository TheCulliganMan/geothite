//! Kindlit and Rimepelt both learn Flame Wheel at the evolution level.

use anyhow::Result;
use crystal_core::input::GameButton::{A, B};

use super::super::{VisibleShellController, battle_message_pages};
use super::move_learning_exit;

fn kindlit_at_move_choice() -> Result<VisibleShellController> {
    let mut controller = move_learning_exit::wild_move_reward("KINDLIT", 16, false)?;
    controller.wait_frames(1)?;
    for _ in 0..24 {
        if controller.shell.battle_messages.is_empty()
            && controller.shell.battle_level_stats.is_empty()
        {
            break;
        }
        controller.press(A)?;
    }
    let pending = controller
        .snapshot()?
        .pending_move_learn
        .expect("first offer");
    assert_eq!(pending.species_id, "KINDLIT");
    assert_eq!(pending.learned_move.name, "FLAME_WHEEL");
    controller.press(A)?;
    Ok(controller)
}

#[test]
#[ignore = "requires an external Northstar pack in CRYSTAL_WINONA_TEST_PACK"]
fn kindlit_decline_can_cancel_evolution_before_the_same_move_is_offered_again() -> Result<()> {
    let mut controller = kindlit_at_move_choice()?;
    controller.press(B)?;
    controller.press(A)?;
    let result = controller.shell.battle_messages.front().expect("refusal");
    assert!(result.contains("KINDLIT"), "{result}");
    for _ in battle_message_pages(result) {
        controller.press(A)?;
    }
    let pending = controller
        .snapshot()?
        .pending_move_learn
        .expect("new offer");
    assert_eq!(pending.species_id, "RIMEPELT");
    assert_eq!(pending.learned_move.name, "FLAME_WHEEL");
    let mut messages = controller.shell.battle_messages.iter().map(String::as_str);
    assert_eq!(messages.next(), Some("What? KINDLIT is evolving!"));
    assert_eq!(
        messages.next(),
        Some("Congratulations! KINDLIT evolved into RIMEPELT!")
    );
    assert!(
        messages.any(|page| page.contains("RIMEPELT")),
        "missing evolved offer"
    );

    controller.press(B)?;
    let snapshot = controller.snapshot()?;
    let lead = &snapshot.party.slots[0].pokemon;
    assert_eq!(lead.species.id, "KINDLIT");
    assert_eq!(lead.nickname, "KINDLIT");
    assert!(lead.moves.iter().all(|m| m.name != "FLAME_WHEEL"));
    assert!(snapshot.pending_move_learn.is_none());
    assert!(controller.shell.after_move.is_empty());
    assert_eq!(controller.shell.battle_messages.len(), 1);
    assert_eq!(
        controller.shell.battle_messages[0],
        "Huh? KINDLIT\nstopped evolving!"
    );
    controller.press(A)?;
    assert!(controller.shell.battle_message_scene.is_none());
    Ok(())
}

#[test]
#[ignore = "requires an external Northstar pack in CRYSTAL_WINONA_TEST_PACK"]
fn kindlit_learns_the_move_under_its_original_name_before_evolving() -> Result<()> {
    let mut controller = kindlit_at_move_choice()?;
    controller.press(A)?;
    controller.press(A)?;
    for _ in 0..8 {
        let page = controller
            .shell
            .special_boundary
            .as_ref()
            .expect("move result");
        assert!(controller.shell.battle_messages.is_empty());
        if page.label == "LearnedMoveText" {
            assert!(page.details.join(" ").contains("KINDLIT"));
            break;
        }
        controller.press(A)?;
    }
    controller.press(A)?;
    assert_eq!(
        controller.shell.battle_messages[0],
        "What? KINDLIT is evolving!"
    );
    assert!(controller.snapshot()?.pending_move_learn.is_none());
    Ok(())
}
