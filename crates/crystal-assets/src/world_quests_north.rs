//! Northern local adventures. Independent of badge gates, the existing town
//! services, the Tall Tale legendary and the Champion's Watershed Watch.
//! Every receipt is append-only; no actor slots, map geometry or warps move.
use crate::runtime_script_authoring::{
    callback, choice as menu_choice, command as c, refresh_event_section, say, scene_text,
};
use crate::{GameDataSet, MapModule, TrainerPortraitOverrides};
use anyhow::{Context, Result, ensure};
use crystal_core::{map::ObjectEvent, models::trainer::TrainerPartyPokemon};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub const MILL: &str = "EVENT_MN_WQN_MILL_START";
pub const MILL_NOTE: &str = "EVENT_MN_WQN_MILL_NOTE";
pub const MILL_WHEEL: &str = "EVENT_MN_WQN_MILL_WHEEL";
pub const MILL_WON: &str = "EVENT_MN_WQN_MILL_WON";
pub const MILL_PRIZE: &str = "EVENT_MN_WQN_MILL_PRIZE";
pub const TALE: &str = "EVENT_MN_WQN_TALE_START";
pub const TALE_MARK: &str = "EVENT_MN_WQN_TALE_MARK";
pub const TALE_GATE: &str = "EVENT_MN_WQN_TALE_GATE";
pub const TALE_DONE: &str = "EVENT_MN_WQN_TALE_DONE";
pub const TALE_CHOICE: &str = "EVENT_MN_WQN_TALE_CHOICE";
pub const TALE_PRIZE: &str = "EVENT_MN_WQN_TALE_PRIZE";
pub const SNOW: &str = "EVENT_MN_WQN_SNOW_START";
pub const SNOW_GAUGE: &str = "EVENT_MN_WQN_SNOW_GAUGE";
pub const SNOW_CHART: &str = "EVENT_MN_WQN_SNOW_CHART";
pub const SNOW_HUT: &str = "EVENT_MN_WQN_SNOW_HUT";
pub const SNOW_DONE: &str = "EVENT_MN_WQN_SNOW_DONE";
pub const SNOW_PRIZE: &str = "EVENT_MN_WQN_SNOW_PRIZE";
pub const LIGHT: &str = "EVENT_MN_WQN_LIGHT_START";
pub const LIGHT_SPLIT: &str = "EVENT_MN_WQN_LIGHT_SPLIT";
pub const LIGHT_HORN: &str = "EVENT_MN_WQN_LIGHT_HORN";
pub const LIGHT_MARAIS: &str = "EVENT_MN_WQN_LIGHT_MARAIS";
pub const LIGHT_DONE: &str = "EVENT_MN_WQN_LIGHT_DONE";
pub const LIGHT_CHOICE: &str = "EVENT_MN_WQN_LIGHT_CHOICE";
pub const LIGHT_PRIZE: &str = "EVENT_MN_WQN_LIGHT_PRIZE";
const FLAGS: &[&str] = &[
    MILL,
    MILL_NOTE,
    MILL_WHEEL,
    MILL_WON,
    MILL_PRIZE,
    TALE,
    TALE_MARK,
    TALE_GATE,
    TALE_DONE,
    TALE_CHOICE,
    TALE_PRIZE,
    SNOW,
    SNOW_GAUGE,
    SNOW_CHART,
    SNOW_HUT,
    SNOW_DONE,
    SNOW_PRIZE,
    LIGHT,
    LIGHT_SPLIT,
    LIGHT_HORN,
    LIGHT_MARAIS,
    LIGHT_DONE,
    LIGHT_CHOICE,
    LIGHT_PRIZE,
];
const TRAINER: &str = "MN_WQN_MILL_ARLO";
const TRAVELER: &str = "MnWqnSnowTraveler";
const TRAVELER_SPRITE: &str = "SPRITE_MN_VAR_BACKCOUNTRY_GUIDE";
fn put(room: &mut MapModule, label: &str, rows: Vec<Value>) {
    room.scripts.insert(label.into(), Value::Array(rows));
}
fn line(room: &mut MapModule, label: &str) -> Result<()> {
    let t = format!("{label}Text");
    scene_text(room, &t)?;
    put(room, label, vec![c("jumptext", &[&t])]);
    Ok(())
}
fn on(flag: &str, target: &str) -> [Value; 2] {
    [c("checkevent", &[flag]), c("iftrue", &[target])]
}
fn off(flag: &str, target: &str) -> [Value; 2] {
    [c("checkevent", &[flag]), c("iffalse", &[target])]
}
fn go(target: &str) -> Value {
    c("sjump", &[target])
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
    let prior = room
        .scripts
        .get(label)
        .with_context(|| format!("Northern adventure binding {}/{label}", room.id))?
        .clone();
    ensure!(
        !room.scripts.contains_key(old),
        "duplicate quest branch {old}"
    );
    room.scripts.insert(old.into(), prior);
    put(room, label, rows);
    Ok(())
}
fn ask(room: &mut MapModule, label: &str, yes: &str, no: &str) -> Result<()> {
    let t = format!("{label}Text");
    scene_text(room, &t)?;
    put(
        room,
        label,
        vec![
            c("opentext", &[]),
            c("writetext", &[&t]),
            c("yesorno", &[]),
            c("iffalse", &[no]),
            c("closetext", &[]),
            go(yes),
        ],
    );
    Ok(())
}
fn menu(room: &mut MapModule, label: &str, opts: &[(&str, &str)]) -> Result<()> {
    let t = format!("{label}Text");
    let picker = format!("{label}Pick");
    let cancel = format!("{label}Cancel");
    scene_text(room, &t)?;
    menu_choice(room, &picker, &t, opts, &cancel)?;
    put(room, &cancel, close());
    put(room, label, vec![c("opentext", &[]), go(&picker)]);
    Ok(())
}
fn success(room: &mut MapModule, label: &str, flag: &str, extras: Vec<Value>) -> Result<()> {
    let t = format!("{label}Text");
    scene_text(room, &t)?;
    let mut rows = say(&t);
    rows.extend(extras);
    rows.extend([set(flag), end()]);
    put(room, label, rows);
    Ok(())
}
fn prize(room: &mut MapModule, label: &str, flag: &str, item: &str) -> Result<()> {
    let t = format!("{label}Text");
    let full = format!("{label}Full");
    let again = format!("{label}Again");
    scene_text(room, &t)?;
    line(room, &full)?;
    line(room, &again)?;
    let mut rows = on(flag, &again).to_vec();
    rows.extend(say(&t));
    rows.extend([
        c("verbosegiveitem", &[item, "1"]),
        c("iffalse", &[&full]),
        set(flag),
        end(),
    ]);
    put(room, label, rows);
    Ok(())
}
fn revisit(room: &mut MapModule, label: &str, old: &str) -> Result<()> {
    let t = format!("{label}Text");
    scene_text(room, &t)?;
    let mut rows = say(&t);
    rows.push(go(old));
    put(room, label, rows);
    Ok(())
}
fn refusal(room: &mut MapModule, label: &str, next: &str) {
    put(room, label, vec![c("closetext", &[]), go(next)]);
}
// Only stage the return at the authentic west mill bell. The five-cell
// lane is native floor in the current town and avoids every possible adjacent
// conversation square of Finn (5,10). Future geometry simply retains the
// original two-ring conversation instead of moving a creature through walls.
fn mill_reunion_lane(data: &GameDataSet) -> bool {
    let room = &data.maps["MnGrandRapids"];
    let actor = |id: &str, at: (u16, u16)| {
        room.objects.iter().any(|o| {
            o.script == id && (o.x, o.y) == at
        })
    };
    if !actor("MN_MILL_FINN", (5, 10)) || !actor("MN_MILL_OATLET", (43, 10)) {
        return false;
    }
    [(9u16, 10u16), (8, 10), (7, 10), (7, 9), (6, 9)]
        .into_iter()
        .all(|(x, y)| {
            if x >= room.attributes.width * 2 || y >= room.attributes.height * 2 {
                return false;
            }
            let Some(block) = room.blocks.get(
                usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2),
            ) else {
                return false;
            };
            data.tilesets
                .get(&room.attributes.tileset_name)
                .and_then(|t| t.collision.get(&format!("{block:02x}")))
                .and_then(|roles| roles.get(usize::from(y % 2 * 2 + x % 2)))
                .is_some_and(|role| role == "FLOOR")
                && !room.objects.iter().any(|o| (o.x, o.y) == (x, y))
                && !room.events.warps.iter().any(|o| (o.x, o.y) == (x, y))
                && !room.events.bg_events.iter().any(|o| (o.x, o.y) == (x, y))
                && !room.events.coord_events.iter().any(|o| (o.x, o.y) == (x, y))
        })
}
fn mill_reunion(room: &mut MapModule) -> Result<()> {
    const FINN: &str = "MN_MILL_FINN";
    const OATLET: &str = "MN_MILL_OATLET";
    const HOME: &str = "EVENT_MN_MILL_HOME";
    let prior = room.scripts.get_mut(FINN).and_then(Value::as_array_mut)
        .context("authentic Finn homecoming")?;
    let ending = [set(HOME), c("jumptext", &["MnMillRingText"])];
    if !prior.ends_with(&ending) {
        return Ok(());
    }
    // Retain all original checks and the first ring/yes-no branch. Only
    // replace the remote, unacted window description after the second ring.
    prior.truncate(prior.len() - ending.len());
    prior.push(go("MnWqnMillReunion"));
    for (label, steps) in [
        ("MnWqnMillReunionApproach", ["LEFT", "LEFT", "UP", "LEFT"]),
        ("MnWqnMillReunionDepart", ["RIGHT", "DOWN", "RIGHT", "RIGHT"]),
    ] {
        let mut rows = steps.iter().map(|s| c("step", &[*s])).collect::<Vec<_>>();
        rows.push(c("step_end", &[]));
        put(room, label, rows);
    }
    scene_text(room, "MnWqnMillReunionText")?;
    let mut rows = vec![
        c("disappear", &[OATLET]),
        c("moveobject", &[OATLET, "9", "10"]),
        c("appear", &[OATLET]),
        c("applymovement", &[OATLET, "MnWqnMillReunionApproach"]),
        c("turnobject", &[FINN, "RIGHT"]),
        c("turnobject", &[OATLET, "DOWN"]),
        c("cry", &["OATLET"]),
        c("waitsfx", &[]),
        c("showemote", &["EMOTE_HAPPY", FINN, "12"]),
    ];
    rows.extend(say("MnWqnMillReunionText"));
    rows.extend([
        c("applymovement", &[OATLET, "MnWqnMillReunionDepart"]),
        c("disappear", &[OATLET]),
        c("moveobject", &[OATLET, "43", "10"]),
        c("appear", &[OATLET]),
        // Restore the same east-trail partner for the old clue and callback.
        // The homecoming receipt is the existing Journal TWO RINGS reward.
        c("faceplayer", &[]),
        set(HOME),
        end(),
    ]);
    put(room, "MnWqnMillReunion", rows);
    Ok(())
}
fn mill_museum(room: &mut MapModule, class: &str) -> Result<()> {
    let mut start = vec![c("faceplayer", &[])];
    start.extend(on(MILL_PRIZE, "MnWqnMillReturn"));
    start.extend(on(MILL_WON, "MnWqnMillPrize"));
    start.extend(off(MILL, "MnWqnMillOffer"));
    start.extend(off(MILL_NOTE, "MnWqnMillNeedNote"));
    start.extend(off(MILL_WHEEL, "MnWqnMillNeedWheel"));
    start.push(go("MnWqnMillChallenge"));
    wrap(
        room,
        "MnGrandRapidsLoggingMuseumTalk1",
        "MnWqnMillOrdinary",
        start,
    )?;
    ask(room, "MnWqnMillOffer", "MnWqnMillAccept", "MnWqnMillDecline")?;
    refusal(room, "MnWqnMillDecline", "MnWqnMillOrdinary");
    success(room, "MnWqnMillAccept", MILL, vec![])?;
    line(room, "MnWqnMillNeedNote")?;
    line(room, "MnWqnMillNeedWheel")?;
    ask(room, "MnWqnMillChallenge", "MnWqnMillBattle", "MnWqnMillBattleNo")?;
    put(room, "MnWqnMillBattleNo", close());
    scene_text(room, "MnWqnMillBattleWonText")?;
    scene_text(room, "MnWqnMillBattleLostText")?;
    put(
        room,
        "MnWqnMillBattle",
        vec![
            c(
                "winlosstext",
                &["MnWqnMillBattleWonText", "MnWqnMillBattleLostText"],
            ),
            c("loadtrainer", &[class, TRAINER]),
            c("startbattle", &[]),
            c("reloadmapafterbattle", &[]),
            set(MILL_WON),
            go("MnWqnMillPrize"),
        ],
    );
    prize(room, "MnWqnMillPrize", MILL_PRIZE, "METAL_COAT")?;
    revisit(room, "MnWqnMillReturn", "MnWqnMillOrdinary")?;
    let mut wheel = off(MILL, "MnWqnWheelOrdinary").to_vec();
    wheel.extend(on(MILL_WHEEL, "MnWqnWheelOrdinary"));
    wheel.extend(off(MILL_NOTE, "MnWqnMillNeedNote"));
    wheel.push(go("MnWqnWheelChoice"));
    wrap(
        room,
        "MnGrandRapidsLoggingMuseumRead1",
        "MnWqnWheelOrdinary",
        wheel,
    )?;
    ask(room, "MnWqnWheelChoice", "MnWqnWheelTurn", "MnWqnWheelNo")?;
    put(room, "MnWqnWheelNo", close());
    success(
        room,
        "MnWqnWheelTurn",
        MILL_WHEEL,
        vec![set("EVENT_MN_NORTH_MUSEUM_MILL"), c("cry", &["OATLET"])],
    )?;
    Ok(())
}
fn mill_library(room: &mut MapModule) -> Result<()> {
    let mut rows = off(MILL, "MnWqnLibraryOrdinary").to_vec();
    rows.extend(on(MILL_NOTE, "MnWqnLibraryOrdinary"));
    rows.push(go("MnWqnLibraryRead"));
    wrap(
        room,
        "MnGrandRapidsRiverLibraryRead0",
        "MnWqnLibraryOrdinary",
        rows,
    )?;
    success(room, "MnWqnLibraryRead", MILL_NOTE, vec![])?;
    Ok(())
}
fn tale_house(room: &mut MapModule) -> Result<()> {
    let mut rows = vec![c("faceplayer", &[])];
    rows.extend(on(TALE_PRIZE, "MnWqnTaleReturn"));
    rows.extend(on(TALE_DONE, "MnWqnTalePrize"));
    rows.extend(off(TALE, "MnWqnTaleOffer"));
    rows.extend(off(TALE_MARK, "MnWqnTaleAskLogger"));
    rows.extend(off(TALE_GATE, "MnWqnTaleAskGate"));
    rows.push(go("MnWqnTaleChoice"));
    wrap(room, "MN_BEMIDJI_ARCHIVIST", "MnWqnTaleOrdinary", rows)?;
    ask(room, "MnWqnTaleOffer", "MnWqnTaleAccept", "MnWqnTaleDecline")?;
    refusal(room, "MnWqnTaleDecline", "MnWqnTaleOrdinary");
    success(room, "MnWqnTaleAccept", TALE, vec![])?;
    line(room, "MnWqnTaleAskLogger")?;
    line(room, "MnWqnTaleAskGate")?;
    menu(
        room,
        "MnWqnTaleChoice",
        &[
            ("TWO PAGES", "MnWqnTaleBoth"),
            ("FACT ONLY", "MnWqnTaleFact"),
        ],
    )?;
    let mut both = vec![c("closetext", &[]), set(TALE_CHOICE)];
    both.extend(say("MnWqnTaleBothText"));
    both.extend([set(TALE_DONE), go("MnWqnTalePrize")]);
    scene_text(room, "MnWqnTaleBothText")?;
    put(room, "MnWqnTaleBoth", both);
    let mut fact = vec![c("closetext", &[])];
    fact.extend(say("MnWqnTaleFactText"));
    fact.extend([set(TALE_DONE), go("MnWqnTalePrize")]);
    scene_text(room, "MnWqnTaleFactText")?;
    put(room, "MnWqnTaleFact", fact);
    prize(room, "MnWqnTalePrize", TALE_PRIZE, "LEAF_STONE")?;
    let mut revisit_branch = on(TALE_CHOICE, "MnWqnTaleReturnBoth").to_vec();
    revisit_branch.push(go("MnWqnTaleReturnFact"));
    put(room, "MnWqnTaleReturn", revisit_branch);
    revisit(room, "MnWqnTaleReturnBoth", "MnWqnTaleOrdinary")?;
    revisit(room, "MnWqnTaleReturnFact", "MnWqnTaleOrdinary")?;
    let mut logger = off(TALE, "MnWqnLoggerOld").to_vec();
    logger.extend(on(TALE_MARK, "MnWqnLoggerOld"));
    logger.push(go("MnWqnLoggerTestimony"));
    wrap(room, "MN_BEMIDJI_LOGGER", "MnWqnLoggerOld", logger)?;
    success(
        room,
        "MnWqnLoggerTestimony",
        TALE_MARK,
        vec![c("showemote", &["EMOTE_HAPPY", "MN_BEMIDJI_LOGGER", "12"])],
    )?;
    Ok(())
}
fn tale_gate(room: &mut MapModule) -> Result<()> {
    let mut rows = off(TALE_MARK, "MnWqnGateOrdinary").to_vec();
    rows.extend(on(TALE_GATE, "MnWqnGateOrdinary"));
    rows.push(go("MnWqnGateQuestion"));
    wrap(room, "MnTaleGateAttendant", "MnWqnGateOrdinary", rows)?;
    ask(room, "MnWqnGateQuestion", "MnWqnGateRight", "MnWqnGateWrong")?;
    line(room, "MnWqnGateWrong")?;
    let mut answer = Vec::new();
    answer.extend(say("MnWqnGateRightText"));
    answer.extend([set(TALE_GATE), end()]);
    scene_text(room, "MnWqnGateRightText")?;
    put(room, "MnWqnGateRight", answer);
    Ok(())
}
fn snow_house(room: &mut MapModule) -> Result<()> {
    let mut rows = vec![c("faceplayer", &[])];
    rows.extend(on(SNOW_PRIZE, "MnWqnSnowReturn"));
    rows.extend(on(SNOW_DONE, "MnWqnSnowPrize"));
    rows.extend(off(SNOW, "MnWqnSnowOffer"));
    rows.extend(off(SNOW_HUT, "MnWqnSnowHint"));
    rows.push(go("MnWqnSnowFinish"));
    wrap(
        room,
        "MnInternationalFallsWarmingHouseTalk0",
        "MnWqnSnowOld",
        rows,
    )?;
    ask(room, "MnWqnSnowOffer", "MnWqnSnowAccept", "MnWqnSnowDecline")?;
    refusal(room, "MnWqnSnowDecline", "MnWqnSnowOld");
    success(room, "MnWqnSnowAccept", SNOW, vec![])?;
    line(room, "MnWqnSnowHint")?;
    let mut done = say("MnWqnSnowFinishText");
    done.extend([set(SNOW_DONE), go("MnWqnSnowPrize")]);
    scene_text(room, "MnWqnSnowFinishText")?;
    put(room, "MnWqnSnowFinish", done);
    prize(room, "MnWqnSnowPrize", SNOW_PRIZE, "FOCUS_BAND")?;
    revisit(room, "MnWqnSnowReturn", "MnWqnSnowOld")?;
    Ok(())
}
fn snow_weather(room: &mut MapModule) -> Result<()> {
    for (original, old, act, flag, legacy) in [
        (
            "MnInternationalFallsWeatherStationRead0",
            "MnWqnGaugeOld",
            "MnWqnGaugeRead",
            SNOW_GAUGE,
            "EVENT_MN_NORTH_FALLS_GAUGE",
        ),
        (
            "MnInternationalFallsWeatherStationRead1",
            "MnWqnChartOld",
            "MnWqnChartRead",
            SNOW_CHART,
            "EVENT_MN_NORTH_FALLS_CHART",
        ),
    ] {
        let mut rows = off(SNOW, old).to_vec();
        rows.extend(on(flag, old));
        rows.push(go(act));
        wrap(room, original, old, rows)?;
        success(room, act, flag, vec![set(legacy)])?;
    }
    Ok(())
}
fn snow_hut(room: &mut MapModule) -> Result<()> {
    ensure!(
        !room.objects.iter().any(|o| (o.x, o.y) == (6, 5)),
        "Whiteout traveler anchor occupied"
    );
    ensure!(
        room.objects.len() < crystal_core::world::object_capacity::MAX_MAP_OBJECTS,
        "Whiteout actor capacity"
    );
    room.objects.push(ObjectEvent {
        sprite: TRAVELER_SPRITE.into(),
        sprite_has_facings: true,
        x: 6,
        y: 5,
        spritemovedata: "SPRITEMOVEDATA_STANDING_DOWN".into(),
        move_range_x: 0,
        move_range_y: 0,
        hram_x: -1,
        hram_y: -1,
        pal: 0,
        object_type: "OBJECTTYPE_SCRIPT".into(),
        radius: 0,
        script: TRAVELER.into(),
        label: Some(TRAVELER.into()),
        event_flag: "-1".into(),
        object_identifier: Some(TRAVELER.into()),
        sightline_direction_override: None,
    });
    let mut visibility = off(SNOW, "MnWqnTravelerHide").to_vec();
    visibility.extend(on(SNOW_HUT, "MnWqnTravelerHide"));
    visibility.extend([c("appear", &[TRAVELER]), c("endcallback", &[])]);
    put(room, "MnWqnTravelerVisibility", visibility);
    put(
        room,
        "MnWqnTravelerHide",
        vec![c("disappear", &[TRAVELER]), c("endcallback", &[])],
    );
    callback(room, "MAPCALLBACK_OBJECTS", "MnWqnTravelerVisibility");
    refresh_event_section(room);
    line(room, TRAVELER)?;
    put(
        room,
        "MnWqnTravelerExit",
        vec![c("step", &["DOWN"]), c("step_end", &[])],
    );
    let mut rows = off(SNOW, "MnWqnMenderOld").to_vec();
    rows.extend(on(SNOW_HUT, "MnWqnMenderOld"));
    rows.extend(off(SNOW_GAUGE, "MnWqnMenderMissing"));
    rows.extend(off(SNOW_CHART, "MnWqnMenderMissing"));
    rows.push(go("MnWqnMenderAsk"));
    wrap(
        room,
        "MN_SMALL_INTERIOR_RAINY_MITTEN_MENDER",
        "MnWqnMenderOld",
        rows,
    )?;
    line(room, "MnWqnMenderMissing")?;
    ask(room, "MnWqnMenderAsk", "MnWqnMenderSafe", "MnWqnMenderWrong")?;
    line(room, "MnWqnMenderWrong")?;
    let mut rows = say("MnWqnMenderSafeText");
    rows.extend([
        c(
            "showemote",
            &["EMOTE_HAPPY", "MNRAINYRIVERWARMINGHUT_NPC2", "12"],
        ),
        c("showemote", &["EMOTE_HAPPY", TRAVELER, "12"]),
        c("applymovement", &[TRAVELER, "MnWqnTravelerExit"]),
        c("disappear", &[TRAVELER]),
        set(SNOW_HUT),
        end(),
    ]);
    scene_text(room, "MnWqnMenderSafeText")?;
    put(room, "MnWqnMenderSafe", rows);
    Ok(())
}
fn light_keeper(room: &mut MapModule) -> Result<()> {
    let mut rows = vec![c("faceplayer", &[])];
    rows.extend(on(LIGHT_PRIZE, "MnWqnLightKeeperOld"));
    rows.extend(on(LIGHT, "MnWqnLightKeeperProgress"));
    rows.push(go("MnWqnLightOffer"));
    wrap(
        room,
        "MnR11SplitRockLighthouseCaretaker",
        "MnWqnLightKeeperOld",
        rows,
    )?;
    ask(room, "MnWqnLightOffer", "MnWqnLightAccept", "MnWqnLightDecline")?;
    refusal(room, "MnWqnLightDecline", "MnWqnLightKeeperOld");
    success(room, "MnWqnLightAccept", LIGHT, vec![])?;
    // The invitation persists, but the original keeper used to give only
    // static tower lore on every return, even when the player forgot which
    // exhibit to use. Point to the next real missing interaction, then keep
    // his original conversation accessible.
    let mut progress = on(LIGHT_DONE, "MnWqnKeeperReward").to_vec();
    progress.extend(off(LIGHT_SPLIT, "MnWqnKeeperCliff"));
    progress.extend(off(LIGHT_HORN, "MnWqnKeeperHorn"));
    progress.extend(off(LIGHT_MARAIS, "MnWqnKeeperHarbor"));
    progress.push(go("MnWqnKeeperArtist"));
    put(room, "MnWqnLightKeeperProgress", progress);
    for label in [
        "MnWqnKeeperCliff",
        "MnWqnKeeperHorn",
        "MnWqnKeeperHarbor",
        "MnWqnKeeperArtist",
        "MnWqnKeeperReward",
    ] {
        revisit(room, label, "MnWqnLightKeeperOld")?;
    }
    Ok(())
}
fn light_telescope(
    room: &mut MapModule,
    original: &str,
    old: &str,
    act: &str,
    flag: &str,
) -> Result<()> {
    let mut rows = off(LIGHT, old).to_vec();
    rows.extend(on(flag, old));
    rows.push(go(act));
    wrap(room, original, old, rows)?;
    success(room, act, flag, vec![])?;
    Ok(())
}
fn light_fog(room: &mut MapModule) -> Result<()> {
    let mut rows = off(LIGHT, "MnWqnFogOld").to_vec();
    rows.extend(on(LIGHT_HORN, "MnWqnFogOld"));
    rows.push(go("MnWqnFogQuestion"));
    wrap(room, "MnR11SplitRockFogExhibit", "MnWqnFogOld", rows)?;
    ask(room, "MnWqnFogQuestion", "MnWqnFogHorn", "MnWqnFogNo")?;
    scene_text(room, "MnWqnFogNoText")?;
    put(
        room,
        "MnWqnFogNo",
        vec![c("closetext", &[]), c("jumptext", &["MnWqnFogNoText"])],
    );
    scene_text(room, "MnWqnFogHornText")?;
    let mut horn = vec![
        c("playsound", &["SFX_BOAT"]),
        c("waitsfx", &[]),
        c("pause", &["8"]),
        c("playsound", &["SFX_BOAT"]),
        c("waitsfx", &[]),
    ];
    horn.extend(say("MnWqnFogHornText"));
    horn.extend([set(LIGHT_HORN), end()]);
    put(room, "MnWqnFogHorn", horn);
    Ok(())
}
fn light_artist(room: &mut MapModule) -> Result<()> {
    let mut rows = off(LIGHT, "MnWqnArtistOld").to_vec();
    rows.extend(on(LIGHT_PRIZE, "MnWqnArtistReturn"));
    rows.extend(on(LIGHT_DONE, "MnWqnLightPrize"));
    rows.extend(off(LIGHT_SPLIT, "MnWqnArtistSplit"));
    rows.extend(off(LIGHT_HORN, "MnWqnArtistHorn"));
    rows.extend(off(LIGHT_MARAIS, "MnWqnArtistMarais"));
    rows.push(go("MnWqnArtistChoice"));
    wrap(
        room,
        "MnGrandMaraisArtistHouseArtist",
        "MnWqnArtistOld",
        rows,
    )?;
    line(room, "MnWqnArtistSplit")?;
    line(room, "MnWqnArtistHorn")?;
    line(room, "MnWqnArtistMarais")?;
    menu(
        room,
        "MnWqnArtistChoice",
        &[
            ("CLIFF LIGHT", "MnWqnArtistCliff"),
            ("HARBOR LIGHT", "MnWqnArtistHarbor"),
        ],
    )?;
    let mut cliff = vec![c("closetext", &[]), set(LIGHT_CHOICE)];
    cliff.extend(say("MnWqnArtistCliffText"));
    cliff.extend([set(LIGHT_DONE), go("MnWqnLightPrize")]);
    scene_text(room, "MnWqnArtistCliffText")?;
    put(room, "MnWqnArtistCliff", cliff);
    let mut harbor = vec![c("closetext", &[])];
    harbor.extend(say("MnWqnArtistHarborText"));
    harbor.extend([set(LIGHT_DONE), go("MnWqnLightPrize")]);
    scene_text(room, "MnWqnArtistHarborText")?;
    put(room, "MnWqnArtistHarbor", harbor);
    prize(room, "MnWqnLightPrize", LIGHT_PRIZE, "WATER_STONE")?;
    let mut artist_return = on(LIGHT_CHOICE, "MnWqnArtistReturnCliff").to_vec();
    artist_return.push(go("MnWqnArtistReturnHarbor"));
    put(room, "MnWqnArtistReturn", artist_return);
    revisit(room, "MnWqnArtistReturnCliff", "MnWqnArtistOld")?;
    revisit(room, "MnWqnArtistReturnHarbor", "MnWqnArtistOld")?;
    Ok(())
}

fn register(data: &mut GameDataSet, portraits: &mut TrainerPortraitOverrides) -> Result<String> {
    let base = "MN_R09_T06";
    let mut t = data
        .trainers
        .get(base)
        .context("wheelwright template")?
        .clone();
    let dvs = t.party.first().context("wheelwright DVs")?.dvs;
    let class = t.trainer_class.clone();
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
        .context("wheelwright trainer id")?;
    t.trainer_id = TRAINER.into();
    t.name = "ARLO".into();
    t.win_quote.clear();
    t.lose_quote.clear();
    t.items.clear();
    t.party = [("OATLET", 38), ("CARTICK", 40), ("HAULGEIST", 41)]
        .into_iter()
        .map(|(s, level)| {
            let p = data.create_pokemon(s, level, dvs)?;
            Ok(TrainerPartyPokemon {
                species: s.into(),
                level,
                item: None,
                moves: p.moves,
                dvs,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    data.trainers.insert(t)?;
    data.story_event_script_constants
        .global
        .insert(TRAINER.into(), next);
    portraits.inherit(&data.trainers, TRAINER, base);
    Ok(class)
}

// Publish changed script labels only. Native typed-only geometry/objects from
// earlier overlays and art branches are deliberately not rebuilt or relocated.
pub(super) fn edit(
    data: &mut GameDataSet,
    name: &str,
    f: impl FnOnce(&mut MapModule) -> Result<()>,
) -> Result<()> {
    let mut room = data
        .maps
        .remove(name)
        .with_context(|| format!("Northern quest map {name}"))?;
    let original = room.scripts.clone();
    f(&mut room)?;
    let changed: BTreeSet<_> = room
        .scripts
        .iter()
        .filter(|(k, v)| original.get(k.as_str()) != Some(*v))
        .map(|(k, _)| k.clone())
        .collect();
    let body = &room.scripts;
    macro_rules! update {
        ($field:ident,$parse:ident) => {{
            room.$field.retain(|r| !changed.contains(&r.source_script));
            room.$field.extend(
                crate::$parse(name, body)?
                    .into_iter()
                    .filter(|r| changed.contains(&r.source_script)),
            );
        }};
    }
    update!(script_flag_commands, parse_script_flag_commands);
    update!(script_control_commands, parse_script_control_commands);
    update!(script_text_commands, parse_script_text_commands);
    update!(script_runtime_commands, parse_script_runtime_commands);
    update!(script_variable_commands, parse_script_variable_commands);
    update!(script_shop_commands, parse_script_shop_commands);
    update!(scripted_wild_battles, parse_scripted_wild_battles);
    update!(script_object_commands, parse_script_object_commands);
    room.script_movements.retain(|r| {
        !changed.contains(&r.label)
            && !r
                .source_script
                .as_ref()
                .is_some_and(|s| changed.contains(s))
    });
    room.script_movements.extend(
        crate::parse_script_movements(name, body, &room.script_object_commands)?
            .into_iter()
            .filter(|r| {
                changed.contains(&r.label)
                    || r.source_script
                        .as_ref()
                        .is_some_and(|s| changed.contains(s))
            }),
    );
    update!(script_audio_commands, parse_script_audio_commands);
    update!(script_item_grants, parse_script_item_grants);
    update!(scripted_trainer_battles, parse_scripted_trainer_battles);
    room.script_menu_definitions.extend(
        crate::parse_script_menu_definitions(name, body)?
            .into_iter()
            .filter(|(k, _)| changed.contains(k)),
    );
    room.script_vertical_menus.extend(
        crate::parse_script_vertical_menus(name, body, &room.script_menu_definitions)?
            .into_iter()
            .filter(|(k, v)| changed.contains(k) || changed.contains(&v.source_script)),
    );
    let (checks, takes) = crate::parse_script_item_accesses(name, body)?;
    room.script_item_checks
        .retain(|r| !changed.contains(&r.source_script));
    room.script_item_checks.extend(
        checks
            .into_iter()
            .filter(|r| changed.contains(&r.source_script)),
    );
    room.script_item_takes
        .retain(|r| !changed.contains(&r.source_script));
    room.script_item_takes.extend(
        takes
            .into_iter()
            .filter(|r| changed.contains(&r.source_script)),
    );
    room.script_text_bodies.extend(
        crate::parse_script_text_bodies(name, body)?
            .into_iter()
            .filter(|(k, _)| changed.contains(k)),
    );
    let names = data
        .runtime_map_metadata
        .values()
        .map(|m| (m.constant.clone(), m.name.clone()))
        .collect::<BTreeMap<_, _>>();
    room.script_map_commands
        .retain(|r| !changed.contains(&r.source_script));
    room.script_map_commands.extend(
        crate::parse_script_map_commands(name, body, &names)?
            .into_iter()
            .filter(|r| changed.contains(&r.source_script)),
    );
    let mut split = room.clone();
    split.scripts.retain(|k, _| changed.contains(k));
    split.script_text_bodies.retain(|k, _| changed.contains(k));
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        name,
        room.attributes
            .map_scripts_label
            .as_deref()
            .context("north quest script section")?,
        room.attributes
            .map_events_label
            .as_deref()
            .context("north quest event section")?,
        &split,
    )?;
    data.maps.insert(name.into(), room);
    Ok(())
}
impl GameDataSet {
    /// Must run after the southern adventure flags and every shipped receipt.
    pub fn materialize_world_quests_north(
        &mut self,
        portraits: &mut TrainerPortraitOverrides,
    ) -> Result<()> {
        if !self.maps.contains_key("MnGrandRapidsLoggingMuseum")
            || self.saved_story_event_constant_declares_flag(MILL)
        {
            return Ok(());
        }
        let constants = &mut self.story_event_script_constants;
        let mut next = constants
            .global
            .iter()
            .chain(constants.maps.values().flatten())
            .filter(|(k, _)| k.starts_with("EVENT_"))
            .map(|(_, v)| *v)
            .max()
            .context("northern quest event floor")?;
        for &flag in FLAGS {
            next += 1;
            ensure!(next <= i64::from(u16::MAX), "northern quest flag capacity");
            ensure!(
                constants.global.insert(flag.into(), next).is_none(),
                "duplicate northern quest flag {flag}"
            );
        }
        for item in ["METAL_COAT", "LEAF_STONE", "FOCUS_BAND", "WATER_STONE"] {
            ensure!(
                self.items.contains_key(item),
                "northern quest reward {item}"
            );
        }
        let class = register(self, portraits)?;
        if mill_reunion_lane(self) {
            edit(self, "MnGrandRapids", mill_reunion)?;
        }
        edit(self, "MnGrandRapidsLoggingMuseum", |m| {
            mill_museum(m, &class)
        })?;
        edit(self, "MnGrandRapidsRiverLibrary", mill_library)?;
        edit(self, "MnBemidjiHeritageHouse", tale_house)?;
        edit(self, "MnTallTaleForestGate", tale_gate)?;
        edit(self, "MnInternationalFallsWarmingHouse", snow_house)?;
        edit(self, "MnInternationalFallsWeatherStation", snow_weather)?;
        ensure!(self.sprite_palette_defaults.contains_key(TRAVELER_SPRITE),"Whiteout traveler must use a registered native backcountry wardrobe");
        let hut = &self.maps["MnRainyRiverWarmingHut"];
        for (x, y) in [(6u16, 5u16), (6, 6)] {
            let block = hut.blocks
                [usize::from(y / 2) * usize::from(hut.attributes.width) + usize::from(x / 2)];
            ensure!(
                self.tilesets[&hut.attributes.tileset_name].collision[&format!("{block:02x}")]
                    [usize::from(y % 2 * 2 + x % 2)]
                    == "FLOOR",
                "Whiteout traveler route must remain dry floor at {x},{y}"
            );
        }
        edit(self, "MnRainyRiverWarmingHut", snow_hut)?;
        edit(self, "MnR11SplitRockLighthouseQuarters", light_keeper)?;
        edit(self, "MnR11SplitRockLighthouse", light_fog)?;
        edit(self, "MnR11SplitRockLighthouseLantern", |m| {
            light_telescope(
                m,
                "MnR11SplitRockLighthouseTelescope",
                "MnWqnSplitScopeOld",
                "MnWqnSplitScope",
                LIGHT_SPLIT,
            )
        })?;
        edit(self, "MnGrandMaraisLighthouseLantern", |m| {
            light_telescope(
                m,
                "MnGrandMaraisLighthouseTelescope",
                "MnWqnMaraisScopeOld",
                "MnWqnMaraisScope",
                LIGHT_MARAIS,
            )
        })?;
        edit(self, "MnGrandMaraisArtistHouse", light_artist)?;
        Ok(())
    }
}
