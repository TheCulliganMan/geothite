//! New Game to the Care Badge using earned partners and production input only.
#[path = "earned_driver_trace.rs"]
mod driver_trace;
#[path = "earned_evolution_dex.rs"]
mod evolution_dex;
#[path = "earned_league_choices.rs"]
mod league_choices;
#[path = "earned_learning_coverage.rs"]
mod learning_coverage;
#[path = "earned_mine_choices.rs"]
mod mine_choices;
#[path = "rochester_training_return.rs"]
mod training_return;

use crystal_core::battle::damage::{calculate_type_effectiveness_multiplier, is_physical_move};
use crystal_core::battle::stats::apply_stage;
use crystal_core::battle::turn::move_priority;
use crystal_core::input::GameButton;
use crystal_core::models::Pokemon;
use crystal_core::models::pokemon::Stat;
use crystal_runtime::{CrystalRuntime, RuntimeBattleKind, RuntimeShellSnapshot};

use super::super::{VisibleShellController, VisibleTmHmDecision, carried_battle_non_ball_item_ids};
use super::authored_route_fixture::indoor_walk;
use super::northstar_earned_gyms;
use super::rochester::{delivery, flee, gym_front, trail, try_trail_with};
use super::winona::{at, continue_in_place, continued, finish, press, travel};

/// A read-only attack preference, not an engine turn or RNG preview.
/// Account for physical/special stats, STAB and types so Leer is followed by a
/// physical attack rather than blindly preferring the largest printed power.
pub(super) fn best_attack(
    r: &CrystalRuntime,
    b: &crystal_runtime::RuntimeBattleSnapshot,
    p: &Pokemon,
) -> usize {
    let mut types = vec![b.enemy_pokemon.species.type1.clone()];
    if b.enemy_pokemon.species.type2 != types[0] {
        types.push(b.enemy_pokemon.species.type2.clone());
    }
    b.player_moves
        .iter()
        .enumerate()
        .filter(|(_, m)| {
            m.current_pp > 0
                && b.player_disabled_move.as_deref() != Some(m.name.as_str())
                && r.data().moves[&m.name].power > 0
        })
        .max_by_key(|(_, learned)| {
            let m = &r.data().moves[&learned.name];
            let physical =
                is_physical_move(&r.data().type_categories, m).expect("native move category");
            let (attack, defense, a, d) = if physical {
                (
                    p.attack,
                    b.enemy_pokemon.defense,
                    Stat::Attack,
                    Stat::Defense,
                )
            } else {
                (
                    p.special_attack,
                    b.enemy_pokemon.special_defense,
                    Stat::SpecialAttack,
                    Stat::SpecialDefense,
                )
            };
            let attack = apply_stage(&r.data().battle_stat_multipliers, attack, p.stat_boosts[&a])
                .expect("native attack stage");
            let defense = apply_stage(
                &r.data().battle_stat_multipliers,
                defense,
                b.enemy_pokemon.stat_boosts[&d],
            )
            .expect("native defense stage");
            let effect = calculate_type_effectiveness_multiplier(
                &r.data().type_effectiveness,
                &m.move_type,
                &types,
            )
            .expect("known visible opponent types");
            let stab = if m.move_type == p.species.type1 || m.move_type == p.species.type2 {
                3_u64
            } else {
                2
            };
            let damage_score = u64::from(m.power)
                * u64::from(attack)
                * u64::from(effect.numerator)
                * stab
                * u64::from(m.accuracy.max(1))
                * 100
                / (u64::from(defense).max(1) * u64::from(effect.denominator));
            // Finish a visibly low opponent before a faster reply. This reads
            // the move's authored priority, without executing or previewing a turn.
            let priority_finish = b.enemy_pokemon.hp * 4 <= b.enemy_pokemon.max_hp
                && effect.numerator > 0
                && move_priority(m, &r.data().move_priorities).expect("authored move priority")
                    > r.data().move_priorities.base_priority;
            (priority_finish, damage_score)
        })
        .map(|(i, _)| i)
        .expect("earned damaging move with PP")
}

fn spent_move_pp(before: &RuntimeShellSnapshot, after: &RuntimeShellSnapshot) -> bool {
    after.party.slots.iter().any(|slot| {
        before.party.slots.iter().any(|old| {
            old.index == slot.index
                && slot.pokemon.moves.iter().any(|m| {
                    old.pokemon
                        .moves
                        .iter()
                        .any(|om| om.name == m.name && m.current_pp < om.current_pp)
                })
        })
    })
}

fn event(c: &VisibleShellController, name: &str) -> bool {
    c.shell
        .shell
        .session()
        .state()
        .flags
        .is_event_flag_set(name)
        .expect("journey event")
}

fn battle(c: &mut VisibleShellController, r: &CrystalRuntime, id: &str, win: &str) {
    assert!(try_battle(c, r, id, win), "{id}: actual victory required");
}

pub(super) fn try_battle(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    id: &str,
    win: &str,
) -> bool {
    play_battle(c, r, id, Victory::Event(win), None, true)
}

/// Train the chosen lead through ordinary battles and carried-partner switches.
/// The battle engine determines participation and awards all experience.
pub(super) fn train_wild(c: &mut VisibleShellController, r: &CrystalRuntime) -> bool {
    play_battle(c, r, "WILD", Victory::Wild, None, true)
}

/// Train an already suitable lead without an automatic higher-level switch.
/// Ordinary forced switches and authoritative experience awards still apply.
pub(super) fn train_wild_with_lead(c: &mut VisibleShellController, r: &CrystalRuntime) -> bool {
    play_battle(c, r, "WILD", Victory::Wild, None, false)
}

enum Victory<'a> {
    Event(&'a str),
    League(u8),
    Wild,
}

pub(super) fn try_league_battle(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    id: &str,
    completed: u8,
) -> bool {
    play_battle(c, r, id, Victory::League(completed), None, false)
}

/// Attempt an ordinary wild capture, weakening it with a carried basic move
/// when available, then throwing actual purchased balls.
/// Returns whether the native capture actually adds a party member.
pub(super) fn try_recruit(c: &mut VisibleShellController, r: &CrystalRuntime) -> bool {
    recruit_with_ball(c, r, None, false)
}

/// Throw a carried ball immediately when an ordinary attack would risk
/// knocking out a much weaker wild partner.
pub(super) fn try_recruit_without_weakening(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
) -> bool {
    recruit_with_ball(c, r, None, true)
}

/// Attempt capture using an explicitly chosen carried ball, including Master Ball.
/// Selection and consumption still use the native PACK menu and battle engine.
pub(super) fn try_recruit_with_ball(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    ball: &str,
) -> bool {
    recruit_with_ball(c, r, Some(ball), false)
}

#[derive(Clone, Copy)]
struct Recruitment<'a> {
    ball: Option<&'a str>,
    throw_immediately: bool,
}

fn recruit_with_ball(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    ball: Option<&str>,
    throw_immediately: bool,
) -> bool {
    let before = c.snapshot().expect("wild recruitment");
    assert!(before.party.slots.len() < 6);
    assert!(matches!(
        before.battle.as_ref().expect("encounter to recruit").kind,
        RuntimeBattleKind::Wild { .. } | RuntimeBattleKind::StaticWild { .. }
    ));
    assert!(before.bag.balls.iter().any(|b| b.quantity > 0));
    if let Some(item_id) = ball {
        assert!(
            before
                .bag
                .balls
                .iter()
                .any(|item| item.item_id == item_id && item.quantity > 0),
            "explicit capture ball must already be carried: {item_id}"
        );
    }
    let _ = play_battle(
        c,
        r,
        "WILD",
        Victory::Wild,
        Some(Recruitment {
            ball,
            throw_immediately,
        }),
        false,
    );
    c.snapshot()
        .expect("actual recruitment outcome")
        .party
        .slots
        .len()
        > before.party.slots.len()
}

fn definition_safe_for_capture(
    r: &CrystalRuntime,
    move_id: &str,
    player: &Pokemon,
    enemy: &Pokemon,
) -> bool {
    let definition = &r.data().moves[move_id];
    if definition.power == 0
        || definition.power > 100
        || u16::from(player.level) > u16::from(enemy.level) * 5 / 4
    {
        return false;
    }
    let multiplier = calculate_type_effectiveness_multiplier(
        &r.data().type_effectiveness,
        &definition.move_type,
        &[enemy.species.type1.clone(), enemy.species.type2.clone()],
    )
    .expect("capture type effectiveness");
    multiplier.numerator > 0
        && (definition.power <= 50 || multiplier.numerator * 2 <= multiplier.denominator)
}

fn play_battle(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    id: &str,
    victory: Victory<'_>,
    recruitment: Option<Recruitment<'_>>,
    allow_training_switch: bool,
) -> bool {
    let initial = c.snapshot().expect("before earned battle");
    let recruit = recruitment.is_some();
    let requested_ball = recruitment.and_then(|options| options.ball);
    let mine = matches!(
        id,
        "MN_LODE_FOREMAN" | "MN_REED_MINE" | "MN_LODE_CHIEF" | "MN_REED_BOUNDARY"
    ) || id.starts_with("MN_LODE_ARC_")
        || id.starts_with("MN_ICE_HQ_");
    let mut saw_battle = false;
    let mut spent_pp = false;
    let mut executed_move = false;
    let mut lowered_accuracy = false;
    let mut switched_since_attack = false;
    let mut last_league_enemy = None;
    let mut traced_turn = None;
    let capture = id == "WILD" && (initial.party.slots.len() < 2 || recruit);
    let initial_balls: u32 = initial
        .bag
        .balls
        .iter()
        .map(|b| u32::from(b.quantity))
        .sum();
    for step in 0..1024 {
        let s = c.snapshot().expect("earned battle");
        spent_pp |= spent_move_pp(&initial, &s);
        if let Some(battle) = &s.battle {
            // A learned move can replace the spent slot before the party view
            // updates. The native turn still records the move that executed.
            executed_move |= battle.player_turns_taken > 0 && battle.player_last_move.is_some();
        }
        if let Some(button) = learning_button(c, r) {
            press(c, button);
            continue;
        }
        if let Some(choice) = &c.shell.pending_name_choice {
            if choice.nickname_pages.len() > 1 {
                press(c, GameButton::A);
            } else {
                press(c, GameButton::Down);
                press(c, GameButton::A);
            }
            continue;
        }
        if c.shell.pokedex_menu_open {
            press(c, GameButton::A);
            continue;
        }
        if let Some(b) = &s.battle {
            saw_battle = true;
            lowered_accuracy |= b.enemy_pokemon.stat_boosts[&Stat::Accuracy] < 0;
            let potions = c
                .shell
                .shell
                .session()
                .state()
                .bag
                .quantity(&r.data().items["POTION"]);
            if (matches!(
                id,
                "MN_GYM_1"
                    | "MN_GYM_2"
                    | "MN_ICE_ENFORCER"
                    | "MN_GYM_5"
                    | "MN_GYM_6"
                    | "MN_LODE_FOREMAN"
            ) || matches!(&victory, Victory::League(_)))
                && traced_turn != Some(b.player_turns_taken)
            {
                traced_turn = Some(b.player_turns_taken);
                eprintln!(
                    "leader turn {} {:?}: player {} enemy {} stage {:?}, potions {}, super potions {}",
                    b.player_turns_taken,
                    b.enemy_pokemon.species.id,
                    s.party.slots[b.active_player_party_index.unwrap_or(0)]
                        .pokemon
                        .hp,
                    b.enemy_pokemon.hp,
                    b.enemy_pokemon.stat_boosts,
                    potions,
                    c.shell
                        .shell
                        .session()
                        .state()
                        .bag
                        .quantity(&r.data().items["SUPER_POTION"])
                );
            }
            if id == "WILD" {
                assert!(matches!(
                    b.kind,
                    RuntimeBattleKind::Wild { .. } | RuntimeBattleKind::StaticWild { .. }
                ));
            } else {
                assert!(
                    matches!(&b.kind, RuntimeBattleKind::Trainer { trainer_id, .. } if trainer_id == id)
                );
            }
        } else if saw_battle {
            break;
        }
        let b = s.battle.as_ref();
        let active = b.and_then(|b| b.active_player_party_index).unwrap_or(0);
        let p = &s.party.slots[active].pokemon;
        let prairie_sand =
            id == "MN_GYM_2" && std::env::var_os("CRYSTAL_PRAIRIE_SAND_STRATEGY").is_some();
        let league = matches!(&victory, Victory::League(_));
        let react_to_enemy_change = league || id == "MN_ICE_ENFORCER" || id.starts_with("MN_R13_T");
        let sleep_talk = league
            && p.status.as_deref() == Some("SLEEP")
            && b.is_some_and(|battle| {
                battle.player_moves.iter().any(|m| {
                    m.name == "SLEEP_TALK"
                        && m.current_pp > 0
                        && battle.player_disabled_move.as_deref() != Some("SLEEP_TALK")
                })
            });
        let status_cure = (p.status.as_deref() == Some("SLEEP")
            && !sleep_talk
            && c.shell
                .shell
                .session()
                .state()
                .bag
                .quantity(&r.data().items["AWAKENING"])
                > 0)
        .then_some("AWAKENING");
        let status_cure = status_cure.or_else(|| {
            (league && p.status.is_some() && !sleep_talk)
                .then(|| {
                    ["FULL_RESTORE", "FULL_HEAL"].into_iter().find(|id| {
                        c.shell
                            .shell
                            .session()
                            .state()
                            .bag
                            .quantity(&r.data().items[*id])
                            > 0
                    })
                })
                .flatten()
        });
        let healing_item = status_cure.or_else(|| {
            (p.hp > 0 && p.hp * 2 < p.max_hp)
                .then(|| {
                    let choices: &[&str] = if league {
                        &[
                            "FULL_RESTORE",
                            "MAX_POTION",
                            "HYPER_POTION",
                            "SUPER_POTION",
                            "POTION",
                        ]
                    } else {
                        &["HYPER_POTION", "SUPER_POTION", "POTION"]
                    };
                    choices.iter().copied().find(|id| {
                        c.shell
                            .shell
                            .session()
                            .state()
                            .bag
                            .quantity(&r.data().items[*id])
                            > 0
                    })
                })
                .flatten()
        });
        let heal = healing_item.is_some();
        let switch_training = allow_training_switch
            && id == "WILD"
            && active == 0
            && s.party.slots.iter().any(|partner| {
                partner.index != active
                    && partner.pokemon.hp > 0
                    && partner.pokemon.level >= p.level + 2
            });
        let weak_attack = b.and_then(|battle| {
            battle
                .player_moves
                .iter()
                .enumerate()
                .filter(|(_, learned)| {
                    learned.current_pp > 0
                        && battle.player_disabled_move.as_deref() != Some(learned.name.as_str())
                        && (matches!(
                            learned.name.as_str(),
                            "TACKLE"
                                | "SCRATCH"
                                | "POUND"
                                | "ABSORB"
                                | "EMBER"
                                | "WATER_GUN"
                                | "PECK"
                                | "QUICK_ATTACK"
                                | "MUD_SLAP"
                        ) || (recruit
                            && battle
                                .enemy_pokemon
                                .species
                                .tmhm_learnset
                                .iter()
                                .any(|m| m == "FLY")
                            && definition_safe_for_capture(
                                r,
                                &learned.name,
                                p,
                                &battle.enemy_pokemon,
                            )))
                        && calculate_type_effectiveness_multiplier(
                            &r.data().type_effectiveness,
                            &r.data().moves[&learned.name].move_type,
                            &[
                                battle.enemy_pokemon.species.type1.clone(),
                                battle.enemy_pokemon.species.type2.clone(),
                            ],
                        )
                        .expect("visible wild opponent types")
                        .numerator
                            > 0
                })
                .min_by_key(|(_, learned)| r.data().moves[&learned.name].power)
                .map(|(index, _)| index)
        });
        let capture_ball = if let Some(item_id) = requested_ball {
            s.bag
                .balls
                .iter()
                .position(|ball| ball.item_id == item_id && ball.quantity > 0)
        } else {
            ["ULTRA_BALL", "GREAT_BALL", "POKE_BALL"]
                .into_iter()
                .find_map(|item_id| {
                    s.bag
                        .balls
                        .iter()
                        .position(|ball| ball.item_id == item_id && ball.quantity > 0)
                })
        };
        // Explicit recruitment may retreat; an exhausted or unsafe capture
        // attempt must not turn into an automatic fight to a full-party loss.
        let retreat =
            recruit && !heal && (capture_ball.is_none() || (p.hp > 0 && p.hp * 3 < p.max_hp));
        let catch = !heal
            && !retreat
            && capture
            && (recruitment.is_some_and(|options| options.throw_immediately)
                || requested_ball == Some("MASTER_BALL")
                || weak_attack.is_none()
                || b.is_some_and(|b| {
                    if recruit {
                        b.enemy_pokemon.hp < b.enemy_pokemon.max_hp
                    } else {
                        b.enemy_pokemon.hp * 2 <= b.enemy_pokemon.max_hp
                    }
                }))
            && capture_ball.is_some();
        let change_prompt = s.ui.menu.as_ref().is_some_and(|m| {
            m.layout
                .vertical_menus
                .iter()
                .flat_map(|m| &m.options)
                .any(|o| o.contains("change <PKMN>"))
        });
        // The enforcer's mixed team also requires defensive matchups: selecting
        // a strong attack alone can strand a frail partner in repeated healing.
        let prairie_switch = prairie_sand
            && p.species.id == "NIBBIN"
            && b.is_some_and(|battle| {
                battle.enemy_pokemon.species.id != "CASTOROCK"
                    || battle.enemy_pokemon.stat_boosts[&Stat::Accuracy] <= -2
            });
        let can_damage_current_enemy = b.is_some_and(|battle| {
            let enemy_types =
                if battle.enemy_pokemon.species.type1 == battle.enemy_pokemon.species.type2 {
                    vec![battle.enemy_pokemon.species.type1.clone()]
                } else {
                    vec![
                        battle.enemy_pokemon.species.type1.clone(),
                        battle.enemy_pokemon.species.type2.clone(),
                    ]
                };
            battle.player_moves.iter().any(|m| {
                let definition = &r.data().moves[&m.name];
                m.current_pp > 0
                    && definition.power > 0
                    && battle.player_disabled_move.as_deref() != Some(m.name.as_str())
                    && calculate_type_effectiveness_multiplier(
                        &r.data().type_effectiveness,
                        &definition.move_type,
                        &enemy_types,
                    )
                    .expect("current visible opponent type")
                    .numerator
                        > 0
            })
        });
        let exhausted_counter = league && !can_damage_current_enemy;
        let mine_partner = if prairie_switch {
            s.party
                .slots
                .iter()
                .find(|slot| {
                    super::winona::campaign_starter()
                        .family
                        .contains(&slot.pokemon.species.id.as_str())
                        && slot.pokemon.hp > 0
                })
                .map(|slot| slot.index)
        } else if react_to_enemy_change {
            league_choices::partner(r, &s)
        } else {
            mine.then(|| mine_choices::partner(r, &s)).flatten()
        };
        let button = if retreat
            && (c.shell.ball_cursor.is_some()
                || c.shell.bag_cursor.is_some()
                || c.shell.key_item_cursor.is_some()
                || c.shell.tmhm_cursor.is_some()
                || c.shell.field_pack_action_cursor.is_some()
                || c.shell.battle_pack_target_mode.is_some())
        {
            GameButton::B
        } else if !c.shell.battle_messages.is_empty()
            || (s.battle.is_none()
                && s.ui.menu.is_none()
                && s.ui.text_window_open
                && s.ui.text.is_some())
        {
            GameButton::A
        } else if change_prompt {
            if mine_partner.is_some_and(|target| target != active) {
                if c.shell
                    .battle_shift_prompt_cursor
                    .as_ref()
                    .expect("native Shift cursor")
                    .option_index
                    == 0
                {
                    GameButton::A
                } else {
                    GameButton::Up
                }
            } else {
                GameButton::B
            }
        } else if c.shell.battle_pack_target_mode.is_some() {
            if c.shell.party_cursor < active {
                GameButton::Down
            } else if c.shell.party_cursor > active {
                GameButton::Up
            } else {
                GameButton::A
            }
        } else if let Some(cursor) = &c.shell.battle_party_action_cursor {
            if cursor.option_index > 0 {
                GameButton::Up
            } else {
                switched_since_attack = true;
                GameButton::A
            }
        } else if let Some(cursor) = &c.shell.battle_switch_cursor {
            let target = mine_partner
                .filter(|&target| target != active)
                .or_else(|| {
                    s.party
                        .slots
                        .iter()
                        .filter(|s| s.pokemon.hp > 0 && s.index != active)
                        .max_by_key(|s| s.pokemon.level)
                        .map(|s| s.index)
                })
                .expect("living earned partner");
            if cursor.option_index < target {
                GameButton::Down
            } else if cursor.option_index > target {
                GameButton::Up
            } else {
                GameButton::A
            }
        } else if c.shell.field_pack_action_cursor.is_some() {
            GameButton::A
        } else if let Some(cursor) = &c.shell.ball_cursor {
            if heal {
                GameButton::Left
            } else if let Some(target) = capture_ball {
                if cursor.option_index < target {
                    GameButton::Down
                } else if cursor.option_index > target {
                    GameButton::Up
                } else {
                    GameButton::A
                }
            } else {
                GameButton::A
            }
        } else if c.shell.key_item_cursor.is_some() || c.shell.tmhm_cursor.is_some() {
            // Pack remembers the last field pocket. After teaching Headbutt (or
            // using a key item), healing must navigate back to battle Items
            // rather than confirming an unusable TM/HM forever. Right wraps
            // Key Items -> TM/HM -> Items -> Balls through the native pocket UI.
            GameButton::Right
        } else if let Some(cursor) = &c.shell.bag_cursor {
            if catch {
                GameButton::Right
            } else {
                let ids = carried_battle_non_ball_item_ids(&s);
                let target = ids
                    .iter()
                    .position(|id| Some(id.as_str()) == healing_item)
                    .expect("purchased healing item");
                if cursor.option_index < target {
                    GameButton::Down
                } else if cursor.option_index > target {
                    GameButton::Up
                } else {
                    GameButton::A
                }
            }
        } else if let (Some(cursor), Some(b)) = (&c.shell.battle_move_cursor, &s.battle) {
            let sustain = b.player_moves.iter().position(|m| {
                league
                    && m.current_pp > 0
                    && b.player_disabled_move.as_deref() != Some(m.name.as_str())
                    && ((sleep_talk && m.name == "SLEEP_TALK")
                        || (!sleep_talk
                            && p.hp * 2 < p.max_hp
                            && m.name == "REST"
                            && p.status.as_deref() != Some("SLEEP")))
            });
            let support = sustain.or_else(|| {
                b.player_moves.iter().position(|m| {
                    (prairie_sand
                        && m.name == "SAND_ATTACK"
                        && b.enemy_pokemon.species.id == "CASTOROCK"
                        && b.enemy_pokemon.stat_boosts[&Stat::Accuracy] > -2
                        && m.current_pp > 0)
                        || (matches!(id, "MN_GYM_1" | "MN_ICE_ENFORCER")
                            && m.current_pp > 0
                            && ((m.name == "MUD_SLAP"
                                && id == "MN_ICE_ENFORCER"
                                && b.enemy_pokemon.stat_boosts[&Stat::Accuracy] > -3)
                                || (m.name == "SMOKESCREEN"
                                    && !b.player_moves.iter().any(|m| m.name == "MUD_SLAP")
                                    && b.enemy_pokemon.stat_boosts[&Stat::Accuracy] > -3)
                                || (m.name == "LEER"
                                    && id == "MN_GYM_1"
                                    && b.enemy_pokemon.stat_boosts[&Stat::Accuracy] <= -3
                                    && b.enemy_pokemon.stat_boosts[&Stat::Defense] > -1)))
                })
            });
            let target = if capture && !catch {
                weak_attack.unwrap_or_else(|| best_attack(r, b, p))
            } else {
                support.unwrap_or_else(|| best_attack(r, b, p))
            };
            if cursor.option_index == target {
                switched_since_attack = false;
                if react_to_enemy_change {
                    last_league_enemy = b.active_enemy_party_index;
                }
            }
            if mine && cursor.option_index == target {
                eprintln!(
                    "mine attack: {} uses {}, disabled={:?}, previous={:?}, status={:?}",
                    p.species.id,
                    b.player_moves[target].name,
                    b.player_disabled_move,
                    b.player_last_move,
                    p.status
                );
            }
            if cursor.option_index < target {
                GameButton::Down
            } else if cursor.option_index > target {
                GameButton::Up
            } else {
                GameButton::A
            }
        } else if let Some(cursor) = &c.shell.battle_action_cursor {
            let target = if retreat {
                3
            } else if heal || catch {
                2
            } else if switch_training
                || ((!switched_since_attack || exhausted_counter)
                    && mine_partner.is_some_and(|target| target != active)
                    && (!react_to_enemy_change
                        || exhausted_counter
                        || b.is_some_and(|battle| {
                            battle.active_enemy_party_index != last_league_enemy
                        })))
            {
                1
            } else {
                0
            };
            if cursor.option_index / 2 < target / 2 {
                GameButton::Down
            } else if cursor.option_index / 2 > target / 2 {
                GameButton::Up
            } else if cursor.option_index % 2 > target % 2 {
                GameButton::Left
            } else if cursor.option_index % 2 < target % 2 {
                GameButton::Right
            } else {
                GameButton::A
            }
        } else {
            GameButton::A
        };
        driver_trace::record(c, &s, id, step, button, mine_partner);
        press(c, button);
    }
    assert!(saw_battle, "{id}: actual battle required");
    driver_trace::require_finished(c, id);
    // Both Mina's offer and the slip at Relay belong to the player after
    // the victory. Leave those choices for the scene fixture.
    super::winona::finish_dialogue(c, matches!(id, "MN_REED_STPAUL" | "MN_REED_RELAY"));
    let after = c.snapshot().expect("earned outcome");
    spent_pp |= spent_move_pp(&initial, &after);
    assert!(after.battle.is_none());
    let same_clinic_loss = c.shell.shell.session().state().battle_result & 0x3f == 1
        && match &victory {
            Victory::Event(flag) => flag.is_empty() || !event(c, flag),
            Victory::Wild | Victory::League(_) => true,
        };
    if same_clinic_loss
        || (after.overworld.map_name.ends_with("Pokecenter1F")
            && initial.overworld.map_name != after.overworld.map_name)
    {
        match victory {
            Victory::Event(flag) => {
                assert!(flag.is_empty() || !event(c, flag), "loss grants no victory");
            }
            Victory::League(_) => assert!(
                c.shell
                    .shell
                    .session()
                    .state()
                    .script_runtime
                    .memory
                    .get("wMnLeagueRun")
                    .is_none_or(|value| value == "0"),
                "a native League loss resets its run"
            ),
            Victory::Wild => {}
        }
        if std::env::var_os("CRYSTAL_WINONA_SAVE_DIR").is_some() {
            let root = c.shell.asset_root.clone();
            continue_in_place(c, &root, r, &format!("campaign-{id}-native-loss"));
        }
        return false;
    }
    if id == "WILD" && c.shell.shell.session().state().battle_result & 0x3f == 2 {
        assert_eq!(after.overworld.map_name, initial.overworld.map_name);
        assert_eq!(
            after
                .party
                .slots
                .iter()
                .map(|s| s.pokemon.experience)
                .sum::<i32>(),
            initial
                .party
                .slots
                .iter()
                .map(|s| s.pokemon.experience)
                .sum::<i32>(),
            "a native escape cannot count as earned training"
        );
        eprintln!(
            "wild escape: {:?}; balls {} -> {}; no training credit",
            initial.battle.as_ref().map(|b| &b.enemy_pokemon.species.id),
            initial_balls,
            after
                .bag
                .balls
                .iter()
                .map(|ball| u32::from(ball.quantity))
                .sum::<u32>()
        );
        return false;
    }
    assert!(
        spent_pp || capture || executed_move,
        "{id}: actual PP spending, an executed native move or capture required"
    );
    if id == "WILD" {
        assert_eq!(
            after.overworld.map_name, initial.overworld.map_name,
            "wild loss cannot pass for progress"
        );
    } else {
        assert!(
            match victory {
                Victory::Event(flag) => event(c, flag),
                Victory::League(completed) => c
                    .shell
                    .shell
                    .session()
                    .state()
                    .script_runtime
                    .memory
                    .get("wMnLeagueRun")
                    .is_some_and(|value| value.parse::<u8>() == Ok(completed)),
                Victory::Wild => false,
            },
            "{id}: actual trainer victory required; result={}, map={}, party={:?}, trainer_result={:?}, ui={:?}",
            c.shell.shell.session().state().battle_result,
            after.overworld.map_name,
            after.party,
            c.shell.battle_trainer_result,
            after.ui
        );
    }
    if id == "MN_ICE_ENFORCER"
        // A boosted review can faint the target before the secondary effect.
        && std::env::var_os("CRYSTAL_NORTHSTAR_REVIEW_LEVEL").is_none()
        && initial.party.slots[0]
            .pokemon
            .moves
            .iter()
            .any(|m| m.name == "MUD_SLAP")
    {
        assert!(
            lowered_accuracy,
            "the native pack's earned Mud-Slap must lower accuracy in battle"
        );
    }
    if capture && after.party.slots.len() > initial.party.slots.len() {
        assert_eq!(
            after.party.slots.len(),
            initial.party.slots.len() + 1,
            "native capture adds one partner"
        );
        assert!(
            after
                .bag
                .balls
                .iter()
                .map(|b| u32::from(b.quantity))
                .sum::<u32>()
                < initial_balls
        );
    } else if initial.party.slots.iter().all(|s| s.pokemon.level == 100) {
        assert_eq!(
            after
                .party
                .slots
                .iter()
                .map(|s| s.pokemon.experience)
                .sum::<i32>(),
            initial
                .party
                .slots
                .iter()
                .map(|s| s.pokemon.experience)
                .sum::<i32>(),
            "the native level cap cannot award additional XP"
        );
    } else {
        assert!(
            after
                .party
                .slots
                .iter()
                .map(|s| s.pokemon.experience)
                .sum::<i32>()
                > initial
                    .party
                    .slots
                    .iter()
                    .map(|s| s.pokemon.experience)
                    .sum::<i32>()
        );
    }
    eprintln!(
        "earned {id}: level {} HP {}/{}",
        after.party.slots[0].pokemon.level,
        after.party.slots[0].pokemon.hp,
        after.party.slots[0].pokemon.max_hp
    );
    true
}

fn forgettable(name: &str) -> bool {
    !matches!(
        name,
        "CUT" | "FLY" | "SURF" | "STRENGTH" | "FLASH" | "WHIRLPOOL" | "WATERFALL"
    )
}

/// Choose moves through the production learning UI, preserving the useful
/// attacks and Smokescreen instead of blindly overwriting the first slot.
pub(super) fn learning_button(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
) -> Option<GameButton> {
    let snapshot = c.snapshot().expect("move-learning owner");
    let pending = snapshot.pending_move_learn.as_ref()?;
    let pokemon = &snapshot
        .party
        .slots
        .iter()
        .find(|slot| slot.index == pending.party_index)
        .expect("learning party member")
        .pokemon;
    let replacement = ["LEER", "GROWL", "FORESIGHT", "DEFENSE_CURL", "TACKLE"]
        .iter()
        .find_map(|name| pokemon.moves.iter().position(|m| m.name == *name))
        .or_else(|| {
            let new_move = &r.data().moves[&pending.learned_move.name];
            if new_move.power == 0
                || pokemon.moves.iter().any(|m| {
                    let old = &r.data().moves[&m.name];
                    old.move_type == new_move.move_type && old.power >= new_move.power
                })
            {
                return None;
            }
            pokemon
                .moves
                .iter()
                .enumerate()
                .filter(|(_, m)| {
                    let old = &r.data().moves[&m.name];
                    forgettable(&m.name)
                        && old.move_type == new_move.move_type
                        && old.power > 0
                        && old.power < new_move.power
                })
                .min_by_key(|(_, m)| r.data().moves[&m.name].power)
                .map(|(i, _)| i)
        })
        .or_else(|| {
            let new_move = &r.data().moves[&pending.learned_move.name];
            if new_move.power == 0
                || (new_move.move_type != pokemon.species.type1
                    && new_move.move_type != pokemon.species.type2)
                || pokemon.moves.iter().any(|learned| {
                    let old = &r.data().moves[&learned.name];
                    old.power > 0 && old.move_type == new_move.move_type
                })
            {
                return None;
            }
            pokemon
                .moves
                .iter()
                .enumerate()
                .filter(|(_, learned)| {
                    if !forgettable(&learned.name)
                        || matches!(learned.name.as_str(), "SMOKESCREEN" | "REST" | "SLEEP_TALK")
                    {
                        return false;
                    }
                    let old = &r.data().moves[&learned.name];
                    old.power == 0
                        || (old.move_type != pokemon.species.type1
                            && old.move_type != pokemon.species.type2
                            && (u16::from(new_move.power) * 3 / 2 >= u16::from(old.power)
                                || pokemon
                                    .moves
                                    .iter()
                                    .filter(|other| {
                                        r.data().moves[&other.name].move_type == old.move_type
                                    })
                                    .count()
                                    > 1))
                })
                .min_by_key(|(_, learned)| r.data().moves[&learned.name].power)
                .map(|(index, _)| index)
        });
    if !c.shell.battle_messages.is_empty() {
        return Some(GameButton::A);
    }
    if let Some(cursor) = &c.shell.move_learn_decision_cursor {
        let target = usize::from(
            replacement.is_none()
                && c.shell.move_learn_decision == Some(VisibleTmHmDecision::ForgetMove),
        );
        return Some(if cursor.option_index == target {
            GameButton::A
        } else if cursor.option_index < target {
            GameButton::Down
        } else {
            GameButton::Up
        });
    }
    if c.shell.move_learn_forget_menu_open {
        let target = replacement.unwrap_or(pokemon.moves.len());
        let cursor = c
            .shell
            .party_move_cursor
            .as_ref()
            .expect("forget-move cursor")
            .option_index;
        return Some(if cursor < target {
            GameButton::Down
        } else if cursor > target {
            GameButton::Up
        } else {
            GameButton::A
        });
    }
    Some(GameButton::A)
}

pub(super) fn heal_party(c: &mut VisibleShellController, r: &CrystalRuntime) {
    let clinic = c.snapshot().expect("clinic location").overworld.map_name;
    // The installed clinic can be compact even when legacy service metadata
    // describes a larger room. Read the actual loaded nurse actor and approach
    // its counter with ordinary D-pad inputs. Verify the resolved interaction
    // before spending A; never heal by invoking the script directly.
    let (nurse_script, nurse_tile) = {
        let world = c.shell.shell.session().overworld();
        let (index, nurse) = world
            .objects
            .iter()
            .enumerate()
            .find(|(_, actor)| {
                actor.sprite == "SPRITE_NURSE"
                    || actor.script.to_ascii_uppercase().contains("NURSE")
            })
            .expect("actual loaded nurse actor");
        (
            nurse.script.clone(),
            world
                .object_runtime_tile_checked(index, nurse)
                .expect("loaded nurse tile"),
        )
    };
    let mut reached_counter = false;
    for distance in [2, 1] {
        for offset in [0, -1, 1] {
            let counter = (nurse_tile.x + offset, nurse_tile.y + distance);
            if super::northstar_ice_lair::path(c, r, counter).is_none() {
                continue;
            }
            indoor_walk(c, r, counter);
            finish(c); // settle any field-poison notice on the walk.
            at(c, &clinic, counter);
            press(c, GameButton::Up);
            let interaction = c
                .shell
                .shell
                .current_overworld_interaction_checked()
                .expect("live nurse interaction");
            if interaction.is_some_and(|event| event.script == nurse_script) {
                reached_counter = true;
                break;
            }
        }
        if reached_counter {
            break;
        }
    }
    assert!(
        reached_counter,
        "actual nurse at {nurse_tile:?} / {nurse_script} has no reachable counter on {clinic}"
    );
    let money = c.shell.shell.session().state().money;
    press(c, GameButton::A);
    let mut released = false;
    for _ in 0..256 {
        let snapshot = c.snapshot().expect("nurse recovery");
        if snapshot.phase == crystal_runtime::RuntimeShellPhase::Overworld
            && !snapshot.ui.text_window_open
            && !c.has_pending_script_work()
        {
            released = true;
            break;
        }
        if snapshot.ui.pending_yes_no.is_some()
            && c.shell
                .yes_no_cursor
                .as_ref()
                .is_some_and(|cursor| cursor.option_index != 0)
        {
            press(c, GameButton::Up);
        } else {
            press(c, GameButton::A);
        }
    }
    assert!(released, "nurse recovery did not release input");
    assert_eq!(
        c.shell.shell.session().state().money,
        money,
        "native nurse service is free"
    );
    let s = c.snapshot().expect("earned clinic recovery");
    for slot in &s.party.slots {
        let p = &slot.pokemon;
        assert_eq!(
            (p.hp, p.status.as_deref()),
            (p.max_hp, None),
            "clinic recovery for {}",
            p.species.id
        );
        for m in &p.moves {
            assert_eq!(
                m.current_pp,
                crystal_core::models::max_move_pp(r.data().moves[&m.name].pp, m.pp_ups),
                "clinic PP recovery for {} using {}",
                p.species.id,
                m.name
            );
        }
    }
}

pub(super) fn heal(c: &mut VisibleShellController, r: &CrystalRuntime) {
    heal_party(c, r);
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .last_spawn_map_constant
            .as_deref(),
        Some("MN_ROCHESTER_POKECENTER_1F")
    );
}

pub(super) fn clinic_arrival(r: &CrystalRuntime) -> (i16, i16) {
    let clinic = &r.data().maps["MnRochesterPokecenter1F"];
    let arrival = clinic
        .events
        .warps
        .iter()
        .find(|warp| warp.index == 3)
        .expect("Rochester clinic arrival warp");
    (
        i16::try_from(arrival.x).expect("clinic arrival x"),
        i16::try_from(arrival.y).expect("clinic arrival y"),
    )
}

/// Leave through the real downward exit carpet, not the whiteout anchor.
/// The room's indexed return supplies the actual exterior destination.
pub(super) fn leave_service_room(c: &mut VisibleShellController, r: &CrystalRuntime, city: &str) {
    use crystal_core::world::collision::{directional_warp_facing, sample_collision};
    use crystal_core::world::map::{Direction, TilePosition};
    use crystal_core::world::session::WarpTrigger;
    let (carpet, outside) = {
        let world = c.shell.shell.session().overworld();
        let (warp, tile, permission) = world
            .map_events
            .warps
            .iter()
            .find_map(|warp| {
                let tile =
                    TilePosition::new(i16::try_from(warp.x).ok()?, i16::try_from(warp.y).ok()?);
                let permission = sample_collision(&world.map, &world.tileset, tile)?.permission;
                if super::interior_life::target_name(r, &warp.target_map_constant) == city
                    && directional_warp_facing(permission) == Some(Direction::Down)
                {
                    Some((warp, tile, permission))
                } else {
                    None
                }
            })
            .expect("actual loaded downward service exit");
        let target = r
            .data()
            .resolve_warp_transition(&WarpTrigger {
                map_name: world.map.name.clone(),
                tile,
                permission,
                warp: warp.clone(),
            })
            .expect("native indexed city return")
            .destination;
        assert_eq!(target.map_name, city);
        ((tile.x, tile.y), (target.tile.x, target.tile.y))
    };
    indoor_walk(c, r, (carpet.0, carpet.1 - 1));
    travel(c, GameButton::Down, city, outside);
}

pub(super) fn clinic_exit(c: &mut VisibleShellController, r: &CrystalRuntime) {
    leave_service_room(c, r, "MnRochester");
}

pub(super) fn supplies(c: &mut VisibleShellController, r: &CrystalRuntime, quantity: u16) {
    buy(c, r, "POTION", quantity);
}

pub(super) fn mart_arrival(r: &CrystalRuntime, map: &str) -> (i16, i16) {
    let arrival = r.data().maps[map]
        .events
        .warps
        .iter()
        .find(|warp| warp.index == 3)
        .expect("Mart passive arrival");
    (
        i16::try_from(arrival.x).expect("Mart arrival x"),
        i16::try_from(arrival.y).expect("Mart arrival y"),
    )
}

pub(super) fn buy(c: &mut VisibleShellController, r: &CrystalRuntime, id: &str, quantity: u16) {
    indoor_walk(c, r, (29, 10));
    super::winona::enter_room(c, GameButton::Up, "MnRochesterMart");
    indoor_walk(c, r, (3, 3));
    press(c, GameButton::Left);
    press(c, GameButton::A);
    checkout(c, r, id, quantity);
    leave_service_room(c, r, "MnRochester");
}

pub(super) fn checkout(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    id: &str,
    quantity: u16,
) {
    for _ in 0..32 {
        if c.shell.shop_top_cursor.is_some()
            && c.shell.shop_welcome_seen
            && c.shell.shop_notice.is_none()
        {
            break;
        }
        press(c, GameButton::A);
    }
    let before = c.shell.shell.session().state().clone();
    let target = c
        .snapshot()
        .expect("native mart stock")
        .pending_shop
        .expect("shop")
        .inventory
        .iter()
        .position(|s| s == id)
        .unwrap_or_else(|| panic!("native mart does not stock {id}"));
    for _ in 0..32 {
        if c.shell.shop_top_cursor.is_none() && c.shell.menu_cursor.is_some() {
            break;
        }
        let button = if c
            .shell
            .shop_top_cursor
            .as_ref()
            .is_some_and(|cursor| cursor.option_index > 0)
        {
            GameButton::Up
        } else {
            GameButton::A
        };
        press(c, button);
    }
    for _ in 0..32 {
        let index = c
            .shell
            .menu_cursor
            .as_ref()
            .expect("native buy cursor")
            .option_index;
        if index == target {
            break;
        }
        press(
            c,
            if index < target {
                GameButton::Down
            } else {
                GameButton::Up
            },
        );
    }
    press(c, GameButton::A);
    assert_eq!(
        c.shell
            .shop_quantity
            .as_ref()
            .expect("purchase quantity")
            .item_id,
        id
    );
    for _ in 1..quantity {
        press(c, GameButton::Up);
    }
    press(c, GameButton::A);
    press(c, GameButton::A);
    let item = &r.data().items[id];
    let state = c.shell.shell.session().state();
    assert_eq!(
        state.bag.quantity(item),
        before.bag.quantity(item) + quantity
    );
    assert_eq!(
        state.money,
        before.money - u32::from(quantity) * u32::from(item.price)
    );
    assert_eq!(state.flags, before.flags);
    for _ in 0..96 {
        let s = c.snapshot().expect("shop departure");
        if s.pending_shop.is_none()
            && !s.ui.text_window_open
            && s.ui.menu.is_none()
            && !c.has_pending_script_work()
            && c.shell.field_notice.is_none()
        {
            break;
        }
        let button = if s.pending_shop.is_none() || c.shell.shop_notice.is_some() {
            GameButton::A
        } else {
            GameButton::B
        };
        press(c, button);
    }
    assert!(c.snapshot().expect("closed shop").pending_shop.is_none());
}

fn carried_capture_balls(c: &mut VisibleShellController) -> u32 {
    c.snapshot()
        .expect("actual catching supplies")
        .bag
        .balls
        .iter()
        .map(|ball| u32::from(ball.quantity))
        .sum()
}

fn recruit(c: &mut VisibleShellController, r: &CrystalRuntime, root: &crystal_assets::AssetRoot) {
    if c.snapshot()
        .expect("current carried party")
        .party
        .slots
        .len()
        == 2
    {
        return;
    }
    fn depart(c: &mut VisibleShellController, r: &CrystalRuntime) {
        if c.snapshot()
            .expect("recruitment departure")
            .overworld
            .map_name
            == "MnRochester"
        {
            indoor_walk(c, r, (15, 8));
            super::winona::enter_room(c, GameButton::Up, "MnRochesterPokecenter1F");
        }
        heal(c, r);
        clinic_exit(c, r);
        // Every replacement ball is purchased in the actual town Mart from
        // earned trainer winnings; no bag item or money is injected.
        if carried_capture_balls(c) == 0 {
            let quantity = (c.shell.shell.session().state().money
                / u32::from(r.data().items["POKE_BALL"].price))
            .min(5) as u16;
            assert!(
                quantity > 0,
                "catching supplies require actual earned money"
            );
            buy(c, r, "POKE_BALL", quantity);
        }
        indoor_walk(c, r, (38, 18));
        travel(c, GameButton::Right, "MnR01C00R00", (0, 24));
    }
    depart(c, r);
    let mut grass = super::rochester::r01_encounter_grass_pair(c);
    let mut encounters = 0usize;
    for step in 0..256 {
        if c.snapshot().expect("recruited party").party.slots.len() == 2 {
            break;
        }
        if carried_capture_balls(c) == 0 {
            training_return::play(c, r, root, "fresh-recruit-no-balls-return");
            depart(c, r);
            grass = super::rochester::r01_encounter_grass_pair(c);
        }
        let tile = grass[step % 2];
        let arrived = try_trail_with(c, r, tile, |c| {
            let s = c.snapshot().expect("visible encounter");
            let b = s.battle.as_ref().expect("wild partner");
            if s.party.slots.len() >= 2 || s.bag.balls.iter().all(|ball| ball.quantity == 0) {
                flee(c);
                return;
            }
            // Route 1 intentionally preserves low-level Pokemon availability.
            // Do not discard its ordinary encounters for an artificial L8 floor.
            // Throw immediately at much weaker opponents to avoid a one-hit KO.
            encounters += 1;
            let species = b.enemy_pokemon.species.id.clone();
            let level = b.enemy_pokemon.level;
            let balls = s
                .bag
                .balls
                .iter()
                .map(|ball| u32::from(ball.quantity))
                .sum::<u32>();
            eprintln!(
                "R01 native recruitment encounter #{encounters}: {species} Lv{level}, carried balls {balls}"
            );
            let caught = if level.saturating_add(3) <= s.party.slots[0].pokemon.level {
                try_recruit_without_weakening(c, r)
            } else {
                try_recruit(c, r)
            };
            if caught {
                let after = c.snapshot().expect("actual party after catching");
                assert_eq!(after.party.slots.len(), 2);
                assert!(
                    after
                        .party
                        .slots
                        .iter()
                        .any(|slot| slot.pokemon.species.id == species
                            && slot.pokemon.level == level)
                );
                eprintln!(
                    "R01 actual caught partner: {species} Lv{level}, remaining balls {}",
                    carried_capture_balls(c)
                );
            }
        });
        if !arrived {
            at(c, "MnRochesterPokecenter1F", clinic_arrival(r));
            continue_in_place(c, root, r, "fresh-recruit-blackout");
            depart(c, r);
            grass = super::rochester::r01_encounter_grass_pair(c);
        }
    }
    assert_eq!(
        c.snapshot().expect("native recruitment").party.slots.len(),
        2,
        "{encounters} actual encounter attempts must earn an ordinary caught partner"
    );
    training_return::play(c, r, root, "fresh-recruit-return-blackout");
}

fn train_for_care(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    root: &crystal_assets::AssetRoot,
    level: u8,
) {
    for outing in 0..24 {
        if c.snapshot().expect("earned starter level").party.slots[0]
            .pokemon
            .level
            >= level
        {
            return;
        }
        if c.snapshot().expect("training recovery").overworld.map_name != "MnRochesterPokecenter1F"
        {
            indoor_walk(c, r, (15, 8));
            super::winona::enter_room(c, GameButton::Up, "MnRochesterPokecenter1F");
        }
        heal(c, r);
        clinic_exit(c, r);
        indoor_walk(c, r, (38, 18));
        travel(c, GameButton::Right, "MnR01C00R00", (0, 24));
        let mut fought = false;
        let grass = super::rochester::r01_encounter_grass_pair(c);
        for step in 0..64 {
            let target = grass[step % 2];
            let arrived = try_trail_with(c, r, target, |c| {
                if fought {
                    flee(c);
                    return;
                }
                let s = c.snapshot().expect("visible training encounter");
                let b = s.battle.as_ref().expect("wild training");
                if b.enemy_pokemon.level <= s.party.slots[0].pokemon.level + 1
                    && !["WATER", "GROUND", "ROCK"]
                        .contains(&b.enemy_pokemon.species.type1.as_str())
                    && !["WATER", "GROUND", "ROCK"]
                        .contains(&b.enemy_pokemon.species.type2.as_str())
                {
                    let _ = try_battle(c, r, "WILD", "");
                    fought = true;
                } else {
                    flee(c);
                }
            });
            if !arrived || fought {
                break;
            }
        }
        training_return::play(c, r, root, &format!("fresh-training-loss-{outing}"));
    }
    assert!(
        c.snapshot().expect("native earned training").party.slots[0]
            .pokemon
            .level
            >= level,
        "bounded ordinary wild training must prepare Care"
    );
}

/// The existing registration clerk will refuse the first gym until Josie's
/// actual Nelson Farm visit and bluff battle are finished. Following her
/// visible directions is part of the earned journey, not a gym fixture flag.
pub(super) fn visit_nelson(c: &mut VisibleShellController, r: &CrystalRuntime) {
    const FARM: &str = "EVENT_MN_JOSIE_FARM_VISIT";
    if !r.data().maps["MnRochesterGym"]
        .scripts
        .contains_key("MnJosieRegister")
        || event(c, FARM)
    {
        return;
    }
    assert!(event(c, "EVENT_MN_JOSIE_MET"));
    // Read the actual farmhouse facade/return from the native route, then
    // walk to its approach and enter with Up (not a scripted teleport).
    let door = r.data().maps["MnR01C00R00"]
        .events
        .warps
        .iter()
        .find(|warp| {
            super::interior_life::target_name(r, &warp.target_map_constant) == "MnR01Farmhouse"
                && super::interior_life::collision(
                    r,
                    &r.data().maps["MnR01C00R00"],
                    (warp.x as i16, warp.y as i16),
                ) == Some("DOOR")
        })
        .expect("native Nelson Farm facade");
    trail(c, r, (door.x as i16, door.y as i16 + 1));
    super::winona::enter_room(c, GameButton::Up, "MnR01Farmhouse");
    finish(c);
    let actor = {
        let world = c.shell.shell.session().overworld();
        world
            .object_runtime_tile_by_id("MN_FRIEND_NELSON")
            .expect("loaded Josie at Nelson Farm")
    };
    super::minnesota_gyms::interact(c, r, (actor.x as u16, actor.y as u16));
    super::northstar_ice_lair::page(c, "MnJosieNelsonVisitText");
    assert!(!event(c, FARM));
    super::winona::cinematic_read(c, "MnJosieNelsonVisitText", &["ROUTE 1", "GYM VOUCHER"]);
    assert!(event(c, FARM));
    assert!(!event(c, "EVENT_MN_JOSIE_BLUFF_WON"));
    leave_service_room(c, r, "MnR01C00R00");
}

fn earn_josie_bluff(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    root: &crystal_assets::AssetRoot,
) {
    const WON: &str = "EVENT_MN_JOSIE_BLUFF_WON";
    if !r.data().maps["MnRochesterGym"]
        .scripts
        .contains_key("MnJosieRegister")
        || event(c, WON)
    {
        return;
    }
    assert!(event(c, "EVENT_MN_JOSIE_FARM_VISIT"));
    assert!(
        crystal_assets::northstar_friend::PRACTICE
            .iter()
            .filter(|flag| event(c, flag))
            .count()
            >= 2
    );
    for attempt in 0..4 {
        if c.snapshot().expect("voucher route").overworld.map_name != "MnR01C00R00" {
            // A native loss is recovered through the clinic and real wild
            // training. Never put the voucher, levels or HP into the save.
            if attempt > 0 {
                train_for_care(c, r, root, 9 + attempt);
            }
            if c.snapshot().expect("voucher clinic").overworld.map_name == "MnRochester" {
                indoor_walk(c, r, (15, 8));
                super::winona::enter_room(c, GameButton::Up, "MnRochesterPokecenter1F");
            }
            heal(c, r);
            clinic_exit(c, r);
            indoor_walk(c, r, (38, 18));
            travel(c, GameButton::Right, "MnR01C00R00", (0, 24));
        }
        let actor = c
            .shell
            .shell
            .session()
            .overworld()
            .object_runtime_tile_by_id("MN_FRIEND_BLUFF")
            .expect("native Josie bluff actor");
        trail(c, r, (actor.x, actor.y + 1));
        super::northstar_ice_lair::talk(c, GameButton::Up);
        super::northstar_ice_lair::page(c, "MnJosieFarmOfferText");
        assert!(!event(c, WON));
        super::northstar_ice_lair::choice(c, true);
        let battle = c
            .snapshot()
            .expect("accepted real bluff challenge")
            .battle
            .expect("native Josie battle");
        let RuntimeBattleKind::Trainer { trainer_id, .. } = battle.kind else {
            panic!("bluff challenge must be a trainer")
        };
        assert!(trainer_id.starts_with("MN_JOSIE_FARM_"));
        if try_battle(c, r, &trainer_id, WON) {
            finish(c);
            assert!(event(c, WON));
            continue_in_place(c, root, r, "earned-actual-josie-bluff-voucher");
            break;
        }
        assert!(!event(c, WON), "a loss does not register the gym voucher");
        continue_in_place(c, root, r, &format!("actual-josie-bluff-loss-{attempt}"));
    }
    assert!(
        event(c, WON),
        "actual Josie victory is mandatory for Rochester admission"
    );
    assert!(!c.shell.shell.session().state().badges.johto[0]);
}

pub(super) fn care_badge() -> (
    crystal_assets::AssetRoot,
    CrystalRuntime,
    VisibleShellController,
) {
    let (root, r, mut c) = delivery();
    heal(&mut c, &r);
    clinic_exit(&mut c, &r);
    supplies(&mut c, &r, 8);
    indoor_walk(&mut c, &r, (38, 18));
    travel(&mut c, GameButton::Right, "MnR01C00R00", (0, 24));
    if r.data()
        .story_event_script_constants
        .global
        .contains_key("EVENT_MN_N2_IVY_REPORT_SENT")
    {
        trail(&mut c, &r, (63, 24));
        travel(&mut c, GameButton::Right, "MnWinona", (0, 18));
        super::winona::cinematic_read(&mut c, "MnN2SouthWinonaAideText", &["TAMARACK"]);
        indoor_walk(&mut c, &r, (18, 20));
        super::winona::enter_room(&mut c, GameButton::Up, "MnWinonaFieldStation");
        super::northstar_ice_lair::page(&mut c, "MnN2SouthDebriefText");
        assert!(!event(&c, "EVENT_MN_N2_TAMARACK_DEBRIEF"));
        super::winona::cinematic_read(
            &mut c,
            "MnN2SouthDebriefText",
            &["VAREL", "MANKATO", "TORVEN"],
        );
        assert!(event(&c, "EVENT_MN_N2_TAMARACK_DEBRIEF"));
        assert!(!c.shell.shell.session().state().badges.johto[0]);
        continue_in_place(&mut c, &root, &r, "cinematic-tamarack-debrief");
        indoor_walk(&mut c, &r, (4, 10));
        travel(&mut c, GameButton::Down, "MnWinona", (18, 20));
        indoor_walk(&mut c, &r, (4, 18));
        travel(&mut c, GameButton::Left, "MnR01C00R00", (63, 24));
    }
    // Legacy opening drivers also owe this actual conversation whenever the
    // installed gym has Josie's voucher registration.
    visit_nelson(&mut c, &r);
    for (tile, facing, id, win) in [
        (
            (44, 27),
            GameButton::Right,
            "MN_R01_T01",
            "EVENT_MN_R01_TRAINER_01",
        ),
        (
            (25, 28),
            GameButton::Down,
            "MN_R01_T02",
            "EVENT_MN_R01_TRAINER_02",
        ),
        (
            (33, 14),
            GameButton::Up,
            "MN_R01_T03",
            "EVENT_MN_R01_TRAINER_03",
        ),
    ] {
        if event(&c, win) {
            continue;
        }
        trail(&mut c, &r, tile);
        if !event(&c, win) {
            press(&mut c, facing);
            press(&mut c, GameButton::A);
            battle(&mut c, &r, id, win);
        }
        assert!(!c.shell.shell.session().state().badges.johto[0]);
    }
    trail(&mut c, &r, (19, 12));
    let potions = c
        .shell
        .shell
        .session()
        .state()
        .bag
        .quantity(&r.data().items["POTION"]);
    press(&mut c, GameButton::Up);
    press(&mut c, GameButton::A);
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_R01_ITEM_01"));
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["POTION"]),
        potions + 1
    );
    earn_josie_bluff(&mut c, &r, &root);
    trail(&mut c, &r, (0, 24));
    travel(&mut c, GameButton::Left, "MnRochester", (39, 18));
    for id in ["MN_GYM_1_TRAINER_1", "MN_GYM_1_TRAINER_2", "MN_GYM_1"] {
        let win = &format!("EVENT_{id}_DEFEATED");
        if id == "MN_GYM_1"
            && c.shell
                .shell
                .session()
                .state()
                .bag
                .quantity(&r.data().items["POTION"])
                <= 3
        {
            supplies(&mut c, &r, 2);
        }
        if id == "MN_GYM_1" {
            recruit(&mut c, &r, &root);
            train_for_care(&mut c, &r, &root, 12);
            if r.data().maps.contains_key("MnBoundaryIntake")
                && !event(&c, "EVENT_MN_REED_ROCHESTER_DEFEATED")
            {
                if c.snapshot().expect("early rival return").overworld.map_name
                    != "MnRochesterPokecenter1F"
                {
                    indoor_walk(&mut c, &r, (15, 8));
                    super::winona::enter_room(&mut c, GameButton::Up, "MnRochesterPokecenter1F");
                }
                heal(&mut c, &r);
                let (tile, facing) = if clinic_arrival(&r) == (10, 13) {
                    ((9, 9), GameButton::Down)
                } else {
                    ((4, 4), GameButton::Right)
                };
                indoor_walk(&mut c, &r, tile);
                super::northstar_ice_lair::talk(&mut c, facing);
                super::northstar_ice_lair::choice(&mut c, true);
                assert!(try_battle(
                    &mut c,
                    &r,
                    "MN_REED_ROCHESTER",
                    "EVENT_MN_REED_ROCHESTER_DEFEATED"
                ));
                finish(&mut c);
                heal(&mut c, &r);
                clinic_exit(&mut c, &r);
                continue_in_place(&mut c, &root, &r, "campaign-rochester-rival-earned");
            }
            if c.snapshot()
                .expect("post-training location")
                .overworld
                .map_name
                == "MnRochesterPokecenter1F"
            {
                heal(&mut c, &r);
                clinic_exit(&mut c, &r);
            }
            let owned = c
                .shell
                .shell
                .session()
                .state()
                .bag
                .quantity(&r.data().items["POTION"]);
            let available = (c.shell.shell.session().state().money
                / u32::from(r.data().items["POTION"].price))
            .min(u32::from(6_u16.saturating_sub(owned))) as u16;
            if available > 0 {
                supplies(&mut c, &r, available);
            }
        }
        for attempt in 0..4 {
            if c.snapshot().expect("recovery or street").overworld.map_name
                != "MnRochesterPokecenter1F"
            {
                indoor_walk(&mut c, &r, (15, 8));
                super::winona::enter_room(&mut c, GameButton::Up, "MnRochesterPokecenter1F");
            }
            heal(&mut c, &r);
            clinic_exit(&mut c, &r);
            indoor_walk(&mut c, &r, gym_front(&r));
            northstar_earned_gyms::enter(&mut c, 1);
            finish(&mut c); // resolve actual Josie registration before movement.
            assert_eq!(
                c.snapshot()
                    .expect("earned gym admission")
                    .overworld
                    .map_name,
                "MnRochesterGym",
                "the real voucher must grant admission, not redirect"
            );
            super::minnesota_gyms::interact(&mut c, &r, northstar_earned_gyms::opponent(&r, 1, id));
            if try_battle(&mut c, &r, id, win) {
                break;
            }
            at(&mut c, "MnRochesterPokecenter1F", clinic_arrival(&r));
            c = continued(c, &root, &r, &format!("fresh-{id}-loss-{attempt}"));
            if id == "MN_GYM_1" && attempt < 3 {
                train_for_care(&mut c, &r, &root, 13 + attempt);
            }
        }
        assert!(
            event(&c, win),
            "{id}: bounded played retry must earn victory"
        );
        northstar_earned_gyms::leave(&mut c, &r, 1, "MnRochester", gym_front(&r));
        c = continued(c, &root, &r, id);
        assert!(event(&c, win));
    }
    let s = c.snapshot().expect("earned Care Badge");
    assert_eq!(
        c.shell.shell.session().state().badges.johto,
        [true, false, false, false, false, false, false, false]
    );
    assert!(event(&c, "EVENT_MN_DELIVERED_ROCHESTER_PARCEL"));
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["TM_HEADBUTT"]),
        1
    );
    assert_eq!(s.party.slots.len(), 2);
    assert!(
        super::winona::campaign_starter()
            .family
            .contains(&s.party.slots[0].pokemon.species.id.as_str()),
        "the selected starter remains the earned lead"
    );
    c = continued(c, &root, &r, "rochester-earned-care-badge");
    assert!(event(&c, "EVENT_MN_GYM_1_DEFEATED"));
    at(&mut c, "MnRochester", gym_front(&r));
    (root, r, c)
}

#[test]
#[ignore = "requires connected Rochester via CRYSTAL_WINONA_TEST_PACK"]
fn rochester_earned_starter_route_trainers_first_badge_and_continue() {
    let _ = care_badge();
}

#[test]
#[ignore = "requires actual same-pack CRYSTAL_R01_RECRUIT_EARNED_SAVE after two Care trainers"]
fn r01_earned_second_gym_trainer_recruits_native_grass_partner() {
    let (root, runtime) = super::winona::load();
    let path = std::path::PathBuf::from(
        std::env::var_os("CRYSTAL_R01_RECRUIT_EARNED_SAVE")
            .expect("actual earned second-trainer save"),
    );
    let mut c = VisibleShellController::load_save(root.clone(), runtime.clone(), path, None)
        .expect("Continue real same-pack campaign");
    c.set_runtime_journal_enabled(false);
    let before = c.snapshot().expect("earned trainer checkpoint");
    assert_eq!(before.overworld.map_name, "MnRochester");
    assert_eq!(before.party.slots.len(), 1);
    for flag in [
        "EVENT_MN_GYM_1_TRAINER_1_DEFEATED",
        "EVENT_MN_GYM_1_TRAINER_2_DEFEATED",
        "EVENT_MN_JOSIE_BLUFF_WON",
        "EVENT_MN_N2_TAMARACK_DEBRIEF",
    ] {
        assert!(event(&c, flag));
    }
    let badges = c.shell.shell.session().state().badges.johto;
    recruit(&mut c, &runtime, &root);
    let after = c.snapshot().expect("authentically caught partner");
    assert_eq!(after.party.slots.len(), 2);
    assert_eq!(
        before.party.slots[0].pokemon.species.id,
        after.party.slots[0].pokemon.species.id
    );
    assert_eq!(c.shell.shell.session().state().badges.johto, badges);
    assert!(!event(&c, "EVENT_MN_GYM_1_DEFEATED"));
    continue_in_place(&mut c, &root, &runtime, "earned-caught-second-partner");
}
