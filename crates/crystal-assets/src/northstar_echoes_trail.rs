//! Last Post. Each station's existing conversation or notice answers one card.
//! The five stamps can be earned in any order, even before train service opens.

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::authored_town_geometry::{kind, reachable};
use crate::glacier_line_service::{ServiceSource, Station};
use crate::grand_marais_modpack::authoring::command as c;
use crate::northstar_lair_authoring as events;
use crate::northstar_rival_arc::put;
use crate::northstar_trail_caches::{self, Landmark};
use crate::{CompiledGamePack, MapModule};

const SOURCE: &str =
    include_str!("../../../planning/minnesota/revisions/echoes-v01/last-post.json");
const FIRST: &str = "EVENT_MN_LAST_POST_BALLS";
const DELIVERED: &str = "EVENT_MN_LAST_POST_DELIVERED";
const WALL: u8 = 0x24;
const BOX: u8 = 0x40;
const SHEET: &str = "train_station";
const PREFIX: &str = "MnLastPost";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Mail {
    intro: Vec<AuthoredDialoguePage>,
    first: Vec<AuthoredDialoguePage>,
    balls_full: Vec<AuthoredDialoguePage>,
    finish: Vec<AuthoredDialoguePage>,
    gift: Vec<AuthoredDialoguePage>,
    items_full: Vec<AuthoredDialoguePage>,
    epilogue: Vec<AuthoredDialoguePage>,
    cards: [Card; 5],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Card {
    id: String,
    x: u16,
    clue: String,
    evidence: String,
    question: Vec<AuthoredDialoguePage>,
    answers: [String; 3],
    correct: String,
    hint: Vec<AuthoredDialoguePage>,
    letter: Vec<AuthoredDialoguePage>,
    stamp: [String; 10],
}

impl Card {
    fn event(&self) -> String {
        format!("EVENT_MN_LAST_POST_{}", self.id)
    }

    fn answer_row(&self) -> Result<usize> {
        ensure!(
            self.answers
                .iter()
                .enumerate()
                .all(|(i, answer)| !answer.is_empty()
                    && answer.len() <= 15
                    && answer.bytes().all(|b| b.is_ascii_uppercase() || b == b' ')
                    && !self.answers[..i].contains(answer)),
            "invalid answers at {}",
            self.id
        );
        self.answers
            .iter()
            .position(|answer| answer == &self.correct)
            .map(|index| index + 1)
            .with_context(|| format!("missing correct answer at {}", self.id))
    }
}

/// Adds two readable panels on an already solid wall in each public hall.
/// Rejects changed clue text, inaccessible panels and conflicting art or flags.
pub(super) fn apply(pack: &mut CompiledGamePack) -> Result<()> {
    let mail: Mail = serde_json::from_str(SOURCE)?;
    let service: ServiceSource = serde_json::from_str(include_str!(
        "../../../planning/minnesota/transit/glacier-current-v01/service.json"
    ))?;
    ensure!(
        service.stations.len() == mail.cards.len()
            && pack.data.items.contains_key("GREAT_BALL")
            && pack
                .data
                .items
                .get("LEFTOVERS")
                .is_some_and(|item| item.held_effect == "HELD_LEFTOVERS")
            && !pack
                .data
                .map_scripts
                .keys()
                .any(|name| name.starts_with(PREFIX)),
        "Last Post needs five unmodified stations and both rewards"
    );
    events::flag(pack, FIRST)?;
    events::flag(pack, DELIVERED)?;
    let mut art = vec![mailbox(BOX, None)?];
    for card in &mail.cards {
        events::flag(pack, &card.event())?;
        art.push(mailbox(BOX + u8::try_from(art.len())?, Some(card))?);
    }
    northstar_trail_caches::install_art(pack, SHEET, &art, 0x84)?;
    for (card, design) in mail.cards.iter().zip(&art[1..]) {
        let stop = service
            .stations
            .iter()
            .find(|stop| stop.id == card.id)
            .with_context(|| format!("unknown Glacier Line station {}", card.id))?;
        let mut room = pack
            .data
            .maps
            .get(&stop.map)
            .context("station hall")?
            .clone();
        let prefix = format!("{PREFIX}{}", card.id);
        place(pack, &mut room, stop, card, &prefix)?;
        scripts(&mut room, &mail, card, &prefix, design.block)?;
        room.script_menu_definitions =
            crate::parse_script_menu_definitions(&room.id, &room.scripts)?;
        room.script_vertical_menus = crate::parse_script_vertical_menus(
            &room.id,
            &room.scripts,
            &room.script_menu_definitions,
        )?;
        crate::northstar_story_revision::publish(pack, room)?;
    }
    Ok(())
}

fn place(
    pack: &CompiledGamePack,
    room: &mut MapModule,
    stop: &Station,
    card: &Card,
    prefix: &str,
) -> Result<()> {
    let x = card.x;
    let from_door = reachable(pack, room, stop.public_arrival_core, false)?;
    let from_train = reachable(pack, room, stop.ride_arrival_core, false)?;
    ensure!(
        room.attributes.tileset_name == SHEET
            && room.attributes.map_constant.as_deref() == Some(stop.constant.as_str())
            && x.is_multiple_of(2)
            && !room.map_script_section_commands.iter().any(|row| row
                .args
                .first()
                .is_some_and(|kind| kind == "MAPCALLBACK_TILES")),
        "changed Last Post wall or tile callback at {}",
        room.id
    );
    // The character or register providing the answer must remain accessible
    // during every chapter. Use the actual public hall with all actors present.
    let (cx, cy) = room
        .objects
        .iter()
        .find(|o| o.script == card.clue && o.event_flag == "-1")
        .map(|o| (o.x, o.y))
        .or_else(|| {
            room.events
                .bg_events
                .iter()
                .find(|e| e.script == card.clue && e.event_type == "BGEVENT_READ")
                .map(|e| (e.x, e.y))
        })
        .with_context(|| format!("missing clue {}", card.clue))?;
    check_clue(room, card)?;
    ensure!(
        from_door
            .iter()
            .any(|&[x, y]| x.abs_diff(cx) + y.abs_diff(cy) == 1)
            && from_door.contains(&stop.approach_core),
        "unreachable clue or blocked conductor at {}",
        room.id
    );
    for col in [x, x + 1] {
        let approach = [col, 11];
        ensure!(
            kind(pack, room, [col, 10])? == "WALL"
                && kind(pack, room, approach)? == "FLOOR"
                && from_door.contains(&approach)
                && from_train.contains(&approach)
                && !room
                    .events
                    .bg_events
                    .iter()
                    .any(|bg| bg.x == col && bg.y == 10)
                && !room.objects.iter().any(|o| o.x == col && o.y == 10),
            "occupied or inaccessible letterbox at {} ({col},10)",
            room.id
        );
        events::read(room, [col, 10], prefix);
    }
    let index = usize::from(room.attributes.width) * 5 + usize::from(x / 2);
    ensure!(
        room.blocks[index] == u16::from(WALL),
        "notice wall at {}",
        room.id
    );
    room.blocks[index] = u16::from(BOX);
    events::callback(room, "MAPCALLBACK_TILES", &format!("{prefix}Restore"));
    Ok(())
}

fn check_clue(room: &MapModule, card: &Card) -> Result<()> {
    let text = room
        .scripts
        .get(&format!("{}Text", card.clue))
        .and_then(Value::as_array)
        .context("native station clue text")?
        .iter()
        .filter_map(|row| row["args"][0].as_str())
        .map(|line| line.trim_matches('"'))
        .collect::<Vec<_>>()
        .join(" ");
    ensure!(
        text.contains(&card.evidence),
        "changed answer at {}",
        room.id
    );
    Ok(())
}

fn passages<'a>(
    mail: &'a Mail,
    card: &'a Card,
) -> [(&'static str, &'a [AuthoredDialoguePage]); 10] {
    [
        ("Intro", &mail.intro),
        ("Question", &card.question),
        ("Hint", &card.hint),
        ("Card", &card.letter),
        ("First", &mail.first),
        ("BallsFull", &mail.balls_full),
        ("Finish", &mail.finish),
        ("Gift", &mail.gift),
        ("ItemsFull", &mail.items_full),
        ("Epilogue", &mail.epilogue),
    ]
}

/// Update only the installed letters and ensure every quiz still has its clue.
pub(super) fn refresh_text(pack: &mut CompiledGamePack) -> Result<()> {
    let mail: Mail = serde_json::from_str(SOURCE)?;
    let service: ServiceSource = serde_json::from_str(include_str!(
        "../../../planning/minnesota/transit/glacier-current-v01/service.json"
    ))?;
    for card in &mail.cards {
        let station = service
            .stations
            .iter()
            .find(|stop| stop.id == card.id)
            .with_context(|| format!("unknown station {}", card.id))?;
        check_clue(
            pack.data.maps.get(&station.map).context("station hall")?,
            card,
        )?;
        for (name, pages) in passages(&mail, card) {
            let label = format!("{PREFIX}{}{name}Text", card.id);
            crate::northstar_dialogue_clarity::replace_text(pack, &station.map, &label, pages)?;
        }
    }
    Ok(())
}

fn scripts(room: &mut MapModule, mail: &Mail, card: &Card, prefix: &str, stamp: u8) -> Result<()> {
    let label = |suffix: &str| format!("{prefix}{suffix}");
    for (name, pages) in passages(mail, card) {
        room.scripts.insert(
            label(&format!("{name}Text")),
            authored_dialogue::compile(pages).with_context(|| format!("{prefix}/{name}"))?,
        );
    }
    let event = card.event();
    let change = c(
        "changeblock",
        &[&card.x.to_string(), "10", &stamp.to_string()],
    );
    put(
        room,
        &label("Restore"),
        vec![
            c("checkevent", &[&event]),
            c("iffalse", &[&label("Return")]),
            change.clone(),
            c("endcallback", &[]),
        ],
    );
    put(room, &label("Return"), vec![c("endcallback", &[])]);

    let mut entry = vec![
        c("opentext", &[]),
        c("checkevent", &[&event]),
        c("iftrue", &[&label("Read")]),
    ];
    for other in &mail.cards {
        if other.id != card.id {
            entry.extend([
                c("checkevent", &[&other.event()]),
                c("iftrue", &[&label("Ask")]),
            ]);
        }
    }
    entry.extend([
        c("writetext", &[&label("IntroText")]),
        c("waitbutton", &[]),
        c("sjump", &[&label("Ask")]),
    ]);
    put(room, prefix, entry);
    put(
        room,
        &label("Header"),
        vec![
            c("db", &["MENU_BACKUP_TILES"]),
            c("menu_coords", &["0", "0", "19", "12"]),
            c("dw", &[&label("Options")]),
            c("db", &["1"]),
        ],
    );
    let mut options = vec![c("db", &["STATICMENU_CURSOR"]), c("db", &["5"])];
    for answer in card
        .answers
        .iter()
        .map(String::as_str)
        .chain(["HINT", "LEAVE"])
    {
        options.push(c("db", &[&format!("\"{answer}@\"")]));
    }
    put(room, &label("Options"), options);
    put(
        room,
        &label("Ask"),
        vec![
            c("writetext", &[&label("QuestionText")]),
            c("loadmenu", &[&label("Header")]),
            c("verticalmenu", &[]),
            c("closewindow", &[]),
            c(
                "ifequal",
                &[&card.answer_row()?.to_string(), &label("Stamp")],
            ),
            c("ifequal", &["1", &label("Hint")]),
            c("ifequal", &["2", &label("Hint")]),
            c("ifequal", &["3", &label("Hint")]),
            c("ifequal", &["4", &label("Hint")]),
            c("sjump", &[&label("Close")]),
        ],
    );
    // Ma's letter belongs to the fifth stamp, not each failed delivery attempt.
    let mut stamp_card = vec![
        c("setevent", &[&event]),
        change,
        c("playsound", &["SFX_READ_TEXT_2"]),
        c("waitsfx", &[]),
        c("writetext", &[&label("CardText")]),
        c("waitbutton", &[]),
    ];
    for other in mail.cards.iter().filter(|other| other.id != card.id) {
        stamp_card.extend([
            c("checkevent", &[&other.event()]),
            c("iffalse", &[&label("Rewards")]),
        ]);
    }
    stamp_card.extend([
        c("writetext", &[&label("FinishText")]),
        c("waitbutton", &[]),
        c("sjump", &[&label("Rewards")]),
    ]);
    put(room, &label("Stamp"), stamp_card);
    put(
        room,
        &label("Read"),
        vec![
            c("writetext", &[&label("CardText")]),
            c("waitbutton", &[]),
            c("sjump", &[&label("Rewards")]),
        ],
    );
    put(
        room,
        &label("Rewards"),
        vec![
            c("checkevent", &[FIRST]),
            c("iftrue", &[&label("Next")]),
            c("giveitem", &["GREAT_BALL", "2"]),
            c("iffalse", &[&label("BallsFull")]),
            c("setevent", &[FIRST]),
            c("playsound", &["SFX_ITEM"]),
            c("waitsfx", &[]),
            c("writetext", &[&label("FirstText")]),
            c("waitbutton", &[]),
            c("sjump", &[&label("Next")]),
        ],
    );

    // Any stamped box can pay either outstanding reward. In particular a full
    // BALLS pocket never blocks a stamp or the ITEMS pocket's final parcel.
    let mut next = vec![
        c("checkevent", &[DELIVERED]),
        c("iftrue", &[&label("Epilogue")]),
    ];
    for other in &mail.cards {
        if other.id == card.id {
            continue;
        }
        let stop = label(&format!("Missing{}", other.id));
        next.extend([c("checkevent", &[&other.event()]), c("iffalse", &[&stop])]);
        let text = format!("{stop}Text");
        room.scripts.insert(
            text.clone(),
            authored_dialogue::compile(&[AuthoredDialoguePage {
                lines: vec![
                    "Stamped! Try the".into(),
                    format!("{} box.", other.id.replace('_', " ")),
                ],
            }])?,
        );
        put(
            room,
            &stop,
            vec![
                c("writetext", &[&text]),
                c("waitbutton", &[]),
                c("sjump", &[&label("Close")]),
            ],
        );
    }
    next.extend([
        c("giveitem", &["LEFTOVERS", "1"]),
        c("iffalse", &[&label("ItemsFull")]),
        c("setevent", &[DELIVERED]),
        c("playsound", &["SFX_ITEM"]),
        c("waitsfx", &[]),
        c("sjump", &[&label("Gift")]),
    ]);
    put(room, &label("Next"), next);
    for (name, destination) in [
        ("Hint", "Close"),
        ("BallsFull", "Next"),
        ("Gift", "Close"),
        ("ItemsFull", "Close"),
        ("Epilogue", "Close"),
    ] {
        put(
            room,
            &label(name),
            vec![
                c("writetext", &[&label(&format!("{name}Text"))]),
                c("waitbutton", &[]),
                c("sjump", &[&label(destination)]),
            ],
        );
    }
    put(
        room,
        &label("Close"),
        vec![c("closetext", &[]), c("end", &[])],
    );
    Ok(())
}

// The top two glyph rows replace blank brick. The lower two retain the original
// wood floor. Palette donor 14 selects native red enamel and cream highlights.
fn mailbox(block: u8, card: Option<&Card>) -> Result<Landmark> {
    let mut rows = [
        "33333333333333333333333333333333",
        "31110000000000000000000000111113",
        "31222222222222222222222222222223",
        "31222222222222223222222222222223",
        "31233333333333323233333333333223",
        "31230000000000323233333333333223",
        "31233000000003323211111111111223",
        "31230330000330323222222222222223",
        "31230003333000323220000000223223",
        "31230000000000323220033000220223",
        "31230000000000323220000000223223",
        "31233333333333323222222222222223",
        "31222222222222223222222222222223",
        "31222222222222222222222222222223",
        "32222222222222222222222222222223",
        "33333333333333333333333333333333",
    ]
    .map(str::to_owned)
    .to_vec();
    if let Some(card) = card {
        for (row, emblem) in rows[3..13].iter_mut().zip(&card.stamp) {
            ensure!(emblem.len() == 12, "bad station mark at {}", card.id);
            row.replace_range(3..15, emblem);
        }
    }
    rows.resize(32, ".".repeat(32));
    let result: Landmark = serde_json::from_value(json!({
        "name": card.map_or("LAST_POST", |card| card.id.as_str()),
        "tileset": SHEET,
        "block": block,
        "collision_from": WALL,
        "background": WALL,
        "foreground": 14,
        "rows": rows,
    }))?;
    result.validate_rows()?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::{BOX, Mail, SOURCE, mailbox};
    use crate::authored_dialogue;

    #[test]
    fn last_post_native_cards_and_marks_fit() {
        let mail: Mail = serde_json::from_str(SOURCE).expect("Last Post data");
        mailbox(BOX, None).expect("unread envelope");
        for pages in [
            &mail.intro,
            &mail.first,
            &mail.balls_full,
            &mail.finish,
            &mail.gift,
            &mail.items_full,
            &mail.epilogue,
        ] {
            authored_dialogue::compile(pages).expect("native receipt");
        }
        for (i, card) in mail.cards.iter().enumerate() {
            mailbox(BOX + 1 + u8::try_from(i).expect("five stops"), Some(card))
                .expect("native stamp");
            card.answer_row().expect("one answer");
            for pages in [&card.question, &card.hint, &card.letter] {
                authored_dialogue::compile(pages).expect("native card");
            }
        }
    }
}
