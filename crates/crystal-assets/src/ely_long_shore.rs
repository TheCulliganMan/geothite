//! Ely to the North Shore. Compile the pass from the same terrain used by
//! the native renderer, with the original guide and both reciprocal gates.
mod arrowhead;
mod black_beach;

use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::runtime_script_authoring::{command as c, refresh_event_section};
use crate::{GameDataSet, MapModule, encode_base64_bytes};
use anyhow::{Context, Result, ensure};
use crystal_core::map::{BackgroundEvent, ObjectEvent};
use crystal_core::models::TrainerPartyPokemon;
use crystal_core::state::{GameState, OverworldMemory};
use crystal_core::world::collision::PlayerTraversalState;
use crystal_core::world::map::{OverworldMapData, TilePosition};
use crystal_core::world::movement::MovementMode;
use serde_json::{Value, json};
use std::collections::{BTreeMap, VecDeque};

const MAP: &str = "MnElyShorePass";
const BANK: &str = "mn_winter_north_shore";
const RANGER: &str = "MN_ELY_SHORE_RANGER_NELL";
const RANGER_FLAG: &str = "EVENT_MN_ELY_SHORE_RANGER_NELL_DEFEATED";
const CACHE: &str = "MnElyShoreGraniteCache";
const CACHE_FLAG: &str = "EVENT_MN_ELY_SHORE_GRANITE_CACHE";
// Verify the original external pack before replacing this room.
const SOURCE: [u16; 84] = [
    0xa5, 0xa7, 0x8f, 0xa4, 0x91, 0xaf, 0x91, 0xa4, 0xa3, 0xa5, 0x83, 0x84, 0xb3, 0xb3, 0xa4, 0x84,
    0xa8, 0xa9, 0xb6, 0xb3, 0xb3, 0xa2, 0xa9, 0x83, 0x93, 0x91, 0xb1, 0xb1, 0x90, 0x83, 0x83, 0x83,
    0xb5, 0x92, 0x91, 0xa6, 0xa3, 0x83, 0xa7, 0xb5, 0xb9, 0xb8, 0x94, 0x83, 0x83, 0x95, 0x03, 0xb6,
    0xb1, 0x83, 0x83, 0xa8, 0xa3, 0x02, 0xb1, 0xaf, 0x8f, 0x83, 0x83, 0xa8, 0xaf, 0x91, 0xb1, 0xa4,
    0xaa, 0xaa, 0xa8, 0xa9, 0xaf, 0x91, 0x90, 0x84, 0x84, 0xa8, 0x83, 0xaf, 0xaf, 0x90, 0xa3, 0xa2,
    0xa5, 0xbb, 0xaf, 0xba,
];
const WIDTH: u16 = 39;
const HEIGHT: u16 = 38;
const SHORE: [[u8; WIDTH as usize]; HEIGHT as usize] =
    include!("../../../planning/minnesota/regions/arrowhead/ely.rs");
const GUIDE: [u16; 2] = [8, 14];
const RANGER_TILE: [u16; 2] = [9, 56];
const WEST: [u16; 2] = [0, 14];
const EAST: [u16; 2] = [WIDTH * 2 - 1, 10];
const HOLE: [u16; 2] = [6, 26];
const CACHE_TARGET: [u16; 2] = [6, 66];
const CACHE_APPROACH: [u16; 2] = [6, 65];
const REWARD: &str = "TM_ICY_WIND";

fn kind<'a>(data: &'a GameDataSet, room: &MapModule, [x, y]: [u16; 2]) -> Option<&'a str> {
    if x >= room.attributes.width * 2 || y >= room.attributes.height * 2 {
        return None;
    }
    let b = room
        .blocks
        .get(usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2))?;
    data.tilesets
        .get(&room.attributes.tileset_name)?
        .collision
        .get(&format!("{b:02x}"))?
        .get(usize::from(y % 2 * 2 + x % 2))
        .map(String::as_str)
}
fn neighbours([x, y]: [u16; 2]) -> impl Iterator<Item = [u16; 2]> {
    [
        x.checked_sub(1).map(|n| [n, y]),
        x.checked_add(1).map(|n| [n, y]),
        y.checked_sub(1).map(|n| [x, n]),
        y.checked_add(1).map(|n| [x, n]),
    ]
    .into_iter()
    .flatten()
}
fn dry(data: &GameDataSet, room: &MapModule, p: [u16; 2]) -> bool {
    matches!(kind(data, room, p), Some("FLOOR" | "TALL_GRASS"))
}
fn occupied(room: &MapModule, p: [u16; 2]) -> bool {
    room.objects.iter().any(|o| [o.x, o.y] == p)
        || room.events.warps.iter().any(|o| [o.x, o.y] == p)
        || room.events.coord_events.iter().any(|o| [o.x, o.y] == p)
        || room.events.bg_events.iter().any(|o| [o.x, o.y] == p)
}
fn reach(
    data: &GameDataSet,
    room: &MapModule,
    start: [u16; 2],
    reserved: &[[u16; 2]],
) -> BTreeMap<[u16; 2], usize> {
    let mut out = BTreeMap::from([(start, 0)]);
    let mut q = VecDeque::from([start]);
    while let Some(p) = q.pop_front() {
        let steps = out[&p];
        for n in neighbours(p) {
            if dry(data, room, n)
                && !occupied(room, n)
                && !reserved.contains(&n)
                && !out.contains_key(&n)
            {
                out.insert(n, steps + 1);
                q.push_back(n);
            }
        }
    }
    out
}
fn text(lines: &[&str]) -> Result<Value> {
    compile(
        &lines
            .chunks(2)
            .map(|p| AuthoredDialoguePage {
                lines: p.iter().map(|s| s.to_string()).collect(),
            })
            .collect::<Vec<_>>(),
    )
}
fn next_event(data: &mut GameDataSet, flag: &str) -> Result<()> {
    ensure!(
        !data.saved_story_event_constant_declares_flag(flag),
        "Ely receipt already exists"
    );
    let next = data
        .story_event_script_constants
        .global
        .iter()
        .chain(data.story_event_script_constants.maps.values().flatten())
        .filter(|(k, _)| k.starts_with("EVENT_"))
        .map(|(_, v)| *v)
        .max()
        .context("event table")?
        + 1;
    u16::try_from(next)?;
    data.story_event_script_constants
        .global
        .insert(flag.into(), next);
    Ok(())
}
fn ranger_scripts(class: &str) -> Result<BTreeMap<String, Value>> {
    Ok(BTreeMap::from([
        (
            RANGER.into(),
            json!([c(
                "trainer",
                &[
                    class,
                    RANGER,
                    RANGER_FLAG,
                    "MnElyShoreNellSeen",
                    "MnElyShoreNellWon",
                    "MnElyShoreNellLost",
                    "MnElyShoreNellAfter"
                ]
            )]),
        ),
        (
            "MnElyShoreNellAfter".into(),
            json!([
                c("endifjustbattled", &[]),
                c("jumptextfaceplayer", &["MnElyShoreNellReturn"])
            ]),
        ),
        (
            "MnElyShoreNellSeen".into(),
            text(&[
                "I patrol this",
                "granite point.",
                "Let's test your",
                "trail partners.",
            ])?,
        ),
        (
            "MnElyShoreNellWon".into(),
            text(&["You're ready", "for the ridge!"])?,
        ),
        (
            "MnElyShoreNellLost".into(),
            text(&["Take the long", "shore trail."])?,
        ),
        (
            "MnElyShoreNellReturn".into(),
            text(&[
                "The split pine ",
                "at the south end",
                "hides an old",
                "weather TM.",
            ])?,
        ),
    ]))
}
fn install_ranger(data: &mut GameDataSet, room: &mut MapModule, p: [u16; 2]) -> Result<()> {
    // The variety pass has already installed the field-ranger wardrobe,
    // where available. Retain a real native class in older compatible packs.
    let template = data
        .trainers
        .trainers
        .values()
        .find(|t| t.trainer_class == "MN_VAR_FIELD_RANGER")
        .or_else(|| {
            data.trainers
                .trainers
                .values()
                .find(|t| t.trainer_class == "HIKER" && !t.party.is_empty())
        })
        .context("trail ranger class")?
        .clone();
    let mut trainer = template.clone();
    let class = trainer.trainer_class.clone();
    trainer.trainer_id = RANGER.into();
    trainer.name = "NELL".into();
    trainer.win_quote.clear();
    trainer.lose_quote.clear();
    trainer.items.clear();
    let dvs = template.party.first().context("ranger DVs")?.dvs;
    trainer.party = [("RIMEPELT", 44), ("FORTIGARD", 46), ("MOTHOSAIC", 45)]
        .into_iter()
        .map(|(species, level)| {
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
    let number = data
        .trainers
        .trainers
        .iter()
        .filter(|(_, t)| t.trainer_class == class)
        .filter_map(|(id, _)| data.story_event_script_constants.global.get(id))
        .copied()
        .max()
        .unwrap_or(0)
        + 1;
    next_event(data, RANGER_FLAG)?;
    ensure!(
        data.story_event_script_constants
            .global
            .insert(RANGER.into(), number)
            .is_none(),
        "ranger ID"
    );
    let rows = ranger_scripts(&class)?;
    ensure!(
        rows.keys()
            .all(|k| !room.scripts.contains_key(k) && !data.map_scripts.contains_key(k)),
        "new ranger scripts"
    );
    room.scripts.extend(rows);
    room.objects.push(ObjectEvent {
        sprite: format!("SPRITE_{class}"),
        sprite_has_facings: true,
        x: p[0],
        y: p[1],
        spritemovedata: "SPRITEMOVEDATA_STANDING_LEFT".into(),
        move_range_x: 0,
        move_range_y: 0,
        hram_x: -1,
        hram_y: -1,
        pal: 0,
        object_type: "OBJECTTYPE_TRAINER".into(),
        radius: 0,
        script: RANGER.into(),
        label: None,
        event_flag: "-1".into(),
        object_identifier: Some(RANGER.into()),
        sightline_direction_override: Some("LEFT".into()),
    });
    data.trainers.insert(trainer)?;
    Ok(())
}
impl GameDataSet {
    /// Remove an orphaned, nonfunctional rail/bollard glyph beside the existing
    /// Ely clinic. The original and donor blocks are all FLOOR; no new
    /// junction, event, encounter zone, route, or permission is created.
    pub fn materialize_ely_clinic_verge(&mut self) -> Result<()> {
        const TOWN: &str = "MnEly";
        let mut town = self.maps.get(TOWN).context("Ely clinic verge")?.clone();
        ensure!(
            town.attributes.tileset_name == "mn_ely_snow",
            "Ely clinic native bank"
        );
        let w = usize::from(town.attributes.width);
        let at = 11 * w + 4;
        let before = *town.blocks.get(at).context("Ely verge source")?;
        if before == 0x0a {
            return Ok(());
        }
        ensure!(before == 0x22, "Ely stray rail preimage");
        for p in [[8, 22], [9, 22], [8, 23], [9, 23]] {
            ensure!(
                !occupied(&town, p) && kind(self, &town, p) == Some("FLOOR"),
                "Ely verge occupied or nonfloor"
            );
        }
        town.blocks[at] = 0x0a;
        for p in [[8, 22], [9, 22], [8, 23], [9, 23]] {
            ensure!(
                kind(self, &town, p) == Some("FLOOR"),
                "Ely verge donated collision differs"
            );
        }
        let label = town
            .attributes
            .blocks_label
            .clone()
            .context("Ely verge blocks")?;
        ensure!(self.maps.iter().all(|(name,m)|name==TOWN||m.attributes.blocks_label.as_ref()!=Some(&label)),"shared Ely verge blocks");
        self.map_blocks.insert(
            label,
            encode_base64_bytes(
                &town
                    .blocks
                    .iter()
                    .copied()
                    .map(u8::try_from)
                    .collect::<std::result::Result<Vec<_>, _>>()?,
            ),
        );
        self.maps.insert(TOWN.into(), town);
        Ok(())
    }

    /// Install the pass, shoreline trail, optional ranger and hidden TM.
    ///
    /// # Errors
    /// Rejects a mismatched pack or a disconnected trail.
    pub fn materialize_ely_long_shore(&mut self) -> Result<()> {
        let mut room = self.maps.get(MAP).context("Ely shore pass")?.clone();
        let new: Vec<u16> = SHORE.iter().flatten().copied().map(u16::from).collect();
        if (room.attributes.width, room.attributes.height) == (WIDTH, HEIGHT) {
            ensure!(
                room.blocks == new && room.objects.iter().any(|o| o.script == RANGER),
                "partial Ely rebuild"
            );
            return Ok(());
        }
        ensure!(
            room.attributes.tileset_name == BANK
                && room.attributes.width == 7
                && room.attributes.height == 12
                && room.blocks == SOURCE
                && room.attributes.connections.len() == 2
                && room
                    .objects
                    .iter()
                    .any(|o| o.script == "MnElyShorePassTrailGuide" && [o.x, o.y] == GUIDE),
            "Ely source geometry or identity changed"
        );
        // Width changes the boundary x, not the orthogonal y offsets.
        for (from, direction, target, offset) in [
            (MAP, "west", "MnEly", 0),
            ("MnEly", "east", MAP, 0),
            (MAP, "east", "MnR11C00R02", -10),
            ("MnR11C00R02", "west", MAP, 10),
        ] {
            ensure!(
                self.maps[from]
                    .attributes
                    .connections
                    .iter()
                    .any(|c| c.direction == direction
                        && c.target_map == target
                        && c.offset == offset),
                "Ely reciprocal seam contract"
            );
        }

        room.attributes.width = WIDTH;
        room.attributes.height = HEIGHT;
        room.blocks = new;
        for y in 0..HEIGHT * 2 {
            for x in 0..WIDTH * 2 {
                let p = [x, y];
                let role = kind(self, &room, p).context("Ely native block role")?;
                if x == 0 || y == 0 || x + 1 == WIDTH * 2 || y + 1 == HEIGHT * 2 {
                    let port = (x == 0 && (14..=15).contains(&y))
                        || (x + 1 == WIDTH * 2 && (10..=11).contains(&y));
                    ensure!(
                        if port {
                            role == "FLOOR"
                        } else {
                            role == "WALL"
                        },
                        "Ely edge {p:?}"
                    );
                }
            }
        }
        for object in &room.objects {
            ensure!(
                dry(self, &room, [object.x, object.y]),
                "original guide or actor footing"
            );
        }
        ensure!(
            kind(self, &room, HOLE) == Some("WATER")
                && neighbours(HOLE).any(|p| dry(self, &room, p))
                && kind(self, &room, CACHE_TARGET) == Some("WALL")
                && dry(self, &room, CACHE_APPROACH)
                && dry(self, &room, RANGER_TILE)
                && !occupied(&room, CACHE_TARGET)
                && !occupied(&room, RANGER_TILE),
            "Ely lake/south reward footing"
        );
        let reserved = [RANGER_TILE];
        let graph = reach(self, &room, WEST, &reserved);
        ensure!(
            graph.get(&EAST).is_some_and(|n| *n >= 140)
                && graph.contains_key(&CACHE_APPROACH)
                && neighbours(RANGER_TILE).any(|p| graph.contains_key(&p)),
            "Ely long route/side trail disconnected"
        );
        ensure!(
            self.items
                .get(REWARD)
                .is_some_and(|t| t.tmhm_index.is_some()),
            "Ely cache must be a TM"
        );
        next_event(self, CACHE_FLAG)?;
        room.scripts.insert(
            CACHE.into(),
            json!([c("hiddenitem", &[REWARD, CACHE_FLAG])]),
        );
        room.events.bg_events.push(BackgroundEvent {
            x: CACHE_TARGET[0],
            y: CACHE_TARGET[1],
            event_type: "BGEVENT_ITEM".into(),
            script: CACHE.into(),
        });
        install_ranger(self, &mut room, RANGER_TILE)?;
        refresh_event_section(&mut room);
        arrowhead::publish(self, &room)?;
        let revised = &self.maps[MAP];
        ensure!(
            revised.trainer_scripts.contains_key(RANGER)
                && revised
                    .script_field_pickups
                    .iter()
                    .any(|p| p.source_script == CACHE),
            "Ely native mirrors lost trainer or reward"
        );
        Ok(())
    }

    /// Keep every usable position, including a current winter ice or Surf save.
    /// Rescue a stranded save within the former 14-by-68 footprint to the
    /// nearest free tile on the connected path. Preserve facing and progress.
    pub fn restore_ely_long_shore_landing(&self, state: &mut GameState) {
        let Some((MAP, saved, _, mode)) = state.overworld.snapshot_identity() else {
            return;
        };
        let Some(room) = self.maps.get(MAP) else {
            return;
        };
        let (Ok(x), Ok(y)) = (u16::try_from(saved.x), u16::try_from(saved.y)) else {
            return;
        };
        if room.attributes.width != WIDTH || x >= 14 || y >= 68 {
            return;
        }
        let surfing = mode.traversal_state() == PlayerTraversalState::Surf;
        if !occupied(room, [x, y]) {
            if dry(self, room, [x, y]) && !surfing {
                return;
            }
            if kind(self, room, [x, y]) == Some("WATER") {
                if surfing {
                    return;
                }
                if let Ok(tileset) = self.tileset_collision(BANK) {
                    let mut map = OverworldMapData::from_attributes(
                        MAP,
                        &room.attributes,
                        room.blocks.clone(),
                    );
                    self.seasonal_water_phase(
                        state,
                        &mut map,
                        &tileset,
                        saved,
                        mode.traversal_state(),
                    );
                    if Self::can_occupy_runtime_tile(&map, &tileset, saved, mode.traversal_state())
                    {
                        return;
                    }
                }
            }
        }
        let nearest = reach(self, room, WEST, &[])
            .into_keys()
            .filter(|p| p[0] > 0 && p[0] < EAST[0])
            .min_by_key(|p| (p[0].abs_diff(x) + p[1].abs_diff(y), p[1], p[0]));
        if let (Some([xx, yy]), OverworldMemory::Active { tile, mode, .. }) =
            (nearest, &mut state.overworld)
        {
            *tile = TilePosition::new(xx as i16, yy as i16);
            if surfing {
                *mode = MovementMode::Normal;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_core::world::map::Direction;
    #[test]
    fn ely_shore_ranger_dialogue_compiles_native_pages() -> Result<()> {
        let rows = ranger_scripts("MN_VAR_FIELD_RANGER")?;
        assert_eq!(rows.len(), 6);
        Ok(())
    }

    #[test]
    #[ignore = "requires exact Northstar hosted source pack"]
    fn ely_clinic_verge_removes_only_nonfunctional_floor_rail_and_preserves_pond() -> Result<()> {
        let pack = crate::read_verified_compiled_game_pack(
            std::env::var_os("CRYSTAL_CINEMATIC_STORY_PACK").context("pack")?,
        )?;
        let mut data = pack.data().clone();
        let before = data.maps["MnEly"].clone();
        let encounters = data.wild_encounters.get("MnEly").cloned();
        // Authentic hosted Ely is a city with no native wild table; its
        // neighboring Shore Pass does have one. Do not require phantom tables.
        assert!(encounters.is_none());
        assert!(data.wild_encounters.contains_key("MnElyShorePass"));
        let all_encounters = data.wild_encounters.clone();
        data.materialize_ely_clinic_verge()?;
        let after = &data.maps["MnEly"];
        let w = usize::from(after.attributes.width);
        let mut expected = before.clone();
        assert_eq!(expected.blocks[11 * w + 4], 0x22);
        expected.blocks[11 * w + 4] = 0x0a;
        assert_eq!(after, &expected);
        assert_eq!(data.wild_encounters.get("MnEly"), encounters.as_ref());
        assert_eq!(data.wild_encounters, all_encounters);
        let mut wet = 0;
        for y in 0..after.attributes.height * 2 {
            for x in 0..after.attributes.width * 2 {
                assert_eq!(kind(&data, &before, [x, y]), kind(&data, after, [x, y]));
                if kind(&data, after, [x, y]) == Some("WATER") {
                    wet += 1;
                    assert!((6..=11).contains(&x) && (8..=13).contains(&y));
                }
            }
        }
        assert_eq!(wet, 36);
        let again = after.clone();
        data.materialize_ely_clinic_verge()?;
        assert_eq!(data.maps["MnEly"], again);
        Ok(())
    }

    #[test]
    #[ignore = "requires exact Northstar hosted MnElyShorePass source pack"]
    fn ely_long_shore_preserves_ports_has_real_water_and_native_reward() -> Result<()> {
        let pack = crate::read_verified_compiled_game_pack(
            std::env::var_os("CRYSTAL_CINEMATIC_STORY_PACK").context("pack")?,
        )?;
        let mut data = pack.data().clone();
        let before = data.maps[MAP].clone();
        let encounters = data.wild_encounters.clone();
        let west = data.maps["MnEly"].clone();
        let coast = data.maps["MnR11C00R02"].clone();
        data.materialize_ely_long_shore()?;
        let room = &data.maps[MAP];
        assert_eq!((room.attributes.width, room.attributes.height), (39, 38));
        assert_eq!(room.attributes.connections, before.attributes.connections);
        assert_eq!(data.maps["MnEly"], west);
        assert_eq!(data.maps["MnR11C00R02"], coast);
        assert_eq!(data.wild_encounters, encounters);
        assert!(
            room.objects
                .iter()
                .any(|o| o.script == RANGER && (o.x, o.y, o.radius) == (9, 56, 0))
        );
        assert_eq!(&room.objects[..before.objects.len()], &before.objects);
        assert_eq!(room.events.warps, before.events.warps);
        assert_eq!(room.events.coord_events, before.events.coord_events);
        assert_eq!(
            &room.events.bg_events[..before.events.bg_events.len()],
            &before.events.bg_events
        );
        // The original authored guide was redirected before this shoreline pass.
        // Preserve every original program globally, but the compiled map includes
        // only programs reachable from its script and event section roots.
        use std::collections::BTreeSet;
        const LEGACY_TEXT: &str = "MnElyShorePassTrailGuideText";
        let active = [
            "MnAfterChampionShoreGuideText",
            "MnElyShorePassTrailGuide",
            "MnElyShorePassTrailGuideVisit0",
            "MnElyShorePassTrailGuideVisit0Text",
        ];
        let expected: BTreeSet<_> = active.into_iter().chain([LEGACY_TEXT]).collect();
        assert_eq!(
            before.scripts.keys().map(String::as_str).collect::<BTreeSet<_>>(),
            expected
        );
        assert_eq!(before.objects.len(), 1);
        assert_eq!(before.objects[0].script, "MnElyShorePassTrailGuide");
        assert!(before.events.warps.is_empty());
        assert!(before.events.coord_events.is_empty());
        assert!(before.events.bg_events.is_empty());
        assert!(before.map_script_section_commands.iter().all(|row| {
            matches!(row.command.as_str(), "def_scene_scripts" | "def_callbacks")
                && row.args.is_empty()
        }));
        let mut pending = vec![before.objects[0].script.as_str()];
        let mut reachable = BTreeSet::new();
        for (key, old_script) in &before.scripts {
            assert_eq!(data.map_scripts.get(key), Some(old_script), "{key}");
            assert!(old_script.as_array().unwrap().iter().all(|row| {
                row["args"].as_array().unwrap().iter().all(|arg| {
                    arg.as_str() != Some(LEGACY_TEXT)
                })
            }), "unexpected inbound legacy text reference in {key}");
        }
        while let Some(label) = pending.pop() {
            if !reachable.insert(label) {
                continue;
            }
            let body = before.scripts.get(label).unwrap();
            for row in body.as_array().unwrap() {
                for arg in row["args"].as_array().unwrap().iter().filter_map(Value::as_str) {
                    if before.scripts.contains_key(arg) {
                        pending.push(arg);
                    }
                }
            }
        }
        assert_eq!(reachable, active.into_iter().collect::<BTreeSet<_>>());
        for key in active {
            assert_eq!(room.scripts.get(key), before.scripts.get(key), "{key}");
        }
        assert!(!room.scripts.contains_key(LEGACY_TEXT));
        let kind_at = |p| kind(&data, room, p);
        use crystal_core::northstar::winter_water::{self, Phase};
        use crystal_core::world::collision::permissions;
        let mut frozen = 0;
        let mut holes = 0;
        for y in 0..76 {
            for x in 0..78 {
                let pt = TilePosition::new(x as i16, y as i16);
                if kind_at([x, y]) != Some("WATER") {
                    continue;
                }
                assert_eq!(
                    winter_water::effective_permission(
                        MAP,
                        Phase::Open,
                        pt,
                        78,
                        76,
                        permissions::WATER
                    ),
                    permissions::WATER
                );
                if winter_water::ice_hole(MAP, pt, 78, 76) {
                    assert!(matches!(
                        (x, y),
                        (6, 26) | (7, 35) | (44, 30) | (51, 9) | (15, 60)
                    ));
                    assert_eq!(
                        winter_water::effective_permission(
                            MAP,
                            Phase::Frozen,
                            pt,
                            78,
                            76,
                            permissions::WATER
                        ),
                        permissions::WATER
                    );
                    holes += 1;
                } else {
                    assert_eq!(
                        winter_water::effective_permission(
                            MAP,
                            Phase::Frozen,
                            pt,
                            78,
                            76,
                            permissions::WATER
                        ),
                        permissions::FLOOR
                    );
                    assert_eq!(
                        winter_water::effective_permission(
                            MAP,
                            Phase::FrozenLocked,
                            pt,
                            78,
                            76,
                            permissions::WATER
                        ),
                        permissions::WALL
                    );
                    frozen += 1;
                }
            }
        }
        assert_eq!((frozen, holes), (718, 5));
        for start in [[0, 14], [0, 15]] {
            let global = reach(&data, room, start, &[]);
            for goal in [[77, 10], [77, 11]] {
                assert_eq!(
                    global[&goal],
                    usize::from(145 - (start[1] - 14) - (goal[1] - 10))
                );
            }
            assert_eq!(global.len(), 2851);
            // Zero-one breadth-first traversal finds the minimum encounter
            // grass count on ANY dry route, not one convenient sample path.
            let mut cost = BTreeMap::from([(start, 0usize)]);
            let mut pending = VecDeque::from([start]);
            while let Some(p) = pending.pop_front() {
                for n in neighbours(p) {
                    if !dry(&data, room, n) || occupied(room, n) {
                        continue;
                    }
                    let grass = usize::from(kind(&data, room, n) == Some("TALL_GRASS"));
                    let candidate = cost[&p] + grass;
                    if candidate >= *cost.get(&n).unwrap_or(&usize::MAX) {
                        continue;
                    }
                    cost.insert(n, candidate);
                    if grass == 0 {
                        pending.push_front(n);
                    } else {
                        pending.push_back(n);
                    }
                }
            }
            for goal in [[77, 10], [77, 11]] {
                assert_eq!(cost[&goal], 25);
            }
            for landmark in [[6, 65], [16, 4], [65, 50], [9, 14], [66, 70]] {
                assert!(global.contains_key(&landmark));
            }
            // Over-approximate Surf/ice by admitting every raw WATER tile,
            // including holes. The two dry gates must not become shortcuts.
            let mut wet_graph = BTreeMap::from([(start, 0usize)]);
            let mut q = VecDeque::from([start]);
            while let Some(p) = q.pop_front() {
                let nsteps = wet_graph[&p] + 1;
                for n in neighbours(p) {
                    if !occupied(room, n)
                        && !wet_graph.contains_key(&n)
                        && matches!(kind(&data, room, n), Some("WATER" | "FLOOR" | "TALL_GRASS"))
                    {
                        wet_graph.insert(n, nsteps);
                        q.push_back(n);
                    }
                }
            }
            for goal in [[77, 10], [77, 11]] {
                assert_eq!(wet_graph[&goal], global[&goal]);
            }
        }
        let wet = (0..76)
            .flat_map(|y| (0..78).map(move |x| [x, y]))
            .filter(|p| kind(&data, room, *p) == Some("WATER"))
            .count();
        assert_eq!(wet, 723);
        assert_eq!(kind(&data, room, [6, 26]), Some("WATER"));
        assert_eq!(kind(&data, room, [7, 35]), Some("WATER"));
        assert!(room.trainer_scripts.contains_key(RANGER));
        assert!(
            room.script_field_pickups
                .iter()
                .any(|p| p.source_script == CACHE && p.item_id.as_deref() == Some("TM_ICY_WIND"))
        );
        let again = data.maps[MAP].clone();
        data.materialize_ely_long_shore()?;
        assert_eq!(data.maps[MAP], again);
        let mut state = GameState::default();
        state.overworld = OverworldMemory::Active {
            map_name: MAP.into(),
            tile: TilePosition::new(4, 4),
            facing: Direction::Down,
            mode: MovementMode::Normal,
        };
        data.restore_ely_long_shore_landing(&mut state);
        let (_, tile, _, _) = state
            .overworld
            .snapshot_identity()
            .context("restored Ely position")?;
        assert!(dry(&data, &data.maps[MAP], [tile.x as u16, tile.y as u16]));
        for old in [(13, 10), (13, 11), (6, 65), (5, 28), (13, 40)] {
            state.overworld = OverworldMemory::Active {
                map_name: MAP.into(),
                tile: TilePosition::new(old.0, old.1),
                facing: Direction::Down,
                mode: MovementMode::Normal,
            };
            data.restore_ely_long_shore_landing(&mut state);
            let (_, tile, _, _) = state
                .overworld
                .snapshot_identity()
                .context("restored Ely position")?;
            assert!(dry(&data, &data.maps[MAP], [tile.x as u16, tile.y as u16]));
        }
        Ok(())
    }
}
