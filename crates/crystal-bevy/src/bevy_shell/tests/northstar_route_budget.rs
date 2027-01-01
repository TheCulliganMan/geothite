//! Independent budget checkpoints. No walking, save I/O or synthetic XP.
use super::super::mark_runtime_snapshot_dirty;
use super::{
    battle_render_regression_app, held_picnic, interior_life, render_live_battle_canvas_for_test,
    winona,
};
use anyhow::{Context, Result, ensure};
use crystal_assets::GameDataSet;
use crystal_core::battle::damage::{DamageContext, calculate_damage};
use crystal_core::battle::start::{
    TrainerBattleRequest, TrainerBattleStartStatus, activate_trainer_battle_start_status,
    trainer_battle_start_from_trainer,
};
use crystal_core::input::GameButton;
use crystal_core::models::{Dv, Pokemon};
use crystal_core::state::GameState;
use crystal_core::systems::battle_rewards::{
    TrainerExperience, trainer_experience_award, wild_experience_award,
};
use crystal_core::systems::experience::calculate_experience;
use std::{env, fs, path::PathBuf};

// The bluff accepts any two wins. The Capitol and beach each allow one student
// plus a puzzle. The sun puzzle replaces the third garden student.
// Relay powers the cell, the depot supplies the manifest, Reed
// blocks drill shutdown and the intake bypass. Ely checks all eight badges
// and survey restoration. No guard sightline or optional Lena award assumed.
const ROUTE: &[&str] = &[
    "REED_WINONA",
    "first",
    "second",
    "farm",
    "GYM_1_TRAINER_1",
    "GYM_1_TRAINER_2",
    "GYM_1",
    "GYM_2_TRAINER_1",
    "GYM_2_TRAINER_2",
    "GYM_2",
    "REED_RELAY",
    "ICE_ENFORCER",
    "GYM_3_TRAINER_1",
    "GYM_3_TRAINER_2",
    "GYM_3",
    "LODE_COURIER",
    "REED_STPAUL",
    "capitol",
    "GYM_4",
    "GYM_5_TRAINER_1",
    "GYM_5_TRAINER_2",
    "GYM_5",
    "beach",
    "GYM_6",
    "GYM_7_TRAINER_1",
    "GYM_7_TRAINER_2",
    "GYM_7",
    "LODE_FOREMAN",
    "REED_MINE",
    "GYM_8_TRAINER_1",
    "GYM_8_TRAINER_2",
    "GYM_8_TRAINER_3",
    "GYM_8",
    "LODE_CHIEF",
    "REED_BOUNDARY",
    "LEAGUE_1",
    "LEAGUE_2",
    "LEAGUE_3",
    "HALDEN_FIRST",
    "CHAMPION",
];

fn extras(step: &str) -> &'static [&'static str] {
    match step {
        "first" => &["@01"],
        "GYM_1_TRAINER_1" => &["REED_ROCHESTER"],
        "GYM_2_TRAINER_1" => &["@02", "prairie", "R02_T01"],
        "REED_RELAY" => &["@03", "R03_T01", "ICE_CARGO_GUARD"],
        "LODE_COURIER" => &["R04_T01"],
        "GYM_5_TRAINER_1" => &["R05_T01"],
        "beach" => &["@06", "R06_T01"],
        "GYM_7_TRAINER_1" => &["R07_T01"],
        "REED_MINE" => &["LODE_ARC_ACCESS"],
        "LODE_CHIEF" => &["@11", "R11_T01"],
        _ => &[],
    }
}

// Recreate recorded enemy identities from the preceding local release.
// The production save validator must accept both these teams and new ones.
fn opponent(
    data: &GameDataSet,
    state: &GameState,
    id: &str,
    prior: bool,
) -> Result<TrainerBattleStartStatus> {
    let t = data.trainers.get(id).context("unknown checkpoint")?;
    let req = if let Some((map, _)) = location(id) {
        data.maps[map]
            .scripted_trainer_battles
            .iter()
            .find(|b| b.request.trainer_id == id)
            .context("missing authored encounter")?
            .request
            .clone()
    } else {
        TrainerBattleRequest::new(&t.trainer_class, id, "")
    };
    if !prior {
        return data.trainer_battle_start(state, req);
    }
    let ace = match id {
        "MN_GYM_3_TRAINER_1" => 16,
        "MN_GYM_3_TRAINER_2" => 17,
        "MN_REED_RELAY" => 20,
        "MN_GYM_4" | "MN_GYM_4_WORKSHOP" => 24,
        "MN_REED_STPAUL" => 25,
        "MN_GYM_6" => 33,
        "MN_GYM_7" => 39,
        "MN_REED_MINE" => 39,
        "MN_GYM_8" => 43,
        "MN_REED_BOUNDARY" => 45,
        "MN_LEAGUE_1" => 46,
        "MN_LEAGUE_2" => 47,
        "MN_LEAGUE_3" => 48,
        "MN_HALDEN_FIRST" => 49,
        "MN_CHAMPION" => 50,
        _ if id.starts_with("MN_JOSIE_")
            || matches!(
                id,
                "MN_R01_T01" | "MN_R01_T02" | "MN_R01_T03" | "MN_R02_T01" | "MN_R03_T01"
            )
            || id.starts_with("MN_GYM_1")
            || id.starts_with("MN_GYM_2")
            || matches!(
                id,
                "MN_REED_ROCHESTER"
                    | "MN_CAVE_DRIFTLESS_ROOKIE"
                    | "MN_R02_T02"
                    | "MN_R02_T03"
                    | "MN_R03_T02"
                    | "MN_R03_T03"
                    | "MN_R03_T04"
            ) =>
        {
            return data.trainer_battle_start(state, req);
        }
        _ => 100,
    };
    let mut old = t.clone();
    let drop = t
        .party
        .iter()
        .map(|m| m.level)
        .max()
        .context("empty team")?
        .saturating_sub(ace);
    for m in &mut old.party {
        m.level -= drop;
        if id == "MN_GYM_7" && m.species == "ZIZALITH" {
            m.level = 38;
        }
    }
    Ok(TrainerBattleStartStatus::Started(
        trainer_battle_start_from_trainer(
            &old,
            &data.pokemon,
            &data.learnsets,
            &data.moves,
            &data.growth_rates,
            req,
        )?,
    ))
}

fn raise(data: &GameDataSet, mon: &mut Pokemon, xp: i32) -> Result<()> {
    let total = mon.experience + xp;
    let mut lv = mon.level;
    while lv < 100
        && total >= calculate_experience(&data.growth_rates, &mon.species.growth_rate, lv + 1)?
    {
        lv += 1;
    }
    if lv != mon.level {
        let source = &mon.species.id;
        let next = data
            .evolutions
            .0
            .get(source)
            .and_then(|ev| {
                ev.iter()
                    .find(|e| e.method == "LEVEL" && e.level.is_some_and(|n| n <= lv))
            })
            .map_or(source, |e| &e.species);
        let mut grown = data.create_pokemon(next, lv, mon.dvs)?;
        // Retain prior lessons, accepting new ones in order (no TMs or tutors).
        grown.moves.clone_from(&mon.moves);
        for entry in &data.learnsets[source] {
            let (level, name) = (&entry.0, &entry.1);
            if *level > mon.level && *level <= lv && !grown.moves.iter().any(|m| m.name == *name) {
                if grown.moves.len() == 4 {
                    grown.moves.remove(0);
                }
                grown.moves.push(crystal_core::models::LearnedMove {
                    name: name.clone(),
                    current_pp: data.moves[name].pp,
                    pp_ups: 0,
                });
            }
        }
        *mon = grown;
    }
    mon.experience = total;
    Ok(())
}

fn pressure(data: &GameDataSet, lead: &Pokemon, foes: &[Pokemon]) -> u32 {
    foes.iter()
        .flat_map(|foe| {
            foe.moves.iter().filter_map(move |m| {
                let attack = &data.moves[&m.name];
                if attack.power <= 1 {
                    return None;
                }
                let hit = calculate_damage(
                    foe,
                    lead,
                    attack,
                    &data.battle_stat_multipliers,
                    &data.type_categories,
                    &data.type_effectiveness,
                    &data.weather_modifiers,
                    DamageContext {
                        random_roll: 236,
                        ..Default::default()
                    },
                )
                .ok()?;
                Some(u32::from(hit.damage) * 100 / u32::from(lead.max_hp))
            })
        })
        .max()
        .unwrap_or(0)
}

fn location(id: &str) -> Option<(&'static str, (i16, i16))> {
    Some(match id {
        "MN_REED_RELAY" => ("MnIceRelayFloor", (21, 5)),
        "MN_GYM_5" => ("MnStCloudGym", (4, 3)),
        "MN_LODE_CHIEF" => ("MnBoundaryWatersSurveyShelter", (9, 6)),
        "MN_CHAMPION" => ("MnLeagueChampion", (5, 8)),
        _ => return None,
    })
}

fn capture(
    id: &str,
    state: &GameState,
    battle: &TrainerBattleStartStatus,
    prior: bool,
    dir: &std::path::Path,
) -> Result<()> {
    let Some((map, at)) = location(id) else {
        return Ok(());
    };
    let (root, r) = winona::load();
    let mut c = interior_life::fixture_at_tile(&root, &r, map, at);
    let local = c.shell.shell.session_mut().state_mut();
    local.storage.party.clone_from(&state.storage.party);
    local.sync_party_from_storage();
    activate_trainer_battle_start_status(local, battle, &r.data().items)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.wait_frames(128)
        .with_context(|| format!("opening {id}"))?;
    for _ in 0..32 {
        if held_picnic::at_battle_menu(&c) {
            break;
        }
        winona::press(&mut c, GameButton::A);
    }
    ensure!(held_picnic::at_battle_menu(&c), "menu {id}");
    let mut app = battle_render_regression_app(c.shell);
    app.update();
    app.update();
    let phase = if prior { "before" } else { "after" };
    render_live_battle_canvas_for_test(app.world_mut(), id)
        .save(dir.join(format!("{id}-{phase}.png")))?;
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK, optionally NORTHSTAR_BUDGET_DIR for receipts"]
fn first_credits_route_budget() -> Result<()> {
    let (_, r) = winona::load();
    let data = r.data();
    check_lineups(data)?;
    let out = env::var_os("NORTHSTAR_BUDGET_DIR").map(PathBuf::from);
    let mut csv = String::from(
        "starter,pair,workshop,east,extras,prior,step,trainer,party,enemy,max_hit_pct,lead_xp\n",
    );
    for (starter, counter) in [
        ("KINDLIT", "BIRCHIT"),
        ("POUCHID", "KINDLIT"),
        ("BIRCHIT", "POUCHID"),
    ] {
        for pair in [[1, 3], [1, 2], [2, 3]] {
            for (workshop, east) in [(false, false), (false, true), (true, false), (true, true)] {
                for extra in [false, true] {
                    for prior in [true, false] {
                        let route = Route {
                            starter,
                            counter,
                            pair,
                            workshop,
                            east,
                            extra,
                            prior,
                        };
                        route.record(data, &mut csv, None)?;
                    }
                }
            }
        }
    }
    if let Some(dir) = out {
        fs::write(dir.join("budget.csv"), csv)?;
        // Only these two series need a painted frame.
        for prior in [true, false] {
            let route = Route {
                starter: "KINDLIT",
                counter: "BIRCHIT",
                pair: [1, 3],
                workshop: false,
                east: false,
                extra: true,
                prior,
            };
            route.record(data, &mut String::new(), Some(&dir))?;
        }
    }
    Ok(())
}

struct Route {
    starter: &'static str,
    counter: &'static str,
    pair: [u8; 2],
    workshop: bool,
    east: bool,
    extra: bool,
    prior: bool,
}
impl Route {
    fn record(
        self,
        data: &GameDataSet,
        csv: &mut String,
        out: Option<&std::path::Path>,
    ) -> Result<()> {
        let Self {
            starter,
            counter,
            pair,
            workshop,
            east,
            extra,
            prior,
        } = self;
        let mut state = GameState::reset_wram_for_new_game();
        let dvs = Dv::from_non_hp(8, 9, 8, 9);
        state
            .storage
            .party
            .add_pokemon(data.create_pokemon(starter, 5, dvs)?);
        let mut ko = 0;
        for (i, &step) in ROUTE.iter().enumerate() {
            let optional = if extra { extras(step) } else { &[] };
            for &token in optional.iter().chain(std::iter::once(&step)) {
                if let Some(route) = token.strip_prefix('@') {
                    let wild = &data.wild_encounters[&format!("MnR{route}C00R00")]
                        .grass
                        .as_ref()
                        .context("no grass")?
                        .day[0];
                    let catch = data.create_pokemon(&wild.species, wild.level, dvs)?;
                    let xp = wild_experience_award(&data.battle_reward_rules, &catch)?;
                    for (j, mon) in state.storage.party.pokemon.iter_mut().flatten().enumerate() {
                        raise(data, mon, if j == 0 { xp } else { xp / 2 })?;
                    }
                    assert!(state.storage.party.add_pokemon(catch));
                    continue;
                }
                let id = match token {
                    "first" => format!("MN_R01_T0{}", pair[0]),
                    "second" => format!("MN_R01_T0{}", pair[1]),
                    "farm" => format!("MN_JOSIE_FARM_{counter}"),
                    "prairie" => format!("MN_JOSIE_PRAIRIE_{counter}"),
                    "capitol" => format!("MN_GYM_4_TRAINER_{}", if workshop { 2 } else { 1 }),
                    "beach" => format!("MN_GYM_6_TRAINER_{}", if east { 2 } else { 1 }),
                    "GYM_4" if workshop => "MN_GYM_4_WORKSHOP".into(),
                    _ => format!("MN_{token}"),
                };
                state.sync_party_from_storage();
                let battle = opponent(data, &state, &id, prior)?;
                let TrainerBattleStartStatus::Started(b) = &battle else {
                    anyhow::bail!("not started {id}")
                };
                let party = &state.storage.party;
                let lead = party.pokemon[0].as_ref().context("starter")?;
                let team = &b.enemy_party;
                data.validate_saved_trainer_enemy_party_for_player(
                    data.trainers.get(&id).context("missing trainer")?,
                    team,
                    &team[0],
                    "",
                    party,
                )
                .with_context(|| id.clone())?;
                for mon in team {
                    ensure!(
                        mon.moves
                            .iter()
                            .any(|m| data.moves[&m.name].power > 1 && m.current_pp > 0),
                        "no attack {id}"
                    );
                }
                let describe = |p: &Pokemon| format!("{} {}", p.species.id, p.level);
                let friends = party
                    .pokemon
                    .iter()
                    .flatten()
                    .map(describe)
                    .collect::<Vec<_>>()
                    .join(" / ");
                let opponents = team.iter().map(describe).collect::<Vec<_>>().join(" / ");
                if !prior && token == step {
                    let peak = team.iter().map(|m| m.level).max().context("empty team")?;
                    // Gym evolution floors can exceed the solo budget. Other newly
                    // balanced story encounters should stay within three levels.
                    if matches!(
                        step,
                        "REED_RELAY"
                            | "ICE_ENFORCER"
                            | "LODE_COURIER"
                            | "REED_STPAUL"
                            | "REED_MINE"
                            | "REED_BOUNDARY"
                            | "LODE_CHIEF"
                    ) {
                        ensure!(peak <= lead.level + 3, "{id} outpaces {}", lead.level);
                    }
                }
                let hit = pressure(data, lead, team);
                let index = if token == step { i + 1 } else { 0 };
                csv.push_str(&format!("{starter},{}{},{},{east},{extra},{prior},{index},{id},{friends},{opponents},{hit},{}\n",pair[0],pair[1],workshop,lead.experience));
                if let Some(dir) = out {
                    capture(&id, &state, &battle, prior, dir)?;
                }
                for foe in team {
                    let xp = trainer_experience_award(&data.battle_reward_rules, foe)?;
                    let rate = match token {
                        "ICE_CARGO_GUARD" | "LODE_ARC_ACCESS" | "R11_T01" => {
                            TrainerExperience::Diminishing
                        }
                        _ => TrainerExperience::Standard,
                    };
                    let count = state.storage.party.pokemon.iter().flatten().count();
                    let active = if count > 1 && ko % 4 == 3 {
                        1 + (ko / 4) % (count - 1)
                    } else {
                        0
                    };
                    for (j, mon) in state.storage.party.pokemon.iter_mut().flatten().enumerate() {
                        let gain =
                            rate.award(if j == active { xp } else { xp / 2 }, mon.level, foe.level);
                        raise(data, mon, gain)?;
                    }
                    ko += 1;
                }
            }
        }
        Ok(())
    }
}

// Also check the bypassed gym students, every guard and road trainer,
// and untouched rematches against their original pack identities.
fn check_lineups(data: &GameDataSet) -> Result<()> {
    let mut state = GameState::reset_wram_for_new_game();
    state.storage.party.add_pokemon(data.create_pokemon(
        "KINDLIT",
        5,
        Dv::from_non_hp(8, 9, 8, 9),
    )?);
    state.sync_party_from_storage();
    let mut changed = 0;
    for (id, t) in &data.trainers.trainers {
        if !id.starts_with("MN_")
            || id.starts_with("MN_JOSIE_")
            || id.starts_with("MN_RYAN")
            || id == "MN_ADENA_FINAL"
        {
            continue;
        }
        let req = TrainerBattleRequest::new(&t.trainer_class, id, "");
        let TrainerBattleStartStatus::Started(current) = data.trainer_battle_start(&state, req)?
        else {
            continue;
        };
        if current
            .enemy_party
            .iter()
            .map(|m| m.level)
            .eq(t.party.iter().map(|m| m.level))
        {
            continue;
        }
        ensure!(
            !id.contains("REMATCH") && id != "MN_LEAGUE_4" && id != "MN_REED_REFINEMENT",
            "changed postgame {id}"
        );
        let TrainerBattleStartStatus::Started(old) = opponent(data, &state, id, true)? else {
            anyhow::bail!("missing old team {id}")
        };
        for battle in [&current, &old] {
            data.validate_saved_trainer_enemy_party_for_player(
                t,
                &battle.enemy_party,
                &battle.enemy_pokemon,
                "",
                &state.storage.party,
            )
            .with_context(|| format!("resume {id}"))?;
        }
        if current.enemy_party == old.enemy_party {
            continue;
        }
        changed += 1;
        ensure!(current.enemy_party.len() == t.party.len(), "{id} team size");
        for (index, (mon, authored)) in current.enemy_party.iter().zip(&t.party).enumerate() {
            ensure!(
                (mon.species.id == authored.species
                    || data.local_trainer_ecology_replacement(
                        id,
                        index,
                        &authored.species,
                        &mon.species.id
                    ))
                    && mon.item == authored.item
                    && mon.level <= authored.level,
                "identity {id}"
            );
            ensure!(
                mon.moves.iter().any(|m| data.moves[&m.name].power > 1),
                "{id} no attack"
            );
            for m in &mon.moves {
                if !authored.moves.iter().any(|old| old.name == m.name) {
                    ensure!(
                        data.learnsets[&mon.species.id]
                            .iter()
                            .any(|entry| entry.0 <= mon.level && entry.1 == m.name),
                        "{id} illegal replacement {}",
                        m.name
                    );
                }
            }
            for e in data
                .evolutions
                .0
                .values()
                .flatten()
                .filter(|e| e.method == "LEVEL" && e.species == mon.species.id)
            {
                ensure!(
                    e.level.is_none_or(|lv| lv <= mon.level),
                    "{id} early evolution"
                );
            }
        }
    }
    println!("Checked {changed} changed lineups and prior saved teams");
    ensure!(changed >= 100, "missing campaign changes");
    Ok(())
}

/// The exact map encounter catalog and native trainer battle preparation must
/// agree for every reviewed ordinary slot. Disposable state only; no input,
/// travel, combat turns, story mutation, or campaign playthrough.
#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with current Northstar runtime overlays"]
fn northstar_local_trainer_ecology_native_receipt() -> Result<()> {
    let (_, runtime) = winona::load();
    let data = runtime.data();
    // Read the earlier complete 204+9 receipt stage separately. Only the
    // exact newly reviewed Willow winter habitat is disabled; her previous
    // two local substitutions were bound to different source maps.
    let mut receipt_stage=data.clone();
    let zone=receipt_stage.wild_encounters.get_mut("MnR08C00R01").context("Willow habitat")?
        .zones.iter_mut().find(|z|z.id=="MN_GLADE_R08").context("Willow actual glade")?;
    ensure!(zone.grass_rates.insert("day".into(),0)==Some(10),"exact positive native glade encounter rate");
    // A native encounter table by itself is not evidence of an active spawn.
    // Leech Lake's base grass is disabled; Inez must use the actual local
    // night-water source. Nora's Loobit is caught only in active night grass.
    let mut no_water = data.clone();
    no_water.wild_encounters.get_mut("MnLeechLake").context("Leech lake habitat")?
        .water_rate = Some(0);
    ensure!(!no_water.local_trainer_ecology_replacement(
        "MN_ICE_FISHER_LEECH_INEZ", 0, "REEDRAFT", "TROLLURE"
    ), "disabled lake has no qualifying Trollure");
    let mut no_night = data.clone();
    no_night.wild_encounters.get_mut("MnLakeItasca").context("Itasca habitat")?
        .grass_rates.as_mut().context("Itasca grass rates")?.insert("night".into(), 0);
    ensure!(!no_night.local_trainer_ecology_replacement(
        "MN_ICE_FISHER_ITASCA_NORA", 2, "REEDRAFT", "YODELOON"
    ), "daytime grass rate does not activate a night-only Loobit");
    let mut rows: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../../../planning/minnesota/revisions/1227-local-trainer-ecology/teams.json"
    ))?;
    let refinements: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../../../planning/minnesota/revisions/1227-local-trainer-ecology/refinement-teams.json"
    ))?;
    ensure!(rows.len() == 204 && refinements.len() == 9, "reviewed receipt scope");
    let refinement_slots: std::collections::BTreeSet<_> = refinements.iter()
        .map(|r| (r["trainer"].as_str().unwrap().to_owned(), r["slot"].as_u64().unwrap()))
        .collect();
    ensure!(rows.iter().all(|r| !refinement_slots.contains(&(
        r["trainer"].as_str().unwrap().to_owned(), r["slot"].as_u64().unwrap()
    ))), "do not overwrite the original 204 reviewed members");
    rows.extend(refinements);
    let mut grouped = std::collections::BTreeMap::<String, Vec<&serde_json::Value>>::new();
    let mut legacy_data = data.clone();
    for row in &rows {
        let id = row["trainer"].as_str().context("reviewed trainer")?;
        grouped.entry(id.to_owned()).or_default().push(row);
        // The ecology binding requires this actual owning map. The preceding
        // native team programs are otherwise identical and remain available.
        legacy_data
            .maps
            .remove(row["map"].as_str().context("owning map")?);
    }
    let mut checked = 0usize;
    let mut rejected_mix = false;
    let mut rejected_refinement_mix = false;
    let mut previous_ecology_verified = 0;
    for level in [1, 100] {
        let mut state = GameState::reset_wram_for_new_game();
        assert!(state.storage.party.add_pokemon(data.create_pokemon(
            "KINDLIT",
            level,
            Dv::default()
        )?));
        state.sync_party_from_storage();
        for (id, rs) in &grouped {
            let authored = data
                .trainers
                .get(id)
                .with_context(|| format!("missing trainer {id}"))?;
            let owner = &data.maps[rs[0]["map"].as_str().context("owner")?];
            let request = owner
                .trainer_scripts
                .values()
                .find(|r| r.trainer_id == *id)
                .or_else(|| {
                    owner
                        .scripted_trainer_battles
                        .iter()
                        .map(|r| &r.request)
                        .find(|r| r.trainer_id == *id)
                })
                .with_context(|| format!("{id} actual encounter"))?
                .clone();
            let TrainerBattleStartStatus::Started(current) =
                receipt_stage.trainer_battle_start(&state, request.clone())?
            else {
                anyhow::bail!("{id} native current")
            };
            let TrainerBattleStartStatus::Started(old) =
                legacy_data.trainer_battle_start(&state, request.clone())?
            else {
                anyhow::bail!("{id} native legacy")
            };
            ensure!(
                current.enemy_party.len() == old.enemy_party.len(),
                "{id} team size"
            );
            ensure!(
                current
                    .enemy_party
                    .iter()
                    .map(|m| (m.level, &m.item, &m.dvs))
                    .eq(old.enemy_party.iter().map(|m| (m.level, &m.item, &m.dvs))),
                "{id} preserved levels/items/DVs"
            );
            for (i, (a, b)) in current.enemy_party.iter().zip(&old.enemy_party).enumerate() {
                if let Some(row) = rs.iter().find(|r| r["slot"].as_u64() == Some(i as u64)) {
                    ensure!(
                        a.species.id == row["new"].as_str().unwrap()
                            && b.species.id == row["old"].as_str().unwrap(),
                        "{id}/{i} expected old {} new {}, got {} -> {}",
                        row["old"],
                        row["new"],
                        b.species.id,
                        a.species.id
                    );
                    ensure!(
                        data.local_trainer_ecology_replacement(id, i, &b.species.id, &a.species.id),
                        "{id}/{i} effective local origin"
                    );
                    ensure!(
                        a.moves.iter().all(|m| data.learnsets[&a.species.id]
                            .iter()
                            .any(|l| l.0 <= a.level && l.1 == m.name)),
                        "{id}/{i} natural moves"
                    );
                    ensure!(
                        a.moves.iter().any(|m| data.moves[&m.name].power > 1),
                        "{id}/{i} active attack"
                    );
                    checked += 1;
                } else {
                    ensure!(a == b, "{id}/{i} unreviewed mutation");
                }
            }
            for battle in [&current, &old] {
                data.validate_saved_trainer_enemy_party_for_player(
                    authored,
                    &battle.enemy_party,
                    &battle.enemy_pokemon,
                    &request.source_script,
                    &state.storage.party,
                )
                .with_context(|| format!("{id} preserve full saved roster"))?;
            }
            // Rebuild the exact previous 204-member version by restoring
            // only this pass's added slots from the authenticated legacy
            // battle. Earlier reviewed substitutions remain on the party.
            let mut prior = current.enemy_party.clone();
            let mut new_slots = 0;
            for (i, slot) in prior.iter_mut().enumerate() {
                if refinement_slots.contains(&(id.clone(), i as u64)) {
                    *slot = old.enemy_party[i].clone();
                    new_slots += 1;
                }
            }
            if new_slots > 0 && new_slots < rs.len() {
                data.validate_saved_trainer_enemy_party_for_player(
                    authored, &prior, &prior[0], &request.source_script, &state.storage.party,
                ).with_context(|| format!("{id} preserve complete prior ecology version"))?;
                previous_ecology_verified += 1;
            }
            if id == "MN_ICE_FISHER_BOUNDARY_RUTH" {
                ensure!(new_slots == 2, "Ruth's two exact reviewed changes");
                let mut mixed = current.enemy_party.clone();
                mixed[1] = old.enemy_party[1].clone();
                ensure!(data.validate_saved_trainer_enemy_party_for_player(
                    authored, &mixed, &current.enemy_pokemon, &request.source_script, &state.storage.party,
                ).is_err(), "refinement mixture must not resume");
                rejected_refinement_mix = true;
            }
            if !rejected_mix && rs.len() > 1 {
                let slot = rs[1]["slot"].as_u64().unwrap() as usize;
                if slot > 0 {
                    let mut mixed = current.enemy_party.clone();
                    mixed[slot] = old.enemy_party[slot].clone();
                    ensure!(
                        data.validate_saved_trainer_enemy_party_for_player(
                            authored,
                            &mixed,
                            &current.enemy_pokemon,
                            &request.source_script,
                            &state.storage.party
                        )
                        .is_err(),
                        "mixed old/new roster accepted"
                    );
                    rejected_mix = true;
                }
            }
        }
    }
    ensure!(
        checked == rows.len() * 2 && rejected_mix && rejected_refinement_mix && previous_ecology_verified == 2,
        "missing ecology receipt"
    );
    println!(
        "Verified {} native prepared member substitutions across {} trainers at both Guide endpoints, complete legacy/previous/current saves, and mixed-roster rejection",
        rows.len(),
        grouped.len()
    );
    Ok(())
}
/// Exact same native encounter and pressure as the Guide's upstream Fisher.
#[test]
fn upstream_stone_uses_local_riceling_evolution_without_weaker_grass_pressure() -> Result<()> {
    use crystal_core::{systems::time::GameDate, world::encounters::{
        EncounterSurface, TimeOfDay, encounter_threshold, select_wild_encounter,
    }};
    let (_,runtime)=winona::load();
    let data=runtime.data();
    let map="MnMississippiUpstreamWoodsC01R01";
    let id="MN_RIVER_FUN_UPSTREAM_STONE";
    let mut state=GameState::reset_wram_for_new_game();
    state.time.update_server_datetime(GameDate::new(2026,7,1),7,0,0);
    let wild=&data.wild_encounters[map];
    let snapshot=data.guide_encounter_snapshot(&state,wild,EncounterSurface::Water,false)
        .context("actual upstream Surf source")?;
    let rate=encounter_threshold(&snapshot,EncounterSurface::Water,TimeOfDay::Morning,
        None,&data.encounter_music_modifiers,false)?;
    ensure!(rate==10,"exact positive native upstream threshold {rate}/256");
    let mut matches=0;
    for roll in 1..=100 {
        let low=select_wild_encounter(&snapshot,&data.encounter_slot_tables,
            EncounterSurface::Water,TimeOfDay::Morning,roll,0)?.context("native low roll")?;
        let high=select_wild_encounter(&snapshot,&data.encounter_slot_tables,
            EncounterSurface::Water,TimeOfDay::Morning,roll,255)?.context("native high roll")?;
        if low.encounter.species=="RICELING" {
            ensure!(low.slot==2&&low.level==29&&high.level==33&&high.encounter==low.encounter,
                "exact local morning Riceling slot {roll}");
            matches+=1;
        }
    }
    ensure!(matches==10,"native positive 10/100 local Riceling catch");
    ensure!(data.evolutions.0["RICELING"].iter().any(|e|e.species=="REEDRAFT"&&e.level==Some(20)),
        "ordinary evolution before Stone's level 33");
    let owner=&data.maps[map];
    let request=owner.trainer_scripts.values().find(|r|r.trainer_id==id)
        .context("actual upstream Fisher battle request")?.clone();
    ensure!(request.event_flag=="EVENT_MN_RIVER_FUN_UPSTREAM_STONE"
        && owner.objects.iter().any(|o|o.object_identifier.as_deref()==Some(id)),
        "retain the actual local fight and actor");
    let authored=data.trainers.get(id).context("authored Fisher")?;
    ensure!(authored.trainer_class=="FISHER"&&authored.party.len()==2,
        "retain class and two-member team");
    let mut previous=data.clone();
    previous.wild_encounters.get_mut(map).context("native upstream table")?.water_rate=Some(0);
    ensure!(!previous.local_trainer_ecology_replacement(id,1,"RAKEHORN","REEDRAFT"),
        "inactive water must not qualify as a local origin");
    for level in [1,100] {
        let mut state=GameState::reset_wram_for_new_game();
        assert!(state.storage.party.add_pokemon(data.create_pokemon("KINDLIT",level,Dv::default())?));
        state.sync_party_from_storage();
        let TrainerBattleStartStatus::Started(current)=data.trainer_battle_start(&state,request.clone())?
            else{anyhow::bail!("missing current Stone battle")};
        let TrainerBattleStartStatus::Started(old)=previous.trainer_battle_start(&state,request.clone())?
            else{anyhow::bail!("missing preceding Stone battle")};
        ensure!(current.enemy_party.len()==2&&old.enemy_party.len()==2
            &&current.enemy_party[0]==old.enemy_party[0]
            &&current.enemy_party[0].species.id=="KEYPOUT",
            "same two-partner identity, first partner and moves unchanged");
        let a=&current.enemy_party[1];let b=&old.enemy_party[1];
        ensure!(a.species.id=="REEDRAFT"&&b.species.id=="RAKEHORN"
            &&a.level==33&&a.level==b.level&&a.item==b.item&&a.dvs==b.dvs,
            "only the reviewed second partner changes");
        let bst=|p:&Pokemon|{let b=&p.species.base_stats;b.hp+b.attack+b.defense+b.speed+b.special_attack+b.special_defense};
        ensure!(bst(a)==bst(b)&&bst(a)==380&&a.species.type1.as_str()=="GRASS",
            "equal base-stat budget and retained Grass pressure");
        ensure!(a.moves.iter().all(|m|data.learnsets[&a.species.id].iter().any(|l|l.0<=a.level&&l.1==m.name))
            &&a.moves.iter().any(|m|data.moves[&m.name].power>1&&data.moves[&m.name].move_type.as_str()=="GRASS"),
            "the replacement uses real learned Grass attacks");
        let neutral=data.create_pokemon("BRISTUB",33,Dv::default())?;
        let fish=data.create_pokemon("KEYPOUT",33,Dv::default())?;
        let before=pressure(data,&neutral,std::slice::from_ref(b));
        let after=pressure(data,&neutral,std::slice::from_ref(a));
        ensure!(after*100>=before*80,"neutral average-roll pressure {before}% -> {after}%");
        let before_water=pressure(data,&fish,std::slice::from_ref(b));
        let after_water=pressure(data,&fish,std::slice::from_ref(a));
        ensure!(after_water>=before_water,"local water average-roll pressure {before_water}% -> {after_water}%");
        for battle in [&current,&old] {
            data.validate_saved_trainer_enemy_party_for_player(authored,&battle.enemy_party,&battle.enemy_pokemon,
                &request.source_script,&state.storage.party)?;
        }
    }
    Ok(())
}

#[test]
fn seasonal_trainer_ecology_preserves_local_catch_levels_and_complete_prior_parties() -> Result<()> {
    let (_, runtime)=winona::load();
    let data=runtime.data();
    let rows:Vec<serde_json::Value>=serde_json::from_str(include_str!(
        "../../../../../planning/minnesota/revisions/1227-local-trainer-ecology/seasonal-teams.json"
    ))?;
    ensure!(rows.len()==12,"seasonal receipt scope");
    // Eino patrols the actual Route 15 bank. His revised partner is an
    // ordinary, unconditionally catchable local Good Rod resident well
    // below the unchanged trainer level. The Route 3 rod gift precedes it.
    use crystal_core::world::fishing::resolve_fishing_slot;
    let bank="MnR15C00R00";
    let rod=data.maps[bank].attributes.fishing_group.as_deref().context("native shiner bank rod group")?;
    ensure!(rod=="FISHGROUP_MN_ECO_MNR15C00R00" && data.fishing.groups[rod].bite_threshold==128,
        "exact same-map native fishing table and bite rate");
    for phase in [TimeOfDay::Morning,TimeOfDay::Day] {
        let actual=(0..=u8::MAX).filter(|roll|resolve_fishing_slot(&data.fishing,rod,"GOOD_ROD",phase,*roll)
            .is_ok_and(|e|e.species=="RONDIVE"&&e.level==20)).collect::<Vec<_>>();
        ensure!(actual==(231..=255u8).collect::<Vec<_>>(),"actual native/Guide 25 ordinary local rod rolls");
    }
    ensure!(data.maps.contains_key("MnRiverValleyFishingGuruHouse"),
        "real reusable Good Rod gift exists on earlier Route 3");
    ensure!(!(1..=29).any(|level|data.saved_wild_encounter_exists(bank,"PIKEMAN",level)
        || data.saved_wild_encounter_exists(bank,"PIKELING",level)),
        "the former fisher partner was not locally obtainable by this level");
    let actor=data.maps[bank].objects.iter().find(|o|o.object_identifier.as_deref()==Some("MN_R15_T05"))
        .context("native Eino patrol")?;
    ensure!((actor.x,actor.y,actor.radius,actor.move_range_x,actor.move_range_y)==(33,27,3,3,2)
        && actor.spritemovedata=="SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW"
        && actor.object_type=="OBJECTTYPE_TRAINER","authored Eino fight/pressure geometry retained");
    let mut absent_rod=data.clone();
    absent_rod.fishing.groups.get_mut(rod).context("native Eino rod")?.bite_threshold=0;
    ensure!(!absent_rod.local_trainer_ecology_replacement("MN_R15_T05",0,"PIKEMAN","RONDIVE"),
        "disabled local bite source cannot justify the replacement");
    // Early Old Rod fishing is already available by Boyd's Route 3
    // practice battle; prove each positive native roll and the actual free
    // earlier gift rather than assuming a later rod or a higher catch level.
    let boyd_bank="MnR03C00R00";
    let boyd_rod=data.maps[boyd_bank].attributes.fishing_group.as_deref().context("Boyd's native rod group")?;
    ensure!(boyd_rod=="FISHGROUP_MN_ECO_MNR03C00R00" && data.fishing.groups[boyd_rod].bite_threshold==128,
        "actual local Old Rod table and bite rate");
    for phase in [TimeOfDay::Morning,TimeOfDay::Day,TimeOfDay::Night] {
        let actual=(0..=u8::MAX).filter(|roll|resolve_fishing_slot(&data.fishing,boyd_rod,"OLD_ROD",phase,*roll)
            .is_ok_and(|e|e.species=="LEECHIMP"&&e.level==10)).collect::<Vec<_>>();
        ensure!(actual==(218..=255u8).collect::<Vec<_>>(),"ordinary 38/256 local native rolls before Lv11");
    }
    let tutor=&data.maps["MnDriftlessFishingGuruHouse"];
    ensure!(tutor.scripts["MnDriftlessFishingGuruHouseGuru"].as_array().context("earlier rod gift")?.iter()
        .any(|r|r["command"]=="verbosegiveitem"&&r["args"]==serde_json::json!(["OLD_ROD","1"])),
        "actual free Route 1 Old Rod reward precedes Boyd");
    ensure!(!(1..=11).any(|level|data.saved_wild_encounter_exists(boyd_bank,"MUDNIP",level)),
        "former partner has no ordinary same-map capture by the trainer's level");
    let boyd=data.maps[boyd_bank].objects.iter().find(|o|o.object_identifier.as_deref()==Some("MN_R03_T09"))
        .context("native Boyd fisherman")?;
    ensure!((boyd.x,boyd.y,boyd.radius,boyd.move_range_x,boyd.move_range_y)==(30,34,2,0,0)
        && boyd.spritemovedata=="SPRITEMOVEDATA_SPINCOUNTERCLOCKWISE" && boyd.object_type=="OBJECTTYPE_TRAINER",
        "existing sightline and practice fight geometry retained");
    let mut disabled=data.clone();
    disabled.fishing.groups.get_mut(boyd_rod).context("Boyd's local rod")?.bite_threshold=0;
    ensure!(!disabled.local_trainer_ecology_replacement("MN_R03_T09",0,"MUDNIP","LEECHIMP"),"disabled bite source cannot justify replacement");
    let mut ungifted=data.clone();
    ungifted.maps.remove("MnDriftlessFishingGuruHouse");
    ensure!(!ungifted.local_trainer_ecology_replacement("MN_R03_T09",0,"MUDNIP","LEECHIMP"),"missing earlier gift cannot justify a low-level rod replacement");
    // The current local-variety overlay already has Fencicle@47 in the
    // eastern section. Preserve the actual Sten plan through the shared
    // native/Guide seasonal projection on his own western section instead.
    use crystal_core::{systems::time::GameDate, world::encounters::{EncounterSurface, TimeOfDay}};
    let source = data.wild_encounters.get("MnR20C00R00").context("Sten's own grass habitat")?;
    for (date, hour, phase, winter) in [
        (GameDate::new(2026, 1, 3), 7, TimeOfDay::Morning, true),
        (GameDate::new(2026, 1, 3), 12, TimeOfDay::Day, true),
        (GameDate::new(2026, 7, 1), 7, TimeOfDay::Morning, false),
    ] {
        let mut state = GameState::reset_wram_for_new_game();
        state.time.update_server_datetime(date, hour, 0, 0);
        let projected = data.guide_encounter_snapshot(&state, source, EncounterSurface::Grass, true)
            .context("local native encounter snapshot")?;
        ensure!(projected.grass_rates == source.grass_rates, "preserve native encounter rate");
        let entries = projected.grass.as_ref().context("local grass slots")?.slots(phase);
        let mut levels=entries.iter().map(|e|e.level).collect::<Vec<_>>();
        // The preexisting green forecast may swap whole encounter slots.
        // Winter preserves their exact odds/level sequence.
        if !winter { levels.sort_unstable(); }
        ensure!(levels == (42..=48).collect::<Vec<_>>(), "preserve native levels");
        if winter && phase == TimeOfDay::Morning {
            ensure!(entries.iter().map(|e|e.species.as_str()).eq([
                "FENCICLE","LATCHQUILL","PASQUIB","PITCHWICK","THAWBONNET","FLURRIT","SNOWPIP",
            ]), "exact cold-morning species identities, including retained Pitchwick");
        } else {
            ensure!(entries.iter().any(|e|e.species=="PITCHWICK" && e.level==42),
                "ordinary daytime or summer Pitchwick habitat must remain");
        }
    }

    let earlier:Vec<serde_json::Value>=serde_json::from_str(include_str!(
        "../../../../../planning/minnesota/revisions/1227-local-trainer-ecology/teams.json"
    ))?;
    let refinements:Vec<serde_json::Value>=serde_json::from_str(include_str!(
        "../../../../../planning/minnesota/revisions/1227-local-trainer-ecology/refinement-teams.json"
    ))?;
    ensure!(rows.iter().all(|r|!earlier.iter().chain(&refinements).any(|p|p["trainer"]==r["trainer"])),
        "do not invalidate preceding complete receipts");
    let mut without_snow_source=data.clone();
    let source=without_snow_source.wild_encounters.get_mut("MnR05C00R00").context("Route 5 habitat")?;
    if let Some(rates)=&mut source.grass_rates{for rate in rates.values_mut(){*rate=0;}}
    for zone in &mut source.zones{for rate in zone.grass_rates.values_mut(){*rate=0;}}
    ensure!(!without_snow_source.local_trainer_ecology_replacement("MN_R05_T03",1,"TAPACITOR","SQUALLFIN"),
        "disabled seasonal habitat is not evidence");
    for row in rows {
        let id=row["trainer"].as_str().context("trainer id")?;
        let map=row["map"].as_str().context("trainer source map")?;
        let slot=row["slot"].as_u64().context("trainer party slot")? as usize;
        let old=row["old"].as_str().context("old species")?;
        let new=row["new"].as_str().context("new species")?;
        let owner=&data.maps[map];
        let request=owner.trainer_scripts.values().find(|r|r.trainer_id==id)
            .or_else(||owner.scripted_trainer_battles.iter().map(|r|&r.request).find(|r|r.trainer_id==id))
            .context("actual field trainer request")?.clone();
        let authored=data.trainers.get(id).context("authored field trainer")?;
        let mut prior=data.clone();prior.maps.remove(map);
        for level in [1,100] {
            let mut state=GameState::reset_wram_for_new_game();
            assert!(state.storage.party.add_pokemon(data.create_pokemon("KINDLIT",level,Dv::default())?));
            state.sync_party_from_storage();
            let TrainerBattleStartStatus::Started(current)=data.trainer_battle_start(&state,request.clone())?
                else{anyhow::bail!("missing current seasonal trainer {id}")};
            let TrainerBattleStartStatus::Started(previous)=prior.trainer_battle_start(&state,request.clone())?
                else{anyhow::bail!("missing previous trainer {id}")};
            ensure!(current.enemy_party.len()==previous.enemy_party.len(),"unchanged team size");
            ensure!(current.enemy_party.iter().map(|m|(m.level,&m.item,&m.dvs))
                .eq(previous.enemy_party.iter().map(|m|(m.level,&m.item,&m.dvs))),"unchanged difficulty identity");
            for (index,(a,b)) in current.enemy_party.iter().zip(&previous.enemy_party).enumerate(){
                if index!=slot{ensure!(a==b,"unreviewed teammate changed");continue;}
                ensure!(a.species.id==new&&b.species.id==old,"unexpected {id} seasonal partner {} -> {}",b.species.id,a.species.id);
                ensure!(data.local_trainer_ecology_replacement(id,index,old,new),"actual season and positive local rate");
                ensure!(a.moves.iter().all(|m|data.learnsets[&a.species.id].iter().any(|l|l.0<=a.level&&l.1==m.name)),"natural moves");
                ensure!(a.moves.iter().any(|m|data.moves[&m.name].power>1),"active attack");
            }
            if id=="MN_R15_T05" {
                ensure!(authored.trainer_class=="FISHER" && current.enemy_party.len()==1
                    && request.event_flag=="EVENT_MN_R15_TRAINER_05","same actual one-partner trainer and result flag");
                let new=&current.enemy_party[0];let old=&previous.enemy_party[0];
                ensure!(new.level==29&&old.level==29&&new.species.id=="RONDIVE"&&old.species.id=="PIKEMAN",
                    "exact prepared single partner and unchanged level");
                ensure!(new.species.type1.as_str()=="BUG" && new.species.type2.as_str()=="WATER",
                    "local aquatic partner");
                let bst=|p:&Pokemon|{let b=&p.species.base_stats;b.hp+b.attack+b.defense+b.speed+b.special_attack+b.special_defense};
                ensure!(bst(new)==440 && bst(old)==414 && new.speed>old.speed
                    && new.max_hp>=old.max_hp && new.defense>=old.defense && new.special_defense>=old.special_defense,
                    "retain practical one-member battle pace and improve bulk");
                let best=|p:&Pokemon|p.moves.iter().map(|m|data.moves[&m.name].power).max().unwrap_or(0);
                ensure!(best(new)>=75 && best(new).saturating_add(10)>=best(old)
                    && new.moves.iter().any(|m|m.name=="SIGNAL_BEAM")
                    && new.moves.iter().any(|m|data.moves[&m.name].power>1&&data.moves[&m.name].move_type.as_str()=="WATER"),
                    "real learned heavy Bug and Water attacks, not machine coverage or softened attack ceiling");
                // Compare actual engine damage against a neutral regional
                // partner and a same-map fish. There is room for different
                // matchups, not a blanket easier battle.
                let neutral=data.create_pokemon("BRISTUB",29,Dv::default())?;
                let fish=data.create_pokemon("CHORIP",29,Dv::default())?;
                let from=pressure(data,&neutral,&previous.enemy_party);
                let to=pressure(data,&neutral,&current.enemy_party);
                ensure!(to*100>=from*80,"neutral average-roll pressure {from}% -> {to}%");
                ensure!(pressure(data,&fish,&current.enemy_party)>=pressure(data,&fish,&previous.enemy_party),
                    "real local water opponent pressure cannot regress");
            }
            if id=="MN_R03_T09" {
                ensure!(authored.trainer_class=="FISHER"&&current.enemy_party.len()==1
                    && request.event_flag=="EVENT_MN_R03_TRAINER_09","same single early fisherman and victory receipt");
                let new=&current.enemy_party[0];let old=&previous.enemy_party[0];
                ensure!(new.species.id=="LEECHIMP"&&old.species.id=="MUDNIP"&&new.level==11&&old.level==11,
                    "only the locally obtainable partner changes");
                ensure!(new.max_hp==old.max_hp && new.speed>old.speed && new.defense<old.defense
                    && new.special_attack>old.special_attack,"different tactical shape, same HP and an accessible physical weakness");
                ensure!(new.moves.iter().any(|m|m.name=="WATER_GUN")&&new.moves.iter().any(|m|m.name=="POUND"),
                    "real early Water/Normal attacks at the unchanged level");
                let neutral=data.create_pokemon("BRISTUB",11,Dv::default())?;
                let before=pressure(data,&neutral,&previous.enemy_party);
                let after=pressure(data,&neutral,&current.enemy_party);
                ensure!(after*100>=before*80 && after*100<=before*160,
                    "comparable neutral practice pressure {before}% -> {after}%");
                // The fire starter remains a challenge rather than a new
                // one-shot wall; the grass choice can attack the former
                // Ground weakness less, but receives resistive Water damage.
                for partner in ["KINDLIT","POUCHID"] {
                    let lead=data.create_pokemon(partner,11,Dv::default())?;
                    let p=pressure(data,&lead,&current.enemy_party);
                    ensure!(p<=55,"early practice battle may not spike into an immediate KO: {partner} {p}%");
                }
            }
            for battle in [&current,&previous] {
                data.validate_saved_trainer_enemy_party_for_player(authored,&battle.enemy_party,&battle.enemy_pokemon,
                    &request.source_script,&state.storage.party)?;
            }
        }
    }
    Ok(())
}


#[test]
fn mille_lacs_frozen_shore_night_habitat_preserves_green_leeches_and_native_odds() -> Result<()> {
    use crystal_core::{systems::time::GameDate, world::encounters::{EncounterSurface, TimeOfDay}};
    let (_,runtime)=winona::load();
    let data=runtime.data();
    for (map,index,level,before,after,exact,levels) in [
        ("MnMilleLacs",5,34,"LEECHURGE","SKATUFF",
         ["SKIMNYMPH","OWLETCH","HISSIP","SQUALLFIN","RIMEFOIL","SKATUFF","DRIFTPEG"],
         [25,30,31,32,33,34,35]),
        ("MnR18C00R00",2,31,"LEECHIMP","PUCKLET",
         ["SNOWPIP","CROOKIT","PUCKLET","THAWBONNET","HOLLOWL","SQUALLFIN","FENCICLE"],
         [29,30,31,32,33,34,35]),
    ] {
        ensure!(crystal_core::northstar::winter_water::seasonal_water_map(map), "only real winter lake habitat");
        let source=data.wild_encounters.get(map).context("local native lake grass")?;
        let raw=source.grass.as_ref().context("lake native grass")?.slots(TimeOfDay::Night);
        ensure!(raw[index].species==before&&raw[index].level==level,"authenticated green source slot");
        for (date,winter) in [(GameDate::new(2026,1,3),true),(GameDate::new(2026,7,1),false)] {
            let mut state=GameState::reset_wram_for_new_game();
            state.time.update_server_datetime(date,22,0,0);
            ensure!(crystal_core::northstar::winter_water::snow_cover(&state.time)==winter, "native season");
            let projected=data.guide_encounter_snapshot(&state,source,EncounterSurface::Grass,true)
                .context("real local native/Guide habitat")?;
            ensure!(projected.grass_rates==source.grass_rates && projected.water==source.water && projected.water_rate==source.water_rate,
                "native rates and water unchanged");
            let entries=projected.grass.as_ref().context("local projected grass")?.slots(TimeOfDay::Night);
            if winter {
                ensure!(entries.iter().map(|e|e.level).eq(levels)&&entries.iter().map(|e|e.species.as_str()).eq(exact),
                    "exact seven winter slot identities/levels including all untouched residents");
                ensure!(entries[index].species==after&&entries[index].level==level,"local ice specialist at original probability");
            } else {
                ensure!(entries.iter().any(|e|e.species==before&&e.level==level),"green leech catch remains at original level");
                ensure!(!entries.iter().any(|e|e.species==after),"winter specialist does not leak into green grass");
            }
            ensure!(!entries.iter().any(|e|e.species=="TESSLARV"),"do not reintroduce ubiquitous larvae");
        }
    }
    Ok(())
}


/// Native standing-water banks towards Leech Lake and Headwaters: snow
/// changes these five terrestrial slots, never the aquatic rod/Surf sources.
#[test]
fn leech_headwaters_frozen_banks_keep_native_odds_and_aquatic_catches() -> Result<()> {
    use crystal_core::{
        northstar::winter_water::{seasonal_water_map, river_ice_map, snow_cover},
        systems::time::GameDate,
        world::{encounters::{EncounterSurface, TimeOfDay, select_wild_encounter}, fishing::resolve_fishing_slot},
    };
    let (_,runtime)=winona::load();
    let data=runtime.data();
    type Slot = (usize,&'static str,u8,&'static str,usize);
    let cases: [(&str,TimeOfDay,u8,&[Slot],[&str;7],[u8;7]);4] = [
        ("MnR07C00R01",TimeOfDay::Night,22,&[(2,"LEECHIMP",31,"FENCICLE",20)],
         ["FLURRIT","HOLLOWL","FENCICLE","SNOWPIP","OWLETCH","HARESKIFT","LOOBIT"],
         [29,30,31,32,33,33,34]),
        ("MnR08C00R00",TimeOfDay::Night,22,&[(0,"LEECHURGE",31,"HOLLOWL",30)],
         ["HOLLOWL","HISSIP","RIMEFOIL","SMOULDEN","POTHOLLOW","HARESKIFT","THAWBONNET"],
         [31,32,33,34,35,35,36]),
        ("MnR08C01R01",TimeOfDay::Morning,7,&[(5,"LEECHIMP",35,"DRIFTPEG",4)],
         ["HARESKIFT","THAWBONNET","PASQUIB","SQUALLFIN","HISSIP","DRIFTPEG","SKIMNYMPH"],
         [31,32,33,34,35,35,36]),
        ("MnR08C01R01",TimeOfDay::Night,22,&[(0,"LEECHIMP",31,"HARESKIFT",30),(4,"LEECHURGE",35,"RIMEFOIL",5)],
         ["HARESKIFT","HOLLOWL","THAWBONNET","SKIMNYMPH","RIMEFOIL","POTHOLLOW","TACTUNNEL"],
         [31,32,33,34,35,35,36]),
    ];
    for (map,period,hour,changes,exact,levels) in cases {
        ensure!(seasonal_water_map(map)&&!river_ice_map(map),"only standing native lake basins");
        let source=&data.wild_encounters[map];
        let raw=source.grass.as_ref().context("native base grass")?.slots(period);
        ensure!(source.grass_rates.as_ref().and_then(|r|r.get(period.as_key()))==Some(&10),"original grass rate");
        for &(index,before,level,after,_) in changes {
            ensure!(raw[index].species==before&&raw[index].level==level,"exact source preimage {map}");
            ensure!(data.pokemon.contains_key(after),"real native regional species");
            ensure!(data.seasonal_wild_encounter_origins(map).contains(&(after.into(),level)),"new seasonal save origin");
            ensure!(data.saved_wild_encounter_exists(map,before,level)&&data.saved_wild_encounter_exists(map,after,level),
                "historical green and winter captures remain legal through thaw/Continue");
        }
        for (date,winter) in [(GameDate::new(2026,1,3),true),(GameDate::new(2026,7,1),false)] {
            let mut state=GameState::reset_wram_for_new_game();
            state.time.update_server_datetime(date,hour,0,0);
            ensure!(snow_cover(&state.time)==winter&&state.time.time_of_day==period,"native season/period");
            let projected=data.guide_encounter_snapshot(&state,source,EncounterSurface::Grass,true)
                .context("same weather projection used by native steps and Guide")?;
            ensure!(projected.grass_rates==source.grass_rates&&projected.water==source.water&&projected.water_rate==source.water_rate
                &&projected.zones==source.zones,"unchanged rates, water and local zones");
            let entries=projected.grass.as_ref().context("effective grass")?.slots(period);
            if winter {
                ensure!(entries.iter().map(|e|e.level).eq(levels)&&entries.iter().map(|e|e.species.as_str()).eq(exact),
                    "exact seven winter slot identities/levels at {map} {period:?}");
                let mut counts=std::collections::BTreeMap::new();
                // The actual native weighted selector must resolve each of
                // the 100 percent rolls, not just find a species name.
                for roll in 1..=100 {
                    let before=select_wild_encounter(source,&data.encounter_slot_tables,EncounterSurface::Grass,period,roll,0)?
                        .context("original native weighted encounter")?;
                    let actual=select_wild_encounter(&projected,&data.encounter_slot_tables,EncounterSurface::Grass,period,roll,0)?
                        .context("winter native weighted encounter")?;
                    ensure!((actual.slot,actual.level)==(before.slot,before.level),"same roll/index/level");
                    ensure!(actual.encounter.species==exact[actual.slot],"actual native identity, no hidden substitution");
                    *counts.entry(actual.slot).or_insert(0usize)+=1;
                }
                for &(index,before,level,_,count) in changes {
                    ensure!(counts[&index]==count,"exact affected conditional probability");
                    // A future edited native slot with the wrong level is
                    // not authority to insert a winter resident here.
                    let mut altered=source.clone();
                    let changed=match period {
                        TimeOfDay::Morning=>&mut altered.grass.as_mut().unwrap().morning,
                        TimeOfDay::Day=>&mut altered.grass.as_mut().unwrap().day,
                        TimeOfDay::Night=>&mut altered.grass.as_mut().unwrap().night,
                    };
                    changed[index].level=level+1;
                    let guard=data.guide_encounter_snapshot(&state,&altered,EncounterSurface::Grass,true)
                        .context("nonmatching native slot")?;
                    let check=&guard.grass.as_ref().unwrap().slots(period)[index];
                    ensure!(check.species==before&&check.level==level+1,"wrong preimage is not a new encounter authority");
                }
            } else {
                for &(_,before,level,after,_) in changes {
                    ensure!(entries.iter().any(|e|e.species==before&&e.level==level),"green leech remains catchable on the same bank");
                    ensure!(!entries.iter().any(|e|e.species==after),"winter resident not forced into green grass");
                }
            }
        }
        // Ordinary, positive Old Rod on each actual lake retains the whole
        // Leechimp interval, without depending on a fishing swarm. Lv10
        // grows into Leechurge at24; green Lv31--35 still available above.
        let group=data.maps[map].attributes.fishing_group.as_deref().context("native lake rod header")?;
        ensure!(group==format!("FISHGROUP_MN_ECO_{}",map.to_ascii_uppercase())&&data.fishing.groups[group].bite_threshold==128,
            "ordinary private lake rod group");
        let catches=(0..=u8::MAX).map(|roll|resolve_fishing_slot(&data.fishing,group,"OLD_ROD",period,roll))
            .collect::<std::result::Result<Vec<_>,_>>()?;
        ensure!(catches[..218].iter().all(|e|e.species=="SCUTLET"&&e.level==10)
            &&catches[218..].iter().all(|e|e.species=="LEECHIMP"&&e.level==10),"all actual ordinary rod rolls unchanged");
    }
    ensure!(data.evolutions.0["LEECHIMP"].iter().any(|e|e.species=="LEECHURGE"&&e.level==Some(24)),"actual unobstructed evolution");
    for (ancestor,descendant,level) in [("DRIFTPEG","FENCICLE",24),("OWLETCH","HOLLOWL",18),
        ("FLURRIT","HARESKIFT",28),("SKIMNYMPH","RIMEFOIL",28)] {
        ensure!(data.evolutions.0[ancestor].iter().any(|e|e.species==descendant&&e.level==Some(level)),
            "winter partner natural evolution before the new 31--35 catches");
    }
    // The rare winter specialist is drawn from existing nearby winter
    // habitat, rather than a globally arbitrary Ice species.
    for (map,period,hour,id,level) in [
        ("MnR08C00R01",TimeOfDay::Day,12,"FENCICLE",31),
        ("MnR07C00R01",TimeOfDay::Night,22,"HOLLOWL",30),
        ("MnR08C00R00",TimeOfDay::Morning,7,"DRIFTPEG",31),
        ("MnR08C01R01",TimeOfDay::Morning,7,"HARESKIFT",31),
        ("MnR08C00R01",TimeOfDay::Night,22,"RIMEFOIL",35),
    ] {
        let mut state=GameState::reset_wram_for_new_game();state.time.update_server_datetime(GameDate::new(2026,1,3),hour,0,0);
        let habitat=data.guide_encounter_snapshot(&state,&data.wild_encounters[map],EncounterSurface::Grass,true)
            .context("prior neighboring cold habitat")?;
        ensure!(habitat.grass.as_ref().context("winter grass")?.slots(period).iter().any(|e|e.species==id&&e.level==level),
            "existing neighboring winter resident {id}");
    }
    Ok(())
}


/// Actual native prepared ordinary battles, not a campaign playthrough.
#[test]
fn early_trainer_identity_uses_local_rod_and_glade_catches_and_keeps_full_prior_parties() -> Result<()> {
    use crystal_core::world::{encounters::TimeOfDay, fishing::resolve_fishing_slot};
    let (_,runtime)=winona::load(); let data=runtime.data();
    let rows:Vec<serde_json::Value>=serde_json::from_str(include_str!(
        "../../../../../planning/minnesota/revisions/1227-local-trainer-ecology/identity-teams.json"
    ))?;
    ensure!(rows.len()==5,"exact class identity scope");
    let group=data.maps["MnR07C00R01"].attributes.fishing_group.as_deref().context("real local rod group")?;
    let fish_group=&data.fishing.groups[group];
    ensure!(group=="FISHGROUP_MN_ECO_MNR07C00R01"&&fish_group.bite_threshold==128,"exact native lake fishing group and positive chance");
    for (species,expected_rolls) in [("MAYQUIP",90),("PIKELING",89)] {
        let rolls=(0..=u8::MAX).filter(|roll|resolve_fishing_slot(&data.fishing,group,"GOOD_ROD",TimeOfDay::Day,*roll)
            .is_ok_and(|e|e.species==species&&e.level==20)).count();
        ensure!(rolls==expected_rolls,"{species} exact positive native day rod slot probability");
    }
    // The separate earned_rods_native_claim_helper_all_three_houses_and_continue
    // test exercises the real prior Route 3 door and reusable Good Rod gift.
    ensure!(data.maps.contains_key("MnRiverValleyFishingGuruHouse"),"Good Rod house exists before Route 7");
    // Sal's field partner is an actual stage-one nursery catch available
    // before the unchanged Lv28 trainer. The very same native/Guide weather
    // projection must show it only in green daytime grass, at 30% conditional
    // odds (one of the first two native slots), not a winter-only substitute.
    use crystal_core::{systems::time::GameDate, world::encounters::EncounterSurface};
    let source=&data.wild_encounters["MnR07C00R00"];
    ensure!(source.grass_rates.as_ref().and_then(|r|r.get("day")).is_some_and(|r|*r>0),"positive local marsh walking rate");
    for (date,expected) in [(GameDate::new(2026,7,1),true),(GameDate::new(2026,1,3),false)] {
        let mut state=GameState::reset_wram_for_new_game();
        state.time.update_server_datetime(date,12,0,0);
        let projection=data.guide_encounter_snapshot(&state,source,EncounterSurface::Grass,true).context("native/Guide rice field")?;
        ensure!(projection.grass_rates==source.grass_rates && projection.water==source.water && projection.water_rate==source.water_rate,"same wild and fishing rates");
        let entries=projection.grass.as_ref().context("marsh day table")?.slots(TimeOfDay::Day);
        let wadebud=entries.iter().enumerate().filter(|(_,e)|e.species=="WADEBUD"&&e.level==17).collect::<Vec<_>>();
        if expected {ensure!(wadebud.len()==1&&wadebud[0].0<2,"exact green native 30-percent level17 nursery");}
        else {ensure!(wadebud.is_empty()&&entries.iter().any(|e|e.species=="SNOWPIP"&&e.level==17),"winter projection instead contains Snowpip, no forced warm catch");}
    }
    let mara_group=data.maps["MnR08C01R00"].attributes.fishing_group.as_deref().context("real Mara fishing group")?;
    ensure!(mara_group=="FISHGROUP_MN_ECO_MNR08C01R00"&&data.fishing.groups[mara_group].bite_threshold==128,
        "Mara's exact ordinary native rod group and bite rate");
    // The ordinary table, not the daily fishing swarm, proves a reliable
    // local Hissip origin. The public Guide sorts *aggregated* weights (not
    // raw slot precedence). Check ordered native rolls separately from the
    // exact displayed counts, and cover the actual daily flag and clocks.
    use crystal_core::world::fishing::{resolve_group_token,roll_fishing_encounter};
    let swarm=data.fishing.swarm_rules.values().find(|r|r.base_group==mara_group&&r.swarm==1)
        .context("Mara's separate native swarm rule")?;
    ensure!(swarm.swarm_group=="FISHGROUP_MN_ECO_MNR08C01R00_SWARM"&&swarm.daily_flag_bit==2
        &&data.fishing.groups[&swarm.swarm_group].bite_threshold==128,"exact distinct swarm group, daily bit and bite rate");
    for (native_group,active,first_three,timed_day,timed_night) in [
        (mara_group,false,["LEECHIMP","LEECHIMP","HISSIP"],"HISSIP","PIKELING"),
        (swarm.swarm_group.as_str(),true,["LEECHIMP","HISSIP","HISSIP"],"PIKELING","RONDIVE"),
    ] {
        let table=&data.fishing.groups[native_group].rod_tables["GOOD_ROD"].slots;
        ensure!(table.iter().map(|s|s.threshold).eq([89,178,230,255]),"exact raw {native_group} slot threshold order: {table:?}");
        for (slot,id) in table[..3].iter().zip(first_three) {
            ensure!(slot.species.as_deref()==Some(id)&&slot.level==20&&slot.time_group.is_none(),
                "exact raw {native_group} direct slot {slot:?}, wanted {id}");
        }
        let clock=table[3].time_group.as_deref().context("native Good Rod clock slot")?;
        ensure!(table[3].species.is_none()&&table[3].level==0&&clock==format!("MN_REGION_{native_group}_GOOD_ROD_3"),
            "exact native final timed slot for {native_group}");
        let entry=&data.fishing.time_groups[clock];
        ensure!(entry.day_species==timed_day&&entry.day_level==20&&entry.night_species==timed_night&&entry.night_level==20,
            "exact distinct timed alternatives {native_group}: {entry:?}");
        for time in [TimeOfDay::Morning,TimeOfDay::Day,TimeOfDay::Night] {
            let mut state=GameState::reset_wram_for_new_game();
            // Swarm number alone is not enough: the daily flag must also
            // be set. Both conditions are selected by the real group resolver.
            state.fishing.swarm_flag=swarm.swarm;
            state.fishing.daily_flags1=if active {1<<swarm.daily_flag_bit}else{0};
            ensure!(resolve_group_token(Some(mara_group),Some(&state),Some(&data.fishing)).as_deref()==Some(native_group),
                "native daily swarm routing {active} {time:?}");
            let mut runs:Vec<(u8,u8,String,u8)>=Vec::new();
            let mut entries=std::collections::BTreeMap::<String,(u16,u8,u8)>::new();
            for roll in 0..=u8::MAX {
                let mon=resolve_fishing_slot(&data.fishing,native_group,"GOOD_ROD",time,roll)?;
                let caught=roll_fishing_encounter(&state,&data.fishing,Some(mara_group),"GOOD_ROD",time,127,roll)?;
                ensure!(caught.bite&&caught.group.as_deref()==Some(native_group)&&caught.encounter.as_ref()==Some(&mon),
                    "actual ordinary/swarm fishing roll {active} {time:?} {roll} did not match native slot: {caught:?}");
                let missed=roll_fishing_encounter(&state,&data.fishing,Some(mara_group),"GOOD_ROD",time,128,roll)?;
                ensure!(!missed.bite&&missed.encounter.is_none()&&missed.group.as_deref()==Some(native_group),
                    "exact 128/256 bite threshold {native_group}");
                if let Some(last)=runs.last_mut() && last.2==mon.species&&last.3==mon.level {
                    last.1=roll;
                } else {runs.push((roll,roll,mon.species.clone(),mon.level));}
                // Same per-species roll counting and ordering as
                // export_overworld_guide::encounters::fishing_methods/entries_json.
                let aggregate=entries.entry(mon.species).or_insert((0,mon.level,mon.level));
                aggregate.0+=1;
                aggregate.1=aggregate.1.min(mon.level);
                aggregate.2=aggregate.2.max(mon.level);
            }
            let expected_runs:&[(u8,u8,&str,u8)]=match (active,time) {
                (false,TimeOfDay::Night)=>&[(0,178,"LEECHIMP",20),(179,230,"HISSIP",20),(231,255,"PIKELING",20)],
                (false,_)=>&[(0,178,"LEECHIMP",20),(179,255,"HISSIP",20)],
                (true,TimeOfDay::Night)=>&[(0,89,"LEECHIMP",20),(90,230,"HISSIP",20),(231,255,"RONDIVE",20)],
                (true,_)=>&[(0,89,"LEECHIMP",20),(90,230,"HISSIP",20),(231,255,"PIKELING",20)],
            };
            ensure!(runs.iter().map(|(a,b,s,l)|(*a,*b,s.as_str(),*l)).eq(expected_runs.iter().copied()),
                "exact ordered {native_group} {time:?} rolls: expected {expected_runs:?}, actual {runs:?}");
            let mut guide_entries=entries.into_iter().collect::<Vec<_>>();
            guide_entries.sort_by(|a,b|b.1.0.cmp(&a.1.0).then_with(||a.0.cmp(&b.0)));
            // The same-pack published Guide's Water and Ice fishing hole
            // groups both have these sorted weights, all Level 20.
            let expected_guide:&[(&str,(u16,u8,u8))]=match (active,time) {
                (false,TimeOfDay::Night)=>&[("LEECHIMP",(179,20,20)),("HISSIP",(52,20,20)),("PIKELING",(25,20,20))],
                (false,_)=>&[("LEECHIMP",(179,20,20)),("HISSIP",(77,20,20))],
                (true,TimeOfDay::Night)=>&[("HISSIP",(141,20,20)),("LEECHIMP",(90,20,20)),("RONDIVE",(25,20,20))],
                (true,_)=>&[("HISSIP",(141,20,20)),("LEECHIMP",(90,20,20)),("PIKELING",(25,20,20))],
            };
            ensure!(guide_entries.iter().map(|(id,weight)|(id.as_str(),*weight)).eq(expected_guide.iter().copied()),
                "exact Guide aggregate {native_group} {time:?}: expected {expected_guide:?}, actual {guide_entries:?}");
            eprintln!("Mara {native_group} {time:?}: native ordered runs {runs:?}; Guide weights {guide_entries:?}");
        }
    }
    ensure!(data.evolutions.0["HISSIP"].iter().any(|e|e.species=="CROSSPOUT"&&e.level==Some(22)),"local Hissip naturally evolves before level31");
    let mut previous=data.clone();
    previous.wild_encounters.get_mut("MnR07C00R00").context("Sal native field")?.grass_rates.as_mut().context("Sal walking rate")?.insert("day".into(),0);
    previous.fishing.groups.get_mut(group).context("rod group")?.bite_threshold=0;
    previous.fishing.groups.get_mut(mara_group).context("Mara rod group")?.bite_threshold=0;
    let zone=previous.wild_encounters.get_mut("MnR08C00R01").context("Willow local habitat")?
        .zones.iter_mut().find(|z|z.id=="MN_GLADE_R08").context("Willow local glade")?;
    ensure!(zone.grass_rates.insert("day".into(),0)==Some(10),"exact native winter glade rate");
    let mut checked=0;
    for row in rows {
        let id=row["trainer"].as_str().context("trainer identity")?;
        let map=row["map"].as_str().context("actual trainer map")?;
        let old=row["old"].as_str().context("previous partner")?;
        let new=row["new"].as_str().context("new partner")?;
        let slot=row["slot"].as_u64().context("partner slot")? as usize;
        ensure!(data.local_trainer_ecology_replacement(id,slot,old,new),"positive local origin for {id}");
        ensure!(!previous.local_trainer_ecology_replacement(id,slot,old,new),"disabled source cannot justify {id}");
        let owner=&data.maps[map];
        let request=owner.trainer_scripts.values().find(|r|r.trainer_id==id)
            .or_else(||owner.scripted_trainer_battles.iter().map(|r|&r.request).find(|r|r.trainer_id==id))
            .context("actual local trainer request")?.clone();
        let authored=data.trainers.get(id).context("actual authored trainer")?;
        let mut legacy=data.clone(); legacy.maps.remove(map);
        for level in [1,100] {
            let mut state=GameState::reset_wram_for_new_game();
            assert!(state.storage.party.add_pokemon(data.create_pokemon("KINDLIT",level,Dv::default())?));
            state.sync_party_from_storage();
            let TrainerBattleStartStatus::Started(current)=data.trainer_battle_start(&state,request.clone())?
                else{anyhow::bail!("missing current {id}")};
            let TrainerBattleStartStatus::Started(prior)=previous.trainer_battle_start(&state,request.clone())?
                else{anyhow::bail!("missing previous {id}")};
            let TrainerBattleStartStatus::Started(original)=legacy.trainer_battle_start(&state,request.clone())?
                else{anyhow::bail!("missing authored {id}")};
            ensure!(current.enemy_party.len()==2 && prior.enemy_party.len()==2,"unchanged two-party identity");
            ensure!(current.enemy_party.iter().map(|p|(p.level,&p.item,&p.dvs)).eq(prior.enemy_party.iter().map(|p|(p.level,&p.item,&p.dvs))),"unchanged difficulty identity");
            ensure!(current.enemy_party[0]==prior.enemy_party[0]&&slot==1,"keep actual first partner");
            let new_partner=&current.enemy_party[slot];
            ensure!(new_partner.species.id==new&&prior.enemy_party[slot].species.id==old,"actual class-specific swap {id}");
            let desired_type=match id {"MN_R07_T04"=>"BUG","MN_R07_T02"=>"WATER", "MN_R08_T02"=>"ICE", "MN_R07_T05"=>"GRASS", "MN_R08_T06"=>"WATER", _=>unreachable!()};
            if id=="MN_R08_T06" {
                ensure!(current.enemy_party[0].species.id=="SCUTLET" && current.enemy_party[0].level==30 && new_partner.level==31,"Mara exact original first partner and second level");
                ensure!(new_partner.moves.iter().any(|m|data.moves[&m.name].move_type.as_str()=="WATER"&&data.moves[&m.name].power>1),"natural Water STAB retained");
            }
            if id=="MN_R07_T05" {
                ensure!(current.enemy_party[0].species.id=="RICELING" && current.enemy_party[0].level==27 && new_partner.level==28,"unchanged rice specialist level and first partner");
                ensure!(current.enemy_party[1].moves.iter().any(|m|data.moves[&m.name].move_type.as_str()=="GRASS"&&data.moves[&m.name].power>1),"natural Grass STAB retained");
            }
            ensure!(new_partner.species.type1.as_str()==desired_type || new_partner.species.type2.as_str()==desired_type,"class identity");
            let bst=|m:&crystal_core::models::Pokemon|{let b=&m.species.base_stats; b.hp+b.attack+b.defense+b.special_attack+b.special_defense+b.speed};
            ensure!(bst(new_partner).abs_diff(bst(&prior.enemy_party[slot]))<=50,"bounded ordinary partner pressure");

            ensure!(new_partner.moves.iter().all(|m|data.learnsets[new].iter().any(|l|l.0<=new_partner.level&&l.1==m.name))&&
                new_partner.moves.iter().any(|m|data.moves[&m.name].power>1),"natural active attacks");
            for battle in [&current,&prior,&original] {
                data.validate_saved_trainer_enemy_party_for_player(authored,&battle.enemy_party,&battle.enemy_pokemon,&request.source_script,&state.storage.party)?;
            }
            if id=="MN_R08_T02" {
                ensure!(prior.enemy_party[0].species.id=="RIMEFOIL"&&original.enemy_party[0].species.id=="HARESKIFT","exact Willow predecessor stages");
                let mut mixed=current.enemy_party.clone(); mixed[0]=original.enemy_party[0].clone();
                ensure!(data.validate_saved_trainer_enemy_party_for_player(authored,&mixed,&mixed[0],&request.source_script,&state.storage.party).is_err(),"reject unauthorized staged mixture");
            }
            checked+=1;
        }
    }
    ensure!(checked==10,"all five exact native endpoint receipts");
    Ok(())
}

/// Six-badge Route 8 checkpoint: ordinary field input opens Mara's real
/// trainer battle. Compare engine damage of the two complete prepared teams,
/// not simulated campaign wins or a species-only replacement.
#[test]
fn route8_mara_actual_contact_and_six_badge_starter_pressure() -> Result<()> {
    use crystal_core::state::BattleMemory;
    const MAP: &str = "MnR08C01R00";
    const ID: &str = "MN_R08_T06";
    let (root, runtime) = winona::load();
    let data = runtime.data();
    let req = data.maps[MAP].trainer_scripts.values().find(|r|r.trainer_id==ID)
        .context("Mara's real route trainer request")?.clone();
    let authored = data.trainers.get(ID).context("Mara's authored team")?;
    ensure!(req.source_script==ID && req.event_flag=="EVENT_MN_R08_TRAINER_06", "original interaction and receipt");
    let group = data.maps[MAP].attributes.fishing_group.as_deref().context("Mara's fishing group")?;
    // Disable only the positive origin guard in a separate in-memory catalog
    // to obtain precisely the preceding prepared team, not an invented foe.
    let mut prior = data.clone();
    prior.fishing.groups.get_mut(group).context("old origin guard")?.bite_threshold=0;
    let mut controller = interior_life::fixture_at_tile(&root,&runtime,MAP,(2,11));
    {
        let state=controller.shell.shell.session_mut().state_mut();
        ensure!(state.storage.party.filled_slots()==0,"fresh checkpoint party");
        for (species,level) in [("SLIPPERINA",33),("SCUTLET",30),("LATCHQUILL",32)] {
            ensure!(state.storage.party.add_pokemon(data.create_pokemon(species,level,Dv::default())?),"checkpoint party");
        }
        state.badges.johto=[true,true,true,true,true,true,false,false];
        state.sync_party_from_storage();
    }
    let checkpoint=controller.shell.shell.session().state().clone();
    mark_runtime_snapshot_dirty(&mut controller.shell);
    let old=match prior.trainer_battle_start(&checkpoint,req.clone())? {
        TrainerBattleStartStatus::Started(b)=>b,
        _=>anyhow::bail!("actual preceding Mara team unavailable"),
    };
    // Authenticated Guide sight ray ends at (2,11), directly west of Mara.
    // Either the sight trigger or ordinary A contact may start this event.
    winona::press(&mut controller,GameButton::Right);
    let native_contact=controller.shell.shell.current_overworld_interaction_checked()?;
    if controller.shell.pending_trainer_sight.as_ref().is_none_or(|s|s.interaction.script!=ID)
        && controller.shell.pending_trainer_intro.as_ref().is_none_or(|s|s.source_script!=ID)
        && controller.snapshot()?.battle.is_none() {
        ensure!(native_contact.is_some_and(|event|event.script==ID),"actual Mara contact, not another actor");
        winona::press(&mut controller,GameButton::A);
    }
    for _ in 0..48 {
        if held_picnic::at_battle_menu(&controller) {break;}
        winona::press(&mut controller,GameButton::A);
    }
    ensure!(held_picnic::at_battle_menu(&controller),"actual native battle menu from field input");
    let state=controller.shell.shell.session().state();
    let BattleMemory::Trainer {trainer_id,event_flag,source_script,enemy_party,..}=&state.battle else {
        anyhow::bail!("no actual trainer battle");
    };
    ensure!(trainer_id==ID && source_script==ID && event_flag==&req.event_flag,"native original trainer and battle receipt");
    ensure!(enemy_party.iter().map(|p|(p.species.id.as_str(),p.level)).eq([("SCUTLET",30),("CROSSPOUT",31)]),"exact current two partners");
    ensure!(old.enemy_party.iter().map(|p|(p.species.id.as_str(),p.level)).eq([("SCUTLET",30),("TROLLURE",31)]),"exact preceding two partners");
    ensure!(enemy_party[0]==old.enemy_party[0],"identical preceding first partner");
    ensure!(enemy_party[1].moves.iter().all(|m|data.learnsets["CROSSPOUT"].iter().any(|entry|entry.0<=31&&entry.1==m.name)),"legal native level-31 moves");
    for name in ["WAKE_SPLIT","FLAME_WHEEL","WATER_PULSE","SCARY_FACE"] {
        ensure!(enemy_party[1].moves.iter().any(|m|m.name==name),"expected natural selected move {name}");
    }
    ensure!(authored.trainer_class=="FISHER","unchanged fisherman class");
    // Three ordinary starter branches at a representative pre-Pine level.
    // Same level, DVs, and native neutral weather/236 damage roll on both
    // sides; these are matchup receipts, not a promise of actual fight wins.
    let mut no_relief=0;
    for starter in ["SLIPPERINA","RIMEPELT","PORTABEAU"] {
        let lead=data.create_pokemon(starter,33,Dv::default())?;
        let old_team=pressure(data,&lead,&old.enemy_party);
        let new_team=pressure(data,&lead,enemy_party);
        let old_second=pressure(data,&lead,&old.enemy_party[1..]);
        let new_second=pressure(data,&lead,&enemy_party[1..]);
        let old_reply=pressure(data,&old.enemy_party[1],std::slice::from_ref(&lead));
        let new_reply=pressure(data,&enemy_party[1],std::slice::from_ref(&lead));
        println!("Mara {starter}: max whole-team damage {old_team}% -> {new_team}%; second {old_second}% -> {new_second}%; player's best reply into second {old_reply}% -> {new_reply}%");
        if new_team>=old_team {no_relief+=1;}
        // Deliberately fail a severe loss of whole-encounter offensive
        // pressure in any branch. This is a review threshold, not parity.
        ensure!(new_team*100>=old_team*75,"Mara {starter} severe whole-team pressure drop: {old_team}% -> {new_team}%");
    }
    ensure!(no_relief>=2,"candidate weakens most starter matchups");
    Ok(())
}
