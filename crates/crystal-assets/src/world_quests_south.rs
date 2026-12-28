//! Four optional, native southern adventures. Each has a visible invitation,
//! real places/objects to investigate, stateful directions, a satisfying
//! return, and a once-only reward. Original resident/field/battle scripts are
//! retained as fallbacks. No route terrain, main-story gate or old flag moves.
use crate::runtime_script_authoring::{choice, command as c, put, refresh_event_section, text};
use crate::{GameDataSet, MapModule};
use anyhow::{Context, Result, ensure};
use serde_json::Value;

pub const KITE: &str = "EVENT_MN_SOUTH_KITE_STARTED";
pub const KITE_CLUE: &str = "EVENT_MN_SOUTH_KITE_CLUE";
pub const KITE_FOUND: &str = "EVENT_MN_SOUTH_KITE_FOUND";
pub const KITE_DONE: &str = "EVENT_MN_SOUTH_KITE_DONE";
pub const SEED: &str = "EVENT_MN_SOUTH_SEED_STARTED";
pub const SEED_LOW: &str = "EVENT_MN_SOUTH_SEED_LOW_READ";
pub const SEED_HIGH: &str = "EVENT_MN_SOUTH_SEED_HIGH_READ";
pub const SEED_FIXED: &str = "EVENT_MN_SOUTH_SEED_DRAIN_FIXED";
pub const SEED_DONE: &str = "EVENT_MN_SOUTH_SEED_DONE";
pub const PULSE: &str = "EVENT_MN_SOUTH_PULSE_STARTED";
pub const PULSE_NOTE: &str = "EVENT_MN_SOUTH_PULSE_WITNESS";
pub const PULSE_TRACE: &str = "EVENT_MN_SOUTH_PULSE_TRACE";
pub const PULSE_QA: &str = "EVENT_MN_SOUTH_PULSE_QA";
pub const PULSE_DONE: &str = "EVENT_MN_SOUTH_PULSE_DONE";
pub const SHOW: &str = "EVENT_MN_SOUTH_SHOW_STARTED";
pub const SHOW_RIBBON: &str = "EVENT_MN_SOUTH_SHOW_RIBBON";
pub const SHOW_TIP: &str = "EVENT_MN_SOUTH_SHOW_TIP";
pub const SHOW_READY: &str = "EVENT_MN_SOUTH_SHOW_READY";
pub const SHOW_DONE: &str = "EVENT_MN_SOUTH_SHOW_DONE";
pub const SHOW_BATTLE: &str = "EVENT_MN_SPX_TRAINER_2";
const BUNDLE: &str = "MnSouthKiteBundle";
const BUNDLE_ROOM: &str = "MnR01C00R00";
const BUNDLE_TILE: (u16, u16) = (17, 35);

fn say(m: &mut MapModule, label: &str, lines: &[&str]) -> Result<()> {
    let body = format!("{label}Text");
    text(m, &body, lines);
    put(m, label, vec![c("jumptext", &[&body])])
}
fn close() -> Vec<Value> {
    vec![c("closetext", &[]), c("end", &[])]
}
fn opened(m: &mut MapModule, label: &str, lines: &[&str], flag: Option<&str>) -> Result<()> {
    let body = format!("{label}Text");
    text(m, &body, lines);
    let mut rows = vec![c("writetext", &[&body]), c("waitbutton", &[])];
    if let Some(f) = flag {
        rows.push(c("setevent", &[f]));
    }
    rows.extend(close());
    put(m, label, rows)
}
fn fallback(m: &mut MapModule, label: &str, old: &str) -> Result<()> {
    ensure!(
        m.objects.iter().any(|o| o.script == label)
            || m.events.bg_events.iter().any(|o| o.script == label),
        "missing visible quest interaction {}/{}",
        m.id,
        label
    );
    ensure!(
        !m.scripts.contains_key(old),
        "duplicate quest fallback {old}"
    );
    let original = m
        .scripts
        .get(label)
        .with_context(|| format!("missing quest script {}/{}", m.id, label))?
        .clone();
    m.scripts.insert(old.into(), original);
    Ok(())
}
fn replace(m: &mut MapModule, label: &str, rows: Vec<Value>) {
    m.scripts.insert(label.into(), Value::Array(rows));
}
fn host(
    m: &mut MapModule,
    label: &str,
    prefix: &str,
    gate: Option<(&str, &str)>,
    active: &str,
    done: &str,
    current: &str,
    offer: &[&str],
    start: &[&str],
    after: &[&str],
) -> Result<()> {
    let old = format!("{prefix}Old");
    fallback(m, label, &old)?;
    let end = format!("{prefix}After");
    say(m, &end, after)?;
    let accept = format!("{prefix}Start");
    opened(m, &accept, start, Some(active))?;
    let no = format!("{prefix}No");
    let mut cancel = close();
    cancel.pop();
    cancel.push(c("sjump", &[&old]));
    put(m, &no, cancel)?;
    let msg = format!("{prefix}Offer");
    text(m, &msg, offer);
    let mut rows = vec![
        c("faceplayer", &[]),
        c("checkevent", &[done]),
        c("iftrue", &[&end]),
        c("checkevent", &[active]),
        c("iftrue", &[current]),
    ];
    if let Some((cmd, flag)) = gate {
        rows.extend([c(cmd, &[flag]), c("iffalse", &[&old])]);
    }
    rows.extend([
        c("opentext", &[]),
        c("writetext", &[&msg]),
        c("yesorno", &[]),
        c("iffalse", &[&no]),
        c("sjump", &[&accept]),
    ]);
    replace(m, label, rows);
    Ok(())
}
fn clue(
    m: &mut MapModule,
    label: &str,
    prefix: &str,
    active: &str,
    done: &str,
    flag: &str,
    human: bool,
    lines: &[&str],
) -> Result<()> {
    let old = format!("{prefix}Old");
    fallback(m, label, &old)?;
    let body = format!("{prefix}Text");
    text(m, &body, lines);
    let mut rows = Vec::new();
    if human {
        rows.push(c("faceplayer", &[]));
    }
    rows.extend([
        c("checkevent", &[active]),
        c("iffalse", &[&old]),
        c("checkevent", &[done]),
        c("iftrue", &[&old]),
        c("opentext", &[]),
        c("writetext", &[&body]),
        c("waitbutton", &[]),
        c("setevent", &[flag]),
    ]);
    rows.extend(close());
    replace(m, label, rows);
    Ok(())
}
fn reward(
    m: &mut MapModule,
    label: &str,
    item: &str,
    flag: &str,
    lines: &[&str],
    gift: &[&str],
) -> Result<()> {
    let intro = format!("{label}Text");
    text(m, &intro, lines);
    let got = format!("{label}GotText");
    text(m, &got, gift);
    let full = format!("{label}Full");
    opened(
        m,
        &full,
        &["Your pack is full. I'll keep this safely until you have room."],
        None,
    )?;
    put(
        m,
        label,
        vec![
            c("opentext", &[]),
            c("writetext", &[&intro]),
            c("waitbutton", &[]),
            c("giveitem", &[item, "1"]),
            c("iffalse", &[&full]),
            c("setevent", &[flag]),
            c("writetext", &[&got]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    )
}
fn publish(data: &mut GameDataSet, mut m: MapModule) -> Result<()> {
    refresh_event_section(&mut m);
    let id = m.id.clone();
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        &id,
        m.attributes
            .map_scripts_label
            .as_deref()
            .context("south adventure scripts")?,
        m.attributes
            .map_events_label
            .as_deref()
            .context("south adventure events")?,
        &m,
    )?;
    data.maps.remove(&id);
    let mut rebuilt = data.assemble_map_module_from_compiled_payloads(&id)?;
    rebuilt.blocks = m.blocks;
    rebuilt.attributes = m.attributes;
    data.maps.insert(id, rebuilt);
    Ok(())
}
fn edit(
    data: &mut GameDataSet,
    id: &str,
    author: impl FnOnce(&mut MapModule) -> Result<()>,
) -> Result<()> {
    let mut m = data
        .maps
        .get(id)
        .with_context(|| format!("south adventure map {id}"))?
        .clone();
    author(&mut m)?;
    publish(data, m)
}

fn kite(data: &mut GameDataSet) -> Result<()> {
    edit(data, "MnWinona", |m| {
        // The original street cameo was daylight-only. It is now a quest
        // host whom players must find and return to without a time clue.
        // Resolve the actual baked object too, not merely the generator:
        // old hosted packs retain the original day mask in their event row.
        let quest_host = m
            .objects
            .iter_mut()
            .find(|o| o.script == "MN_W_KITE_KID")
            .context("lost kite host")?;
        quest_host.hram_x = -1;
        quest_host.hram_y = -1;
        say(
            m,
            "MnSouthKiteNeedNet",
            &["The NET HOUSE is southeast of the POKEMON CENTER, on the river street. Ask the net mender about the broken cord."],
        )?;
        say(
            m,
            "MnSouthKiteNeedDock",
            &[
                "My blue kite blew west onto ROUTE 1. Take the trail south below the bluff. The fishing dock is just west of the creek kid and fishing house.",
            ],
        )?;
        reward(
            m,
            "MnSouthKitePrize",
            "QUICK_CLAW",
            KITE_DONE,
            &[
                "My kite! The tail is all wet. I thought I'd lost it for good.",
                "The net mender says this time we should use a good knot.",
            ],
            &[
                "Take my lucky QUICK CLAW. It helps a Pokemon act first sometimes. I'll fly the kite with both hands now!",
            ],
        )?;
        put(
            m,
            "MnSouthKiteCurrent",
            vec![
                c("checkevent", &[KITE_FOUND]),
                c("iftrue", &["MnSouthKitePrize"]),
                c("checkevent", &[KITE_CLUE]),
                c("iftrue", &["MnSouthKiteNeedDock"]),
                c("sjump", &["MnSouthKiteNeedNet"]),
            ],
        )?;
        host(
            m,
            "MN_W_KITE_KID",
            "MnSouthKiteKid",
            Some(("checkevent", "EVENT_MN_STARTER_RECEIVED")),
            KITE,
            KITE_DONE,
            "MnSouthKiteCurrent",
            &[
                "Oh no! My blue kite snapped off its string in the river wind. It flew out of town.",
                "Mum won't let me go alone. Could you help find it?",
            ],
            &["Ask the net mender at the NET HOUSE southeast of the POKEMON CENTER, on the river street. He saw which way the wind took it."],
            &[
                "Look! Two loops just like he showed me. My kite stays up now, even when the wind gusts.",
            ],
        )
    })?;
    edit(data, "MnWinonaNetHouse", |m| {
        clue(
            m,
            "MN_W_NET_MENDER",
            "MnSouthKiteMender",
            KITE,
            KITE_DONE,
            KITE_CLUE,
            true,
            &[
                "I saw something blue catch on a dock post out on ROUTE 1. The broken cord was trailing behind.",
                "Take ROUTE 1 west, then the trail south below the bluff. The fishing dock is west of the creek kid and fishing house. Tell our kite flyer I'll mend the cord.",
            ],
        )
    })?;
    // A real, visible pickup at the unused middle of a two-wide dock. No new
    // inventory burden or obstruction on the required route.
    let mut m = data.maps.get(BUNDLE_ROOM).context("kite dock")?.clone();
    let (x, y) = BUNDLE_TILE;
    let free = |x, y| {
        !m.objects.iter().any(|o| (o.x, o.y) == (x, y))
            && !m.events.warps.iter().any(|o| (o.x, o.y) == (x, y))
            && !m.events.bg_events.iter().any(|o| (o.x, o.y) == (x, y))
            && !m.events.coord_events.iter().any(|o| (o.x, o.y) == (x, y))
    };
    for (a, b) in [(x, y), (x, y - 1), (x + 1, y)] {
        let block =
            m.blocks[usize::from(b / 2) * usize::from(m.attributes.width) + usize::from(a / 2)];
        ensure!(
            free(a, b)
                && data.tilesets[&m.attributes.tileset_name].collision[&format!("{block:02x}")]
                    [usize::from(2 * (b % 2) + a % 2)]
                    == "FLOOR",
            "kite or approach blocked"
        );
    }
    let donor = m
        .objects
        .iter()
        .find(|o| o.sprite == "SPRITE_POKE_BALL")
        .context("kite bundle donor")?
        .clone();
    let mut actor = donor;
    actor.x = x;
    actor.y = y;
    actor.script = BUNDLE.into();
    actor.object_identifier = Some(BUNDLE.into());
    actor.label = None;
    actor.object_type = "OBJECTTYPE_SCRIPT".into();
    actor.event_flag = KITE_FOUND.into();
    actor.radius = 0;
    actor.sprite_has_facings = false;
    actor.move_range_x = 0;
    actor.move_range_y = 0;
    actor.hram_x = -1;
    actor.hram_y = -1;
    m.objects.push(actor);
    say(
        &mut m,
        "MnSouthKiteUnclaimed",
        &["A blue kite is folded around the dock railing. Someone in WINONA must have lost it."],
    )?;
    say(
        &mut m,
        "MnSouthKiteNoClue",
        &["A blue kite is snagged here. Check with the net mender before carrying it away."],
    )?;
    text(
        &mut m,
        "MnSouthKiteFoundText",
        &[
            "You untangle the blue kite from the post. The frame is whole! Roll it around the broken cord. Return east to WINONA. The kite kid is just southwest of the FIELD STATION.",
        ],
    );
    put(
        &mut m,
        BUNDLE,
        vec![
            c("checkevent", &[KITE]),
            c("iffalse", &["MnSouthKiteUnclaimed"]),
            c("checkevent", &[KITE_CLUE]),
            c("iffalse", &["MnSouthKiteNoClue"]),
            c("opentext", &[]),
            c("writetext", &["MnSouthKiteFoundText"]),
            c("waitbutton", &[]),
            c("setevent", &[KITE_FOUND]),
            c("disappear", &["LAST_TALKED"]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    )?;
    let child = "MN_R01_CREEK_CHILD";
    fallback(&mut m, child, "MnSouthKiteCreekOld")?;
    say(
        &mut m,
        "MnSouthKiteCreekHint",
        &[
            "See the blue bundle on the fishing dock just west of me? It came floating along the creek. Follow the planks and press A at the bundle.",
        ],
    )?;
    replace(
        &mut m,
        child,
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[KITE_CLUE]),
            c("iffalse", &["MnSouthKiteCreekOld"]),
            c("checkevent", &[KITE_FOUND]),
            c("iftrue", &["MnSouthKiteCreekOld"]),
            c("sjump", &["MnSouthKiteCreekHint"]),
        ],
    );
    publish(data, m)
}

fn seed(data: &mut GameDataSet) -> Result<()> {
    edit(data, "MnMankatoSeedHouse", |m| {
        say(
            m,
            "MnSouthSeedNeedRead",
            &[
                "Go east to ROUTE 2. Read the LIND FARM board southeast of the farmhouse on the west bank. Cross the bridge, then go northeast to the NURSERY BANK board north of the tool shed. Meet the drain keeper at the east end of the bridge.",
            ],
        )?;
        reward(
            m,
            "MnSouthSeedPrize",
            "SOFT_SAND",
            SEED_DONE,
            &[
                "The drain keeper sent word! The new seedlings can breathe again.",
                "You listened to the fields instead of pulling up every plant.",
            ],
            &["Take this SOFT SAND from the garden bench. It strengthens Ground-type moves."],
        )?;
        put(
            m,
            "MnSouthSeedCurrent",
            vec![
                c("checkevent", &[SEED_FIXED]),
                c("iftrue", &["MnSouthSeedPrize"]),
                c("sjump", &["MnSouthSeedNeedRead"]),
            ],
        )?;
        host(
            m,
            "MN_MK_SEEDER",
            "MnSouthSeedHost",
            Some(("checkflag", "ENGINE_HIVEBADGE")),
            SEED,
            SEED_DONE,
            "MnSouthSeedCurrent",
            &[
                "Our prairie seedlings are drooping. The farm on ROUTE 2 says it needs more water, but the lower beds look soaked.",
                "You've traveled those fields. Would you find out what is wrong?",
            ],
            &[
                "On ROUTE 2, read the LIND FARM board southeast of the farmhouse. Cross the bridge and head northeast to the NURSERY BANK board north of the tool shed. Take what you learn to the drain keeper at the east end of the bridge.",
                "Don't wade into the drain; he'll handle the equipment.",
            ],
            &[
                "The new seedlings are standing straight. We left the wild grasses along the ditch, too. They hold the bank in place.",
            ],
        )
    })?;
    edit(data, "MnR02C00R00", |m| {
        clue(
            m,
            "MN_R02_FARM_BOARD",
            "MnSouthSeedFarmNote",
            SEED,
            SEED_DONE,
            SEED_LOW,
            false,
            &[
                "LIND FARM. Please keep the walking gap clear.",
                "FIELD NOTE: The low bed is flooded. Water stands between the wilted stems. Its drain stopped flowing yesterday.",
            ],
        )?;
        clue(
            m,
            "MN_R02_BANK_BOARD",
            "MnSouthSeedBankNote",
            SEED,
            SEED_DONE,
            SEED_HIGH,
            false,
            &[
                "NURSERY BANK. Hop west. East: take the windbreak lane past the shed.",
                "FIELD NOTE: The raised bed has crumbly soil and healthy leaves. Its water supply is normal.",
            ],
        )?;
        let label = "MN_R02_DRAIN_KEEPER";
        fallback(m, label, "MnSouthDrainOld")?;
        say(
            m,
            "MnSouthDrainNeed",
            &[
                "Read the LIND FARM board southeast of the west-bank farmhouse, and the NURSERY BANK board northeast of this bridge. We need both field notes before changing the water.",
            ],
        )?;
        say(
            m,
            "MnSouthDrainAfter",
            &[
                "The low field drains freely now. Head west to MANKATO. Tell the seed keeper in the house just east of the prairie greenhouse.",
            ],
        )?;
        text(
            m,
            "MnSouthDrainQuestion",
            &["Which change should I make to help the wilted low bed?"],
        );
        choice(
            m,
            "MnSouthDrainMenu",
            "MnSouthDrainQuestion",
            &[
                ("OPEN DRAIN", "MnSouthDrainRight"),
                ("ADD WATER", "MnSouthDrainWrong"),
                ("STOP ALL FLOW", "MnSouthDrainWrong"),
            ],
            "MnSouthDrainCancel",
        )?;
        opened(
            m,
            "MnSouthDrainWrong",
            &[
                "Check the two notes again. The high bed is healthy. The low bed already has standing water. We don't need to change every field.",
            ],
            None,
        )?;
        opened(
            m,
            "MnSouthDrainRight",
            &[
                "Right. I'll clear the blocked drain from the service bank. You stay on the bridge.",
                "There! Water flows out of the low field again. Return west to MANKATO. Tell the seed keeper in the house just east of the prairie greenhouse.",
            ],
            Some(SEED_FIXED),
        )?;
        put(m, "MnSouthDrainCancel", close())?;
        replace(
            m,
            label,
            vec![
                c("faceplayer", &[]),
                c("checkevent", &[SEED]),
                c("iffalse", &["MnSouthDrainOld"]),
                c("checkevent", &[SEED_DONE]),
                c("iftrue", &["MnSouthDrainOld"]),
                c("checkevent", &[SEED_FIXED]),
                c("iftrue", &["MnSouthDrainAfter"]),
                c("checkevent", &[SEED_LOW]),
                c("iffalse", &["MnSouthDrainNeed"]),
                c("checkevent", &[SEED_HIGH]),
                c("iffalse", &["MnSouthDrainNeed"]),
                c("opentext", &[]),
                c("sjump", &["MnSouthDrainMenu"]),
            ],
        );
        Ok(())
    })
}

fn pulse(data: &mut GameDataSet) -> Result<()> {
    edit(data, "MnMinneapolisPulseLab", |m| {
        say(
            m,
            "MnSouthPulseNeedKitchen",
            &[
                "Cross the south bridge to the far southeast of town. Find the COMMUNITY KITCHEN south of the GYM. Ask the diner about our demo monitor. No real patient was connected.",
            ],
        )?;
        say(
            m,
            "MnSouthPulseNeedTrace",
            &[
                "DEVICE WORKS is west of this lab, on the same bank. Read the trace label station and speak to the parts inspector. Bring their check back here.",
            ],
        )?;
        text(
            m,
            "MnSouthPulseQuestion",
            &[
                "We have a working practice alarm but a sample that won't match the factory record. What should we fix before it leaves the lab?",
            ],
        );
        choice(
            m,
            "MnSouthPulseMenu",
            "MnSouthPulseQuestion",
            &[
                ("TRACE LABEL", "MnSouthPulseRight"),
                ("ALARM BATTERY", "MnSouthPulseWrong"),
                ("CASE SEAL", "MnSouthPulseWrong"),
            ],
            "MnSouthPulseCancel",
        )?;
        opened(
            m,
            "MnSouthPulseWrong",
            &[
                "Look again at the witness's note and the lot number. A working alarm and intact case don't tell us where a sample came from.",
            ],
            None,
        )?;
        put(m, "MnSouthPulseCancel", close())?;
        // Keep the successful QA decision and gift in the same native script;
        // bag full leaves the quest ready to retry without redoing the visits.
        put(
            m,
            "MnSouthPulseRight",
            vec![c("closetext", &[]), c("sjump", &["MnSouthPulsePrize"])],
        )?;
        reward(
            m,
            "MnSouthPulsePrize",
            "MAGNET",
            PULSE_DONE,
            &[
                "Exactly! An incorrect trace label means we cannot identify the sample. We can relabel it after checking the record.",
                "PIPULSE ran the practice test while VALORYTHM held the fixture. They helped us find the mix-up.",
            ],
            &[
                "Please take a MAGNET. It's a spare training accessory for Electric-type partners. The demo is safe to exhibit now.",
            ],
        )?;
        put(
            m,
            "MnSouthPulseCurrent",
            vec![
                c("checkevent", &[PULSE_NOTE]),
                c("iffalse", &["MnSouthPulseNeedKitchen"]),
                c("checkevent", &[PULSE_QA]),
                c("iffalse", &["MnSouthPulseNeedTrace"]),
                c("opentext", &[]),
                c("sjump", &["MnSouthPulseMenu"]),
            ],
        )?;
        host(
            m,
            "MnMinneapolisPulseLabTalk2",
            "MnSouthPulseDesigner",
            Some(("checkflag", "ENGINE_PLAINBADGE")),
            PULSE,
            PULSE_DONE,
            "MnSouthPulseCurrent",
            &[
                "I'm the case designer. We donated a demo pulse monitor to the COMMUNITY KITCHEN, but its sample label doesn't match our ledger.",
                "It isn't being used for treatment. Could you help trace the mix-up before tomorrow's exhibit?",
            ],
            &[
                "Cross the south bridge. The COMMUNITY KITCHEN is at the far southeast of town, south of the GYM. Then return to this bank and check the trace station and parts inspector at DEVICE WORKS, west of this lab.",
            ],
            &[
                "Our demo has a verified lot number. PIPULSE and VALORYTHM are on the poster now, too!",
            ],
        )
    })?;
    edit(data, "MnMinneapolisCommunityKitchen", |m| {
        clue(
            m,
            "MN_MP_KITCHEN_DINER",
            "MnSouthPulseWitness",
            PULSE,
            PULSE_DONE,
            PULSE_NOTE,
            true,
            &[
                "I helped set up the monitor's training display. The practice alarm sounded as expected, and the case was still sealed.",
                "But the handwritten SAMPLE tag said L7. The shipping sleeve said L2. Cross the south bridge to the west bank. DEVICE WORKS is far west of PULSE LAB. Read its trace station, then ask the inspector.",
            ],
        )
    })?;
    edit(data, "MnMinneapolisDeviceWorks", |m| {
        // The original trace display also supplies Metal Coat. Its exact
        // original script still executes after this new quest observation.
        let trace = "MnMinneapolisDeviceWorksRead1";
        fallback(m, trace, "MnSouthPulseTraceOld")?;
        text(
            m,
            "MnSouthPulseTraceText",
            &[
                "SAMPLE TRACE: Factory ledger L2. The demo shipping record matches L2. The handwritten L7 tag does not belong to this record.",
            ],
        );
        put(
            m,
            "MnSouthPulseTraceRead",
            vec![
                c("opentext", &[]),
                c("writetext", &["MnSouthPulseTraceText"]),
                c("waitbutton", &[]),
                c("setevent", &[PULSE_TRACE]),
                c("closetext", &[]),
                c("sjump", &["MnSouthPulseTraceOld"]),
            ],
        )?;
        replace(
            m,
            trace,
            vec![
                c("checkevent", &[PULSE]),
                c("iffalse", &["MnSouthPulseTraceOld"]),
                c("checkevent", &[PULSE_DONE]),
                c("iftrue", &["MnSouthPulseTraceOld"]),
                c("checkevent", &[PULSE_NOTE]),
                c("iffalse", &["MnSouthPulseTraceOld"]),
                c("sjump", &["MnSouthPulseTraceRead"]),
            ],
        );
        let inspector = "MnMinneapolisDeviceWorksTalk2";
        fallback(m, inspector, "MnSouthPulseInspectorOld")?;
        say(
            m,
            "MnSouthPulseInspectorNeed",
            &[
                "Read the trace label sample station first. We'll compare its lot number to the kitchen witness's account.",
            ],
        )?;
        say(
            m,
            "MnSouthPulseInspectorKitchen",
            &[
                "First ask the Community Kitchen diner who set up the demo. We can't guess from a label alone.",
            ],
        )?;
        text(
            m,
            "MnSouthPulseInspectorText",
            &[
                "The factory record confirms L2. VALORYTHM checked the case and fixture; it is intact.",
                "A loose handwritten tag must be quarantined. PULSE LAB is east along this same bank. Tell its case designer what you found.",
            ],
        );
        put(
            m,
            "MnSouthPulseInspectorCheck",
            vec![
                c("opentext", &[]),
                c("writetext", &["MnSouthPulseInspectorText"]),
                c("waitbutton", &[]),
                c("setevent", &[PULSE_QA]),
                c("closetext", &[]),
                c("end", &[]),
            ],
        )?;
        replace(
            m,
            inspector,
            vec![
                c("faceplayer", &[]),
                c("checkevent", &[PULSE]),
                c("iffalse", &["MnSouthPulseInspectorOld"]),
                c("checkevent", &[PULSE_DONE]),
                c("iftrue", &["MnSouthPulseInspectorOld"]),
                c("checkevent", &[PULSE_NOTE]),
                c("iffalse", &["MnSouthPulseInspectorKitchen"]),
                c("checkevent", &[PULSE_TRACE]),
                c("iffalse", &["MnSouthPulseInspectorNeed"]),
                c("sjump", &["MnSouthPulseInspectorCheck"]),
            ],
        );
        Ok(())
    })
}

fn show(data: &mut GameDataSet) -> Result<()> {
    edit(data, "MnStPaulFairBreederBarn", |m| {
        say(
            m,
            "MnSouthShowNeedCraft",
            &[
                "Stay in ST PAUL. The FAIR CRAFT HOUSE is northeast of this barn, before GATE 5. Ask the learner for a soft neck ribbon. TOTLIT won't tolerate a stiff one.",
            ],
        )?;
        say(
            m,
            "MnSouthShowNeedTip",
            &[
                "The FAIR AGRICULTURE HALL is north of this barn, on the avenue east of UNION DEPOT. Ask the crop grower how they introduce nervous partners to the judges.",
            ],
        )?;
        say(
            m,
            "MnSouthShowNeedBattle",
            &[
                "JUNE is beside the rail here. Ask her for a friendly practice match. Let her Pokemon choose to battle.",
            ],
        )?;
        say(
            m,
            "MnSouthShowAfterReady",
            &[
                "JUNE and TOTLIT are ready! The FAIR EXHIBITION HALL is west of this barn, in ST PAUL. Visit the first exhibitor to hear how it went.",
            ],
        )?;
        text(
            m,
            "MnSouthShowReadyText",
            &[
                "You brought the ribbon, asked how to welcome a nervous partner, and practiced with JUNE. She's smiling now.",
                "I'll walk them west to the FAIR EXHIBITION HALL here in ST PAUL. Ask the first exhibitor for the result.",
            ],
        );
        put(
            m,
            "MnSouthShowReadySet",
            vec![
                c("opentext", &[]),
                c("writetext", &["MnSouthShowReadyText"]),
                c("waitbutton", &[]),
                c("setevent", &[SHOW_READY]),
                c("closetext", &[]),
                c("end", &[]),
            ],
        )?;
        put(
            m,
            "MnSouthShowCurrent",
            vec![
                c("checkevent", &[SHOW_READY]),
                c("iftrue", &["MnSouthShowAfterReady"]),
                c("checkevent", &[SHOW_RIBBON]),
                c("iffalse", &["MnSouthShowNeedCraft"]),
                c("checkevent", &[SHOW_TIP]),
                c("iffalse", &["MnSouthShowNeedTip"]),
                c("checkevent", &[SHOW_BATTLE]),
                c("iffalse", &["MnSouthShowNeedBattle"]),
                c("sjump", &["MnSouthShowReadySet"]),
            ],
        )?;
        host(
            m,
            "MN_SPX_FAIRBREEDERBARN_HOST",
            "MnSouthShowKeeper",
            Some(("checkflag", "ENGINE_FOGBADGE")),
            SHOW,
            SHOW_DONE,
            "MnSouthShowCurrent",
            &[
                "JUNE wants to enter TOTLIT in its first fair exhibition. The poor thing trembles whenever the gate opens.",
                "We won't make it show if it wants out. Could you help them prepare?",
            ],
            &[
                "All three halls are here in ST PAUL. You needn't enter GATE 5. First visit the FAIR CRAFT HOUSE northeast of this barn, then the FAIR AGRICULTURE HALL east of UNION DEPOT.",
                "Then ask JUNE for her usual friendly match here, and report back.",
            ],
            &[
                "The crowd cheered softly so TOTLIT wouldn't be startled. JUNE said that was better than any prize.",
            ],
        )
    })?;
    edit(data, "MnStPaulFairCraftHouse", |m| {
        clue(
            m,
            "MN_SP_INTERIOR_CRAFT_LEARNER",
            "MnSouthShowCraft",
            SHOW,
            SHOW_DONE,
            SHOW_RIBBON,
            true,
            &[
                "This soft cotton ribbon was made for the fair. I'll wrap one for JUNE. Don't tie it tight; let TOTLIT sniff it first.",
            ],
        )
    })?;
    edit(data, "MnStPaulFairAgricultureHall", |m| {
        clue(
            m,
            "MN_SP_INTERIOR_CROP_GROWER",
            "MnSouthShowGrower",
            SHOW,
            SHOW_DONE,
            SHOW_TIP,
            true,
            &[
                "Let a shy partner watch the ring from the gate before entering. If it steps away, let it rest.",
                "A friendly match can build confidence. Tell JUNE there is no rush; the judges will wait.",
            ],
        )
    })?;
    edit(data, "MnStPaulFairExhibitionHall", |m| {
        let label = "MN_SP_INTERIOR_FIRST_EXHIBITOR";
        fallback(m, label, "MnSouthShowExhibitOld")?;
        say(
            m,
            "MnSouthShowExhibitWait",
            &[
                "JUNE hasn't arrived yet. Go east through ST PAUL to the FAIR BREEDER BARN. Her keeper will help TOTLIT when it is ready.",
            ],
        )?;
        say(
            m,
            "MnSouthShowExhibitAfter",
            &[
                "JUNE and TOTLIT took their first ribbon home. Everyone remembered how patiently they waited by the gate.",
            ],
        )?;
        reward(
            m,
            "MnSouthShowPrize",
            "PINK_BOW",
            SHOW_DONE,
            &[
                "Look! JUNE and TOTLIT earned a ribbon for their gentle introduction. TOTLIT walked through the gate all by itself!",
                "JUNE asked us to give you this extra ribbon. You've been a good friend to them both.",
            ],
            &["You received a PINK BOW. It strengthens Normal-type moves. A fair keepsake!"],
        )?;
        replace(
            m,
            label,
            vec![
                c("faceplayer", &[]),
                c("checkevent", &[SHOW]),
                c("iffalse", &["MnSouthShowExhibitOld"]),
                c("checkevent", &[SHOW_DONE]),
                c("iftrue", &["MnSouthShowExhibitAfter"]),
                c("checkevent", &[SHOW_READY]),
                c("iffalse", &["MnSouthShowExhibitWait"]),
                c("sjump", &["MnSouthShowPrize"]),
            ],
        );
        Ok(())
    })
}

impl GameDataSet {
    pub fn materialize_world_quests_south(&mut self) -> Result<()> {
        if self.saved_story_event_constant_declares_flag(KITE) {
            return Ok(());
        }
        for item in ["QUICK_CLAW", "SOFT_SAND", "MAGNET", "PINK_BOW"] {
            ensure!(
                self.items.contains_key(item),
                "missing south adventure reward {item}"
            )
        }
        ensure!(
            self.saved_story_event_constant_declares_flag(SHOW_BATTLE),
            "June's original battle receipt"
        );
        let constants = &mut self.story_event_script_constants;
        let mut next = constants
            .global
            .iter()
            .chain(constants.maps.values().flatten())
            .filter(|(k, _)| k.starts_with("EVENT_"))
            .map(|(_, v)| *v)
            .max()
            .unwrap_or(0);
        for flag in [
            KITE,
            KITE_CLUE,
            KITE_FOUND,
            KITE_DONE,
            SEED,
            SEED_LOW,
            SEED_HIGH,
            SEED_FIXED,
            SEED_DONE,
            PULSE,
            PULSE_NOTE,
            PULSE_TRACE,
            PULSE_QA,
            PULSE_DONE,
            SHOW,
            SHOW_RIBBON,
            SHOW_TIP,
            SHOW_READY,
            SHOW_DONE,
        ] {
            ensure!(
                !constants.global.contains_key(flag)
                    && !constants.maps.values().any(|m| m.contains_key(flag)),
                "duplicate south adventure flag {flag}"
            );
            next = next
                .checked_add(1)
                .context("south adventure event capacity")?;
            ensure!(
                u16::try_from(next).is_ok(),
                "south adventure event capacity"
            );
            constants.global.insert(flag.into(), next);
        }
        kite(self)?;
        seed(self)?;
        pulse(self)?;
        show(self)?;
        Ok(())
    }

    /// A Continue from before this content may occupy the newly visible dock
    /// pickup. Never move the player or old actors; defer the new pickup until
    /// next normal entry to this map if its anchor is occupied.
    pub fn restore_world_quests_south(&self, state: &mut crystal_core::state::GameState) {
        use crystal_core::world::session::raw_event_tile_to_runtime_tile_checked;
        let Some((name, tile, _, _)) = state.overworld.snapshot_identity() else {
            return;
        };
        if name != BUNDLE_ROOM {
            return;
        }
        let Some(anchor) = raw_event_tile_to_runtime_tile_checked(BUNDLE_TILE.0, BUNDLE_TILE.1)
        else {
            return;
        };
        let Some(index) = self
            .maps
            .get(name)
            .and_then(|m| m.objects.iter().position(|a| a.script == BUNDLE))
        else {
            return;
        };
        let occupied = anchor == tile
            || state.map_object_overrides.get(name).is_some_and(|memory| {
                memory.object_structs.structs.iter().any(|s| {
                    usize::from(s.map_object_index) != index + 1
                        && (s.live_tile == anchor || s.last_tile == Some(anchor))
                })
            });
        if occupied {
            state
                .map_object_overrides
                .entry(name.to_owned())
                .or_default()
                .hidden_object_identifiers
                .insert(BUNDLE.into());
        }
    }
}
