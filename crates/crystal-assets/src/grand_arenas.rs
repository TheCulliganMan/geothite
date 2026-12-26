//! Grand League chambers and regional gym identities. The exact authored
//! collision grids retain all old warp indices and installed progression.
//! The League uses one northbound lane centered through each court.
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::LazyLock;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::json;

use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::runtime_script_authoring::refresh_event_section;
use crate::{GameDataSet, MapModule};

mod entry_challenge;
mod linear_layout;

#[derive(Deserialize)]
pub(crate) struct Plan {
    pub(crate) id: String,
    pub(crate) theme: String,
    pub(crate) bank: String,
    pub(crate) width: u16,
    pub(crate) height: u16,
    #[serde(default)]
    pub(crate) axis: Option<u16>,
    #[serde(default)]
    backgrounds: Vec<[u16; 2]>,
    #[serde(default)]
    secondary_actor: Option<(String, u16, u16)>,
    old_width: u16,
    old_height: u16,
    old_blocks: Vec<u16>,
    pub(crate) blocks: Vec<u16>,
    actor: Option<(String, u16, u16)>,
    #[serde(default)]
    actor_from: Option<[u16; 2]>,
    pub(crate) cells: Vec<String>,
    pub(crate) dynamic: BTreeMap<usize, BTreeMap<u16, String>>,
}

pub(crate) fn plans() -> Result<&'static [Plan]> {
    static PLANS: LazyLock<Result<Vec<Plan>>> = LazyLock::new(|| {
        serde_json::from_str(include_str!(
            "../../../planning/minnesota/gyms/grand-arenas-v01/layout.json"
        ))
        .context("grand arena plans")
    });
    PLANS
        .as_ref()
        .map(Vec::as_slice)
        .map_err(|err| anyhow::anyhow!("{err:#}"))
}

fn kind<'a>(data: &'a GameDataSet, room: &MapModule, [x, y]: [u16; 2]) -> Result<&'a str> {
    ensure!(
        x < room.attributes.width * 2 && y < room.attributes.height * 2,
        "arena collision coordinate"
    );
    let block =
        room.blocks[usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2)];
    let collision = &data.tilesets[&room.attributes.tileset_name].collision;
    collision
        .get(&format!("{block:02x}"))
        .and_then(|roles| roles.get(usize::from(y % 2 * 2 + x % 2)))
        .map(String::as_str)
        .context("arena collision tile")
}

fn floor(kind: &str) -> bool {
    matches!(kind, "FLOOR" | "LADDER" | "DOOR" | "WARP_CARPET_DOWN")
}

fn reach(data: &GameDataSet, room: &MapModule, start: [u16; 2]) -> Result<BTreeSet<[u16; 2]>> {
    ensure!(floor(kind(data, room, start)?), "arena arrival {}", room.id);
    let mut reached = BTreeSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some([x, y]) = queue.pop_front() {
        let next = [
            [x.saturating_sub(1), y],
            [x.saturating_add(1), y],
            [x, y.saturating_sub(1)],
            [x, y.saturating_add(1)],
        ];
        for tile in next {
            if tile[0] < room.attributes.width * 2
                && tile[1] < room.attributes.height * 2
                && floor(kind(data, room, tile)?)
                && !room.objects.iter().any(|actor| [actor.x, actor.y] == tile)
                && reached.insert(tile)
            {
                queue.push_back(tile);
            }
        }
    }
    Ok(reached)
}

fn validate(data: &GameDataSet, before: &MapModule, room: &MapModule, plan: &Plan) -> Result<()> {
    ensure!(
        room.attributes.tileset_name == before.attributes.tileset_name,
        "arena retained tileset {}", room.id
    );
    if room.id.ends_with("Gym") {
        ensure!(
            room.blocks == before.blocks && room.objects == before.objects
                && room.events == before.events,
            "gym programmed puzzle collision or placement changed"
        );
        return Ok(());
    }
    let axis = plan.axis.context("linear League center")?;
    ensure!(
        room.events.warps.len() == before.events.warps.len()
            && room.events.warps.iter().zip(&before.events.warps).all(|(new, old)| {
                new.index == old.index && new.y == old.y
                    && new.x == axis + old.x - 4
                    && new.target_map_constant == old.target_map_constant
                    && new.target_warp_id == old.target_warp_id
            }),
        "arena retained linked warp indices {}", room.id
    );
    let start = if room.events.warps.len() == 8 {
        let warp = &room.events.warps[4];
        [warp.x, warp.y]
    } else {
        [axis, 12]
    };
    let reached = reach(data, room, start)?;
    for warp in &room.events.warps {
        if room.events.warps.len() == 8 && matches!(warp.index, 3 | 4) {
            ensure!(
                !reached.contains(&[warp.x, warp.y]),
                "{} closed League gate bypass",
                room.id
            );
        } else {
            ensure!(
                reached.contains(&[warp.x, warp.y]),
                "{} inaccessible retained warp {}",
                room.id,
                warp.index
            );
        }
    }
    if let Some((_, x, y)) = plan.actor.as_ref() {
        ensure!(
            kind(data, room, [*x, *y])? == "FLOOR"
                && reached.contains(&[*x, y + 1])
                && !room.events.warps.iter().any(|w| [w.x, w.y] == [*x, *y]),
            "{} trainer approach",
            room.id
        );
    }
    for event in &room.events.bg_events {
        ensure!(
            [[event.x.saturating_sub(1), event.y], [event.x + 1,event.y],
             [event.x,event.y.saturating_sub(1)], [event.x,event.y+1]]
                .iter().any(|tile| reached.contains(tile)),
            "{} unreadable Hall station {}", room.id, event.script
        );
    }
    if room.events.warps.len() == 8 {
        // Apply the exact existing callback's open block for a purely static
        // check; don't change any runtime script or gate-state flag.
        let (y, open): (u16, u16) = if room.id == "MnLeagueChampion" {
            (0, 0x0b)
        } else {
            (2, 0x16)
        };
        let mut probe = room.clone();
        let at = usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(axis / 2);
        probe.blocks[at] = open;
        let reached = reach(data, &probe, start)?;
        ensure!(
            probe
                .events
                .warps
                .iter()
                .all(|w| reached.contains(&[w.x, w.y])),
            "{} open League gate unreachable",
            room.id
        );
    }
    Ok(())
}

fn dialogue(room: &mut MapModule) -> Result<()> {
    let edits: &[(&str, &[&str])] = match room.id.as_str() {
        "MnBrainerdGym" => &[
            (
                "MnBrainerdGymGuideText",
                &[
                    "Welcome to the",
                    "LAKE SCHOOL!",
                    "LORLA trains west.",
                    "BRAVEL trains EAST",
                    "Beat either one.",
                    "Then win both OR",
                    "check the red",
                    "buoy stations.",
                    "SIVREN is past",
                    "the north dock.",
                ],
            ),
            (
                "MnBrainerdShoreEastText",
                &[
                    "GUIDE: Go east",
                    "for BRAVEL, or",
                    "read the EAST buoy",
                    "beside the pool.",
                    "Then try WEST.",
                    "GRASS hits BANKMAW",
                ],
            ),
            (
                "MnBrainerdShoreWestText",
                &[
                    "GUIDE: LORLA is",
                    "on the west dock.",
                    "Beat her, or take",
                    "EAST buoy notes",
                    "to the WEST buoy.",
                    "Watch for rain!",
                ],
            ),
            (
                "MnFloatFoundText",
                &[
                    "DING! TAP! TAP!",
                    "YODELOON pushes",
                    "the float onto",
                    "the dock.",
                    "BRAVEL: My float!",
                    "Keep the ring!",
                    "The north dock is",
                    "open to SIVREN.",
                ],
            ),
        ],
        "MnBemidjiGym" => &[
            (
                "MnGardenCutText",
                &[
                    "GUIDE: HM CUT!",
                    "Keep it in PACK.",
                    "No need to teach",
                    "the move. Face a",
                    "hedge and press A.",
                    "The first hedge is",
                    "just north-west.",
                    "Start there.",
                ],
            ),
            (
                "MnGardenForkText",
                &[
                    "GUIDE: Welcome to",
                    "PINE HOUSE!",
                    "Cut the south",
                    "hedge. Beat MOSLEN",
                    "and ELVREN.",
                    "Then read SUN",
                    "near the entrance",
                    "or beat BRINDEL.",
                    "Try FLYING moves",
                    "on GRASS types.",
                ],
            ),
            (
                "MnGardenWestText",
                &[
                    "GUIDE: BRINDEL is",
                    "in the west bed.",
                    "SUN is next to",
                    "the entrance.",
                    "BURROOT dislikes",
                    "ICE moves!",
                ],
            ),
            (
                "MnGardenNorthText",
                &[
                    "GUIDE: Cut the",
                    "north hedge next.",
                    "ORLIS trains in",
                    "the upper garden.",
                    "SHEDSTAG is GHOST.",
                    "Try FIRE!",
                ],
            ),
        ],
        "MnLeagueHallOfFame" => &[(
            "MnElyRecordText",
            &[
                "RECORDER: Bring",
                "every partner.",
                "Even those who",
                "sat out the final",
                "match helped you",
                "reach this hall.",
                "Now your names",
                "join our records.",
                "CASEY went outside",
                "to meet the crowd.",
                "CHAMPION, welcome",
                "to the HALL OF",
                "FAME!",
            ],
        )],
        _ => &[],
    };
    for (label, lines) in edits {
        ensure!(
            room.scripts.contains_key(*label),
            "missing arena text {label}"
        );
        let pages = lines
            .chunks(2)
            .map(|pair| AuthoredDialoguePage {
                lines: pair.iter().map(|line| (*line).to_owned()).collect(),
            })
            .collect::<Vec<_>>();
        room.scripts.insert((*label).into(), compile(&pages)?);
    }
    if !edits.is_empty() {
        room.script_text_bodies = crate::parse_script_text_bodies(&room.id, &room.scripts)?;
    }
    Ok(())
}

impl GameDataSet {
    /// Install the centered League architecture and retained scenic gym finishes. No new battles, persistent flags, or badge gates.
    ///
    /// Returns errors for malformed source, inaccessible preserved exits, or
    /// incomplete actor approaches.
    pub fn materialize_grand_arenas(&mut self) -> Result<()> {
        let mut leagues = 0;
        for plan in plans()? {
            let Some(before) = self.maps.get(&plan.id).cloned() else {
                continue;
            };
            // A different content pack may already have redesigned the room.
            // Never overlay its unrelated geometry or move its actors.
            if before.attributes.tileset_name != plan.bank
                || before.attributes.width != plan.old_width
                || before.attributes.height != plan.old_height
                || before.blocks != plan.old_blocks
            {
                continue;
            }
            ensure!(
                plan.blocks.len() == usize::from(plan.width) * usize::from(plan.height)
                    && plan.cells.len() == plan.blocks.len() * 4,
                "grand arena extent {}",
                plan.id
            );
            let mut room = before.clone();
            room.attributes.width = plan.width;
            room.attributes.height = plan.height;
            room.blocks.clone_from(&plan.blocks);
            if let Some((key, x, y)) = &plan.actor {
                let actor = room
                    .objects
                    .iter_mut()
                    .find(|actor| actor.script == *key)
                    .context("retained grand arena actor")?;
                ensure!(
                    plan.actor_from == Some([actor.x, actor.y]),
                    "grand arena actor preimage {}",
                    plan.id
                );
                (actor.x, actor.y) = (*x, *y);
                refresh_event_section(&mut room);
            }
            linear_layout::relocate(&mut room, plan)?;
            validate(self, &before, &room, plan)?;
            entry_challenge::install(self, &mut room)?;
            if room.id.starts_with("MnLeagueRoom") {
                leagues += 1;
            }
            dialogue(&mut room)?;
            let attributes = &room.attributes;
            let constant = attributes
                .map_constant
                .as_ref()
                .context("grand arena constant")?;
            let metadata = self
                .runtime_map_metadata
                .get_mut(constant)
                .context("grand arena metadata")?;
            metadata.width = plan.width;
            metadata.height = plan.height;
            self.map_dimensions.insert(
                constant.clone(),
                json!({"width":plan.width,"height":plan.height}),
            );
            self.map_attributes
                .insert(plan.id.clone(), attributes.clone());
            let blocks = room
                .blocks
                .iter()
                .map(|block| u8::try_from(*block))
                .collect::<std::result::Result<Vec<_>, _>>()?;
            self.map_blocks.insert(
                attributes
                    .blocks_label
                    .as_ref()
                    .context("grand arena blocks")?
                    .clone(),
                crate::encode_base64_bytes(&blocks),
            );
            crate::insert_compiled_map_split_payloads(
                &mut self.map_scripts,
                &mut self.npcs,
                &plan.id,
                attributes
                    .map_scripts_label
                    .as_deref()
                    .context("arena scripts")?,
                attributes
                    .map_events_label
                    .as_deref()
                    .context("arena events")?,
                &room,
            )?;
            self.maps.insert(plan.id.clone(), room);
        }
        if leagues == 4 {
            entry_challenge::hint(self)?;
            let axis = plans()?.iter().find(|plan| plan.id == "MnLeagueRoom1")
                .and_then(|plan| plan.axis).context("first League axis")?;
            linear_layout::registration_arrival(self, axis)?;
        }
        Ok(())
    }
}
