//! Optional wall trials and a final, repeatable leader challenge.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command as c;
use crate::northstar_gym_design::MAPS;
use crate::{
    CompiledGamePack, LoadedCompiledGamePack, MapModule, northstar_gym_art,
    northstar_journey_revision, northstar_lair_authoring, northstar_master_teams,
    northstar_story_revision,
};

const GYMS: [(&str, &str); 2] = [
    (
        "5c3dafd004c78f97accb0f0d12d615e562aa031a4c2cd4d01c677bd3cd5d765e",
        "df9f206b7752a6e7af1fb98af75fde1466f95d8ef8087b7bf6c670bd0efd728f",
    ),
    (
        "b243c07c63c8a74e46f119c40266bb1f6d8d1563a5cb9a2769d2640ce6b92c64",
        "95d8a41a7ee19d777260f84ee023317bb1a15e07411fddd0b63fb501f87ec093",
    ),
];
const PRIZE: &str = "EVENT_MN_GYM_MASTER_PRIZE";
const TRIALS: &str = include_str!("../../../planning/minnesota/gyms/trials.json");
const LESSONS: &str = include_str!("../../../planning/minnesota/gyms/lessons.json");

#[derive(Deserialize)]
struct Trial {
    stations: [[u16; 2]; 3],
    order: [usize; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Course {
    item: String,
    lessons: [Lesson; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lesson {
    choices: [String; 3],
    answer: usize,
}

impl Lesson {
    fn validate(&self) -> Result<()> {
        ensure!((1..=3).contains(&self.answer), "invalid answer row");
        for (i, choice) in self.choices.iter().enumerate() {
            ensure!(
                (1..=16).contains(&choice.len())
                    && choice
                        .bytes()
                        .all(|ch| ch.is_ascii_uppercase() || matches!(ch, b' ' | b'.'))
                    && !self.choices[..i].contains(choice)
                    && !matches!(choice.as_str(), "HINT" | "LEAVE"),
                "invalid trial option {choice}"
            );
        }
        Ok(())
    }
}

/// Builds a pair of Masters editions from the verified Gym packs.
///
/// # Errors
/// Rejects incompatible parents, invalid native scripts and artwork, or an
/// illegal team. Both editions must reproduce the same installed changes.
pub fn build_northstar_masters(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let trials: BTreeMap<String, Trial> = serde_json::from_str(TRIALS)?;
    let courses: BTreeMap<String, Course> = serde_json::from_str(LESSONS)?;
    let story: Value =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    let dialogue = story["gym_masters_dialogue"]
        .as_object()
        .context("Gym dialogue")?;
    ensure!(trials.len() == 8 && courses.len() == 8 && dialogue.len() == 8);
    let art = northstar_gym_art::Gallery::load()?;
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        GYMS,
        18,
        "northstar-masters-v1",
        |pack| {
            northstar_master_teams::install(pack)?;
            for (i, id) in MAPS.into_iter().enumerate() {
                let trial = trials.get(id).context("station order")?;
                let course = courses.get(id).context("trial lessons")?;
                let pages = dialogue.get(id).context("trial dialogue")?;
                let mut room = pack.data.maps.get(id).context("Gym map")?.clone();
                install(pack, &mut room, i + 1, trial, course, pages)
                    .with_context(|| format!("master trial in {id}"))?;
                room.script_flag_commands = crate::parse_script_flag_commands(id, &room.scripts)?;
                art.install_trials(pack, &mut room, i + 1, trial.stations, trial.order)?;
                room.script_menu_definitions =
                    crate::parse_script_menu_definitions(id, &room.scripts)?;
                room.script_vertical_menus = crate::parse_script_vertical_menus(
                    id,
                    &room.scripts,
                    &room.script_menu_definitions,
                )?;
                northstar_story_revision::publish(pack, room)?;
            }
            Ok(())
        },
    )
}

fn put(room: &mut MapModule, label: &str, commands: Vec<Value>) -> Result<()> {
    ensure!(
        room.scripts
            .insert(label.into(), Value::Array(commands))
            .is_none(),
        "occupied trial label {label}"
    );
    Ok(())
}

fn install(
    pack: &CompiledGamePack,
    room: &mut MapModule,
    n: usize,
    trial: &Trial,
    course: &Course,
    pages: &Value,
) -> Result<()> {
    let id = room.id.clone();
    let flag = format!("EVENT_MN_GYM_{n}");
    let mut order = trial.order;
    order.sort_unstable();
    ensure!(order == [1, 2, 3] && pack.data.items.contains_key(&course.item));
    for (label, lines) in pages.as_object().context("dialogue labels")? {
        let text: Vec<AuthoredDialoguePage> = serde_json::from_value(lines.clone())?;
        let mut body = authored_dialogue::compile(&text)?;
        if label == &format!("{id}TrialInviteText") {
            // Preserve the town's directions and the index of every saveable command.
            let gift = room
                .scripts
                .get_mut(&format!("{id}LeaderGiftText"))
                .and_then(Value::as_array_mut)
                .context("badge gift")?;
            ensure!(gift.pop() == Some(c("done", &[])));
            body[0]["command"] = "para".into();
            gift.append(body.as_array_mut().context("invitation")?);
        } else {
            ensure!(
                label.starts_with(&id) && room.scripts.insert(label.clone(), body).is_none(),
                "unexpected dialogue {label}"
            );
        }
    }
    for (i, at) in trial.stations.into_iter().enumerate() {
        ensure!(
            !room.events.bg_events.iter().any(|bg| [bg.x, bg.y] == at),
            "occupied wall"
        );
        let station = format!("{id}Trial{}", i + 1);
        northstar_lair_authoring::read(room, at, &station);
        let mut script = vec![
            c("checkevent", &[&format!("{flag}_DEFEATED")]),
            c("iffalse", &[&format!("{id}TrialLocked")]),
        ];
        // A wrong or already lit mark gives directions to the next one.
        for (step, target) in trial.order.into_iter().enumerate() {
            let action = if i + 1 == target { "Ask" } else { "Find" };
            script.push(c("checkevent", &[&format!("{flag}_TRIAL_{}", step + 1)]));
            script.push(c("iffalse", &[&format!("{id}Trial{}{action}", step + 1)]));
        }
        script.push(c("sjump", &[&format!("{id}TrialReward")]));
        put(room, &station, script)?;
    }
    for (index, lesson) in course.lessons.iter().enumerate() {
        puzzle(room, &flag, index + 1, lesson)?;
    }
    for suffix in ["TrialLocked", "MasterFull", "MasterAfter"] {
        put(
            room,
            &format!("{id}{suffix}"),
            vec![c("jumptext", &[&format!("{id}{suffix}Text")])],
        )?;
    }
    put(
        room,
        &format!("{id}TrialExit"),
        vec![c("closetext", &[]), c("end", &[])],
    )?;
    rewards(room, &flag, &course.item)?;
    challenge(pack, room, n, &flag)
}

fn puzzle(room: &mut MapModule, flag: &str, step: usize, lesson: &Lesson) -> Result<()> {
    lesson.validate()?;
    let id = room.id.clone();
    let name = |suffix: &str| format!("{id}Trial{step}{suffix}");
    put(
        room,
        &name("Find"),
        vec![c("jumptext", &[&name("FindText")])],
    )?;
    put(
        room,
        &name("Header"),
        vec![
            c("db", &["MENU_BACKUP_TILES"]),
            c("menu_coords", &["0", "0", "19", "12"]),
            c("dw", &[&name("Options")]),
            c("db", &["1"]),
        ],
    )?;
    let mut rows = vec![c("db", &["STATICMENU_CURSOR"]), c("db", &["5"])];
    for choice in lesson
        .choices
        .iter()
        .map(String::as_str)
        .chain(["HINT", "LEAVE"])
    {
        rows.push(c("db", &[&format!("\"{choice}@\"")]));
    }
    put(room, &name("Options"), rows)?;
    // Finish every setup page before handing input to the menu. A multi-page
    // prompt would let a page turn consume the player's first answer.
    let mut choices = vec![
        c("opentext", &[]),
        c("writetext", &[&name("IntroText")]),
        c("waitbutton", &[]),
        c("writetext", &[&name("QuestionText")]),
        c("loadmenu", &[&name("Header")]),
        c("verticalmenu", &[]),
        c("closewindow", &[]),
    ];
    for i in 1..=4 {
        let target = if i == lesson.answer { "Light" } else { "Hint" };
        choices.push(c("ifequal", &[&i.to_string(), &name(target)]));
    }
    choices.push(c("sjump", &[&format!("{id}TrialExit")]));
    put(room, &name("Ask"), choices)?;
    put(
        room,
        &name("Hint"),
        vec![
            c("writetext", &[&name("HintText")]),
            c("waitbutton", &[]),
            c("sjump", &[&format!("{id}TrialExit")]),
        ],
    )?;
    let mut light = vec![
        c("setevent", &[&format!("{flag}_TRIAL_{step}")]),
        c("scall", &[&format!("{id}RefreshGates")]),
        c("playsound", &["SFX_READ_TEXT_2"]),
        c("waitsfx", &[]),
        c("writetext", &[&name("RightText")]),
        c("waitbutton", &[]),
        c("closetext", &[]),
    ];
    if step == 3 {
        light.push(c("sjump", &[&format!("{id}TrialReward")]));
    } else {
        light.push(c("end", &[]));
    }
    put(room, &name("Light"), light)
}

// Grant flags follow successful inventory writes. The local medal and all
// eight wins survive a full pocket, so no puzzle or battle has to be repeated.
fn rewards(room: &mut MapModule, flag: &str, item: &str) -> Result<()> {
    let id = room.id.clone();
    let name = |s: &str| format!("{id}{s}");
    let gift = format!("{flag}_TRIAL_GIFT");
    put(
        room,
        &name("TrialReward"),
        vec![
            c("checkevent", &[&gift]),
            c("iftrue", &[&name("TrialReturn")]),
            c("giveitem", &[item, "1"]),
            c("iffalse", &[&name("TrialFull")]),
            c("setevent", &[&gift]),
            c("playsound", &["SFX_ITEM"]),
            c("waitsfx", &[]),
            c("jumptext", &[&name("TrialGiftText")]),
        ],
    )?;
    put(
        room,
        &name("TrialReturn"),
        vec![
            c("checkevent", &[&format!("{flag}_MASTER_WON")]),
            c("iftrue", &[&name("MasterPrize")]),
            c("jumptext", &[&name("TrialReturnText")]),
        ],
    )?;
    // A full ITEMS pocket cannot prevent collecting a Ball. Check the
    // independent reward even when this Gym still owes a held item.
    let mut full = vec![
        c("opentext", &[]),
        c("writetext", &[&name("TrialFullText")]),
        c("waitbutton", &[]),
        c("closetext", &[]),
        c("checkevent", &[PRIZE]),
        c("iftrue", &[&name("TrialEnd")]),
    ];
    let mut final_prize = vec![
        c("checkevent", &[PRIZE]),
        c("iftrue", &[&name("MasterAfter")]),
    ];
    for number in 1..=8 {
        let won = format!("EVENT_MN_GYM_{number}_MASTER_WON");
        full.push(c("checkevent", &[&won]));
        full.push(c("iffalse", &[&name("TrialEnd")]));
        final_prize.push(c("checkevent", &[&won]));
        final_prize.push(c("iffalse", &[&name("MasterAfter")]));
    }
    full.push(c("sjump", &[&name("MasterBall")]));
    final_prize.push(c("sjump", &[&name("MasterBall")]));
    put(room, &name("TrialFull"), full)?;
    put(room, &name("TrialEnd"), vec![c("end", &[])])?;
    put(room, &name("MasterPrize"), final_prize)?;
    put(
        room,
        &name("MasterBall"),
        vec![
            c("giveitem", &["MASTER_BALL", "1"]),
            c("iffalse", &[&name("MasterFull")]),
            c("setevent", &[PRIZE]),
            c("playsound", &["SFX_ITEM"]),
            c("waitsfx", &[]),
            c("jumptext", &[&name("MasterPrizeText")]),
        ],
    )
}

fn challenge(pack: &CompiledGamePack, room: &mut MapModule, n: usize, flag: &str) -> Result<()> {
    let id = room.id.clone();
    let label = |suffix: &str| format!("{id}{suffix}");
    let ordinary = label("RematchOffer");
    let after = room
        .scripts
        .get_mut(&label("LeaderAfter"))
        .and_then(Value::as_array_mut)
        .context("rematch gate")?;
    ensure!(
        *after
            == [
                c("checkevent", &["EVENT_MN_LEAGUE_CHAMPION"]),
                c("iffalse", &[&label("RematchBeforeChampion")]),
                c("checkevent", &[&format!("{flag}_REMATCH_WON")]),
                c("iffalse", &[&ordinary]),
                c("checkevent", &[&format!("{flag}_REMATCH_GIFT")]),
                c("iffalse", &[&label("RematchReward")]),
                c("sjump", &[&ordinary]),
            ],
        "unexpected rematch gate in {id}"
    );
    after[6] = c("sjump", &[&label("MasterOffer")]);
    let trainer_id = format!("MN_GYM_{n}_MASTER");
    let trainer = pack
        .data
        .trainers
        .get(&trainer_id)
        .context("master party")?;
    let mut offer = vec![
        c("checkevent", &[&format!("{flag}_TRIAL_3")]),
        c("iffalse", &[&ordinary]),
    ];
    for student in room.trainer_scripts.values() {
        offer.push(c("checkevent", &[&student.event_flag]));
        offer.push(c("iffalse", &[&ordinary]));
    }
    offer.extend([
        c("opentext", &[]),
        c("writetext", &[&label("MasterOfferText")]),
        c("yesorno", &[]),
        c("iffalse", &[&label("MasterDecline")]),
        c("closetext", &[]),
        c(
            "winlosstext",
            &[&label("MasterWonText"), &label("MasterLostText")],
        ),
        c("loadtrainer", &[&trainer.trainer_class, &trainer_id]),
        c("startbattle", &[]),
        c("reloadmapafterbattle", &[]),
        c("setevent", &[&format!("{flag}_MASTER_WON")]),
        c("sjump", &[&label("MasterPrize")]),
    ]);
    put(room, &label("MasterOffer"), offer)?;
    put(
        room,
        &label("MasterDecline"),
        vec![c("closetext", &[]), c("sjump", &[&ordinary])],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_master_lessons_have_distinct_choices_and_one_solution() -> Result<()> {
        let trials: BTreeMap<String, Trial> = serde_json::from_str(TRIALS)?;
        let courses: BTreeMap<String, Course> = serde_json::from_str(LESSONS)?;
        for map in MAPS {
            let mut order = trials[map].order;
            order.sort_unstable();
            assert_eq!(order, [1, 2, 3]);
            for lesson in &courses[map].lessons {
                lesson.validate()?;
            }
        }
        Ok(())
    }
}
