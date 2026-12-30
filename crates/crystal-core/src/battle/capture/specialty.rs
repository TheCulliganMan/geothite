//! Conditional catch bonuses for balls sold by Minnesota outfitters.
//! The pack's normal HP, status, storage and random-roll rules still apply.

use serde::{Deserialize, Serialize};

use super::{CaptureAttemptContext, CaptureBallRule};
use crate::models::Pokemon;
use crate::state::{GameState, OverworldMemory};
use crate::world::encounters::TimeOfDay;
use crate::world::movement::MovementMode;

/// Facts that cannot be inferred from the two active battlers alone.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureConditions {
    /// Completed battle turns, with zero before the first action.
    pub elapsed: u32,
    pub caught_before: bool,
    pub dark: bool,
    pub surfing: bool,
}

impl CaptureConditions {
    /// Read the state before consuming the ball or registering the catch. A
    /// static encounter uses its origin map, even if a script changed rooms.
    pub fn at_throw(state: &GameState, enemy: &Pokemon, environment: Option<&str>) -> Self {
        let dark = match environment {
            Some("CAVE") => true,
            Some("INDOOR" | "GATE") => false,
            _ => state.time.time_of_day == TimeOfDay::Night,
        };
        Self {
            elapsed: state
                .script_runtime
                .active_battle_combat
                .as_ref()
                .map_or(0, |c| c.turn),
            caught_before: state.pokedex.has_caught(&enemy.species.id),
            dark,
            surfing: matches!(
                state.overworld,
                OverworldMemory::Active {
                    mode: MovementMode::Surf | MovementMode::SurfPika,
                    ..
                }
            ),
        }
    }
}

/// Definitions for the shop, Pack and throw presentation. A pack still needs
/// to register the item and its rule before the battle engine accepts a throw.
#[derive(Clone, Copy, Debug)]
pub struct SpecialtyBall {
    pub id: &'static str,
    pub max_bonus: (u16, u16),
    pub description: &'static str,
}

/// Maximum catch bonuses as exact ratios and their in-game explanations.
pub const SPECIALTY_BALLS: [SpecialtyBall; 7] = [
    SpecialtyBall {
        id: "QUICK_BALL",
        max_bonus: (5, 1),
        description: "5x on the first\nturn of battle.",
    },
    SpecialtyBall {
        id: "TIMER_BALL",
        max_bonus: (4, 1),
        description: "Grows each turn.\n4x after 10 turns.",
    },
    SpecialtyBall {
        id: "NET_BALL",
        max_bonus: (7, 2),
        description: "3.5x on WATER\nor BUG types.",
    },
    SpecialtyBall {
        id: "DIVE_BALL",
        max_bonus: (7, 2),
        description: "3.5x when fishing\nor on the water.",
    },
    SpecialtyBall {
        id: "DUSK_BALL",
        max_bonus: (3, 1),
        description: "3x in caves or\noutdoors at night.",
    },
    SpecialtyBall {
        id: "REPEAT_BALL",
        max_bonus: (7, 2),
        description: "3.5x on species\ncaught before.",
    },
    SpecialtyBall {
        id: "DREAM_BALL",
        max_bonus: (4, 1),
        description: "4x if the target\nis asleep.",
    },
];

/// Return the registered bonus or an ordinary throw when the condition fails.
pub(super) fn multiplier(
    ball: &str,
    rule: &CaptureBallRule,
    enemy: &Pokemon,
    context: &CaptureAttemptContext,
) -> (u16, u16) {
    let conditions = context.conditions;
    let boosted = match ball {
        "QUICK_BALL" => conditions.elapsed == 0,
        "TIMER_BALL" => {
            // The modern step is 1229/4096 per complete turn. Compare the
            // rational numbers before rounding or multiplying the catch rate.
            let ticks = 4096 + 1229 * conditions.elapsed.min(10);
            if ticks * u32::from(rule.multiplier_denominator)
                < 4096 * u32::from(rule.multiplier_numerator)
            {
                return (ticks as u16, 4096);
            }
            true
        }
        "NET_BALL" => [enemy.species.type1.as_str(), enemy.species.type2.as_str()]
            .into_iter()
            .any(|kind| matches!(kind, "WATER" | "BUG")),
        "DIVE_BALL" => conditions.surfing || context.battle_type == "BATTLETYPE_FISH",
        "DUSK_BALL" => conditions.dark,
        "REPEAT_BALL" => conditions.caught_before,
        "DREAM_BALL" => enemy.status.as_deref() == Some("SLEEP"),
        _ => true,
    };
    if boosted {
        (rule.multiplier_numerator, rule.multiplier_denominator)
    } else {
        (1, 1)
    }
}
