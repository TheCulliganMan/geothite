//! Sound effects used by the region, with credits from the supplied pack.
use std::collections::{BTreeMap, BTreeSet};

use crystal_assets::{GameDataSet, ModpackAudioKind};
use serde_json::{Value, json};

use super::music::{map_title, title_case};

/// Combine references to the same recording across moves, maps and runtime actions.
pub(super) fn entries(data: &GameDataSet) -> Vec<Value> {
    let mut maps: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for (name, map) in &data.maps {
        if !name.starts_with("Mn") {
            continue;
        }
        for command in &map.script_audio_commands {
            if command.command == "playsound"
                && let Some(id) = command.audio_id.as_deref()
            {
                maps.entry(id).or_default().insert(map_title(name));
            }
        }
    }

    let mut moves: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    // Entry zero is the dummy animation. Different moves can share an animation.
    for (name, start) in data
        .move_names
        .iter()
        .zip(data.battle_animation_table.iter().skip(1))
    {
        let display = title_case(&name.to_ascii_uppercase().replace(' ', "_"));
        for id in animation_effects(&data.battle_animations, start) {
            moves.entry(id).or_default().insert(display.clone());
        }
    }
    // These battle events are triggered by the message timeline, outside
    // the numbered move table. Burn, for example, has its own recording.
    let mut events: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for (label, event) in [
        ("BattleAnim_Brn", "Burn damage"),
        ("BattleAnim_Confused", "Confusion"),
        ("BattleAnim_FaintMon", "Fainting"),
        ("BattleAnim_Frz", "Freezing"),
        ("BattleAnim_HitConfusion", "Confusion damage"),
        ("BattleAnim_InLove", "Infatuation"),
        ("BattleAnim_InNightmare", "Nightmare damage"),
        ("BattleAnim_InSandstorm", "Sandstorm damage"),
        ("BattleAnim_Par", "Paralysis"),
        ("BattleAnim_Psn", "Poison damage"),
        ("BattleAnim_ReturnMon", "Recall"),
        ("BattleAnim_Sap", "Leech Seed damage"),
        ("BattleAnim_Slp", "Sleep"),
    ] {
        for id in animation_effects(&data.battle_animations, label) {
            events.entry(id).or_default().insert(event.to_owned());
        }
    }

    let mut effects = Vec::new();
    for asset in &data.audio {
        if asset.kind != ModpackAudioKind::SoundEffect {
            continue;
        }
        let id = asset.id.as_str();
        let usage = runtime_group(id).or_else(|| events.contains_key(id).then_some("Battle"));
        let in_field = maps.contains_key(id);
        let in_battle = moves.contains_key(id);
        if usage.is_none() && !in_field && !in_battle {
            continue;
        }
        let group = usage.unwrap_or(if in_field { "Field" } else { "Moves" });
        let mut locations = maps.remove(id).unwrap_or_default();
        locations.extend(moves.remove(id).unwrap_or_default());
        locations.extend(events.remove(id).unwrap_or_default());
        let name = display_name(id);
        let place = locations.first().map(String::as_str).unwrap_or("");
        let entry = json!({
            "id": id,
            "kind": "sound_effect",
            "name": name,
            "group": group,
            "place": place,
            "locations": locations,
            "note": group,
        });
        effects.push(((group, name), entry));
    }
    effects.sort_by(|a, b| a.0.cmp(&b.0));
    effects.into_iter().map(|(_, entry)| entry).collect()
}

// Follow shared subroutines as well as alternate branches. Local labels are
// already inside the current command list. Loops must not add credits twice.
fn animation_effects<'a>(
    animations: &'a BTreeMap<String, Vec<String>>,
    start: &'a str,
) -> BTreeSet<&'a str> {
    let mut sounds = BTreeSet::new();
    let mut visited = BTreeSet::new();
    let mut pending = vec![start];
    while let Some(label) = pending.pop() {
        if !visited.insert(label) {
            continue;
        }
        let Some(lines) = animations.get(label) else {
            continue;
        };
        for line in lines {
            let Some((command, args)) = line.trim().split_once(char::is_whitespace) else {
                continue;
            };
            let target = args.rsplit(',').next().unwrap_or_default().trim();
            match command {
                "anim_sound" if target.starts_with("SFX_") => {
                    sounds.insert(target);
                }
                "anim_call"
                | "anim_jump"
                | "anim_jumpuntil"
                | "anim_loop"
                | "anim_if_var_equal"
                | "anim_if_param_equal"
                | "anim_if_param_and"
                    if !target.starts_with('.') =>
                {
                    pending.push(target)
                }
                _ => {}
            }
        }
    }
    sounds
}

// The shell also plays effects directly, without a map or animation command.
// Keep these controls and event cues independent of the pack's legacy intros.
fn runtime_group(id: &str) -> Option<&'static str> {
    Some(match id {
        "SFX_TITLE_SCREEN_ENTRANCE"
        | "SFX_MENU"
        | "SFX_WRONG"
        | "SFX_READ_TEXT_2"
        | "SFX_SAVE"
        | "SFX_BOOT_PC"
        | "SFX_SHUT_DOWN_PC"
        | "SFX_CHOOSE_PC_OPTION"
        | "SFX_CHANGE_DEX_MODE"
        | "SFX_TRANSACTION" => "Menus & PC",
        "SFX_CALL" | "SFX_HANG_UP" | "SFX_NO_SIGNAL" => "Phone",
        "SFX_BUMP"
        | "SFX_ENTER_DOOR"
        | "SFX_EXIT_BUILDING"
        | "SFX_JUMP_OVER_LEDGE"
        | "SFX_WARP_FROM"
        | "SFX_WARP_TO"
        | "SFX_TRAIN_ARRIVED"
        | "SFX_FLY"
        | "SFX_SURF"
        | "SFX_FLASH"
        | "SFX_STRENGTH"
        | "SFX_SECOND_PART_OF_ITEMFINDER" => "Field",
        "SFX_THROW_BALL" | "SFX_BALL_BOUNCE" | "SFX_BALL_POOF" | "SFX_BALL_WOBBLE"
        | "SFX_MASTER_BALL" | "SFX_CAUGHT_MON" => "Capture",
        "SFX_GET_EGG" | "SFX_EGG_CRACK" | "SFX_EGG_HATCH" | "SFX_2_BOOPS" => "Eggs",
        "SFX_EXP_BAR"
        | "SFX_HIT_END_OF_EXP_BAR"
        | "SFX_FAINT"
        | "SFX_SHINE"
        | "SFX_SWITCH_POKEMON"
        | "SFX_MOVE_DELETED"
        | "SFX_SANDSTORM"
        | "SFX_POISON" => "Battle",
        "SFX_ITEM"
        | "SFX_GET_TM"
        | "SFX_FANFARE"
        | "SFX_DEX_FANFARE_20_49"
        | "SFX_DEX_FANFARE_50_79"
        | "SFX_DEX_FANFARE_80_109"
        | "SFX_DEX_FANFARE_200_229"
        | "SFX_DEX_FANFARE_230_PLUS" => "Rewards",
        "SFX_CHOOSE_A_CARD"
        | "SFX_GET_COIN_FROM_SLOTS"
        | "SFX_QUIT_SLOTS"
        | "SFX_SLOT_MACHINE_START"
        | "SFX_STOP_SLOT"
        | "SFX_PLACE_PUZZLE_PIECE_DOWN"
        | "SFX_GOT_SAFARI_BALLS"
        | "SFX_POKEBALLS_PLACED_ON_TABLE"
        | "SFX_2ND_PLACE"
        | "SFX_3RD_PLACE"
        | "SFX_PRESENT" => "Game Corner",
        _ => return None,
    })
}

fn display_name(id: &str) -> String {
    if let Some(cue) = id.strip_prefix("SFX_MN_")
        && let Some((attack, phase)) = cue.rsplit_once('_')
        && crystal_assets::LAKELIGHT_MOVES.contains(&attack)
    {
        let phase = match phase {
            "CAST" => "Windup",
            "HIT" => "Impact",
            _ => return title_case(cue),
        };
        return format!("{} · {phase}", title_case(attack));
    }
    match id {
        "SFX_2_BOOPS" => "Egg Check",
        "SFX_4_NOTE_DITTY" => "Four-Note Ditty",
        "SFX_2ND_PLACE" => "Second Place",
        "SFX_3RD_PLACE" => "Third Place",
        "SFX_CAUGHT_MON" => "Pokémon Caught",
        "SFX_SWITCH_POKEMON" => "Switch Pokémon",
        "SFX_CHANGE_DEX_MODE" => "Change Pokédex Mode",
        "SFX_SECOND_PART_OF_ITEMFINDER" => "Itemfinder Signal",
        "SFX_READ_TEXT_2" => "Advance Text",
        "SFX_POKEBALLS_PLACED_ON_TABLE" => "Poké Balls on the Table",
        "SFX_DEX_FANFARE_50_79" => "Level Up",
        "SFX_DEX_FANFARE_20_49" => "Pokédex Fanfare 1",
        "SFX_DEX_FANFARE_80_109" => "Tamarack’s Rating 1",
        "SFX_DEX_FANFARE_200_229" => "Tamarack’s Rating 2",
        "SFX_DEX_FANFARE_230_PLUS" => "Tamarack’s Rating 3",
        _ => return title_case(id.trim_start_matches("SFX_")),
    }
    .to_owned()
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::{animation_effects, runtime_group};

    #[test]
    fn lakelight_credits_both_phases_by_move_name() {
        assert_eq!(
            super::display_name("SFX_MN_LOON_ECHO_CAST"),
            "Loon Echo · Windup"
        );
        assert_eq!(
            super::display_name("SFX_MN_LOON_ECHO_HIT"),
            "Loon Echo · Impact"
        );
    }

    #[test]
    fn follows_shared_hits_once_and_ignores_cries_and_unlinked_effects() {
        let animations = BTreeMap::from([
            ("A".into(), vec!["anim_call B".into(), "anim_cry 0".into()]),
            (
                "B".into(),
                vec!["anim_sound 1, 0, SFX_HIT".into(), "anim_loop 2, A".into()],
            ),
            ("C".into(), vec!["anim_sound 0, 1, SFX_UNUSED".into()]),
        ]);
        assert_eq!(
            animation_effects(&animations, "A"),
            BTreeSet::from(["SFX_HIT"])
        );
        assert_eq!(runtime_group("SFX_SAVE"), Some("Menus & PC"));
        assert_eq!(runtime_group("SFX_INTRO_SUICUNE_1"), None);
    }
}
