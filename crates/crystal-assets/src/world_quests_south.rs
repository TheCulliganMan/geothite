//! Four optional, native southern adventures. Each has a visible invitation,
//! real places/objects to investigate, stateful directions, a satisfying
//! return, and a once-only reward. Original resident/field/battle scripts are
//! retained as fallbacks. No route terrain, main-story gate or old flag moves.
use crate::runtime_script_authoring::{
    choice, command as c, put, refresh_event_section, scene_line, scene_text,
};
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

fn close() -> Vec<Value> {
    vec![c("closetext", &[]), c("end", &[])]
}
fn opened(m: &mut MapModule, label: &str, flag: Option<&str>) -> Result<()> {
    let body = format!("{label}Text");
    scene_text(m, &body)?;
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
) -> Result<()> {
    let old = format!("{prefix}Old");
    fallback(m, label, &old)?;
    let end = format!("{prefix}After");
    scene_line(m, &end)?;
    let accept = format!("{prefix}Start");
    opened(m, &accept, Some(active))?;
    let no = format!("{prefix}No");
    let mut cancel = close();
    cancel.pop();
    cancel.push(c("sjump", &[&old]));
    put(m, &no, cancel)?;
    let msg = format!("{prefix}Offer");
    scene_text(m, &msg)?;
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
) -> Result<()> {
    let old = format!("{prefix}Old");
    fallback(m, label, &old)?;
    let body = format!("{prefix}Text");
    scene_text(m, &body)?;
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
) -> Result<()> {
    let intro = format!("{label}Text");
    scene_text(m, &intro)?;
    let got = format!("{label}GotText");
    scene_text(m, &got)?;
    let full = format!("{label}Full");
    opened(m, &full, None)?;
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
        scene_line(m, "MnSouthKiteNeedNet")?;
        scene_line(m, "MnSouthKiteNeedDock")?;
        reward(m, "MnSouthKitePrize", "QUICK_CLAW", KITE_DONE)?;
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
        )
    })?;
    edit(data, "MnWinonaNetHouse", |m| {
        clue(m, "MN_W_NET_MENDER", "MnSouthKiteMender", KITE, KITE_DONE, KITE_CLUE, true)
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
    scene_line(&mut m, "MnSouthKiteUnclaimed")?;
    scene_line(&mut m, "MnSouthKiteNoClue")?;
    scene_text(&mut m, "MnSouthKiteFoundText")?;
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
    scene_line(&mut m, "MnSouthKiteCreekHint")?;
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
        scene_line(m, "MnSouthSeedNeedRead")?;
        reward(m, "MnSouthSeedPrize", "SOFT_SAND", SEED_DONE)?;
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
        )
    })?;
    edit(data, "MnR02C00R00", |m| {
        clue(m, "MN_R02_FARM_BOARD", "MnSouthSeedFarmNote", SEED, SEED_DONE, SEED_LOW, false)?;
        clue(m, "MN_R02_BANK_BOARD", "MnSouthSeedBankNote", SEED, SEED_DONE, SEED_HIGH, false)?;
        let label = "MN_R02_DRAIN_KEEPER";
        fallback(m, label, "MnSouthDrainOld")?;
        scene_line(m, "MnSouthDrainNeed")?;
        scene_line(m, "MnSouthDrainAfter")?;
        scene_text(m, "MnSouthDrainQuestion")?;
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
        opened(m, "MnSouthDrainWrong", None)?;
        opened(m, "MnSouthDrainRight", Some(SEED_FIXED))?;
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
        scene_line(m, "MnSouthPulseNeedKitchen")?;
        scene_line(m, "MnSouthPulseNeedTrace")?;
        scene_text(m, "MnSouthPulseQuestion")?;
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
        opened(m, "MnSouthPulseWrong", None)?;
        put(m, "MnSouthPulseCancel", close())?;
        // Keep the successful QA decision and gift in the same native script;
        // bag full leaves the quest ready to retry without redoing the visits.
        put(
            m,
            "MnSouthPulseRight",
            vec![c("closetext", &[]), c("sjump", &["MnSouthPulsePrize"])],
        )?;
        reward(m, "MnSouthPulsePrize", "MAGNET", PULSE_DONE)?;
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
        )
    })?;
    edit(data, "MnMinneapolisDeviceWorks", |m| {
        // The original trace display also supplies Metal Coat. Its exact
        // original script still executes after this new quest observation.
        let trace = "MnMinneapolisDeviceWorksRead1";
        fallback(m, trace, "MnSouthPulseTraceOld")?;
        scene_text(m, "MnSouthPulseTraceText")?;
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
        scene_line(m, "MnSouthPulseInspectorNeed")?;
        scene_line(m, "MnSouthPulseInspectorKitchen")?;
        scene_text(m, "MnSouthPulseInspectorText")?;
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
        scene_line(m, "MnSouthShowNeedCraft")?;
        scene_line(m, "MnSouthShowNeedTip")?;
        scene_line(m, "MnSouthShowNeedBattle")?;
        scene_line(m, "MnSouthShowAfterReady")?;
        scene_text(m, "MnSouthShowReadyText")?;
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
        )
    })?;
    edit(data, "MnStPaulFairExhibitionHall", |m| {
        let label = "MN_SP_INTERIOR_FIRST_EXHIBITOR";
        fallback(m, label, "MnSouthShowExhibitOld")?;
        scene_line(m, "MnSouthShowExhibitWait")?;
        scene_line(m, "MnSouthShowExhibitAfter")?;
        reward(m, "MnSouthShowPrize", "PINK_BOW", SHOW_DONE)?;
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
