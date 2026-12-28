//! Give the Wind Badge an actual flight lesson, not an easily missed errand.
//! Recovery carries no new event flags: ownership of the reusable machine is
//! authoritative. Terminal transfers preserve the old scene/script continuation.
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

use crate::runtime_script_authoring::{command as c, text};
use crate::{GameDataSet, MapModule};

const WIND: &str = "ENGINE_STORMBADGE";
const FLY: &str = "HM_FLY";
const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";
const CEDAR: &str = "MnBoundaryWatersSurveyShelter";
const GYM: &str = "MnStCloudGym";
const ELY: &str = "MnEly";
const RECOVERY: &[&str] = &[
    "MnStCloud",
    "MnBrainerd",
    "MnBemidji",
    "MnDuluth",
    "MnGrandMarais",
    ELY,
    CEDAR,
];

fn put(m: &mut MapModule, name: &str, rows: Vec<Value>) -> Result<()> {
    ensure!(
        m.scripts.insert(name.into(), Value::Array(rows)).is_none(),
        "duplicate flight label {name}"
    );
    Ok(())
}

// Existing label bodies stay intact. A branch into a new terminal program
// grants (or retries) the machine and transfers straight into its old target,
// even if that target ends rather than returns. No stale stack frame.
fn gift(m: &mut MapModule, entry: &str, next: &str, speaker: &str, local_hint: &str) -> Result<()> {
    let full = format!("{entry}Full");
    let message = format!("{entry}Text");
    let full_text = format!("{entry}FullText");
    text(
        m,
        &message,
        &[
            speaker,
            "Your WIND BADGE allows FLY outside battle!",
            "Open PACK, then TM/HM. Teach FLY to a partner.",
            "Outside, choose FLY from that Pokemon's party actions. Pick a town you have visited.",
            local_hint,
        ],
    );
    text(
        m,
        &full_text,
        &[
            "The machine could not be delivered. Ask the ST. CLOUD depot guide, or visit another northern town to try again.",
        ],
    );
    put(
        m,
        entry,
        vec![
            c("checkflag", &[WIND]),
            c("iffalse", &[next]),
            c("checkitem", &[FLY]),
            c("iftrue", &[next]),
            c("opentext", &[]),
            c("verbosegiveitem", &[FLY, "1"]),
            c("iffalse", &[&full]),
            c("writetext", &[&message]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("sjump", &[next]),
        ],
    )?;
    put(
        m,
        &full,
        vec![
            c("writetext", &[&full_text]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("sjump", &[next]),
        ],
    )
}

fn gym(m: &mut MapModule) -> Result<()> {
    let leader = m
        .scripts
        .get_mut("MnStCloudGymLeader")
        .and_then(Value::as_array_mut)
        .context("Wind Gym leader script")?;
    let old = "MnStCloudGymLeaderReward";
    let entry = "MnQFlySavenGift";
    // Keep command offsets, badge assignment, reward and repeat/rematch paths.
    // Only change the two target references, e.g. a player whose earlier save
    // had already won but missed the optional depot now gets the same handoff.
    let n = leader
        .iter_mut()
        .filter_map(|row| {
            (row["args"][0] == old && matches!(row["command"].as_str(), Some("iftrue" | "sjump")))
                .then_some(row)
        })
        .map(|row| {
            row["args"][0] = entry.into();
        })
        .count();
    ensure!(
        n == 2,
        "Wind Gym leader reward preimage: expected two transfers, found {n}"
    );
    gift(
        m,
        entry,
        old,
        "SAVEN: Hold on! Take HM FLY.",
        "No flying partner? Fish for LOOBIT on ROUTE 6 with a GOOD ROD. You can also find OWLETCH in grass or by HEADBUTT there.",
    )?;
    text(
        m,
        "MnStCloudGymLeaderGiftText",
        &[
            "SAVEN: The tiny vane on your WIND BADGE really turns! Take my SWIFT TM too.",
            "I flew home after my first badge. Mom couldn't believe it! SERA warned BRAINERD. Take the north road, ROUTE 6, and find the ranger at the east pier.",
        ],
    );
    text(
        m,
        "MnStCloudGymLeaderAfterText",
        &[
            "SAVEN: Did I say I flew home? I landed on our porch and knocked. I wanted Mom to see.",
            "The FLY machine can be used again. If you missed yours, the depot guide can help.",
        ],
    );
    Ok(())
}

fn recover(m: &mut MapModule) -> Result<()> {
    let id = m.id.clone();
    let n = m
        .map_script_section_commands
        .iter()
        .filter(|r| r.command == "scene_script")
        .count();
    ensure!(
        n > 0,
        "{id}: missing native entry scene for Wind Badge recovery"
    );
    let mut original = Vec::new();
    for r in m
        .map_script_section_commands
        .iter_mut()
        .filter(|r| r.command == "scene_script")
    {
        let next = r.args.first().context("native scene program")?.clone();
        let name = format!("MnQFly{id}Entry{}", original.len());
        r.args[0] = name.clone();
        let scene = m
            .scenes
            .scenes
            .iter_mut()
            .find(|s| s.scene_id == r.args[1])
            .context("native scene ID")?;
        ensure!(
            scene.script_name.as_deref() == Some(next.as_str()),
            "{id}: scene tables disagree"
        );
        scene.script_name = Some(name.clone());
        original.push((name, next));
    }
    for (name, next) in original {
        // This only runs for an existing Wind Badge owner missing the machine
        // (old save, or interrupted post-victory dialogue); no repeat text.
        gift(
            m,
            &name,
            &next,
            "TRAVEL MAIL: SAVEN left a spare HM FLY for you.",
            "No flying partner? At ROUTE 6, fish for LOOBIT with a GOOD ROD.",
        )?;
    }
    if id == "MnStCloud" {
        text(
            m,
            "MN_ST_CLOUD_DEPOT_GUIDEFieldHMGivenText",
            &[
                "Here's FLY! Open PACK, then TM/HM to teach a partner.",
                "Outside, pick FLY from its party actions. Your WIND BADGE lets you fly to towns you've visited.",
                "Fish for LOOBIT on ROUTE 6 with a GOOD ROD. Or look for OWLETCH by using HEADBUTT.",
            ],
        );
    }
    Ok(())
}

// Use a real native dry flypoint; the ride is a chartered ground/air service,
// independent of whether a party member knows the move. No unearned visit is
// registered except through the ordinary arrival callback.
fn landing(data: &GameDataSet, flag: &str, map_id: &str) -> Result<(String, String, String)> {
    let d = data
        .fly_destinations
        .get(flag)
        .context("registered return point")?;
    let spawn = data
        .runtime_spawn_points
        .get(&d.destination_spawn_identifier.to_string())
        .context("registered return spawn")?;
    ensure!(spawn.map_name == map_id, "wrong destination for {flag}");
    let room = &data.maps[map_id];
    let x = u16::try_from(spawn.tile_x)?;
    let y = u16::try_from(spawn.tile_y)?;
    let b = *room
        .blocks
        .get((y / 2 * room.attributes.width + x / 2) as usize)
        .context("return landing tile")?;
    ensure!(
        data.tilesets[&room.attributes.tileset_name].collision[&format!("{b:02x}")]
            [(y % 2 * 2 + x % 2) as usize]
            == "FLOOR",
        "return landing must be dry floor"
    );
    Ok((spawn.map_constant.clone(), x.to_string(), y.to_string()))
}

fn shuttle(
    m: &mut MapModule,
    prefix: &str,
    old: &str,
    required: &[(&str, bool)],
    visit: &str,
    proof: &str,
    target: (String, String, String),
    offer: &str,
) -> Result<()> {
    let prompt = format!("{prefix}Text");
    let stay = format!("{prefix}Stay");
    let travel = format!("{prefix}Travel");
    // Preserve the original conversation as the explicit decline/denial route.
    // A shuttle entry only changes an existing branch destination, never the
    // command indices of a player's saved pre-update conversation.
    let mut rows = Vec::new();
    for (flag, engine) in required {
        rows.extend([
            c(if *engine { "checkflag" } else { "checkevent" }, &[flag]),
            c("iffalse", &[old]),
        ]);
    }
    rows.extend([
        c("checkflag", &[visit]),
        c("iftrue", &[&travel]),
        c("checkevent", &[proof]),
        c("iffalse", &[old]),
        c("sjump", &[&travel]),
    ]);
    put(m, prefix, rows)?;
    text(m, &prompt, &[offer]);
    put(
        m,
        &travel,
        vec![
            // The caller already owns the real assistant/ranger interaction.
            // This transferred program must not assume a current object.
            c("opentext", &[]),
            c("writetext", &[&prompt]),
            c("yesorno", &[]),
            c("iffalse", &[&stay]),
            c("closetext", &[]),
            c("warp", &[&target.0, &target.1, &target.2]),
            c("end", &[]),
        ],
    )?;
    put(m, &stay, vec![c("closetext", &[]), c("sjump", &[old])])
}

fn cedar_transport(m: &mut MapModule, target: (String, String, String)) -> Result<()> {
    let actor = "MN_BOUNDARY_SURVEY_ASSISTANT";
    let old = "MN_BOUNDARY_SURVEY_ASSISTANTOnAir";
    let entry = "MnQFlyCedarShuttle";
    let program = m
        .scripts
        .get_mut(actor)
        .and_then(Value::as_array_mut)
        .context("Cedar assistant")?;
    let mut n = 0;
    for i in 1..program.len() {
        if program[i]["command"] == "iftrue"
            && program[i]["args"][0] == old
            && ["ENGINE_RISINGBADGE", "EVENT_MN_GYM_8_DEFEATED", RESTORED]
                .iter()
                .any(|flag| program[i - 1]["args"][0] == *flag)
        {
            program[i]["args"][0] = entry.into();
            n += 1;
        }
    }
    ensure!(
        n == 3,
        "three former restoration or Harbor guard branches expected"
    );
    shuttle(
        m,
        entry,
        old,
        &[
            (WIND, true),
            ("ENGINE_GLACIERBADGE", true),
            (RESTORED, false),
        ],
        "ENGINE_FLYPOINT_MN_DULUTH",
        "EVENT_MN_LIGHTHOUSE_SIGNAL",
        target,
        "CLERK: Our crew is heading to DULUTH now that the water is clean. Need a free ride to the harbor?",
    )
}

fn ely_transport(m: &mut MapModule, target: (String, String, String)) -> Result<()> {
    let program = m
        .scripts
        .get_mut("MnElyRanger")
        .and_then(Value::as_array_mut)
        .context("Ely ranger")?;
    let last = program.last_mut().context("Ely ranger conclusion")?;
    let old = last.clone();
    ensure!(
        old == c("jumptextfaceplayer", &["MnAfterChampionReedText"]),
        "Ely ranger finale preimage changed"
    );
    *last = c("sjump", &["MnQFlyChampionRide"]);
    put(m, "MnQFlyChampionRideOld", vec![old])?;
    // The existing Ely Ranger still gives the Reed lead when the ride is
    // declined. Pre-title and unrestored states never enter this branch.
    shuttle(
        m,
        "MnQFlyChampionRide",
        "MnQFlyChampionRideOld",
        &[
            (WIND, true),
            ("EVENT_MN_LEAGUE_CHAMPION", false),
            (RESTORED, false),
        ],
        "ENGINE_FLYPOINT_MN_WINONA",
        "EVENT_MN_STARTER_RECEIVED",
        target,
        "RANGER: Congratulations, CHAMPION! The League is sending a car down to WINONA. Want a free ride home?",
    )
}

// Recompile changed programs only. This is deliberately not a wholesale map
// assembly: other overlays own typed-only movement, residents and geometry.
fn edit(
    data: &mut GameDataSet,
    name: &str,
    f: impl FnOnce(&mut MapModule) -> Result<()>,
) -> Result<()> {
    let mut room = data
        .maps
        .remove(name)
        .with_context(|| format!("Fly map {name}"))?;
    let old = room.scripts.clone();
    f(&mut room)?;
    let changed: BTreeSet<_> = room
        .scripts
        .iter()
        .filter(|(k, v)| old.get(k.as_str()) != Some(*v))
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
    update!(script_item_grants, parse_script_item_grants);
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
            .context("Fly script section")?,
        room.attributes
            .map_events_label
            .as_deref()
            .context("Fly event section")?,
        &split,
    )?;
    data.maps.insert(name.into(), room);
    Ok(())
}

impl GameDataSet {
    /// Runtime-only patch for the deployed Minnesota pack; no changes to raw
    /// pack identity, save numbering, field-use permission, or encounter rates.
    pub fn materialize_northstar_fly_handoff(&mut self) -> Result<()> {
        if self
            .maps
            .get(GYM)
            .is_some_and(|m| m.scripts.contains_key("MnQFlySavenGift"))
        {
            return Ok(());
        }
        edit(self, GYM, gym)?;
        for id in RECOVERY {
            edit(self, id, recover)?;
        }
        let duluth = landing(self, "ENGINE_FLYPOINT_MN_DULUTH", "MnDuluth")?;
        edit(self, CEDAR, |m| cedar_transport(m, duluth))?;
        let winona = landing(self, "ENGINE_FLYPOINT_MN_WINONA", "MnWinona")?;
        edit(self, ELY, |m| ely_transport(m, winona))?;
        Ok(())
    }
}
