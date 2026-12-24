//! One sample from the co-op's crop. After that, press one harvested
//! Apricorn at a time, with an explicit price before either pocket changes.

use anyhow::{Context, Result, ensure};
use serde_json::json;

use super::{Scripts, text};
use crate::GameDataSet;
use crate::trainer_rematches::command as c;

const TOWN: &str = "MnMoorhead";
const TABLE: &str = "MN_MOORHEAD_COMMUNITY_STARTS";
const SAMPLE: &str = "EVENT_MN_RED_RIVER_SAMPLE";
const EXIT: &str = "MnPressClose";
const STALL: &str = "MART_MN_MOORHEAD_GROWERS";
const COLORS: [(&str, &str); 7] = [
    ("Green", "GRN_APRICORN"),
    ("Blue", "BLU_APRICORN"),
    ("Red", "RED_APRICORN"),
    ("Black", "BLK_APRICORN"),
    ("White", "WHT_APRICORN"),
    ("Pink", "PNK_APRICORN"),
    ("Yellow", "YLW_APRICORN"),
];

pub(super) fn install(data: &mut GameDataSet) -> Result<()> {
    let Some(room) = data.maps.get(TOWN) else {
        return Ok(());
    };
    if room.scripts.contains_key(EXIT) || !room.scripts.contains_key(TABLE) {
        return Ok(());
    }

    let mut s = Scripts::new();
    text(
        &mut s,
        "MN_MOORHEAD_WELCOMEText",
        &[
            "MOORHEAD",
            "RED RIVER WALK",
            "APRICORN PRESS",
            "South of the MART",
        ],
    )?;
    text(
        &mut s,
        "MN_MOORHEAD_GARDENERText",
        &[
            "I tried a tomato",
            "in the press.",
            "We had soup!",
            "Try an APRICORN.",
        ],
    )?;
    text(
        &mut s,
        "MN_MOORHEAD_GARDENERVisit0Text",
        &[
            "That BLUE one's",
            "for a LURE BALL.",
            "My sister takes",
            "hers to the pier",
            "at DETROIT LAKES.",
        ],
    )?;
    text(
        &mut s,
        "MN_MOORHEAD_COMMUNITY_STARTSText",
        &["RED RIVER CO-OP", "APRICORN PRESS"],
    )?;
    text(
        &mut s,
        "MnPressSampleText",
        &["First one's free!", "Pick a color."],
    )?;
    text(
        &mut s,
        "MnPressTradeText",
        &["One APRICORN", "for one BALL."],
    )?;
    text(&mut s, "MnPressMoreText", &["More colors", "B to quit."])?;
    text(
        &mut s,
        "MnPressMissingText",
        &[
            "No APRICORN of",
            "that color.",
            "The gardener here",
            "sells all seven!",
        ],
    )?;
    text(
        &mut s,
        "MnPressFullText",
        &["No room for that", "BALL in your PACK!"],
    )?;

    s.insert(
        TABLE.into(),
        json!([
            c("opentext", &[]),
            c("checkevent", &[SAMPLE]),
            c("iftrue", &["MnPressTrade"]),
            c("writetext", &["MN_MOORHEAD_COMMUNITY_STARTSText"]),
            c("promptbutton", &[]),
            c("writetext", &["MnPressSampleText"]),
            c("sjump", &["MnPressMenu"])
        ]),
    );
    for (label, prompt, menu) in [
        ("MnPressTrade", "MnPressTradeText", "MnPressMenu"),
        ("MnPressMore", "MnPressMoreText", "MnPressSecond"),
    ] {
        s.insert(
            label.into(),
            json!([c("writetext", &[prompt]), c("sjump", &[menu])]),
        );
    }
    s.insert(EXIT.into(), json!([c("closetext", &[]), c("end", &[])]));
    for end in ["MnPressMissing", "MnPressFull"] {
        s.insert(
            end.into(),
            json!([
                c("writetext", &[&format!("{end}Text")]),
                c("waitbutton", &[]),
                c("sjump", &[EXIT])
            ]),
        );
    }

    let mut options = Vec::new();
    for (color, fruit) in COLORS {
        let ball = data
            .kurt_apricorn_recipes
            .get(fruit)
            .context("Apricorn recipe")?;
        ensure!(
            data.items.contains_key(ball) && data.items.contains_key(fruit),
            "missing {fruit} press supplies"
        );
        let title = format!(
            "{} {}",
            color.to_uppercase(),
            ball.trim_end_matches("_BALL")
        );
        let label = format!("MnPress{color}");
        recipe(&mut s, &label, color, fruit, ball)?;
        options.push((title, label));
    }
    let second = options.split_off(3);
    options.push(("MORE".into(), "MnPressMore".into()));
    menu(&mut s, "MnPressMenu", &options);
    menu(&mut s, "MnPressSecond", &second);
    // The Shores edition has no harvestable Minnesota Apricorn trees.
    // Stock the gardener's stall from the very same list as the press.
    let stock = COLORS.map(|(_, fruit)| fruit.to_owned()).to_vec();
    data.marts.0.insert(STALL.into(), stock);
    s.insert(
        "MN_MOORHEAD_GARDENER".into(),
        json!([
            c("faceplayer", &[]),
            c("opentext", &[]),
            c("checkevent", &["EVENT_MN_PRAIRIE_CIRCUIT_REWARDED"]),
            c("iftrue", &["MN_MOORHEAD_GARDENERVisit0"]),
            c("writetext", &["MN_MOORHEAD_GARDENERText"]),
            c("sjump", &["MnPressStall"])
        ]),
    );
    s.insert(
        "MN_MOORHEAD_GARDENERVisit0".into(),
        json!([
            c("writetext", &["MN_MOORHEAD_GARDENERVisit0Text"]),
            c("sjump", &["MnPressStall"])
        ]),
    );
    s.insert(
        "MnPressStall".into(),
        json!([
            c("promptbutton", &[]),
            c("pokemart", &["MARTTYPE_STANDARD", STALL]),
            c("closetext", &[]),
            c("end", &[])
        ]),
    );
    data.install_town_scripts(TOWN, s)
}

fn menu(s: &mut Scripts, name: &str, choices: &[(String, String)]) {
    let header = format!("{name}Header");
    let list = format!("{name}List");
    s.insert(
        header.clone(),
        json!([
            c("db", &["MENU_BACKUP_TILES"]),
            c("menu_coords", &["0", "0", "18", "10"]),
            c("dw", &[&list]),
            c("db", &["1"])
        ]),
    );
    let mut lines = vec![c("db", &["STATICMENU_CURSOR"]), c("db", &["4"])];
    let mut pick = vec![
        c("loadmenu", &[&header]),
        c("verticalmenu", &[]),
        c("closewindow", &[]),
    ];
    for (i, (title, target)) in choices.iter().enumerate() {
        lines.push(c("db", &[&format!("\"{title}@\"")]));
        pick.push(c("ifequal", &[&(i + 1).to_string(), target]));
    }
    pick.push(c("sjump", &[EXIT]));
    s.insert(list, lines.into());
    s.insert(name.into(), pick.into());
}

fn recipe(s: &mut Scripts, label: &str, color: &str, fruit: &str, ball: &str) -> Result<()> {
    let name = ball.replace('_', " ");
    let free = format!("{label}Free");
    let cost = format!("{label}Cost");
    let done = format!("{label}Done");
    text(
        s,
        &format!("{free}Text"),
        &["Use our crop for", &format!("a {name}?")],
    )?;
    text(
        s,
        &format!("{cost}Text"),
        &[
            &format!("1 {} APRICORN", color.to_uppercase()),
            &format!("for a {name}?"),
        ],
    )?;
    text(
        s,
        &format!("{done}Text"),
        &["Ka-chunk!", &format!("Got a {name}!")],
    )?;
    s.insert(
        label.into(),
        json!([
            c("checkevent", &[SAMPLE]),
            c("iftrue", &[&cost]),
            c("writetext", &[&format!("{free}Text")]),
            c("yesorno", &[]),
            c("iffalse", &[EXIT]),
            c("giveitem", &[ball, "1"]),
            c("iffalse", &["MnPressFull"]),
            c("setevent", &[SAMPLE]),
            c("sjump", &[&done])
        ]),
    );
    // Both pockets are stable between the check and the two consecutive
    // inventory commands. A full Ball pocket must leave the fruit untouched.
    s.insert(
        cost.clone(),
        json!([
            c("writetext", &[&format!("{cost}Text")]),
            c("yesorno", &[]),
            c("iffalse", &[EXIT]),
            c("checkitem", &[fruit]),
            c("iffalse", &["MnPressMissing"]),
            c("giveitem", &[ball, "1"]),
            c("iffalse", &["MnPressFull"]),
            c("takeitem", &[fruit]),
            c("sjump", &[&done])
        ]),
    );
    s.insert(
        done.clone(),
        json!([
            c("writetext", &[&format!("{done}Text")]),
            c("waitbutton", &[]),
            c("sjump", &[EXIT])
        ]),
    );
    Ok(())
}
