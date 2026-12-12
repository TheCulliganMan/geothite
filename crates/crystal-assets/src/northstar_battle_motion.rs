//! Northstar actor choreography. A background command moves the battler without
//! consuming object slots or shifting creation IDs in the existing script.

use anyhow::{Context, Result, ensure};
use crystal_core::battle::damage::MoveCategory;

use crate::GameDataSet;

/// Give each original move a gesture, keeping cue times and branch targets.
/// The regional moves have their own fully choreographed object programs.
pub(crate) fn install(data: &mut GameDataSet) -> Result<()> {
    for (id, mov) in &data.moves {
        if mov.source_index > 251 {
            continue;
        }
        let label = data
            .battle_animation_table
            .get(usize::from(mov.source_index))
            .context("missing animation slot")?;
        let program = data
            .battle_animations
            .get_mut(label)
            .context("missing move script")?;
        let category = data
            .type_categories
            .moves
            .get(id)
            .context("missing move category")?;
        let (gesture, duration) = gesture(id, *category);
        let strength = match mov.power {
            0..=1 => 3,
            2..=50 => 2,
            51..=85 => 3,
            _ => 4,
        };
        if id == "MIRROR_MOVE" {
            // This entry originally returned immediately. Two reflections close
            // on the user and meet in a glint before the copied attack plays.
            ensure!(
                program.as_slice() == ["anim_ret"],
                "unexpected Mirror Move program"
            );
            program.clear();
            for gap in [18, 12, 6] {
                program.extend([
                    format!(
                        "anim_obj BATTLE_ANIM_OBJ_MN_IMPORT_SHARD, {}, 84, 0",
                        52 - gap
                    ),
                    format!(
                        "anim_obj BATTLE_ANIM_OBJ_MN_IMPORT_SHARD, {}, 84, 0",
                        52 + gap
                    ),
                    "anim_wait 3".into(),
                    "anim_clearobjs".into(),
                ]);
            }
            program.extend([
                "anim_obj BATTLE_ANIM_OBJ_MN_GLINT, 52, 84, 0".into(),
                "anim_wait 5".into(),
                "anim_clearobjs".into(),
                "anim_ret".into(),
            ]);
        }
        program.insert(
            0,
            format!("anim_bgeffect BATTLE_BG_EFFECT_NORTHSTAR_{gesture}, {duration}, BG_EFFECT_USER, {strength}"),
        );
    }
    Ok(())
}

fn gesture(id: &str, category: MoveCategory) -> (&'static str, u8) {
    match id {
        // These moves already have a full horizontal lunge or disappearing act.
        // A short vertical push complements it without doubling the travel.
        "TACKLE" | "BODY_SLAM" | "HEADBUTT" | "TAKE_DOWN" | "DOUBLE_EDGE" | "THIEF"
        | "QUICK_ATTACK" | "EXTREMESPEED" | "VITAL_THROW" | "FLY" | "DIG" | "TELEPORT"
        | "FAINT_ATTACK" | "SUBSTITUTE" | "ROLLOUT" | "RAPID_SPIN" => ("PUSH", 12),
        "HI_JUMP_KICK" | "JUMP_KICK" | "DOUBLE_KICK" | "TRIPLE_KICK" | "MEGA_KICK" | "STOMP"
        | "FURY_SWIPES" | "SLASH" | "AEROBLAST" | "WING_ATTACK" | "DRILL_PECK" | "PECK"
        | "SKY_ATTACK" | "FLAIL" | "SPLASH" => ("ARC", 18),
        "EARTHQUAKE" | "MAGNITUDE" | "FISSURE" | "ROCK_SLIDE" | "ROCK_THROW" | "BELLY_DRUM"
        | "HORN_DRILL" | "SELFDESTRUCT" | "EXPLOSION" => ("STAMP", 20),
        "HARDEN" | "BARRIER" | "REFLECT" | "LIGHT_SCREEN" | "PROTECT" | "DETECT" | "ENDURE"
        | "DEFENSE_CURL" | "WITHDRAW" | "ACID_ARMOR" | "COUNTER" | "MIRROR_COAT" | "SAFEGUARD"
        | "BIDE" => ("BRACE", 18),
        "SING" | "ROAR" | "GROWL" | "SCREECH" | "SUPERSONIC" | "PERISH_SONG" | "SNORE"
        | "HEAL_BELL" | "SLEEP_TALK" | "ENCORE" => ("CALL", 24),
        "REST" | "MORNING_SUN" | "MOONLIGHT" | "RECOVER" | "SOFTBOILED" | "MILK_DRINK"
        | "SYNTHESIS" | "GROWTH" | "MEDITATE" | "FOCUS_ENERGY" | "AMNESIA" | "SUNNY_DAY"
        | "RAIN_DANCE" | "SANDSTORM" | "MIST" | "HAZE" => ("RISE", 26),
        "ABSORB" | "MEGA_DRAIN" | "GIGA_DRAIN" | "DREAM_EATER" | "LEECH_LIFE" | "LEECH_SEED"
        | "PAIN_SPLIT" | "PSYCH_UP" | "MIMIC" | "MIRROR_MOVE" => ("DRAW", 18),
        _ => match category {
            MoveCategory::Physical => ("STRIKE", 14),
            MoveCategory::Special => ("CAST", 18),
            MoveCategory::Status => ("SWAY", 20),
        },
    }
}
