//! An opt-in dry-rescue carry lesson along the four actual, visible cross
//! marks on Detroit Shorecraft Exchange's floor. No lake/rail/quest gate or
//! trader is changed. Every control step has a player-visible landmark.
use crate::runtime_script_authoring::{command as c, put, refresh_event_section, text};
use crate::world_quests_north::edit;
use crate::{GameDataSet, MapModule};
use anyhow::{Context, Result, ensure};
use crystal_core::map::CoordEvent;
use serde_json::Value;

pub const START: &str = "EVENT_MN_SHORECRAFT_START";
pub const RIB: &str = "EVENT_MN_SHORECRAFT_RIB";
pub const PADDLE: &str = "EVENT_MN_SHORECRAFT_PADDLE";
pub const SW: &str = "EVENT_MN_SHORECRAFT_SW";
pub const NW: &str = "EVENT_MN_SHORECRAFT_NW";
pub const NE: &str = "EVENT_MN_SHORECRAFT_NE";
pub const SE: &str = "EVENT_MN_SHORECRAFT_SE";
pub const PRIZE: &str = "EVENT_MN_SHORECRAFT_PRIZE";
const ROOM: &str = "MnWcnDetroitShorecraftExchange";
const HOST: &str = "MnWcnDetroitShorecraftExchangeTalk1";
const RIBS: &str = "MnWcnDetroitShorecraftExchangeRead0";
const RACK: &str = "MnWcnDetroitShorecraftExchangeRead1";
const REWARD: &str = "TM_PROTECT";
const CROSS: [(u16, u16, &str, &str, &str, &str); 4] = [
    (
        6,
        8,
        "MnShorecraftSW",
        PADDLE,
        SW,
        "Line paid out. Walk up the left side to the upper-left cross.",
    ),
    (
        6,
        6,
        "MnShorecraftNW",
        SW,
        NW,
        "Bow clear. Walk right along the top to the upper-right cross.",
    ),
    (
        9,
        6,
        "MnShorecraftNE",
        NW,
        NE,
        "Paddle clear. Walk down to the lower-right cross.",
    ),
    (
        9,
        8,
        "MnShorecraftSE",
        NE,
        SE,
        "Line secured! The carry is done. Return to the fitter on the right.",
    ),
];
fn flag(name: &str, on: bool, target: &str) -> [Value; 2] {
    [
        c("checkevent", &[name]),
        c(if on { "iftrue" } else { "iffalse" }, &[target]),
    ]
}
fn go(label: &str) -> Value {
    c("sjump", &[label])
}
fn set(name: &str) -> Value {
    c("setevent", &[name])
}
fn close() -> Vec<Value> {
    vec![c("closetext", &[]), c("end", &[])]
}
fn line(room: &mut MapModule, label: &str, words: &[&str]) -> Result<()> {
    let body = format!("{label}Text");
    text(room, &body, words);
    put(room, label, vec![c("jumptext", &[&body])])
}
fn wrap(room: &mut MapModule, label: &str, old: &str, rows: Vec<Value>) -> Result<()> {
    let original = room
        .scripts
        .get(label)
        .with_context(|| format!("shorecraft existing {label}"))?
        .clone();
    ensure!(
        !room.scripts.contains_key(old),
        "shorecraft fallback collision {old}"
    );
    room.scripts.insert(old.into(), original);
    room.scripts.insert(label.into(), Value::Array(rows));
    Ok(())
}
fn instruction(room: &mut MapModule, label: &str, words: &[&str], receipt: &str) -> Result<()> {
    let body = format!("{label}Text");
    text(room, &body, words);
    let mut rows = vec![
        c("opentext", &[]),
        c("writetext", &[&body]),
        c("waitbutton", &[]),
        set(receipt),
    ];
    rows.extend(close());
    put(room, label, rows)
}
fn exhibit(
    room: &mut MapModule,
    label: &str,
    old: &str,
    new: &str,
    before: Option<&str>,
    receipt: &str,
    words: &[&str],
) -> Result<()> {
    let mut check = flag(START, false, old).to_vec();
    if let Some(previous) = before {
        check.extend(flag(previous, false, old))
    }
    check.extend(flag(receipt, true, old));
    check.push(go(new));
    wrap(room, label, old, check)?;
    let body = format!("{new}Text");
    let original = format!("{label}Text");
    text(room, &body, words);
    let mut rows = vec![
        c("opentext", &[]),
        c("writetext", &[&original]),
        c("waitbutton", &[]),
        c("writetext", &[&body]),
        c("waitbutton", &[]),
        set(receipt),
    ];
    rows.extend(close());
    put(room, new, rows)
}
fn room_script(room: &mut MapModule) -> Result<()> {
    let mut host = vec![c("faceplayer", &[])];
    host.extend(flag(PRIZE, true, "MnShorecraftAfter"));
    host.extend(flag(SE, true, "MnShorecraftReward"));
    host.extend(flag(START, false, "MnShorecraftOffer"));
    for (receipt, hint) in [
        (RIB, "MnShorecraftNeedRib"),
        (PADDLE, "MnShorecraftNeedPaddle"),
        (SW, "MnShorecraftNeedSW"),
        (NW, "MnShorecraftNeedNW"),
        (NE, "MnShorecraftNeedNE"),
        (SE, "MnShorecraftNeedSE"),
    ] {
        host.extend(flag(receipt, false, hint))
    }
    host.push(go("MnShorecraftReward"));
    wrap(room, HOST, "MnShorecraftOrdinary", host)?;
    text(
        room,
        "MnShorecraftOfferText",
        &[
            "FITTER: A gust pushed a canoe onto the dock. A spare line kept it from drifting away.",
            "Before the next trip, we teach a dry rescue carry. Want to try it on our marked floor?",
        ],
    );
    put(
        room,
        "MnShorecraftOffer",
        vec![
            c("opentext", &[]),
            c("writetext", &["MnShorecraftOfferText"]),
            c("yesorno", &[]),
            c("iffalse", &["MnShorecraftDecline"]),
            c("closetext", &[]),
            go("MnShorecraftAccept"),
        ],
    )?;
    put(
        room,
        "MnShorecraftDecline",
        vec![c("closetext", &[]), go("MnShorecraftOrdinary")],
    )?;
    instruction(
        room,
        "MnShorecraftAccept",
        &[
            "First go to the big canoe on the left. Read CANOE RIBS. Then read the PADDLE RACK on the upper right.",
        ],
        START,
    )?;
    line(
        room,
        "MnShorecraftNeedRib",
        &["Read CANOE RIBS at the end of the long canoe, on the left."],
    )?;
    line(
        room,
        "MnShorecraftNeedPaddle",
        &["Now read the PADDLE RACK on the upper right."],
    )?;
    line(
        room,
        "MnShorecraftNeedSW",
        &["Start at the lower-left cross mark on the four marked floor squares."],
    )?;
    line(
        room,
        "MnShorecraftNeedNW",
        &["Next, the upper-left cross. Walk along the left side."],
    )?;
    line(
        room,
        "MnShorecraftNeedNE",
        &["Cross the top to the upper-right mark."],
    )?;
    line(
        room,
        "MnShorecraftNeedSE",
        &["Finish at the lower-right cross mark, then talk to me."],
    )?;
    exhibit(
        room,
        RIBS,
        "MnShorecraftRibOld",
        "MnShorecraftRib",
        None,
        RIB,
        &[
            "Lift at the ribs near the ends. Keep the long hull level so it cannot catch a rock.",
            "Walk over to the paddle rack on the upper right.",
        ],
    )?;
    exhibit(
        room,
        RACK,
        "MnShorecraftRackOld",
        "MnShorecraftRack",
        Some(RIB),
        PADDLE,
        &[
            "A narrow blade helps a tired paddler. Secure the spare paddle before carrying a canoe.",
            "There are four dark cross marks on the floor. Start at the lower-left cross, go up, right, then down to the lower-right cross.",
        ],
    )?;
    put(room, "MnShorecraftSilent", vec![c("end", &[])])?;
    for (x, y, label, previous, receipt, words) in CROSS {
        // Wrong order and inactive lessons are silent. No actor battle ray,
        // forced movement or new obstacle is introduced.
        let silence = "MnShorecraftSilent";
        let body = format!("{label}Step");
        let mut rows = flag(START, false, silence).to_vec();
        rows.extend(flag(RIB, false, silence));
        rows.extend(flag(PADDLE, false, silence));
        rows.extend(flag(previous, false, silence));
        rows.extend(flag(receipt, true, silence));
        rows.push(go(&body));
        put(room, label, rows)?;
        instruction(room, &body, &[words], receipt)?;
        room.events.coord_events.push(CoordEvent {
            x,
            y,
            scene_id: String::new(),
            script_name: label.into(),
        });
    }
    refresh_event_section(room);
    text(
        room,
        "MnShorecraftRewardText",
        &[
            "FITTER: You kept the hull level and the line clear. A little care protects the whole crew.",
            "This TM teaches PROTECT. Use it to guard a partner during battle, just as we guard our crew on the water.",
        ],
    );
    put(
        room,
        "MnShorecraftReward",
        vec![
            c("showemote", &["EMOTE_HAPPY", "LAST_TALKED", "12"]),
            c("opentext", &[]),
            c("writetext", &["MnShorecraftRewardText"]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("verbosegiveitem", &[REWARD, "1"]),
            c("iffalse", &["MnShorecraftFull"]),
            set(PRIZE),
            c("end", &[]),
        ],
    )?;
    line(
        room,
        "MnShorecraftFull",
        &["Your PACK is full. The carry is done. I'll keep this TM for you."],
    )?;
    line(
        room,
        "MnShorecraftAfter",
        &[
            "FITTER: The crew is ready for the lake. Always keep a spare line handy. Thanks for helping us practice!",
        ],
    )?;
    Ok(())
}
impl GameDataSet {
    pub fn materialize_detroit_shorecraft_drill(&mut self) -> Result<()> {
        if !self.maps.contains_key(ROOM) || self.saved_story_event_constant_declares_flag(START) {
            return Ok(());
        }
        ensure!(self.items.contains_key(REWARD), "native Protect TM");
        let room = &self.maps[ROOM];
        let plan = crate::timber_interiors::northern_towns::CITY_NORTH_ROOMS
            .iter()
            .find(|p| p.name == ROOM)
            .context("actual Shorecraft floor drawing")?;
        ensure!(
            (room.attributes.width, room.attributes.height) == (8, 6)
                && room.attributes.tileset_name == "house"
                && room.blocks == plan.blocks()?,
            "Shorecraft native visible floor drawing"
        );
        ensure!(
            room.objects
                .iter()
                .filter(|o| o.script == HOST
                    && (o.x, o.y) == (11, 8)
                    && o.object_type == "OBJECTTYPE_SCRIPT")
                .count()
                == 1,
            "real shorecraft fitter"
        );
        for (script, x, y) in [(RIBS, 7, 5), (RACK, 11, 3)] {
            ensure!(
                room.events
                    .bg_events
                    .iter()
                    .filter(|e| e.script == script
                        && (e.x, e.y) == (x, y)
                        && e.event_type == "BGEVENT_READ")
                    .count()
                    == 1,
                "real physical shorecraft exhibit {script}"
            )
        }
        for (x, y, _, _, _, _) in CROSS {
            let b = room.blocks
                [usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2)];
            ensure!(
                self.tilesets[&room.attributes.tileset_name].collision[&format!("{b:02x}")]
                    [usize::from(y % 2 * 2 + x % 2)]
                    == "FLOOR"
                    && !room.objects.iter().any(|o| (o.x, o.y) == (x, y))
                    && !room.events.warps.iter().any(|e| (e.x, e.y) == (x, y))
                    && !room.events.bg_events.iter().any(|e| (e.x, e.y) == (x, y))
                    && !room
                        .events
                        .coord_events
                        .iter()
                        .any(|e| (e.x, e.y) == (x, y)),
                "visible practice cross {x},{y} must be dry, unoccupied native floor"
            );
        }
        let constants = &mut self.story_event_script_constants;
        let mut next = constants
            .global
            .iter()
            .chain(constants.maps.values().flatten())
            .filter(|(k, _)| k.starts_with("EVENT_"))
            .map(|(_, v)| *v)
            .max()
            .context("shorecraft receipt capacity")?;
        for receipt in [START, RIB, PADDLE, SW, NW, NE, SE, PRIZE] {
            next += 1;
            ensure!(
                next <= i64::from(u16::MAX)
                    && constants.global.insert(receipt.into(), next).is_none(),
                "shorecraft append-only flag {receipt}"
            );
        }
        edit(self, ROOM, room_script)
    }
}
