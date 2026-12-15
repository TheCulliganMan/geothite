//! Presentation cues for a resolved double turn. All slot numbers use the
//! orientation at command entry, independent of temporary target swaps.

use crate::battle::turn::{self, BattleAction, BattleCombatState, BattleEvent, BattleSide};
use crate::models::Move;

use super::round::positions;
use super::{DoubleTarget, MoveTargets, PartnerAppearance, Position, pair_mut};

/// One half-open span of narration and the field immediately before and after it.
/// Slots 0 and 1 are the player's battlers, 2 and 3 the opposing battlers.
/// Each index belongs to its own team's party. HP never interpolates between
/// different occupants. A send-out has a separate cue from a preceding faint.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DoubleScene {
    pub start: usize,
    pub end: usize,
    pub before_indices: [usize; 4],
    pub before_hp: [u16; 4],
    pub indices: [usize; 4],
    pub hp: [u16; 4],
    /// Battle forms at this boundary. A later switch or a broken substitute
    /// must not change pictures in an earlier action.
    pub appearance: [Option<PartnerAppearance>; 4],
    pub status: [Option<String>; 4],
    /// The acting field slot, including when the action was prevented.
    pub actor: Option<usize>,
    /// The actual executed move and type, including calls and replacements.
    pub move_id: Option<String>,
    pub move_type: Option<String>,
    /// Affected field positions in execution order, even on a miss or Protect.
    pub targets: Vec<usize>,
    /// Newly entering positions. Their outgoing occupants use before_indices.
    pub send_out: Vec<usize>,
    /// Positions leaving the field after the preceding HP change.
    pub fainted: Vec<usize>,
}

/// Retain the original save layout. Only the compact field snapshots ever
/// crossed the wire, and the assets layer drains them before a normal save.
pub(super) mod wire {
    use serde::{Deserialize, Deserializer, Serializer};

    use super::DoubleScene;

    pub(in crate::battle::turn::doubles) fn serialize<S: Serializer>(
        scenes: &[DoubleScene],
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(
            scenes
                .iter()
                .map(|scene| (scene.end, scene.indices, scene.hp)),
        )
    }

    pub(in crate::battle::turn::doubles) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<DoubleScene>, D::Error> {
        let saved = Vec::<(usize, [usize; 4], [u16; 4])>::deserialize(deserializer)?;
        let mut scenes = Vec::with_capacity(saved.len());
        let mut start = 0;
        for (end, indices, hp) in saved {
            scenes.push(DoubleScene {
                start,
                end,
                indices,
                hp,
                before_indices: indices,
                before_hp: hp,
                ..DoubleScene::default()
            });
            start = end;
        }
        Ok(scenes)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Field {
    pub(super) indices: [usize; 4],
    pub(super) hp: [u16; 4],
}

impl Field {
    pub(super) fn capture(state: &BattleCombatState) -> Self {
        let mut field = Self {
            indices: [0; 4],
            hp: [0; 4],
        };
        for pos in positions() {
            field.indices[pos.slot()] = pos.index(state);
            field.hp[pos.slot()] = pos.pokemon(state).hp;
        }
        field
    }

    fn through(self, after: Self) -> DoubleScene {
        DoubleScene {
            before_indices: self.indices,
            before_hp: self.hp,
            indices: after.indices,
            hp: after.hp,
            ..DoubleScene::default()
        }
    }
}

impl DoubleScene {
    fn finish(mut self, state: &mut BattleCombatState, end: usize) {
        for pos in positions() {
            let i = pos.slot();
            if self.indices[i] != pos.index(state) {
                continue;
            }
            self.status[i].clone_from(&pos.pokemon(state).status);
            self.appearance[i] = if pos.partner {
                state.partner_appearance(pos.side)
            } else {
                let (transform, substitute_hp, airborne) = match pos.side {
                    BattleSide::Player => (
                        &state.player_transform,
                        state.player_substitute_hp,
                        &state.player_airborne_move,
                    ),
                    BattleSide::Enemy => (
                        &state.enemy_transform,
                        state.enemy_substitute_hp,
                        &state.enemy_airborne_move,
                    ),
                };
                Some(PartnerAppearance {
                    party_index: self.indices[i],
                    transform: transform.as_ref().map(|t| (t.species.id.clone(), t.dvs)),
                    substitute_hp,
                    semi_invulnerable: airborne.is_some(),
                })
            };
        }
        let pair = pair_mut(state);
        self.start = pair.scenes.last().map_or(0, |previous| previous.end);
        self.end = end;
        if self.start < self.end {
            pair.scenes.push(self);
        }
    }

    fn line(self, state: &mut BattleCombatState, text: String) {
        let pair = pair_mut(state);
        pair.narration.push(text);
        let end = pair.narration.len();
        self.finish(state, end);
    }
}

/// The interpreter can invoke a second move (e.g. Sleep Talk). Keep a cue
/// for each invocation, and use the effective targets chosen by the VM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Invocation {
    start: usize,
    id: String,
    kind: String,
    targets: Vec<usize>,
}

pub(super) fn begin_move(
    state: &mut BattleCombatState,
    side: BattleSide,
    data: &Move,
    range: MoveTargets,
    allied: bool,
    both: bool,
    events: &[BattleEvent],
) {
    let charging = (turn::direct_airborne_effect(data)
        && turn::airborne_move_state(state, side).is_none())
        || (turn::direct_charge_effect(data)
            && turn::charging_move_state(state, side).is_none()
            && !turn::charge_move_skips_charge(state, data));
    let pair = pair_mut(state);
    let [actor, first, second, ally] = pair.context.slots;
    let mut targets = Vec::with_capacity(4);
    if charging {
        targets.push(actor);
    } else {
        match range {
            MoveTargets::Selected if pair.context.target == DoubleTarget::Partner => {
                if allied {
                    targets.push(ally);
                }
            }
            MoveTargets::Selected => targets.push(first),
            MoveTargets::AllOpponents | MoveTargets::Others => {
                targets.push(first);
                if both {
                    targets.push(second);
                }
                if allied && range == MoveTargets::Others {
                    targets.push(ally);
                }
            }
            MoveTargets::Automatic => match data.effect.as_str() {
                "COUNTER" | "MIRROR_COAT" | "RAMPAGE" => targets.push(first),
                "BIDE"
                    if events
                        .iter()
                        .any(|event| matches!(event, BattleEvent::BideUnleashed { .. })) =>
                {
                    targets.push(first);
                }
                "SPIKES" => {
                    targets.push(first);
                    if both {
                        targets.push(second);
                    }
                }
                "PERISH_SONG" | "RESET_STATS" | "RAIN_DANCE" | "SANDSTORM" | "SUNNY_DAY" => {
                    targets.extend([actor, first]);
                    if allied {
                        targets.push(ally);
                    }
                    if both {
                        targets.push(second);
                    }
                }
                "REFLECT" | "LIGHT_SCREEN" | "SAFEGUARD" | "MIST" | "HEAL_BELL" => {
                    targets.push(actor);
                    if allied {
                        targets.push(ally);
                    }
                }
                _ if data.name == "STRUGGLE" || data.name == "UPROAR" => targets.push(first),
                _ => targets.push(actor),
            },
        }
    }
    pair.context.moves.push(Invocation {
        start: pair.narration.len(),
        id: data.name.clone(),
        kind: data.move_type.clone(),
        targets,
    });
}

pub(super) fn action(
    state: &mut BattleCombatState,
    before: Field,
    actor: Position,
    action: &BattleAction,
    moves: Vec<Invocation>,
    events: &[BattleEvent],
) {
    let after = Field::capture(state);
    let end = pair_mut(state).narration.len();
    // A switch has its own text and image. Baton Pass and Roar still show
    // the original user and target for their move animations.
    let mut impact = after;
    for i in 0..4 {
        if before.indices[i] != after.indices[i] {
            impact.indices[i] = before.indices[i];
            impact.hp[i] = before.hp[i];
        }
    }
    if moves.is_empty() {
        let mut scene = before.through(impact);
        scene.actor = Some(actor.slot());
        if let BattleAction::PartyItem { party_index, .. } = action {
            if let Some(i) = before.indices[..2]
                .iter()
                .position(|index| index == party_index)
            {
                scene.targets.push(i);
            }
        } else if matches!(action, BattleAction::Item { .. })
            || events
                .iter()
                .any(|event| matches!(event, BattleEvent::ConfusionSelfDamage { .. }))
        {
            scene.targets.push(actor.slot());
        }
        scene.finish(state, end);
    }
    let mut moves = moves.into_iter().peekable();
    while let Some(call) = moves.next() {
        let next = moves.peek();
        let mut scene = before.through(if next.is_some() { before } else { impact });
        scene.actor = Some(actor.slot());
        let resolved_type = events.iter().find_map(|event| match event {
            BattleEvent::HiddenPowerResolved {
                move_type,
                move_name,
                ..
            } if *move_name == call.id => Some(move_type.clone()),
            _ => None,
        });
        scene.move_type = Some(resolved_type.unwrap_or(call.kind));
        scene.move_id = Some(call.id);
        scene.targets = call.targets;
        scene.finish(state, next.map_or(end, |following| following.start));
    }
    for position in positions() {
        let i = position.slot();
        if before.indices[i] != after.indices[i] {
            send_out(state, position, impact);
            impact.indices[i] = after.indices[i];
            impact.hp[i] = after.hp[i];
        }
    }
}

pub(super) fn send_out(state: &mut BattleCombatState, position: Position, before: Field) {
    let i = position.slot();
    let mut after = before;
    after.indices[i] = position.index(state);
    after.hp[i] = position.pokemon(state).hp;
    let mut scene = before.through(after);
    scene.send_out.push(i);
    let name = &position.pokemon(state).nickname;
    let line = match position.side {
        BattleSide::Player => format!("Go, {name}!"),
        BattleSide::Enemy => format!("Foe sent out {name}!"),
    };
    scene.line(state, line);
}

pub(super) fn faint(state: &mut BattleCombatState, position: Position) {
    let field = Field::capture(state);
    let mut scene = field.through(field);
    scene.fainted.push(position.slot());
    let line = format!("{} fainted!", position.pokemon(state).nickname);
    scene.line(state, line);
}

pub(super) fn delayed(
    state: &mut BattleCombatState,
    before: Field,
    source: Position,
    target: Position,
    data: &Move,
) {
    let mut scene = before.through(Field::capture(state));
    scene.actor = Some(source.slot());
    scene.targets.push(target.slot());
    scene.move_id = Some(data.name.clone());
    scene.move_type = Some(data.move_type.clone());
    let line = format!(
        "{} struck {}!",
        data.name.replace('_', " "),
        target.pokemon(state).nickname
    );
    scene.line(state, line);
}

pub(super) fn residual(state: &mut BattleCombatState, mut before: Field) {
    for position in positions() {
        let i = position.slot();
        let mon = position.pokemon(state);
        if mon.hp == before.hp[i] {
            continue;
        }
        let difference = mon.hp.abs_diff(before.hp[i]);
        let verb = if mon.hp > before.hp[i] {
            "regained"
        } else {
            "lost"
        };
        let line = format!("{} {verb} {difference} HP!", mon.nickname);
        let mut after = before;
        after.hp[i] = mon.hp;
        let mut scene = before.through(after);
        scene.targets.push(i);
        scene.line(state, line);
        before = after;
    }
}
