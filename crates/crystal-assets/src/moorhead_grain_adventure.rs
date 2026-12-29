//! A local, optional grain-quality investigation at Moorhead's existing
//! south exchange. The clue is the physical sorter, not a hidden code note.
//! No geometry, services, existing actors or route/league receipts change.
use crate::runtime_script_authoring::{choice, command as c, put, scene_line, scene_text};
use crate::world_quests_north::edit;
use crate::{GameDataSet, MapModule, TrainerPortraitOverrides};
use anyhow::{Context, Result, ensure};
use crystal_core::models::trainer::TrainerPartyPokemon;
use serde_json::Value;

pub const START: &str = "EVENT_MN_GRAIN_LOT_START";
pub const DOCK: &str = "EVENT_MN_GRAIN_LOT_DOCK";
pub const SORTER: &str = "EVENT_MN_GRAIN_LOT_SORTER";
pub const SAFE: &str = "EVENT_MN_GRAIN_LOT_SAFE";
pub const WON: &str = "EVENT_MN_GRAIN_LOT_WON";
pub const PRIZE: &str = "EVENT_MN_GRAIN_LOT_PRIZE";
const TOWN: &str = "MnMoorhead";
const ROOM: &str = "MnWcnMoorheadGrainExchange";
const CLERK: &str = "MnWcnMoorheadScaleClerk";
const WORKER: &str = "MnWcnMoorheadDockWorker";
const SCIENTIST: &str = "MnWcnMoorheadGrainExchangeTalk1";
const EXHIBIT: &str = "MnWcnMoorheadGrainExchangeRead0";
const TRAINER: &str = "MN_GRAIN_LOT_NELL";
const REWARD: &str = "TM_SUNNY_DAY";

fn check(flag: &str, when: bool, target: &str) -> [Value; 2] {
    [
        c("checkevent", &[flag]),
        c(if when { "iftrue" } else { "iffalse" }, &[target]),
    ]
}
fn jump(label: &str) -> Value {
    c("sjump", &[label])
}
fn set(flag: &str) -> Value {
    c("setevent", &[flag])
}
fn end() -> Value {
    c("end", &[])
}
fn close() -> Vec<Value> {
    vec![c("closetext", &[]), end()]
}
fn wrap(room: &mut MapModule, label: &str, old: &str, rows: Vec<Value>) -> Result<()> {
    let body = room
        .scripts
        .get(label)
        .with_context(|| format!("grain original {label}"))?
        .clone();
    ensure!(
        !room.scripts.contains_key(old),
        "grain fallback collision {old}"
    );
    room.scripts.insert(old.into(), body);
    room.scripts.insert(label.into(), Value::Array(rows));
    Ok(())
}
fn say(room: &mut MapModule, label: &str, flag: Option<&str>) -> Result<()> {
    let body = format!("{label}Text");
    scene_text(room, &body)?;
    let mut rows = vec![
        c("opentext", &[]),
        c("writetext", &[&body]),
        c("waitbutton", &[]),
    ];
    if let Some(flag) = flag {
        rows.push(set(flag))
    }
    rows.extend(close());
    put(room, label, rows)
}
fn ask(room: &mut MapModule, label: &str, yes: &str, no: &str) -> Result<()> {
    let body = format!("{label}Text");
    scene_text(room, &body)?;
    put(
        room,
        label,
        vec![
            c("opentext", &[]),
            c("writetext", &[&body]),
            c("yesorno", &[]),
            c("iffalse", &[no]),
            c("closetext", &[]),
            jump(yes),
        ],
    )
}
fn actor(room: &MapModule, label: &str, x: u16, y: u16) -> bool {
    room.objects
        .iter()
        .filter(|a| {
            a.script == label && (a.x, a.y) == (x, y) && a.object_type == "OBJECTTYPE_SCRIPT"
        })
        .count()
        == 1
}
fn town(room: &mut MapModule) -> Result<()> {
    ensure!(
        actor(room, CLERK, 29, 33) && actor(room, WORKER, 12, 29),
        "real grain yard actor positions"
    );
    let mut clerk = vec![c("faceplayer", &[])];
    clerk.extend(check(SAFE, true, "MnGrainSafeAgain"));
    clerk.extend(check(START, false, "MnGrainOffer"));
    clerk.extend(check(DOCK, false, "MnGrainNeedDock"));
    clerk.extend(check(SORTER, false, "MnGrainNeedSorter"));
    clerk.push(jump("MnGrainDecision"));
    wrap(room, CLERK, "MnGrainClerkOrdinary", clerk)?;
    ask(room, "MnGrainOffer", "MnGrainAccept", "MnGrainDecline")?;
    put(
        room,
        "MnGrainDecline",
        vec![c("closetext", &[]), jump("MnGrainClerkOrdinary")],
    )?;
    say(room, "MnGrainAccept", Some(START))?;
    scene_line(room, "MnGrainNeedDock")?;
    scene_line(room, "MnGrainNeedSorter")?;
    scene_text(room, "MnGrainDecisionText")?;
    choice(
        room,
        "MnGrainPick",
        "MnGrainDecisionText",
        &[("WEST LOT", "MnGrainWrong"), ("EAST LOT", "MnGrainCorrect")],
        "MnGrainCancel",
    )?;
    put(
        room,
        "MnGrainDecision",
        vec![c("opentext", &[]), jump("MnGrainPick")],
    )?;
    put(room, "MnGrainCancel", close())?;
    scene_text(room, "MnGrainWrongText")?;
    put(
        room,
        "MnGrainWrong",
        vec![
            c("writetext", &["MnGrainWrongText"]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            end(),
        ],
    )?;
    scene_text(room, "MnGrainCorrectText")?;
    put(
        room,
        "MnGrainCorrect",
        vec![
            c("closetext", &[]),
            c("showemote", &["EMOTE_HAPPY", CLERK, "12"]),
            c("opentext", &[]),
            c("writetext", &["MnGrainCorrectText"]),
            c("waitbutton", &[]),
            set(SAFE),
            c("closetext", &[]),
            end(),
        ],
    )?;
    scene_line(room, "MnGrainSafeAgain")?;
    let mut worker = vec![c("faceplayer", &[])];
    worker.extend(check(START, false, "MnGrainDockOrdinary"));
    worker.extend(check(SAFE, true, "MnGrainDockClear"));
    worker.push(jump("MnGrainDockWitness"));
    wrap(room, WORKER, "MnGrainDockOrdinary", worker)?;
    say(room, "MnGrainDockWitness", Some(DOCK))?;
    scene_line(room, "MnGrainDockClear")?;
    Ok(())
}
fn exchange(room: &mut MapModule, class: &str) -> Result<()> {
    ensure!(
        actor(room, SCIENTIST, 8, 9)
            && room
                .events
                .bg_events
                .iter()
                .filter(|e| e.script == EXHIBIT
                    && (e.x, e.y) == (5, 3)
                    && e.event_type == "BGEVENT_READ")
                .count()
                == 1,
        "real grain scientist and sorter exhibit"
    );
    let mut read = check(START, false, "MnGrainSorterOrdinary").to_vec();
    read.extend(check(DOCK, false, "MnGrainSorterOrdinary"));
    read.extend(check(SAFE, true, "MnGrainSorterOrdinary"));
    read.push(jump("MnGrainSample"));
    wrap(room, EXHIBIT, "MnGrainSorterOrdinary", read)?;
    // Keep the ordinary readable exhibit, then inspect the two sample lots.
    scene_text(room, "MnGrainSampleText")?;
    put(
        room,
        "MnGrainSample",
        vec![
            c("opentext", &[]),
            c("writetext", &["MnWcnMoorheadGrainExchangeRead0Text"]),
            c("waitbutton", &[]),
            c("writetext", &["MnGrainSampleText"]),
            c("waitbutton", &[]),
            set(SORTER),
            c("closetext", &[]),
            end(),
        ],
    )?;
    let mut scientist = vec![c("faceplayer", &[])];
    scientist.extend(check(SAFE, false, "MnGrainScientistOrdinary"));
    scientist.extend(check(PRIZE, true, "MnGrainAfter"));
    scientist.extend(check(WON, true, "MnGrainReward"));
    scientist.push(jump("MnGrainChallenge"));
    wrap(room, SCIENTIST, "MnGrainScientistOrdinary", scientist)?;
    ask(room, "MnGrainChallenge", "MnGrainBattle", "MnGrainBattleNo")?;
    put(room, "MnGrainBattleNo", close())?;
    scene_text(room, "MnGrainWonText")?;
    scene_text(room, "MnGrainLostText")?;
    put(
        room,
        "MnGrainBattle",
        vec![
            c("winlosstext", &["MnGrainWonText", "MnGrainLostText"]),
            c("loadtrainer", &[class, TRAINER]),
            c("startbattle", &[]),
            c("reloadmapafterbattle", &[]),
            set(WON),
            jump("MnGrainReward"),
        ],
    )?;
    scene_text(room, "MnGrainRewardText")?;
    put(
        room,
        "MnGrainReward",
        vec![
            c("opentext", &[]),
            c("writetext", &["MnGrainRewardText"]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("verbosegiveitem", &[REWARD, "1"]),
            c("iffalse", &["MnGrainBagFull"]),
            set(PRIZE),
            end(),
        ],
    )?;
    scene_line(room, "MnGrainBagFull")?;
    scene_line(room, "MnGrainAfter")?;
    Ok(())
}
fn register(data: &mut GameDataSet, portraits: &mut TrainerPortraitOverrides) -> Result<String> {
    use crystal_core::world::encounters::TimeOfDay;
    let river = data
        .wild_encounters
        .get(TOWN)
        .context("Moorhead local water")?;
    let fields = data
        .wild_encounters
        .get("MnR16C00R00")
        .context("Moorhead field partner origin")?;
    ensure!(
        river.water_rate.is_some_and(|r| r > 0)
            && river.water.as_ref().is_some_and(|t| t
                .slots(TimeOfDay::Day)
                .iter()
                .any(|s| s.species == "RICELING" && s.level == 32)),
        "active native Riceling source before the local battle"
    );
    ensure!(
        fields
            .grass_rates
            .as_ref()
            .and_then(|r| r.get("night"))
            .is_some_and(|r| *r > 0)
            && fields.grass.as_ref().is_some_and(|t| t
                .slots(TimeOfDay::Night)
                .iter()
                .any(|s| s.species == "CROWSCARE" && s.level == 29)),
        "active native field Crowscare source before the local battle"
    );
    let base = "MN_GYM_3_TRAINER_1";
    let mut trainer = data
        .trainers
        .get(base)
        .context("native scientist template")?
        .clone();
    let class = trainer.trainer_class.clone();
    ensure!(class == "SCIENTIST", "actual scientist class");
    let dvs = trainer.party.first().context("scientist template DVs")?.dvs;
    let next = data
        .trainers
        .trainers
        .values()
        .filter(|t| t.trainer_class == class)
        .filter_map(|t| data.story_event_script_constants.global.get(&t.trainer_id))
        .copied()
        .max()
        .unwrap_or(0)
        .checked_add(1)
        .context("grain trainer ID")?;
    trainer.trainer_id = TRAINER.into();
    trainer.name = "NELL".into();
    trainer.items.clear();
    trainer.win_quote.clear();
    trainer.lose_quote.clear();
    // Both are actual local catches: Moorhead Surf Riceling32 and Route 16
    // night grass Crowscare29. No borrowed starters or early evolution.
    trainer.party = [("RICELING", 32), ("CROWSCARE", 31)]
        .into_iter()
        .map(|(species, level)| {
            let p = data.create_pokemon(species, level, dvs)?;
            Ok(TrainerPartyPokemon {
                species: species.into(),
                level,
                item: None,
                moves: p.moves,
                dvs,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    data.trainers.insert(trainer)?;
    ensure!(
        data.story_event_script_constants
            .global
            .insert(TRAINER.into(), next)
            .is_none(),
        "grain trainer constant collision"
    );
    portraits.inherit(&data.trainers, TRAINER, base);
    Ok(class)
}
impl GameDataSet {
    pub fn materialize_moorhead_grain_adventure(
        &mut self,
        portraits: &mut TrainerPortraitOverrides,
    ) -> Result<()> {
        if !self.maps.contains_key(ROOM) || self.saved_story_event_constant_declares_flag(START) {
            return Ok(());
        }
        ensure!(self.items.contains_key(REWARD), "grain native reward item");
        let constants = &mut self.story_event_script_constants;
        let mut next = constants
            .global
            .iter()
            .chain(constants.maps.values().flatten())
            .filter(|(k, _)| k.starts_with("EVENT_"))
            .map(|(_, v)| *v)
            .max()
            .context("grain event capacity")?;
        for flag in [START, DOCK, SORTER, SAFE, WON, PRIZE] {
            next += 1;
            ensure!(
                next <= i64::from(u16::MAX) && constants.global.insert(flag.into(), next).is_none(),
                "grain append-only event {flag}"
            );
        }
        let class = register(self, portraits)?;
        edit(self, TOWN, town)?;
        edit(self, ROOM, |room| exchange(room, &class))?;
        Ok(())
    }
}
