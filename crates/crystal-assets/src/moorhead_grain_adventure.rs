//! A local, optional grain-quality investigation at Moorhead's existing
//! south exchange. The clue is the physical sorter, not a hidden code note.
//! No geometry, services, existing actors or route/league receipts change.
use crate::runtime_script_authoring::{choice, command as c, put, text};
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
fn line(room: &mut MapModule, label: &str, words: &[&str]) -> Result<()> {
    let body = format!("{label}Text");
    text(room, &body, words);
    put(room, label, vec![c("jumptext", &[&body])])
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
fn say(room: &mut MapModule, label: &str, words: &[&str], flag: Option<&str>) -> Result<()> {
    let body = format!("{label}Text");
    text(room, &body, words);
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
fn ask(room: &mut MapModule, label: &str, words: &[&str], yes: &str, no: &str) -> Result<()> {
    let body = format!("{label}Text");
    text(room, &body, words);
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
    ask(
        room,
        "MnGrainOffer",
        &[
            "CLERK: Two seed lots came off the grain cart. One got wet. If we store it with the dry lot, both could spoil.",
            "Will you help us find which lot to dry?",
        ],
        "MnGrainAccept",
        "MnGrainDecline",
    )?;
    put(
        room,
        "MnGrainDecline",
        vec![c("closetext", &[]), jump("MnGrainClerkOrdinary")],
    )?;
    say(
        room,
        "MnGrainAccept",
        &[
            "Ask the dock worker west of this exchange. Then go inside and check the GRAIN SORTER on the north side.",
        ],
        Some(START),
    )?;
    line(
        room,
        "MnGrainNeedDock",
        &["First ask the dock worker west of the exchange. He unloaded both lots."],
    )?;
    line(
        room,
        "MnGrainNeedSorter",
        &["Now read the GRAIN SORTER inside the exchange. It shows how the two samples flow."],
    )?;
    text(
        room,
        "MnGrainDecisionText",
        &["The dock tally matches the sorter. Which lot should we hold back for drying?"],
    );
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
    text(
        room,
        "MnGrainWrongText",
        &[
            "The west lot ran clean. Holding it would delay the farmers. Wet seeds stick to the sorter.",
            "Try again when you're ready.",
        ],
    );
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
    text(
        room,
        "MnGrainCorrectText",
        &[
            "CLERK: East lot goes to the drying shed. West seed can go to the farms. You saved both loads!",
            "Tell NELL, the scientist inside the exchange. She wants to show you how we train crop partners.",
        ],
    );
    put(
        room,
        "MnGrainCorrect",
        vec![
            c("closetext", &[]),
            c("showemote", &["EMOTE_HAPPY", "LAST_TALKED", "12"]),
            c("opentext", &[]),
            c("writetext", &["MnGrainCorrectText"]),
            c("waitbutton", &[]),
            set(SAFE),
            c("closetext", &[]),
            end(),
        ],
    )?;
    line(
        room,
        "MnGrainSafeAgain",
        &[
            "The east lot is drying. The west lot is going to the farms. NELL is still inside the exchange if you want a field test.",
        ],
    )?;
    let mut worker = vec![c("faceplayer", &[])];
    worker.extend(check(START, false, "MnGrainDockOrdinary"));
    worker.extend(check(SAFE, true, "MnGrainDockClear"));
    worker.push(jump("MnGrainDockWitness"));
    wrap(room, WORKER, "MnGrainDockOrdinary", worker)?;
    say(
        room,
        "MnGrainDockWitness",
        &[
            "I unloaded two lots. The tarpaulin over the east cart tore in the rain. Both lots weighed the same.",
            "The sorter can tell if the seed is really damp.",
        ],
        Some(DOCK),
    )?;
    line(
        room,
        "MnGrainDockClear",
        &[
            "West seed loaded! The east sacks go under the shed roof. Thanks for spotting that mix-up.",
        ],
    )?;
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
    text(
        room,
        "MnGrainSampleText",
        &[
            "The west sample runs freely through the sorter. The east sample clumps and sticks. Damp seed will spoil in storage.",
            "Return to the scale clerk outside, east of the exchange.",
        ],
    );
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
    ask(
        room,
        "MnGrainChallenge",
        &[
            "NELL: Safe seed means food for the farms. Our RICELING helps grow it. CROWSCARE guards it from pests.",
            "My team trains in the sun. Want a friendly field battle?",
        ],
        "MnGrainBattle",
        "MnGrainBattleNo",
    )?;
    put(room, "MnGrainBattleNo", close())?;
    text(
        room,
        "MnGrainWonText",
        &["NELL: Good work! Even CROWSCARE needs a rest."],
    );
    text(
        room,
        "MnGrainLostText",
        &["NELL: Rest your team. I'll be here when you're ready."],
    );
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
    text(
        room,
        "MnGrainRewardText",
        &[
            "NELL: Try this TM. SUNNY DAY strengthens Fire moves and supports some crop partners. Put our lesson to use on the road!",
        ],
    );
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
    line(
        room,
        "MnGrainBagFull",
        &["Your PACK is full. The field test is on record. I'll keep the TM until you come back."],
    )?;
    line(
        room,
        "MnGrainAfter",
        &[
            "NELL: The dry seed reached the farms. CROWSCARE watches the yard again. Thanks for looking after our crops!",
        ],
    )?;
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
