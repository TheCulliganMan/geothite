//! Optional miners on the Iron Range and battle-ready rangers on wooded roads.
//! These six authored opponents use fresh victory flags and append object slots;
//! they do not turn any resident/story gatekeeper into a battle.
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use anyhow::{Context, Result, ensure};
use crystal_core::map::ObjectEvent;
use crystal_core::models::{Trainer, TrainerPartyPokemon};
use crystal_core::world::object_capacity::MAX_MAP_OBJECTS;
use serde_json::{Value, json};

use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::grand_marais_modpack::authoring::{command as c, refresh_event_section};
use crate::{GameDataSet, MapModule};

const ASSIGNMENTS: &str =
    include_str!("../../../planning/minnesota/npcs/route-variety-v1/assignments.json");

struct Challenge {
    map: &'static str,
    id: &'static str,
    name: &'static str,
    class: &'static str,
    template: &'static str,
    tile: [u16; 2],
    facing: &'static str,
    team: &'static [(&'static str, u8)],
    seen: &'static [&'static str],
    won: &'static [&'static str],
    lost: &'static [&'static str],
    after: &'static [&'static str],
}

const CHALLENGES: &[Challenge] = &[
    Challenge {
        map: "MnR09C00R01",
        id: "MN_RIDGE_PROSPECTOR_BECK",
        name: "BECK",
        class: "MN_VAR_PROSPECTOR",
        template: "HIKER",
        tile: [12, 8],
        facing: "RIGHT",
        team: &[("AGATOT", 30), ("TACONIB", 32)],
        seen: &[
            "I've sifted ore",
            "all morning.",
            "Care for a battle",
            "with my TACONIB?",
        ],
        won: &["A fine match!", "You found gold."],
        lost: &["Keep digging.", "You'll get there."],
        after: &["AGATOT hides in", "the rocky ground."],
    },
    Challenge {
        map: "MnR09C01R00",
        id: "MN_RIDGE_QUARRY_MARTA",
        name: "MARTA",
        class: "MN_VAR_QUARRY_WORKER",
        template: "HIKER",
        tile: [44, 36],
        facing: "DOWN",
        team: &[("MILLIMP", 32), ("RUMBLEHIDE", 33)],
        seen: &[
            "It's my break!",
            "Let's battle!",
            "RUMBLEHIDE moves",
            "the heaviest rock.",
        ],
        won: &["Strong work!", "Back to the rocks."],
        lost: &["That was a tough", "match anyway."],
        after: &["The old quarry", "has many fossils."],
    },
    Challenge {
        map: "MnR10Cave1F",
        id: "MN_RIDGE_TUNNEL_IVAN",
        name: "IVAN",
        class: "MN_VAR_TUNNEL_ENGINEER",
        template: "HIKER",
        tile: [17, 20],
        facing: "LEFT",
        team: &[("CARTICK", 39), ("CANALARM", 40)],
        seen: &[
            "My crew checked",
            "the tunnel walls.",
            "Let's try a battle",
            "in this open spot.",
        ],
        won: &["A solid team.", "Nice work!"],
        lost: &["CANALARM keeps", "me on my toes."],
        after: &["Mind the ledges", "on the way back."],
    },
    Challenge {
        map: "MnR12C00R01",
        id: "MN_PARK_RANGER_ROSA",
        name: "ROSA",
        class: "MN_VAR_PARK_RANGER",
        template: "CAMPER",
        tile: [10, 8],
        facing: "UP",
        team: &[("BURROOT", 38), ("SHEDSTAG", 39)],
        seen: &[
            "This old trail",
            "is my patrol.",
            "Would you like",
            "a practice match?",
        ],
        won: &["You're prepared", "for the woods."],
        lost: &["Keep your team", "ready for trails."],
        after: &["Give SHEDSTAG", "plenty of space."],
    },
    Challenge {
        map: "MnR17C00R00",
        id: "MN_PARK_WILDLIFE_ASH",
        name: "ASH",
        class: "MN_VAR_WILDLIFE_RANGER",
        template: "BIRD_KEEPER",
        tile: [8, 16],
        facing: "RIGHT",
        team: &[("GREYTAG", 35), ("HARESKIFT", 36)],
        seen: &[
            "I've tracked a",
            "HARESKIFT all day.",
            "Let's see how its",
            "speed holds up.",
        ],
        won: &["Fast thinking!", "Good match."],
        lost: &["A fine effort.", "Try another trail."],
        after: &["Watch the tracks.", "Don't chase them."],
    },
    Challenge {
        map: "MnR20C00R00",
        id: "MN_PARK_RIVER_WARDEN_NOAH",
        name: "NOAH",
        class: "MN_VAR_RIVER_WARDEN",
        template: "FISHER",
        tile: [27, 42],
        facing: "UP",
        team: &[("RONDIVE", 41), ("BANKMAW", 42)],
        seen: &[
            "I watch this bank",
            "and count RONDIVE.",
            "Care for a match",
            "on dry ground?",
        ],
        won: &["You know water", "partners well!"],
        lost: &["The currents are", "full of surprises."],
        after: &["Keep the rivers", "free of litter."],
    },
];

fn cell<'a>(data: &'a GameDataSet, room: &MapModule, [x, y]: [u16; 2]) -> Option<&'a str> {
    if x / 2 >= room.attributes.width || y / 2 >= room.attributes.height {
        return None;
    }
    let block = room
        .blocks
        .get(usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2))?;
    data.tilesets
        .get(&room.attributes.tileset_name)?
        .collision
        .get(&format!("{block:02x}"))?
        .get(usize::from(y % 2 * 2 + x % 2))
        .map(String::as_str)
}

fn adjacent([x, y]: [u16; 2]) -> impl Iterator<Item = [u16; 2]> {
    [
        x.checked_sub(1).map(|x| [x, y]),
        x.checked_add(1).map(|x| [x, y]),
        y.checked_sub(1).map(|y| [x, y]),
        y.checked_add(1).map(|y| [x, y]),
    ]
    .into_iter()
    .flatten()
}

fn flood(road: &BTreeSet<[u16; 2]>, starts: &BTreeSet<[u16; 2]>) -> BTreeSet<[u16; 2]> {
    let mut visited = BTreeSet::new();
    let mut queue: VecDeque<_> = starts.intersection(road).copied().collect();
    while let Some(at) = queue.pop_front() {
        if !visited.insert(at) {
            continue;
        }
        for p in adjacent(at) {
            if road.contains(&p) && !visited.contains(&p) {
                queue.push_back(p);
            }
        }
    }
    visited
}

/// Confirm the exact reviewed floor tile on the actual loaded map, not a
/// generated coordinate. No occupied tile, exit, existing sight ray or
/// mandatory path is displaced, and two adjacent approach squares remain.
fn placement(data: &GameDataSet, room: &MapModule, row: &Challenge) -> Result<()> {
    let [x, y] = row.tile;
    let width = room.attributes.width * 2;
    let height = room.attributes.height * 2;
    let objects: BTreeSet<_> = room.objects.iter().map(|o| [o.x, o.y]).collect();
    let reserved: BTreeSet<_> = objects
        .iter()
        .copied()
        .chain(room.events.warps.iter().map(|e| [e.x, e.y]))
        .chain(room.events.coord_events.iter().map(|e| [e.x, e.y]))
        .chain(room.events.bg_events.iter().map(|e| [e.x, e.y]))
        .collect();
    ensure!(
        room.objects.len() < MAX_MAP_OBJECTS
            && x >= 2
            && y >= 2
            && x + 2 < width
            && y + 2 < height
            && !reserved.contains(&row.tile)
            && cell(data, room, row.tile) == Some("FLOOR"),
        "invalid optional trainer tile in {} {:?}",
        row.map,
        row.tile
    );
    let road: BTreeSet<_> = (0..height)
        .flat_map(|y| (0..width).map(move |x| [x, y]))
        .filter(|tile| {
            !objects.contains(tile)
                && matches!(cell(data, room, *tile), Some("FLOOR" | "TALL_GRASS"))
        })
        .collect();
    let connected_edge = |[x, y]: [u16; 2]| {
        room.attributes
            .connections
            .iter()
            .any(|edge| match edge.direction.as_str() {
                "north" => y == 0,
                "south" => y + 1 == height,
                "west" => x == 0,
                "east" => x + 1 == width,
                _ => false,
            })
    };
    let starts: BTreeSet<_> = road
        .iter()
        .copied()
        .filter(|p| connected_edge(*p))
        .chain(
            room.events
                .warps
                .iter()
                .flat_map(|e| adjacent([e.x, e.y]).chain([[e.x, e.y]])),
        )
        .collect();
    let before = flood(&road, &starts);
    let mut with_actor = road;
    with_actor.remove(&row.tile);
    let after = flood(&with_actor, &starts);
    ensure!(
        before.contains(&row.tile)
            && before.len() == after.len() + 1
            && adjacent(row.tile).filter(|p| after.contains(p)).count() >= 2,
        "optional trainer {} blocks or cannot reach a trail",
        row.id
    );
    for actor in room
        .objects
        .iter()
        .filter(|o| o.radius > 0 && o.object_type == "OBJECTTYPE_TRAINER")
    {
        let facing = actor.sightline_direction_override.as_deref().or_else(|| {
            actor
                .spritemovedata
                .strip_prefix("SPRITEMOVEDATA_STANDING_")
        });
        let [dx, dy] = match facing {
            Some("UP") => [0, -1],
            Some("DOWN") => [0, 1],
            Some("LEFT") => [-1, 0],
            Some("RIGHT") => [1, 0],
            _ => continue,
        };
        let mut p = [actor.x, actor.y];
        for _ in 0..actor.radius {
            let Some(x) = p[0].checked_add_signed(dx) else {
                break;
            };
            let Some(y) = p[1].checked_add_signed(dy) else {
                break;
            };
            p = [x, y];
            if !with_actor.contains(&p) && p != row.tile {
                break;
            }
            ensure!(
                p != row.tile,
                "trainer {} would occupy an existing sight ray",
                row.id
            );
        }
    }
    Ok(())
}

fn text(lines: &[&str]) -> Result<Value> {
    let pages: Vec<_> = lines
        .chunks(2)
        .map(|lines| AuthoredDialoguePage {
            lines: lines.iter().map(|line| (*line).into()).collect(),
        })
        .collect();
    compile(&pages)
}

fn scripts(row: &Challenge, flag: &str) -> Result<BTreeMap<String, Value>> {
    let seen = format!("{}Seen", row.id);
    let won = format!("{}Won", row.id);
    let lost = format!("{}Lost", row.id);
    let after = format!("{}After", row.id);
    let revisit = format!("{}ReturnText", row.id);
    Ok(BTreeMap::from([
        (
            row.id.into(),
            json!([c(
                "trainer",
                &[row.class, row.id, flag, &seen, &won, &lost, &after]
            )]),
        ),
        (
            after,
            json!([
                c("endifjustbattled", &[]),
                c("jumptextfaceplayer", &[&revisit])
            ]),
        ),
        (seen, text(row.seen)?),
        (won, text(row.won)?),
        (lost, text(row.lost)?),
        (revisit, text(row.after)?),
    ]))
}

fn trainer(data: &GameDataSet, row: &Challenge) -> Result<Trainer> {
    let mut t = data
        .trainers
        .trainers
        .values()
        .find(|t| t.trainer_class == row.template && !t.party.is_empty())
        .with_context(|| format!("native trainer template {}", row.template))?
        .clone();
    let dvs = t.party.first().context("trainer template DVs")?.dvs;
    t.trainer_id = row.id.into();
    t.trainer_class = row.class.into();
    t.name = row.name.into();
    t.win_quote.clear();
    t.lose_quote.clear();
    t.items.clear();
    t.party = row
        .team
        .iter()
        .map(|&(species, level)| {
            let p = data.create_pokemon(species, level, dvs)?;
            Ok(TrainerPartyPokemon {
                species: species.into(),
                level,
                moves: p.moves,
                item: None,
                dvs,
            })
        })
        .collect::<Result<_>>()?;
    Ok(t)
}

fn publish(
    data: &mut GameDataSet,
    room: &mut MapModule,
    row: &Challenge,
    flag: &str,
) -> Result<()> {
    placement(data, room, row)?;
    let rows = scripts(row, flag)?;
    ensure!(
        rows.keys()
            .all(|k| !room.scripts.contains_key(k) && !data.map_scripts.contains_key(k)),
        "duplicate optional ranger/miner scripts"
    );
    room.trainer_scripts
        .extend(crate::parse_trainer_scripts(&room.id, &rows)?);
    room.script_object_commands
        .extend(crate::parse_script_object_commands(&room.id, &rows)?);
    room.script_text_commands
        .extend(crate::parse_script_text_commands(&room.id, &rows)?);
    room.script_text_bodies
        .extend(crate::parse_script_text_bodies(&room.id, &rows)?);
    room.script_runtime_commands
        .extend(crate::parse_script_runtime_commands(&room.id, &rows)?);
    room.script_control_commands
        .extend(crate::parse_script_control_commands(&room.id, &rows)?);
    room.script_flag_commands
        .extend(crate::parse_script_flag_commands(&room.id, &rows)?);
    room.scripts.extend(rows);
    room.objects.push(ObjectEvent {
        sprite: format!("SPRITE_{}", row.class),
        sprite_has_facings: true,
        x: row.tile[0],
        y: row.tile[1],
        spritemovedata: format!("SPRITEMOVEDATA_STANDING_{}", row.facing),
        move_range_x: 0,
        move_range_y: 0,
        hram_x: -1,
        hram_y: -1,
        pal: 0,
        object_type: "OBJECTTYPE_TRAINER".into(),
        radius: 0, // They challenge you when spoken to, never a new mandatory sight gate.
        script: row.id.into(),
        label: None,
        event_flag: "-1".into(),
        object_identifier: Some(row.id.into()),
        sightline_direction_override: Some(row.facing.into()),
    });
    refresh_event_section(room);
    let attrs = &room.attributes;
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        &room.id,
        attrs
            .map_scripts_label
            .as_deref()
            .context("optional trainer scripts")?,
        attrs
            .map_events_label
            .as_deref()
            .context("optional trainer events")?,
        room,
    )?;
    Ok(())
}

impl GameDataSet {
    /// Installs six new optional battles before the common wardrobe pass,
    /// after all other runtime fight/event allocations.
    ///
    /// # Errors
    /// Rejects occupied or inaccessible tiles, broken party data and duplicate flags.
    pub fn materialize_miner_ranger_trainers(&mut self) -> Result<()> {
        let assignments: Vec<Value> = serde_json::from_str(ASSIGNMENTS)?;
        let mut next_event = self
            .story_event_script_constants
            .global
            .iter()
            .chain(self.story_event_script_constants.maps.values().flatten())
            .filter(|(k, _)| k.starts_with("EVENT_"))
            .map(|(_, &v)| v)
            .max()
            .context("native event namespace")?;
        for row in CHALLENGES {
            let flag = format!("EVENT_{}_DEFEATED", row.id);
            ensure!(
                self.trainers.get(row.id).is_none()
                    && !self
                        .story_event_script_constants
                        .global
                        .contains_key(row.id)
                    && !self.saved_story_event_constant_declares_flag(&flag),
                "duplicate optional trainer {}",
                row.id
            );
            let mut room = self
                .maps
                .get(row.map)
                .with_context(|| format!("optional road {}", row.map))?
                .clone();
            let t = trainer(self, row)?;
            next_event = next_event
                .checked_add(1)
                .context("trainer event capacity")?;
            ensure!(u16::try_from(next_event).is_ok(), "trainer event capacity");
            // The reclasses retain their prior native number; pick the next
            // unused class-local number above every authored assignment.
            let next_number = assignments
                .iter()
                .filter(|a| {
                    a["wardrobe"]
                        .as_str()
                        .is_some_and(|s| s.eq_ignore_ascii_case(row.class))
                })
                .filter_map(|a| a["id"].as_str())
                .filter_map(|id| self.story_event_script_constants.global.get(id).copied())
                .max()
                .unwrap_or(0)
                .checked_add(1)
                .context("optional trainer number")?;
            ensure!(u8::try_from(next_number).is_ok(), "trainer number overflow");
            publish(self, &mut room, row, &flag)?;
            self.maps.insert(row.map.into(), room);
            self.trainers.insert(t)?;
            self.story_event_script_constants
                .global
                .insert(flag, next_event);
            self.story_event_script_constants
                .global
                .insert(row.id.into(), next_number);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranger_and_miner_authoring_is_distinct_and_optional() -> Result<()> {
        let mut ids = BTreeSet::new();
        let mut tiles = BTreeSet::new();
        for row in CHALLENGES {
            assert!(ids.insert(row.id) && tiles.insert((row.map, row.tile)));
            assert!(row.id.starts_with("MN_") && row.class.starts_with("MN_VAR_"));
            assert_eq!(row.team.len(), 2);
            let authored = scripts(row, &format!("EVENT_{}_DEFEATED", row.id))?;
            let typed = crate::parse_trainer_scripts(row.map, &authored)?;
            assert_eq!(typed[row.id].trainer_id, row.id);
            assert_eq!(typed[row.id].trainer_class, row.class);
        }
        assert_eq!(CHALLENGES.len(), 6);
        Ok(())
    }
}
