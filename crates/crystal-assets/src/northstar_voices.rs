//! Speaker-specific revisions over the verified Field Notes editions.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command;
use crate::{
    CompiledGamePack, LoadedCompiledGamePack, MapModule, moorhead_story, northstar_friend,
    northstar_journey_revision, northstar_story_revision, winona_station_story,
};

type Speeches = BTreeMap<String, Vec<AuthoredDialoguePage>>;

#[path = "northstar_voices_metro.rs"]
mod metro;
#[path = "northstar_voices_paths.rs"]
mod paths;
#[path = "northstar_voices_shore.rs"]
mod shore;

#[derive(Deserialize)]
struct Story {
    voices: Voices,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Voices {
    dialogue: Value,
    counters: BTreeMap<String, Speeches>,
    cards: Speeches,
    trainer_names: BTreeMap<String, [String; 2]>,
}

fn source() -> Result<Voices> {
    let story: Story =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    Ok(story.voices)
}

/// Builds the Voices pair with the same parties, story progress and station access.
///
/// # Errors
/// Rejects unrecognized parents, invalid native pages, changed interaction
/// contracts, or a hosted overlay that differs from the independent revision.
pub fn build_northstar_voices(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    let voices = source()?;
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        northstar_friend::FIELD_NOTES,
        21,
        "northstar-voices-v1",
        |pack| install(pack, &voices),
    )
}

fn install(pack: &mut CompiledGamePack, voices: &Voices) -> Result<()> {
    northstar_journey_revision::install_dialogue_section(pack, &voices.dialogue)?;
    for (id, [old, new]) in &voices.trainer_names {
        let trainer = pack
            .data
            .trainers
            .trainers
            .get_mut(id)
            .with_context(|| format!("missing trainer {id}"))?;
        ensure!(
            id.starts_with("MN_")
                && trainer.name == *old
                && (1..=10).contains(&new.len())
                && new.bytes().all(|b| b.is_ascii_uppercase()),
            "unexpected name for {id}"
        );
        trainer.name.clone_from(new);
    }
    for (map, counters) in &voices.counters {
        let mut room = pack
            .data
            .maps
            .get(map)
            .with_context(|| format!("missing shop {map}"))?
            .clone();
        for (id, pages) in counters {
            greet_customer(&mut room, id, pages)?;
        }
        northstar_story_revision::publish(pack, room)?;
    }
    for (map, story) in &voices.cards {
        let mut hall = pack.data.maps.get(map).context("station hall")?.clone();
        introduce_card(&mut hall, story)?;
        // The extra story shifts both loadmenu and verticalmenu. Refresh
        // their command indices so the cursor belongs to this question.
        crate::gym_scripts::finish(pack, &mut hall)?;
        northstar_story_revision::publish(pack, hall)?;
    }
    simplify_errands(pack)?;
    metro::install(pack)?;
    paths::install(pack)?;
    shore::install(pack)
}

// Give the reader the whole story before opening the answer menu.
// Each station works as a first stop, including after a wrong answer.
fn introduce_card(room: &mut MapModule, story: &[AuthoredDialoguePage]) -> Result<()> {
    let (ask, steps) = room
        .scripts
        .iter_mut()
        .find(|(k, _)| k.starts_with("MnLastPost") && k.ends_with("Ask"))
        .context("postcard question")?;
    let label = format!("{ask}StoryText");
    let steps = steps.as_array_mut().context("postcard script")?;
    ensure!(
        steps
            .first()
            .is_some_and(|step| step["command"] == "writetext")
            && steps
                .get(1)
                .is_some_and(|step| step["command"] == "loadmenu"),
        "expected a postcard menu"
    );
    steps.splice(
        0..0,
        [
            command("writetext", &[&label]),
            command("promptbutton", &[]),
        ],
    );
    ensure!(
        room.scripts
            .insert(label, authored_dialogue::compile(story)?)
            .is_none(),
        "postcard story exists"
    );
    Ok(())
}

// Only prepend a greeting at counters which went straight to a shop menu.
// Leave prices, stock, script ownership and the return from the menu alone.
fn greet_customer(room: &mut MapModule, id: &str, pages: &[AuthoredDialoguePage]) -> Result<()> {
    ensure!(
        room.id.starts_with("Mn") && room.objects.iter().any(|a| a.script == id),
        "unknown shopkeeper {id}"
    );
    let script = room
        .scripts
        .get_mut(id)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("shopkeeper {id}"))?;
    let at = usize::from(script.first() == Some(&command("faceplayer", &[])));
    ensure!(
        script.len() == at + 4
            && script[at] == command("opentext", &[])
            && script[at + 1]["command"] == "pokemart"
            && script[at + 2] == command("closetext", &[])
            && script[at + 3] == command("end", &[]),
        "expected a direct purchase menu for {id}"
    );
    let label = format!("{id}WelcomeText");
    script.splice(
        at + 1..at + 1,
        [
            command("writetext", &[&label]),
            command("promptbutton", &[]),
        ],
    );
    ensure!(
        room.scripts
            .insert(label, authored_dialogue::compile(pages)?)
            .is_none(),
        "existing greeting for {id}"
    );
    Ok(())
}

// These gifts belong to the people handing them out. The mail log, mason
// and flood marker still have their own stories, but none is an item key.
fn simplify_errands(pack: &mut CompiledGamePack) -> Result<()> {
    let mut station = pack.data.maps["MnWinonaStation"].clone();
    replace_steps(
        &mut station,
        "MN_WINONA_STATION_PORTER",
        &[
            command("checkevent", &[winona_station_story::READ]),
            command("iffalse", &["MnWinonaDepotFirst"]),
            command("checkevent", &[winona_station_story::HEARD]),
            command("iffalse", &["MnWinonaDepotFirst"]),
        ],
        [
            command("writetext", &["MN_WINONA_STATION_PORTERText"]),
            command("promptbutton", &[]),
        ],
    )?;
    northstar_story_revision::publish(pack, station)?;

    let mut clinic = pack.data.maps["MnMoorheadPokecenter1F"].clone();
    replace_steps(
        &mut clinic,
        "MN_MOORHEAD_CLINIC_VOLUNTEER",
        &[
            command("checkevent", &[moorhead_story::READ]),
            command("iffalse", &["MnMoorheadKitFirst"]),
        ],
        [],
    )?;
    northstar_story_revision::publish(pack, clinic)?;

    let mut levee = pack.data.maps["MnMoorhead"].clone();
    let helper = "MN_MOORHEAD_LEVEE_HELPER";
    for checks in [
        [
            command("checkflag", &["ENGINE_MINERALBADGE"]),
            command("iffalse", &["MnPrairieNeedLake"]),
        ],
        [
            command("checkevent", &[moorhead_story::READ]),
            command("iffalse", &["MnPrairieGauge"]),
        ],
    ] {
        replace_steps(&mut levee, helper, &checks, [])?;
    }
    northstar_story_revision::publish(pack, levee)?;

    // The person who painted the stripes and the hiker beside the bridge
    // can both give the readings. Keep the gauge available in any order.
    let mut lake = pack.data.maps["MnLakeItasca"].clone();
    for (speaker, dialogue) in [
        ("MN_ITASCA_OBSERVER", "MN_ITASCA_OBSERVERText"),
        ("MN_ITASCA_TRAIL_WALKER", "MN_ITASCA_TRAIL_WALKERText"),
    ] {
        let next = format!("{speaker}AfterReading");
        let old = lake.scripts.get_mut(speaker).context("Itasca speaker")?;
        let intro = json!([
            command("checkevent", &["EVENT_MN_HEADWATERS_READING"]),
            command("iftrue", &[&next]),
            command("checkevent", &["EVENT_MN_SURVEY_RESTORED"]),
            command("iftrue", &[&next]),
            command("faceplayer", &[]),
            command("opentext", &[]),
            command("writetext", &[dialogue]),
            command("sjump", &["MnFlowItascaCopy"]),
        ]);
        let original = std::mem::replace(old, intro);
        ensure!(
            lake.scripts.insert(next, original).is_none(),
            "Itasca return script"
        );
    }
    northstar_story_revision::publish(pack, lake)
}

fn replace_steps<const N: usize>(
    map: &mut MapModule,
    actor: &str,
    previous: &[Value],
    replacement: [Value; N],
) -> Result<()> {
    let script = map
        .scripts
        .get_mut(actor)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("missing resident {actor}"))?;
    let offset = script
        .windows(previous.len())
        .position(|part| part == previous)
        .with_context(|| format!("unexpected checks for {actor}"))?;
    script.splice(offset..offset + previous.len(), replacement);
    Ok(())
}

#[cfg(test)]
#[path = "northstar_voices_tests.rs"]
mod tests;
