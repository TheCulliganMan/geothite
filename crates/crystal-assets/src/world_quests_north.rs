//! Northern local adventures. Independent of badge gates, the existing town
//! services, the Tall Tale legendary and the Champion's Watershed Watch.
//! Every receipt is append-only; no actor slots, map geometry or warps move.
use crate::runtime_script_authoring::{
    callback, choice as menu_choice, command as c, refresh_event_section, text,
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
fn line(room: &mut MapModule, label: &str, lines: &[&str]) {
    let t = format!("{label}Text");
    text(room, &t, lines);
    put(room, label, vec![c("jumptext", &[&t])]);
}
fn say(label: &str) -> Vec<Value> {
    vec![
        c("opentext", &[]),
        c("writetext", &[label]),
        c("waitbutton", &[]),
        c("closetext", &[]),
    ]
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
fn ask(room: &mut MapModule, label: &str, lines: &[&str], yes: &str, no: &str) {
    let t = format!("{label}Text");
    text(room, &t, lines);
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
}
fn menu(room: &mut MapModule, label: &str, lines: &[&str], opts: &[(&str, &str)]) -> Result<()> {
    let t = format!("{label}Text");
    let picker = format!("{label}Pick");
    let cancel = format!("{label}Cancel");
    text(room, &t, lines);
    menu_choice(room, &picker, &t, opts, &cancel)?;
    put(room, &cancel, close());
    put(room, label, vec![c("opentext", &[]), go(&picker)]);
    Ok(())
}
fn success(room: &mut MapModule, label: &str, flag: &str, lines: &[&str], extras: Vec<Value>) {
    let t = format!("{label}Text");
    text(room, &t, lines);
    let mut rows = say(&t);
    rows.extend(extras);
    rows.extend([set(flag), end()]);
    put(room, label, rows);
}
fn prize(room: &mut MapModule, label: &str, flag: &str, item: &str, lines: &[&str]) {
    let t = format!("{label}Text");
    let full = format!("{label}Full");
    let again = format!("{label}Again");
    text(room, &t, lines);
    line(
        room,
        &full,
        &["Your PACK is full. The result is on record. I will hold your reward here."],
    );
    line(
        room,
        &again,
        &["Our work here is done. Thanks for keeping the North in good hands!"],
    );
    let mut rows = on(flag, &again).to_vec();
    rows.extend(say(&t));
    rows.extend([
        c("verbosegiveitem", &[item, "1"]),
        c("iffalse", &[&full]),
        set(flag),
        end(),
    ]);
    put(room, label, rows);
}
fn revisit(room: &mut MapModule, label: &str, lines: &[&str], old: &str) {
    let t = format!("{label}Text");
    text(room, &t, lines);
    let mut rows = say(&t);
    rows.push(go(old));
    put(room, label, rows);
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
    text(room, "MnWqnMillReunionText", &[
        "FINN: Two rings. That's everyone accounted for!",
        "OATLET! You kept the bell going while we were gone.",
        "No one has to wait by the river for us now. I'll tell the crew at the depot we're home.",
        "Thank you for coming back to GRAND RAPIDS. I'll remember those two rings.",
    ]);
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
    ask(
        room,
        "MnWqnMillOffer",
        &[
            "ARLO: My old wheel still turns. My apprentices used to learn on it before battling.",
            "The river LIBRARY has our notebook. Want to try the old wheelwright's test?",
        ],
        "MnWqnMillAccept",
        "MnWqnMillDecline",
    );
    refusal(room, "MnWqnMillDecline", "MnWqnMillOrdinary");
    success(
        room,
        "MnWqnMillAccept",
        MILL,
        &[
            "The RIVER LIBRARY is southeast of this museum, just north of the DEPOT. Read the RIVER NOTEBOOK on its north shelf. Then try my working mill model on this museum's north wall.",
        ],
        vec![],
    );
    line(
        room,
        "MnWqnMillNeedNote",
        &[
            "The RIVER LIBRARY is just north of the DEPOT. Stand below the north shelf and press A to read its RIVER NOTEBOOK. You don't need to borrow it.",
        ],
    );
    line(
        room,
        "MnWqnMillNeedWheel",
        &[
            "Now work the mill model to the right of the crosscut saw. Leave room for the river to flow.",
        ],
    );
    ask(
        room,
        "MnWqnMillChallenge",
        &[
            "ARLO: Your wheel turns! OATLET likes to carry the timber. My other two partners keep the mill running.",
            "Ready for the apprentice battle?",
        ],
        "MnWqnMillBattle",
        "MnWqnMillBattleNo",
    );
    put(room, "MnWqnMillBattleNo", close());
    text(
        room,
        "MnWqnMillBattleWonText",
        &["ARLO: Even the old wheel can't keep up with your team! Well done."],
    );
    text(
        room,
        "MnWqnMillBattleLostText",
        &["ARLO: Rest up. The wheel is not going anywhere."],
    );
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
    prize(
        room,
        "MnWqnMillPrize",
        MILL_PRIZE,
        "METAL_COAT",
        &[
            "ARLO: Look at the old gear. My father used this METAL COAT to teach steelwork. Keep it for your partners.",
            "Your name goes in the apprentice book. You'll always be welcome at this wheel.",
        ],
    );
    revisit(
        room,
        "MnWqnMillReturn",
        &[
            "ARLO: Your name is in our apprentice book. OATLET still runs to the wheel when you visit!",
        ],
        "MnWqnMillOrdinary",
    );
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
    ask(
        room,
        "MnWqnWheelChoice",
        &[
            "WORKING MILL: The wooden sluice opens into a side channel. The main river flows past.",
            "Lift the side gate to turn the wheel?",
        ],
        "MnWqnWheelTurn",
        "MnWqnWheelNo",
    );
    put(room, "MnWqnWheelNo", close());
    success(
        room,
        "MnWqnWheelTurn",
        MILL_WHEEL,
        &[
            "You lift the model's gate. The little wheel turns! Water runs past the main channel undisturbed.",
            "OATLET gives a happy call. Tell ARLO near the bench on the right side of this museum.",
        ],
        vec![set("EVENT_MN_NORTH_MUSEUM_MILL"), c("cry", &["OATLET"])],
    );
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
    success(
        room,
        "MnWqnLibraryRead",
        MILL_NOTE,
        &[
            "RIVER NOTEBOOK: Arlo's father drew the mill with two channels.",
            "Water flows down the MAIN channel. A side gate feeds the wheel. A dam across the main river would trap the fish.",
            "You sketch the side gate. The LOGGING MUSEUM is northwest of this library. Read the working mill to the right of the crosscut saw.",
        ],
        vec![],
    );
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
    ask(
        room,
        "MnWqnTaleOffer",
        &[
            "ARCHIVIST: Grandpa's tale says BABE hauled a whole bunkhouse. His drawing also shows three cuts on a pine.",
            "I want to label the drawing honestly. Will you find what the mark means?",
        ],
        "MnWqnTaleAccept",
        "MnWqnTaleDecline",
    );
    refusal(room, "MnWqnTaleDecline", "MnWqnTaleOrdinary");
    success(
        room,
        "MnWqnTaleAccept",
        TALE,
        &[
            "Talk to the old LOGGER here first. Leave BEMIDJI by its north trail into NORTHWOODS. Ask the attendant in the TALL TALE FOREST GATE on the east side.",
        ],
        vec![],
    );
    line(
        room,
        "MnWqnTaleAskLogger",
        &["The old logger is across this room. Ask about those three cuts."],
    );
    line(
        room,
        "MnWqnTaleAskGate",
        &[
            "Head north out of BEMIDJI into NORTHWOODS. The TALL TALE FOREST GATE is on the east side. Ask its attendant; you need not enter the trail.",
        ],
    );
    menu(
        room,
        "MnWqnTaleChoice",
        &[
            "ARCHIVIST: A mark to spare the tree, not Grandpa's signature! We have two witnesses.",
            "How shall we label the display?",
        ],
        &[
            ("TWO PAGES", "MnWqnTaleBoth"),
            ("FACT ONLY", "MnWqnTaleFact"),
        ],
    )?;
    let mut both = vec![c("closetext", &[]), set(TALE_CHOICE)];
    both.extend(say("MnWqnTaleBothText"));
    both.extend([set(TALE_DONE), go("MnWqnTalePrize")]);
    text(
        room,
        "MnWqnTaleBothText",
        &[
            "ARCHIVIST: Two labels. GRANDPA'S TALE and THE LIVING TREE. Now children can enjoy both without mixing them up.",
        ],
    );
    put(room, "MnWqnTaleBoth", both);
    let mut fact = vec![c("closetext", &[])];
    fact.extend(say("MnWqnTaleFactText"));
    fact.extend([set(TALE_DONE), go("MnWqnTalePrize")]);
    text(
        room,
        "MnWqnTaleFactText",
        &[
            "ARCHIVIST: The main display tells the real story. I'll tuck Grandpa's tall tale safely in the family album.",
        ],
    );
    put(room, "MnWqnTaleFact", fact);
    prize(
        room,
        "MnWqnTalePrize",
        TALE_PRIZE,
        "LEAF_STONE",
        &[
            "ARCHIVIST: The logger gave me this LEAF STONE from the old pine trail. Your care for the story deserves it.",
        ],
    );
    let mut revisit_branch = on(TALE_CHOICE, "MnWqnTaleReturnBoth").to_vec();
    revisit_branch.push(go("MnWqnTaleReturnFact"));
    put(room, "MnWqnTaleReturn", revisit_branch);
    revisit(
        room,
        "MnWqnTaleReturnBoth",
        &["ARCHIVIST: Two pages now, the tale and the true mark. Grandpa would have loved it."],
        "MnWqnTaleOrdinary",
    );
    revisit(
        room,
        "MnWqnTaleReturnFact",
        &["ARCHIVIST: I put the true mark on display. Grandpa's sketch is safe in our album."],
        "MnWqnTaleOrdinary",
    );
    let mut logger = off(TALE, "MnWqnLoggerOld").to_vec();
    logger.extend(on(TALE_MARK, "MnWqnLoggerOld"));
    logger.push(go("MnWqnLoggerTestimony"));
    wrap(room, "MN_BEMIDJI_LOGGER", "MnWqnLoggerOld", logger)?;
    success(
        room,
        "MnWqnLoggerTestimony",
        TALE_MARK,
        &[
            "LOGGER: Three cuts mean leave this tree standing. Dad taught me that. A whole crew knew the mark.",
            "The gate attendant uses it on living pines. Go north out of town into NORTHWOODS to the east-side TALL TALE FOREST GATE. Ask before you label Grandpa's drawing.",
        ],
        vec![c("showemote", &["EMOTE_HAPPY", "MN_BEMIDJI_LOGGER", "12"])],
    );
    Ok(())
}
fn tale_gate(room: &mut MapModule) -> Result<()> {
    let mut rows = off(TALE_MARK, "MnWqnGateOrdinary").to_vec();
    rows.extend(on(TALE_GATE, "MnWqnGateOrdinary"));
    rows.push(go("MnWqnGateQuestion"));
    wrap(room, "MnTaleGateAttendant", "MnWqnGateOrdinary", rows)?;
    ask(
        room,
        "MnWqnGateQuestion",
        &[
            "ATTENDANT: See this pine carving? Three cuts. A sapling grew where the old bunkhouse stood.",
            "Should a logger LEAVE a tree with those three marks standing?",
        ],
        "MnWqnGateRight",
        "MnWqnGateWrong",
    );
    line(
        room,
        "MnWqnGateWrong",
        &["ATTENDANT: No. It's the mark for a tree we LEAVE standing. Try again; there's no rush."],
    );
    let mut answer = Vec::new();
    answer.extend(say("MnWqnGateRightText"));
    answer.extend([set(TALE_GATE), end()]);
    text(
        room,
        "MnWqnGateRightText",
        &[
            "ATTENDANT: Exactly. The crew leaves those trees for the next generation.",
            "Take the west door back to NORTHWOODS, then south to BEMIDJI. Tell the archivist in the southwest HERITAGE HOUSE. My father's name is in her ledger, too.",
        ],
    );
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
    ask(
        room,
        "MnWqnSnowOffer",
        &[
            "MARTA: My sister runs the mitten bench at the RAINY RIVER warming hut. She won't leave while anyone is out.",
            "Help us check the route and bring her a safe weather report?",
        ],
        "MnWqnSnowAccept",
        "MnWqnSnowDecline",
    );
    refusal(room, "MnWqnSnowDecline", "MnWqnSnowOld");
    success(
        room,
        "MnWqnSnowAccept",
        SNOW,
        &[
            "Read both boards at the WEATHER STATION northeast of town. Then talk to the mitten mender in the Rainy River warming hut.",
            "The ski guide southeast of the MART can take you to RAINY RIVER. Say YES, then follow the bank east to the hut. Don't cut across thin ice.",
        ],
        vec![],
    );
    line(
        room,
        "MnWqnSnowHint",
        &[
            "Read both WEATHER STATION boards northeast of town. Ask the ski guide southeast of the MART to take you to RAINY RIVER. The warming hut is east of the guide there.",
        ],
    );
    let mut done = say("MnWqnSnowFinishText");
    done.extend([set(SNOW_DONE), go("MnWqnSnowPrize")]);
    text(
        room,
        "MnWqnSnowFinishText",
        &[
            "MARTA: She can keep the fire going and send people down the safe trail instead! That is the news I wanted.",
            "I'll mend the spare gloves while she watches the next group.",
        ],
    );
    put(room, "MnWqnSnowFinish", done);
    prize(
        room,
        "MnWqnSnowPrize",
        SNOW_PRIZE,
        "FOCUS_BAND",
        &[
            "MARTA: Take this FOCUS BAND. A traveler gave it to us after a bad fall. It might help your partner stand when it matters.",
        ],
    );
    revisit(
        room,
        "MnWqnSnowReturn",
        &[
            "MARTA: Ina sent the repaired gloves home. The traveler took the marked shore trail and made it safely.",
        ],
        "MnWqnSnowOld",
    );
    Ok(())
}
fn snow_weather(room: &mut MapModule) -> Result<()> {
    for (original, old, act, flag, legacy, lines) in [
        (
            "MnInternationalFallsWeatherStationRead0",
            "MnWqnGaugeOld",
            "MnWqnGaugeRead",
            SNOW_GAUGE,
            "EVENT_MN_NORTH_FALLS_GAUGE",
            &[
                "THERMOMETER: Falling pressure and a rising wind mean the air can turn quickly.",
                "Do not trust a calm minute. Mark the hut as the place to wait.",
            ] as &[&str],
        ),
        (
            "MnInternationalFallsWeatherStationRead1",
            "MnWqnChartOld",
            "MnWqnChartRead",
            SNOW_CHART,
            "EVENT_MN_NORTH_FALLS_CHART",
            &[
                "ICE CHART: Blue ice can hide moving water. The marked shore trail stays on firm ground.",
                "Note: use the marked land trail instead of cutting across the river.",
            ] as &[&str],
        ),
    ] {
        let mut rows = off(SNOW, old).to_vec();
        rows.extend(on(flag, old));
        rows.push(go(act));
        wrap(room, original, old, rows)?;
        success(room, act, flag, lines, vec![set(legacy)]);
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
    line(
        room,
        TRAVELER,
        &[
            "TRAVELER: I thought the river was a shortcut. I nearly slipped in. INA said stay by the stove until we know which way is safe.",
        ],
    );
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
    line(
        room,
        "MnWqnMenderMissing",
        &[
            "INA: Is that Marta's weather report? The ski guide west of this hut can take you back. Read both boards in the FALLS WEATHER STATION northeast of town.",
        ],
    );
    ask(
        room,
        "MnWqnMenderAsk",
        &[
            "INA: My sister sent you? The route by the river is getting dark. A traveler is warming up here.",
            "Should I keep the stove lit and use the marked shore trail?",
        ],
        "MnWqnMenderSafe",
        "MnWqnMenderWrong",
    );
    line(
        room,
        "MnWqnMenderWrong",
        &[
            "INA: The chart warns that blue ice hides moving water. I can't risk that. Read it again and tell me what we should do.",
        ],
    );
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
    text(
        room,
        "MnWqnMenderSafeText",
        &[
            "INA: Right. I'll keep the stove lit until they can take the marked LAND TRAIL with the guide.",
            "PATCHEBEE, mend those mittens! Ask the ski guide west of this hut to take you back. Tell MARTA at the FALLS WARMING HOUSE just south of the weather station.",
        ],
    );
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
    ask(
        room,
        "MnWqnLightOffer",
        &[
            "LEIF: My niece is painting the two beacons. She thinks every lighthouse looks alike.",
            "Will you help her see what makes them different?",
        ],
        "MnWqnLightAccept",
        "MnWqnLightDecline",
    );
    refusal(room, "MnWqnLightDecline", "MnWqnLightKeeperOld");
    success(
        room,
        "MnWqnLightAccept",
        LIGHT,
        &[
            "Go upstairs to the lantern gallery. Face the telescope and press A. Then go down to the ground floor and read the FOG SIGNAL exhibit. Test its horn!",
            "At GRAND MARAIS, climb the harbor beacon and use its telescope. Bring all three findings to SIV's ARTIST HOUSE, southwest of the POKEMON CENTER. Come back here if you need a reminder.",
        ],
        vec![],
    );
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
    for (label, lines) in [
        ("MnWqnKeeperCliff", &["LEIF: Go upstairs to the lantern gallery. Face the telescope and press A. We still need the cliff light."][..]),
        ("MnWqnKeeperHorn", &["LEIF: Take the stairs down to the ground floor. Read the FOG SIGNAL exhibit and say YES to test its horn."][..]),
        ("MnWqnKeeperHarbor", &["LEIF: You've checked this tower! Head north to GRAND MARAIS. Climb the harbor beacon and use its telescope."][..]),
        ("MnWqnKeeperArtist", &["LEIF: All three findings are ready. Talk to SIV in the ARTIST HOUSE southwest of the GRAND MARAIS POKEMON CENTER."][..]),
        ("MnWqnKeeperReward", &["LEIF: SIV still has your gift at the GRAND MARAIS ARTIST HOUSE southwest of the POKEMON CENTER. Leave room in your PACK."][..]),
    ] {
        revisit(room, label, lines, "MnWqnLightKeeperOld");
    }
    Ok(())
}
fn light_telescope(
    room: &mut MapModule,
    original: &str,
    old: &str,
    act: &str,
    flag: &str,
    lines: &[&str],
) -> Result<()> {
    let mut rows = off(LIGHT, old).to_vec();
    rows.extend(on(flag, old));
    rows.push(go(act));
    wrap(room, original, old, rows)?;
    success(room, act, flag, lines, vec![]);
    Ok(())
}
fn light_fog(room: &mut MapModule) -> Result<()> {
    let mut rows = off(LIGHT, "MnWqnFogOld").to_vec();
    rows.extend(on(LIGHT_HORN, "MnWqnFogOld"));
    rows.push(go("MnWqnFogQuestion"));
    wrap(room, "MnR11SplitRockFogExhibit", "MnWqnFogOld", rows)?;
    ask(
        room,
        "MnWqnFogQuestion",
        &[
            "FOG SIGNAL: The cliff station used a separate horn when fog hid the lens.",
            "The vessel can't see the light. Test the horn signal instead?",
        ],
        "MnWqnFogHorn",
        "MnWqnFogNo",
    );
    text(
        room,
        "MnWqnFogNoText",
        &["The lens may be invisible in fog. Read the horn exhibit and try again."],
    );
    put(
        room,
        "MnWqnFogNo",
        vec![c("closetext", &[]), c("jumptext", &["MnWqnFogNoText"])],
    );
    text(
        room,
        "MnWqnFogHornText",
        &[
            "Two short blasts echo from the model! The ship's card turns toward the shore.",
            "Remember the difference between a light and a sound signal.",
        ],
    );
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
    line(
        room,
        "MnWqnArtistSplit",
        &[
            "SIV: I'm missing the cliff light. Go to SPLIT ROCK lighthouse. Climb to the lantern gallery and press A at the telescope.",
        ],
    );
    line(
        room,
        "MnWqnArtistHorn",
        &[
            "SIV: I've got the cliff light! Go back to SPLIT ROCK. Read the ground floor FOG SIGNAL exhibit and say YES to test its horn.",
        ],
    );
    line(
        room,
        "MnWqnArtistMarais",
        &[
            "SIV: Only our harbor light is missing! Climb the GRAND MARAIS lighthouse and press A at the upstairs telescope. Then come back here.",
        ],
    );
    menu(
        room,
        "MnWqnArtistChoice",
        &[
            "SIV: One beam from a high cliff, one low above the harbor. Two jobs! I'll paint both.",
            "Which belongs in the postcard's foreground?",
        ],
        &[
            ("CLIFF LIGHT", "MnWqnArtistCliff"),
            ("HARBOR LIGHT", "MnWqnArtistHarbor"),
        ],
    )?;
    let mut cliff = vec![c("closetext", &[]), set(LIGHT_CHOICE)];
    cliff.extend(say("MnWqnArtistCliffText"));
    cliff.extend([set(LIGHT_DONE), go("MnWqnLightPrize")]);
    text(
        room,
        "MnWqnArtistCliffText",
        &[
            "SIV: A gold beam high on the dark cliff. The little harbor light shines across the corner. I'll send this one to Uncle Leif!",
        ],
    );
    put(room, "MnWqnArtistCliff", cliff);
    let mut harbor = vec![c("closetext", &[])];
    harbor.extend(say("MnWqnArtistHarborText"));
    harbor.extend([set(LIGHT_DONE), go("MnWqnLightPrize")]);
    text(
        room,
        "MnWqnArtistHarborText",
        &[
            "SIV: A bright harbor light and a boat home. The cliff station is far away on the horizon. I'll send this one to Uncle Leif!",
        ],
    );
    put(room, "MnWqnArtistHarbor", harbor);
    prize(
        room,
        "MnWqnLightPrize",
        LIGHT_PRIZE,
        "WATER_STONE",
        &[
            "SIV: I found this WATER STONE among the beach agates I was painting. You helped me see the lake properly. Take it along.",
        ],
    );
    let mut artist_return = on(LIGHT_CHOICE, "MnWqnArtistReturnCliff").to_vec();
    artist_return.push(go("MnWqnArtistReturnHarbor"));
    put(room, "MnWqnArtistReturn", artist_return);
    revisit(
        room,
        "MnWqnArtistReturnCliff",
        &["SIV: Uncle Leif loved the cliff postcard. I painted another one to hang here."],
        "MnWqnArtistOld",
    );
    revisit(
        room,
        "MnWqnArtistReturnHarbor",
        &[
            "SIV: Uncle Leif recognized the low harbor light! His postcard is on the keeper's shelf now.",
        ],
        "MnWqnArtistOld",
    );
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
                &[
                    "A wide sweep over the cliff. The beam reaches well out into the open lake. A ship turns away from the rocks.",
                    "You note the cliff beam for LEIF's niece.",
                ],
            )
        })?;
        edit(self, "MnGrandMaraisLighthouseLantern", |m| {
            light_telescope(
                m,
                "MnGrandMaraisLighthouseTelescope",
                "MnWqnMaraisScopeOld",
                "MnWqnMaraisScope",
                LIGHT_MARAIS,
                &[
                    "Through the glass, the low light marks the harbor mouth. A canoe turns in between the breakwaters.",
                    "You note the harbor light. Bring the lighthouse and horn findings to SIV at the ARTIST HOUSE southwest of the POKEMON CENTER.",
                ],
            )
        })?;
        edit(self, "MnGrandMaraisArtistHouse", light_artist)?;
        Ok(())
    }
}
