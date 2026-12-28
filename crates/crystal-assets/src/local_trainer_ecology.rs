//! Reviewed ordinary trainer partners, matched to their real local ecosystem.
//! No stored trainer, metadata, reward, trigger, AI flags, or actor is changed.
//! Apply to the prepared battle copy after Journey levels/moves. Old saves can
//! still validate their complete previous parties; the Guide asks that same
//! production battle preparation, rather than substituting an unrelated list.
use crate::GameDataSet;
use anyhow::Result;
use crystal_core::models::{LearnedMove, Move, PokemonSpecies, Trainer, TrainerPartyPokemon};
use crystal_core::world::encounters::WildEncounterTable;
use serde::Deserialize;
use std::{collections::BTreeSet, sync::OnceLock};

#[derive(Debug, Deserialize)]
struct Swap {
    trainer: String,
    map: String,
    slot: usize,
    old: String,
    new: String,
    level: u8,
    high: u8,
    source: String,
    caught: String,
    access: String,
    #[serde(default)]
    weather: Option<String>,
    #[serde(default)]
    phase: Option<String>,
    #[serde(default,rename="sourceLevel")]
    source_level: Option<u8>,
}
fn swaps() -> &'static [Swap] {
    static ROWS: OnceLock<Vec<Swap>> = OnceLock::new();
    ROWS.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../planning/minnesota/revisions/1227-local-trainer-ecology/teams.json"
        ))
        .expect("reviewed local trainer receipts")
    })
}
// A second narrow review retains the earlier 204-member projection as a
// separately valid complete save alternative. No earlier reviewed slot changes.
fn refinements() -> &'static [Swap] {
    static ROWS: OnceLock<Vec<Swap>> = OnceLock::new();
    ROWS.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../planning/minnesota/revisions/1227-local-trainer-ecology/refinement-teams.json"
        ))
        .expect("reviewed local trainer refinement receipts")
    })
}
// The third receipt is intentionally disjoint from the first two stages,
// so complete prior save parties remain valid independently.
fn seasonal_rows() -> &'static [Swap] {
    static ROWS: OnceLock<Vec<Swap>> = OnceLock::new();
    ROWS.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../planning/minnesota/revisions/1227-local-trainer-ecology/seasonal-teams.json"
        )).expect("reviewed seasonal trainer receipts")
    })
}
// Fourth receipt: improve exact early class identities. Willow's
// older complete local party remains a separate accepted resume version.
fn identity_rows() -> &'static [Swap] {
    static ROWS: OnceLock<Vec<Swap>> = OnceLock::new();
    ROWS.get_or_init(|| serde_json::from_str(include_str!(
        "../../../planning/minnesota/revisions/1227-local-trainer-ecology/identity-teams.json"
    )).expect("reviewed early trainer identity receipts"))
}
pub(crate) fn applies(data: &GameDataSet, id: &str) -> bool {
    data.competitive_battles
        && !data.minnesota_trainer_scaling
        && !data.trainer_rematches
        && data.maps.contains_key("MnBoundaryIntake")
        && swaps().iter().chain(refinements()).chain(seasonal_rows()).chain(identity_rows()).any(|s| s.trainer == id)
}
fn table_has(table: &WildEncounterTable, name: &str) -> bool {
    table
        .morning
        .iter()
        .chain(&table.day)
        .chain(&table.night)
        .any(|s| s.species == name)
}
fn origin(data: &GameDataSet, s: &Swap) -> bool {
    let name = s.caught.as_str();
    let map = s.source.as_str();
    let Some(room) = data.maps.get(map) else {
        return false;
    };
    match s.access.as_str() {
        "grass" => data.wild_encounters.get(map).is_some_and(|w| {
            w.grass_rates
                .as_ref()
                .is_some_and(|r| r.values().any(|v| *v > 0))
                && w.grass.as_ref().is_some_and(|t| table_has(t, name))
                || w.zones
                    .iter()
                    .any(|z| z.grass_rates.values().any(|r| *r > 0) && table_has(&z.grass, name))
        }),
        "water" => data.wild_encounters.get(map).is_some_and(|w| {
            w.water_rate.is_some_and(|r| r > 0)
                && w.water.as_ref().is_some_and(|t| table_has(t, name))
        }),
        "headbutt" => data
            .field_encounters
            .get(map)
            .and_then(|f| f.tables.get("headbutt"))
            .is_some_and(|t| {
                t.common
                    .iter()
                    .chain(&t.rare)
                    .any(|e| e.species == name && e.weight > 0)
            }),
        "OLD_ROD" | "GOOD_ROD" | "SUPER_ROD" => {
            let group = room
                .attributes
                .fishing_group
                .as_ref()
                .and_then(|g| data.fishing.groups.get(g));
            group
                .and_then(|g| g.rod_tables.get(&s.access))
                .is_some_and(|tab| {
                    tab.slots.iter().any(|slot| {
                        slot.species.as_deref() == Some(name)
                            || slot
                                .time_group
                                .as_ref()
                                .and_then(|g| data.fishing.time_groups.get(g))
                                .is_some_and(|t| t.day_species == name || t.night_species == name)
                    })
                })
        }
        _ => false,
    }
}
// A refinement must have an actual native source slot no higher than its
// trainer. Preserve earlier broad ecology policies instead of retroactively
// rejecting their explicitly reviewed historical parties.
fn origin_at_or_below(data: &GameDataSet, s: &Swap, level: u8) -> bool {
    let name = s.caught.as_str();
    let map = s.source.as_str();
    let has_level = |slots: &[crystal_core::world::encounters::WildEncounter]| {
        slots.iter().any(|row| row.species == name && row.level <= level)
    };
    let timed_grass = |rates: &std::collections::BTreeMap<String, u8>, table: &WildEncounterTable| {
        use crystal_core::world::encounters::TimeOfDay;
        [TimeOfDay::Morning, TimeOfDay::Day, TimeOfDay::Night]
            .into_iter()
            .any(|time| {
                rates.get(time.as_key()).is_some_and(|rate| *rate > 0)
                    && has_level(table.slots(time))
            })
    };
    if !origin(data, s) {
        return false;
    }
    match s.access.as_str() {
        "grass" => data.wild_encounters.get(map).is_some_and(|w| {
            w.grass_rates.as_ref().zip(w.grass.as_ref())
                .is_some_and(|(rates, table)| timed_grass(rates, table))
                || w.zones.iter().any(|z| timed_grass(&z.grass_rates, &z.grass))
        }),
        "water" => data.wild_encounters.get(map).is_some_and(|w| {
            w.water_rate.is_some_and(|r| r > 0)
                && w.water.as_ref().is_some_and(|table| {
                    has_level(&table.morning) || has_level(&table.day) || has_level(&table.night)
                })
        }),
        "headbutt" => data
            .field_encounters
            .get(map)
            .and_then(|f| f.tables.get("headbutt"))
            .is_some_and(|t| {
                t.common
                    .iter()
                    .chain(&t.rare)
                    .any(|e| e.species == name && e.weight > 0 && e.level <= level)
            }),
        // No conditional higher-rod substitutions were authorized by this
        // particular second review.
        _ => false,
    }
}
/// Prove the actual timed seasonal catch, including its positive native
/// rate and level. Never infer a winter encounter from a raw green table.
fn seasonal_origin(data: &GameDataSet, s: &Swap, level: u8) -> bool {
    use crystal_core::{state::GameState, systems::time::GameDate, world::encounters::TimeOfDay};
    if !matches!(s.access.as_str(), "grass" | "GOOD_ROD" | "OLD_ROD") || !data.maps.contains_key(&s.source)
        || !data.runtime_map_metadata_for_name(&s.source).is_ok_and(|m|matches!(m.environment.as_str(),"ROUTE"|"TOWN")) {
        return false;
    }
    let (time,hour)=match s.phase.as_deref() {
        Some("morning")=>(TimeOfDay::Morning,7),
        Some("day")=>(TimeOfDay::Day,12),
        Some("night")=>(TimeOfDay::Night,22),
        _=>return false,
    };
    let date=match s.weather.as_deref() {
        Some("green")=>GameDate::new(2026,7,1),
        Some("snow")=>GameDate::new(2026,1,3),
        _=>return false,
    };
    let mut state=GameState::reset_wram_for_new_game();
    state.time.update_server_datetime(date,hour,0,0);
    let snow=crystal_core::northstar::winter_water::snow_cover(&state.time);
    if snow != (s.weather.as_deref()==Some("snow")) {return false;}
    if matches!(s.access.as_str(), "GOOD_ROD" | "OLD_ROD") {
        // Exact native inclusive threshold rolls, not just a named species in
        // an inactive table. Good Rod is a free Route 3 gift before Route 7;
        // the Old Rod is given on Route 1, even before the first badge.
        let rod_available = if s.access == "OLD_ROD" {
            data.maps.get("MnDriftlessFishingGuruHouse")
                .and_then(|m| m.scripts.get("MnDriftlessFishingGuruHouseGuru"))
                .and_then(serde_json::Value::as_array)
                .is_some_and(|rows| rows.iter().any(|r| r["command"] == "verbosegiveitem"
                    && r["args"] == serde_json::json!(["OLD_ROD", "1"])))
        } else {
            data.maps.contains_key("MnRiverValleyFishingGuruHouse")
        };
        if snow || !rod_available { return false; }
        let Some(group)=data.maps[&s.source].attributes.fishing_group.as_deref() else {return false};
        if !data.fishing.groups.get(group).is_some_and(|g|g.bite_threshold>0) {return false;}
        return (0..=u8::MAX).any(|roll|crystal_core::world::fishing::resolve_fishing_slot(
            &data.fishing,group,&s.access,time,roll
        ).is_ok_and(|e|e.species==s.caught && e.level<=level && s.source_level==Some(e.level)));
    }
    let Some(wild)=data.wild_encounters.get(&s.source) else {return false};
    let qualifies=|source: &crystal_core::world::encounters::WildEncounterData|{
        if !source.grass_rates.as_ref().and_then(|r|r.get(time.as_key())).is_some_and(|r|*r>0){return false;}
        let adjusted=crate::game_data_encounter_surfaces::seasonal(source,&s.source,&state.time,&data.pokemon);
        adjusted.as_ref().unwrap_or(source).grass.as_ref().is_some_and(|table| {
            table.slots(time).iter().any(|e| e.species==s.caught && e.level<=level
                && s.source_level==Some(e.level))
        })
    };
    qualifies(wild) || wild.zones.iter().any(|zone|{
        let mut source=wild.clone();source.grass=Some(zone.grass.clone());
        source.grass_rates=Some(zone.grass_rates.clone());source.zones.clear();
        qualifies(&source)
    })
}
fn family_root<'a>(data: &'a GameDataSet, mut species: &'a str) -> &'a str {
    // Protect against malformed branching/cycles in an unrelated modpack.
    for _ in 0..8 {
        let Some((parent, _)) = data
            .evolutions
            .0
            .iter()
            .find(|(_, rows)| rows.iter().any(|e| e.species == species))
        else {
            break;
        };
        species = parent;
    }
    species
}
fn legal_descendant(data: &GameDataSet, caught: &str, new: &str, level: u8) -> bool {
    if caught == new {
        // A directly caught stage can be lower than its evolution threshold
        // in another game, but an ordinary opponent must never gain an early
        // level evolution as an incidental result of this ecology pass.
        return !data
            .evolutions
            .0
            .values()
            .flatten()
            .any(|e| e.species == new && e.level.is_some_and(|l| l > level));
    }
    let mut queue = vec![caught];
    let mut visited = BTreeSet::new();
    while let Some(s) = queue.pop() {
        if !visited.insert(s) {
            continue;
        }
        if s == new {
            return true;
        }
        if let Some(rows) = data.evolutions.0.get(s) {
            for e in rows {
                if e.level.is_none_or(|l| l <= level) {
                    queue.push(e.species.as_str());
                }
            }
        }
    }
    false
}
fn bst(s: &PokemonSpecies) -> u16 {
    let b = &s.base_stats;
    b.hp + b.attack + b.defense + b.special_attack + b.special_defense + b.speed
}
fn is_attack(m: &Move) -> bool {
    m.power > 1
        && m.pp > 0
        && !matches!(
            m.name.as_str(),
            "EXPLOSION" | "SELFDESTRUCT" | "STRUGGLE" | "CURD_CRUNCH"
        )
}
fn natural_moves(
    data: &GameDataSet,
    slot: &TrainerPartyPokemon,
    new: &PokemonSpecies,
) -> Option<Vec<LearnedMove>> {
    let old_moves = data.learnsets.get(&slot.species)?;
    let old_power = slot
        .moves
        .iter()
        .filter_map(|m| data.moves.get(&m.name))
        .chain(
            old_moves
                .iter()
                .filter(|l| l.0 <= slot.level)
                .filter_map(|l| data.moves.get(&l.1)),
        )
        .filter(|m| is_attack(m))
        .map(|m| m.power)
        .max()
        .unwrap_or(40);
    let cap = 40_u16.max(old_power.saturating_add(10));
    let mut candidates: Vec<_> = data
        .learnsets
        .get(&new.id)?
        .iter()
        .filter(|row| row.0 <= slot.level)
        .filter_map(|row| data.moves.get(&row.1))
        .filter(|m| m.pp > 0)
        .collect();
    candidates.sort_by_key(|m| m.source_index);
    candidates.dedup_by_key(|m| m.source_index);
    let stab = |m: &Move| m.move_type == new.type1 || m.move_type == new.type2;
    let mut attack: Vec<_> = candidates
        .iter()
        .copied()
        .filter(|m| is_attack(m) && m.power <= cap)
        .collect();
    // No stronger fixed-damage, OHKO or high-level surprise was introduced.
    if attack.is_empty() {
        return None;
    }
    attack.sort_by_key(|m| {
        std::cmp::Reverse((
            stab(m),
            u32::from(m.power) * u32::from(m.accuracy.max(80)),
            m.power,
            m.source_index,
        ))
    });
    let mut chosen = vec![attack[0]];
    if let Some(second) = attack
        .iter()
        .copied()
        .find(|m| m.move_type != chosen[0].move_type)
    {
        chosen.push(second);
    }
    // Ordinary field partners should always show one honest attack. Add an
    // earlier natural technique rather than machines or arbitrary coverage.
    let support = candidates.iter().copied().filter(|m| {
        m.power == 0
            && matches!(
                m.name.as_str(),
                "GROWL"
                    | "LEER"
                    | "TAIL_WHIP"
                    | "DEFENSE_CURL"
                    | "HARDEN"
                    | "SAND_ATTACK"
                    | "GROWTH"
                    | "FOCUS_ENERGY"
                    | "QUICK_GUARD"
                    | "AGILITY"
                    | "AMNESIA"
                    | "BARRIER"
                    | "REFLECT"
                    | "LIGHT_SCREEN"
                    | "SCARY_FACE"
                    | "STUN_SPORE"
                    | "POISONPOWDER"
                    | "SUPERSONIC"
                    | "CONFUSE_RAY"
                    | "SING"
                    | "STRING_SHOT"
                    | "SMOKESCREEN"
                    | "MIST"
                    | "PROTECT"
            )
    });
    if let Some(m) = support.max_by_key(|m| {
        data.learnsets[&new.id]
            .iter()
            .filter(|r| r.1 == m.name && r.0 <= slot.level)
            .map(|r| r.0)
            .max()
            .unwrap_or(0)
    }) {
        chosen.push(m);
    }
    for m in attack {
        if chosen.len() >= 4 {
            break;
        }
        if !chosen.iter().any(|x| x.name == m.name) {
            chosen.push(m);
        }
    }
    Some(
        chosen
            .into_iter()
            .map(|m| LearnedMove {
                name: m.name.clone(),
                current_pp: m.pp,
                pp_ups: 0,
            })
            .collect(),
    )
}

pub(crate) fn prepare(data: &GameDataSet, team: &mut Trainer) -> Result<bool> {
    prepare_rows(data, team, swaps(), false,false)
}

/// Apply only the eight reviewed new slots to the existing prepared party.
/// Keeping this separate permits exact previous ecology teams to resume.
pub(crate) fn refine(data: &GameDataSet, team: &mut Trainer) -> Result<bool> {
    prepare_rows(data, team, refinements(), true,false)
}

/// Apply only the new ordinary season-matched partners. Existing weather
/// does not mutate a trainer's current team; the partner was caught locally.
pub(crate) fn seasonal_refine(data: &GameDataSet, team: &mut Trainer) -> Result<bool> {
    prepare_rows(data, team, seasonal_rows(), true,true)
}

pub(crate) fn identity_refine(data: &GameDataSet, team: &mut Trainer) -> Result<bool> {
    prepare_rows(data, team, identity_rows(), true, true)
}

fn prepare_rows(
    data: &GameDataSet,
    team: &mut Trainer,
    rows: &[Swap],
    strict_source_level: bool,
    seasonal_source: bool,
) -> Result<bool> {
    if !applies(data, &team.trainer_id) {
        return Ok(false);
    }
    let mut changed = false;
    for s in rows.iter().filter(|s| s.trainer == team.trainer_id) {
        let Some(slot) = team.party.get(s.slot) else {
            continue;
        };
        if slot.species != s.old || slot.level < s.level || slot.level > s.high {
            continue;
        }
        let source_ok=if seasonal_source {
            seasonal_origin(data,s,slot.level)
        } else {
            origin(data,s) && (!strict_source_level || origin_at_or_below(data,s,slot.level))
        };
        if !source_ok {continue;}
        // Bind to the actual owning encounter, never a coincidentally named
        // trainer from a different edition or a new future event.
        let Some(owner) = data.maps.get(&s.map) else {
            continue;
        };
        if !owner
            .trainer_scripts
            .values()
            .any(|r| r.trainer_id == s.trainer)
            && !owner
                .scripted_trainer_battles
                .iter()
                .any(|r| r.request.trainer_id == s.trainer)
        {
            continue;
        }
        let (Some(old), Some(new)) = (data.pokemon.get(&s.old), data.pokemon.get(&s.new)) else {
            continue;
        };
        if new.catch_rate <= 15
            || crate::starter_habitats::StarterHabitats::starter(&s.new).is_some()
            || !legal_descendant(data, &s.caught, &s.new, slot.level)
            || bst(old).abs_diff(bst(new)) > 60
        {
            continue;
        }
        if team
            .party
            .iter()
            .enumerate()
            .any(|(i, p)| i != s.slot && family_root(data, &p.species) == family_root(data, &s.new))
        {
            continue;
        }
        let Some(moves) = natural_moves(data, slot, new) else {
            continue;
        };
        let slot = &mut team.party[s.slot];
        slot.species.clone_from(&s.new);
        slot.moves = moves;
        changed = true;
    }
    Ok(changed)
}

impl GameDataSet {
    /// Allow analytics and regression tests to recognize reviewed substitutions
    /// without treating an unrelated species as equivalent. Effective habitat
    /// ownership is always checked against the installed runtime tables.
    pub fn local_trainer_ecology_replacement(
        &self,
        id: &str,
        index: usize,
        old: &str,
        new: &str,
    ) -> bool {
        let matches = |s: &Swap| s.trainer == id && s.slot == index && s.old == old && s.new == new;
        applies(self, id)
            && (swaps().iter().any(|s| matches(s) && origin(self, s))
                || refinements()
                    .iter()
                    .any(|s| matches(s) && origin_at_or_below(self, s, s.level))
                || seasonal_rows().iter().chain(identity_rows()).any(|s| matches(s)&&seasonal_origin(self,s,s.level))
                // Authored-to-final analytics can acknowledge the exact two
                // validated Willow transitions without declaring unrelated
                // old/current members interchangeable for save validation.
                || identity_rows().iter().any(|last| last.trainer==id && last.slot==index && last.new==new
                    && seasonal_origin(self,last,last.level)
                    && swaps().iter().any(|first|first.trainer==id && first.slot==index && first.old==old
                        && first.new==last.old && origin(self,first))))
    }
}
