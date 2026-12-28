//! Rebuild the former 7x12 Ely connection into a long rocky inland shore
//! without moving either adjacent map, story guide, or reciprocal seam.
use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::runtime_script_authoring::{command as c, refresh_event_section};
use crate::{GameDataSet, MapModule, encode_base64_bytes};
use anyhow::{Context, Result, ensure};
use crystal_core::map::{BackgroundEvent, ObjectEvent};
use crystal_core::models::TrainerPartyPokemon;
use crystal_core::state::{GameState, OverworldMemory};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

const MAP: &str = "MnElyShorePass";
const BANK: &str = "mn_winter_north_shore";
const RANGER: &str = "MN_ELY_SHORE_RANGER_NELL";
const RANGER_FLAG: &str = "EVENT_MN_ELY_SHORE_RANGER_NELL_DEFEATED";
const CACHE: &str = "MnElyShoreGraniteCache";
const CACHE_FLAG: &str = "EVENT_MN_ELY_SHORE_GRANITE_CACHE";
const OLD: &str = "a5 a7 8f a4 91 af 91 a4 a3 a5 83 84 b3 b3 a4 84 a8 a9 b6 b3 b3 a2 a9 83 93 91 b1 b1 90 83 83 83 b5 92 91 a6 a3 83 a7 b5 b9 b8 94 83 83 95 03 b6 b1 83 83 a8 a3 02 b1 af 8f 83 83 a8 af 91 b1 a4 aa aa a8 a9 af 91 90 84 84 a8 83 af af 90 a3 a2 a5 bb af ba";

#[derive(Deserialize)]
struct Layout {
    id: String,
    width: u16,
    height: u16,
    rows: Vec<String>,
    west: [u16; 2],
    east: [u16; 2],
    guide: [u16; 2],
    hole: [u16; 2],
    hidden_reward: Reward,
    ranger: [u16; 2],
}
#[derive(Deserialize)]
struct Reward {
    target: [u16; 2],
    approach: [u16; 2],
    item: String,
}
fn layout() -> Result<Layout> {
    Ok(serde_json::from_str(include_str!(
        "../../../planning/minnesota/revisions/1228-ely-long-shore/layout.json"
    ))?)
}
fn blocks(rows: impl Iterator<Item = String>) -> Result<Vec<u16>> {
    rows.flat_map(|s| s.split_whitespace().map(str::to_owned).collect::<Vec<_>>())
        .map(|s| Ok(u16::from_str_radix(&s, 16)?))
        .collect()
}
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
        const TOWN:&str="MnEly";
        let mut town=self.maps.get(TOWN).context("Ely clinic verge")?.clone();
        ensure!(town.attributes.tileset_name=="mn_ely_snow", "Ely clinic native bank");
        let w=usize::from(town.attributes.width);
        let at=11*w+4;
        let before=*town.blocks.get(at).context("Ely verge source")?;
        if before==0x0a {return Ok(())}
        ensure!(before==0x22,"Ely stray rail preimage");
        for p in [[8,22],[9,22],[8,23],[9,23]] {
            ensure!(!occupied(&town,p)&&kind(self,&town,p)==Some("FLOOR"),"Ely verge occupied or nonfloor");
        }
        town.blocks[at]=0x0a;
        for p in [[8,22],[9,22],[8,23],[9,23]] {
            ensure!(kind(self,&town,p)==Some("FLOOR"),"Ely verge donated collision differs");
        }
        let label=town.attributes.blocks_label.clone().context("Ely verge blocks")?;
        ensure!(self.maps.iter().all(|(name,m)|name==TOWN||m.attributes.blocks_label.as_ref()!=Some(&label)),"shared Ely verge blocks");
        self.map_blocks.insert(label,encode_base64_bytes(&town.blocks.iter().copied().map(u8::try_from).collect::<std::result::Result<Vec<_>,_>>()?));
        self.maps.insert(TOWN.into(),town);
        Ok(())
    }

    pub fn materialize_ely_long_shore(&mut self) -> Result<()> {
        let plan = layout()?;
        let mut room = self.maps.get(MAP).context("Ely shore pass")?.clone();
        let new = blocks(plan.rows.into_iter())?;
        if (room.attributes.width, room.attributes.height) == (plan.width, plan.height) {
            ensure!(
                room.blocks == new && room.objects.iter().any(|o| o.script == RANGER),
                "partial Ely rebuild"
            );
            return Ok(());
        }
        ensure!(
            plan.id == MAP
                && plan.width == 7
                && plan.height == 34
                && new.len() == usize::from(plan.width * plan.height)
                && room.attributes.tileset_name == BANK
                && room.attributes.width == 7
                && room.attributes.height == 12
                && room.blocks == blocks(std::iter::once(OLD.into()))?
                && room.attributes.connections.len() == 2
                && room
                    .objects
                    .iter()
                    .any(|o| o.script == "MnElyShorePassTrailGuide" && [o.x, o.y] == plan.guide),
            "Ely source geometry or identity changed"
        );
        let old_attrs = room.attributes.clone();
        room.attributes.width = plan.width;
        room.attributes.height = plan.height;
        room.blocks = new;
        for y in 0..plan.height * 2 {
            for x in 0..plan.width * 2 {
                let p = [x, y];
                let role = kind(self, &room, p).context("Ely native block role")?;
                if x == 0 || y == 0 || x + 1 == plan.width * 2 || y + 1 == plan.height * 2 {
                    let port =
                        (x == 0 && (14..=15).contains(&y)) || (x == 13 && (10..=11).contains(&y));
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
            kind(self, &room, plan.hole) == Some("WATER")
                && neighbours(plan.hole).any(|p| dry(self, &room, p))
                && kind(self, &room, plan.hidden_reward.target) == Some("WALL")
                && dry(self, &room, plan.hidden_reward.approach)
                && dry(self, &room, plan.ranger)
                && !occupied(&room, plan.hidden_reward.target)
                && !occupied(&room, plan.ranger),
            "Ely lake/south reward footing"
        );
        let reserved = [plan.ranger];
        let graph = reach(self, &room, plan.west, &reserved);
        ensure!(
            graph.get(&plan.east).is_some_and(|n| *n >= 70)
                && graph.contains_key(&plan.hidden_reward.approach)
                && neighbours(plan.ranger).any(|p| graph.contains_key(&p)),
            "Ely long route/side trail disconnected"
        );
        ensure!(
            self.items
                .get(&plan.hidden_reward.item)
                .is_some_and(|t| t.tmhm_index.is_some()),
            "Ely cache must be a TM"
        );
        next_event(self, CACHE_FLAG)?;
        room.scripts.insert(
            CACHE.into(),
            json!([c("hiddenitem", &[&plan.hidden_reward.item, CACHE_FLAG])]),
        );
        room.events.bg_events.push(BackgroundEvent {
            x: plan.hidden_reward.target[0],
            y: plan.hidden_reward.target[1],
            event_type: "BGEVENT_ITEM".into(),
            script: CACHE.into(),
        });
        install_ranger(self, &mut room, plan.ranger)?;
        refresh_event_section(&mut room);
        // Change only this section's extent; the western and eastern map
        // offsets, neighboring dimensions, ports and static atlas width stay exact.
        ensure!(
            room.attributes.connections == old_attrs.connections,
            "Ely seam mutated"
        );
        let a = &room.attributes;
        let constant = a.map_constant.clone().context("Ely constant")?;
        let metadata = self
            .runtime_map_metadata
            .get_mut(&constant)
            .context("Ely metadata")?;
        metadata.width = a.width;
        metadata.height = a.height;
        self.map_dimensions
            .insert(constant, json!({"width":a.width,"height":a.height}));
        self.map_attributes.insert(MAP.into(), a.clone());
        self.map_blocks.insert(
            a.blocks_label.clone().context("Ely blocks")?,
            encode_base64_bytes(
                &room
                    .blocks
                    .iter()
                    .copied()
                    .map(u8::try_from)
                    .collect::<std::result::Result<Vec<_>, _>>()?,
            ),
        );
        self.map_scripts.extend(room.scripts.clone());
        crate::insert_compiled_map_split_payloads(
            &mut self.map_scripts,
            &mut self.npcs,
            MAP,
            a.map_scripts_label.as_deref().context("Ely scripts")?,
            a.map_events_label.as_deref().context("Ely events")?,
            &room,
        )?;
        self.maps.remove(MAP);
        let revised = self.assemble_map_module_from_compiled_payloads(MAP)?;
        ensure!(
            revised.blocks == room.blocks
                && revised.objects == room.objects
                && revised.attributes.connections == old_attrs.connections
                && revised.trainer_scripts.contains_key(RANGER)
                && revised
                    .script_field_pickups
                    .iter()
                    .any(|p| p.source_script == CACHE),
            "Ely native mirrors lost terrain, trainer or reward"
        );
        self.maps.insert(MAP.into(), revised);
        Ok(())
    }
    /// Continue only relocates old saves whose exact prior tile is newly solid.
    /// New route progress, party, facing and all story flags remain untouched.
    pub fn restore_ely_long_shore_landing(&self, state: &mut GameState) {
        let OverworldMemory::Active { map_name, tile, .. } = &mut state.overworld else {
            return;
        };
        if map_name != MAP {
            return;
        }
        let Some(room) = self.maps.get(MAP) else {
            return;
        };
        if room.attributes.height != 34 {
            return;
        }
        let (Ok(x), Ok(y)) = (u16::try_from(tile.x), u16::try_from(tile.y)) else {
            return;
        };
        if y >= 24 || dry(self, room, [x, y]) && !occupied(room, [x, y]) {
            return;
        }
        let old = match blocks(std::iter::once(OLD.into())) {
            Ok(b) => b,
            Err(_) => return,
        };
        let mut previous = room.clone();
        previous.attributes.height = 12;
        previous.blocks = old;
        if !dry(self, &previous, [x, y]) {
            return;
        }
        let graph = reach(self, room, [0, 14], &[]);
        if let Some(([xx, yy], _)) = graph
            .into_iter()
            .filter(|(p, _)| p[0] > 0 && p[0] < 13 && p[1] < 24)
            .min_by_key(|(p, _)| (p[0].abs_diff(x) + p[1].abs_diff(y), p[1], p[0]))
        {
            tile.x = xx as i16;
            tile.y = yy as i16;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_core::world::{
        map::{Direction, TilePosition},
        movement::MovementMode,
    };
    #[test]
    fn ely_shore_ranger_dialogue_compiles_native_pages() -> Result<()> {
        let rows = ranger_scripts("MN_VAR_FIELD_RANGER")?;
        assert_eq!(rows.len(), 6);
        Ok(())
    }

    #[test]
    #[ignore="requires exact Northstar hosted source pack"]
    fn ely_clinic_verge_removes_only_nonfunctional_floor_rail_and_preserves_pond() -> Result<()> {
        let pack=crate::read_verified_compiled_game_pack(std::env::var_os("CRYSTAL_CINEMATIC_STORY_PACK").context("pack")?)?;
        let mut data=pack.data().clone();
        let before=data.maps["MnEly"].clone();let encounters=data.wild_encounters["MnEly"].clone();
        data.materialize_ely_clinic_verge()?;
        let after=&data.maps["MnEly"];
        let w=usize::from(after.attributes.width);let mut expected=before.clone();
        assert_eq!(expected.blocks[11*w+4],0x22);expected.blocks[11*w+4]=0x0a;
        assert_eq!(after,&expected);assert_eq!(data.wild_encounters["MnEly"],encounters);
        let mut wet=0;
        for y in 0..after.attributes.height*2 {for x in 0..after.attributes.width*2 {
            assert_eq!(kind(&data,&before,[x,y]),kind(&data,after,[x,y]));
            if kind(&data,after,[x,y])==Some("WATER") {
                wet+=1;assert!((6..=11).contains(&x)&&(8..=13).contains(&y));
            }
        }}
        assert_eq!(wet,36);
        let again=after.clone();data.materialize_ely_clinic_verge()?;assert_eq!(data.maps["MnEly"],again);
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
        let west = data.maps["MnEly"].clone();
        let coast = data.maps["MnR11C00R02"].clone();
        data.materialize_ely_long_shore()?;
        let room = &data.maps[MAP];
        assert_eq!((room.attributes.width, room.attributes.height), (7, 34));
        assert_eq!(room.attributes.connections, before.attributes.connections);
        assert_eq!(data.maps["MnEly"], west);
        assert_eq!(data.maps["MnR11C00R02"], coast);
        assert_eq!(&room.objects[..before.objects.len()], &before.objects);
        for start in [[0, 14], [0, 15]] {
            let global = reach(&data, room, start, &[]);
            for goal in [[13, 10], [13, 11]] {
                assert!(global[&goal] >= 75);
            }
            assert!(global.contains_key(&[6, 65]));
        }
        let wet = (0..68)
            .flat_map(|y| (0..14).map(move |x| [x, y]))
            .filter(|p| kind(&data, room, *p) == Some("WATER"))
            .count();
        assert_eq!(wet, 67);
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
        let (_, tile, _, _) = state.overworld.snapshot_identity().unwrap();
        assert!(dry(&data, &data.maps[MAP], [tile.x as u16, tile.y as u16]));
        Ok(())
    }
}
