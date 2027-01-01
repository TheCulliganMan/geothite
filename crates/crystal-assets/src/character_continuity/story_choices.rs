//! Name the two outcomes when declining a question would choose the other one.

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::minnesota_runtime_policy::field_partner;
use crate::runtime_script_authoring::{choice, command as c, put, scene_text};
use crate::world_quests_north::edit;
use crate::{GameDataSet, MapModule};

pub(super) fn install(data: &mut GameDataSet) -> Result<()> {
    edit(data, "MnIceRelayFloor", |room| {
        if !room.scripts.contains_key("MnBlueSlipLater") {
            put(
                room,
                "MnBlueSlipLater",
                vec![c("closetext", &[]), c("end", &[])],
            )?;
        }
        actions(
            room,
            "MnBlueSlipAsk",
            "MnBlueSlipMenu",
            ["GIVE BACK", "KEEP SLIP"],
            "MnBlueSlipLater",
        )
    })?;
    edit(data, "MnStPaulUnionDepot", |room| {
        // The manifest is already signed. This is the only chance to pick
        // the call signs, so B must not silently choose either list.
        actions(
            room,
            "MnBlueRollAsk",
            "MnBlueRollMenu",
            ["NAMES", "12A AND 12B"],
            "MnBlueRollMenu",
        )
    })?;
    edit(data, "MnMinneapolisDispatcherHouse", |room| {
        actions(
            room,
            "MnBlueInterview",
            "MnBlueTapeMenu",
            ["BROADCAST", "KEEP PRIVATE"],
            "MnBlueSkip",
        )
    })?;
    edit(data, "MnFairGrandstand", grandstand)?;
    edit(data, "MnBoundarySafariC01R01", dorothy)?;
    for (map, task) in [
        ("MnMinneapolisDispatchOffice", "Cell"),
        ("MnLakeItasca", "Bank"),
        ("MnBoundaryIntake", "Rope"),
    ] {
        edit(data, map, |room| partner(room, task))?;
    }
    Ok(())
}

// Route new conversations to the menu. Saves may still own a printed page
// or a pending yes/no at its original script label and command index.
fn redirect(room: &mut MapModule, old: &str, new: &str) -> Result<()> {
    let mut found = false;
    for row in room
        .scripts
        .values_mut()
        .filter_map(Value::as_array_mut)
        .flatten()
    {
        if matches!(
            row["command"].as_str(),
            Some("sjump" | "scall" | "iftrue" | "iffalse")
        ) && row["args"][0] == old
        {
            row["args"][0] = new.into();
            found = true;
        }
    }
    ensure!(found, "missing call to {old} in {}", room.id);
    Ok(())
}

fn rows<'a>(room: &'a MapModule, label: &str) -> Result<&'a [Value]> {
    room.scripts
        .get(label)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .with_context(|| format!("missing scene {label} in {}", room.id))
}

fn prepend(room: &mut MapModule, menu: &str, prefix: impl IntoIterator<Item = Value>) -> Result<()> {
    room.scripts
        .get_mut(menu)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("missing menu {menu}"))?
        .splice(..0, prefix);
    Ok(())
}

fn actions(
    room: &mut MapModule,
    old: &str,
    menu: &str,
    titles: [&str; 2],
    cancel: &str,
) -> Result<()> {
    let text = format!("{menu}Text");
    scene_text(room, &text)?;
    if room.scripts.contains_key(menu) {
        return Ok(());
    }
    // Keep the cue sounds and Ellis's replay guard before the question.
    let (prefix, [prompt, ask, no, yes]) = rows(room, old)?
        .split_last_chunk::<4>()
        .with_context(|| format!("missing question in {old}"))?;
    ensure!(
        prompt["command"] == "writetext"
            && ask["command"] == "yesorno"
            && no["command"] == "iffalse"
            && yes["command"] == "sjump",
        "unexpected question in {old}"
    );
    let prefix = prefix.to_vec();
    let first = yes["args"][0].as_str().context("first outcome")?.to_owned();
    let second = no["args"][0].as_str().context("second outcome")?.to_owned();
    choice(
        room,
        menu,
        &text,
        &[(titles[0], &first), (titles[1], &second)],
        cancel,
    )?;
    prepend(room, menu, prefix)?;
    redirect(room, old, menu)
}

fn grandstand(room: &mut MapModule) -> Result<()> {
    // Install each follow-up first so the preceding cue inherits its new destination.
    for (cue, titles) in [
        ("Second", ["NOD", "WAIT"]),
        ("First", ["NOD", "WAIT"]),
        ("Silence", ["SING WITH HER", "STAY QUIET"]),
        ("Hold", ["OPEN HAND", "KEEP CLOSED"]),
    ] {
        let old = format!("MnGrand{cue}");
        actions(room, &old, &format!("{old}Menu"), titles, "MnGrandLater")?;
    }
    Ok(())
}

fn dorothy(room: &mut MapModule) -> Result<()> {
    const SERVICE: &str = "BWS_ROOT_BEER_LADYRootBeerService";
    const MENU: &str = "MnDorothyMenu";
    scene_text(room, "MnDorothyMenuText")?;
    if room.scripts.contains_key(MENU) {
        return Ok(());
    }
    let rest = format!("{SERVICE}Choices");
    let shop = format!("{SERVICE}Shop");
    let leave = format!("{SERVICE}Farewell");
    // Keep the free bottle, full bag and the actual mart with its original stock.
    let bench = rows(room, &rest)?.get(3..).context("Dorothy's bench")?;
    let buy = rows(room, &shop)?.get(3..).context("Dorothy's shop")?;
    ensure!(
        bench.first() == Some(&c("special", &["HealParty"]))
            && bench.last() == Some(&c("sjump", &[&shop]))
            && buy.first() == Some(&c("closetext", &[])),
        "unexpected Dorothy services"
    );
    let mut heal = bench[..bench.len() - 1].to_vec();
    heal.push(c("sjump", &[MENU]));
    let buy = buy.to_vec();
    put(room, "MnDorothyShop", buy)?;
    put(room, "MnDorothyRest", heal)?;
    room.script_shop_commands = crate::parse_script_shop_commands(&room.id, &room.scripts)?;
    choice(
        room,
        MENU,
        "MnDorothyMenuText",
        &[
            ("REST TEAM", "MnDorothyRest"),
            ("BUY ROOT BEER", "MnDorothyShop"),
            ("LEAVE", &leave),
        ],
        &leave,
    )?;
    redirect(room, &rest, MENU)
}

fn partner(room: &mut MapModule, task: &str) -> Result<()> {
    let old = format!("MnAssist{task}");
    let menu = format!("Mn{task}Help");
    let text = format!("{menu}Text");
    scene_text(room, &text)?;
    if room.scripts.contains_key(&menu) {
        return Ok(());
    }
    let alone = format!("{old}Alone");
    let send = format!("{old}Send");
    let preview = format!("{menu}Preview");
    choice(
        room,
        &menu,
        &text,
        &[("ASK PARTNER", &send), ("GO ALONE", &alone)],
        &alone,
    )?;
    // With multiple helpers the existing picker already offers GO ALONE.
    // Show the problem once and go straight to the first partner's name.
    prepend(
        room,
        &menu,
        [
            c("readvar", &[field_partner::FIRST]),
            c("ifequal", &["1", &preview]),
        ],
    )?;
    put(
        room,
        &preview,
        vec![
            c("writetext", &[&text]),
            c("promptbutton", &[]),
            c("sjump", &[&format!("{old}Choose")]),
        ],
    )?;
    redirect(room, &old, &menu)
}
