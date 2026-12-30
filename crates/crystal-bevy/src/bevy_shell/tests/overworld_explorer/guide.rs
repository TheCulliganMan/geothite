//! Publish map-linked trainer cards from the verified Headwaters runtime.
//! Use throwaway party endpoints only. No controller, player save or battle turn.

#[path = "art.rs"]
mod art;

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use crystal_assets::{GameDataSet, northstar_friend};
use crystal_core::battle::double_trainers::is_double_trainer;
use crystal_core::battle::start::{TrainerBattleRequest, TrainerBattleStartStatus};
use crystal_core::map::ObjectEvent;
use crystal_core::models::{Dv, TrainerCatalog};
use crystal_core::state::GameState;
use crystal_runtime::CrystalRuntime;
use serde_json::{Value, json};

use super::digest;

fn read(path: &Path) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn roster(dir: &Path) -> Result<BTreeMap<String, String>> {
    let source = read(&dir.join("roster.json"))?;
    let curation = read(&dir.join("roster-curation.json"))?;
    let retired = curation["retired_families"]
        .as_array()
        .context("retired families")?;
    let mut names = BTreeMap::new();
    for family in source["families"].as_array().context("families")? {
        if retired.iter().any(|f| f["id"] == family["id"]) {
            continue;
        }
        for member in family["members"].as_array().context("members")? {
            let name = member["name"].as_str().context("species")?;
            names.insert(name.to_ascii_uppercase(), name.to_owned());
        }
    }
    Ok(names)
}

fn endpoint(data: &GameDataSet, level: u8) -> Result<GameState> {
    let mut state = GameState::reset_wram_for_new_game();
    state.storage.party.pokemon[0] = Some(data.create_pokemon("KINDLIT", level, Dv::default())?);
    state.sync_party_from_storage();
    Ok(state)
}

// The field phone is separate from the first-battle level curve. Ask it
// which actual contacts are eligible at each badge tier and party endpoint.
fn invitations(data: &GameDataSet) -> Result<BTreeMap<String, Vec<Value>>> {
    let mut low = endpoint(data, 1)?;
    let mut high = endpoint(data, 100)?;
    for state in [&mut low, &mut high] {
        for flag in ["ENGINE_POKEGEAR", "ENGINE_PHONE_CARD"] {
            state.flags.set_engine_flag(flag, true)?;
        }
        for (_, room) in data.maps.iter().filter(|(n, _)| n.starts_with("MnR")) {
            for r in room
                .trainer_scripts
                .values()
                .filter(|r| !r.event_flag.is_empty())
            {
                state.flags.set_event_flag(&r.event_flag, true)?;
            }
        }
    }
    let mut tiers = BTreeMap::<String, Vec<Value>>::new();
    for badges in [0, 2, 4, 6, 8, 9] {
        for state in [&mut low, &mut high] {
            state.badges.johto[..badges.min(8)].fill(true);
            if badges == 9 {
                state.hall_of_fame.count = 1;
            }
        }
        let floors = data.field_invitations(&mut low);
        let ceilings = data.field_invitations(&mut high);
        ensure!(floors.len() == ceilings.len());
        for (a, b) in floors.into_iter().zip(ceilings) {
            ensure!(a.id == b.id && a.tier == b.tier);
            tiers.entry(a.id).or_default().push(json!({
                "tier": a.tier, "badges": badges, "low": a.level, "high": b.level,
                "wins": a.wins_left, "pair": a.needs_pair
            }));
        }
    }
    Ok(tiers)
}

struct Guide<'a> {
    runtime: &'a CrystalRuntime,
    names: &'a BTreeMap<String, String>,
    levels: [GameState; 2],
    portraits: BTreeSet<String>,
    species: BTreeSet<String>,
    invitations: BTreeMap<String, Vec<Value>>,
    cards: Vec<Value>,
}

impl Guide<'_> {
    fn team(&mut self, r: &TrainerBattleRequest, kind: &str) -> Result<Value> {
        let data = self.runtime.data();
        let trainer = data
            .trainers
            .get(&r.trainer_id)
            .context("trainer catalog")?;
        ensure!(trainer.trainer_class == r.trainer_class);
        let party = |state: &GameState| -> Result<_> {
            let TrainerBattleStartStatus::Started(start) =
                data.trainer_battle_start(state, r.clone())?
            else {
                anyhow::bail!("unexpected defeat flag for {}", r.trainer_id)
            };
            ensure!(start.trainer_id == r.trainer_id && !start.enemy_party.is_empty());
            Ok(start.enemy_party)
        };
        let low = party(&self.levels[0])?;
        let high = party(&self.levels[1])?;
        ensure!(low.len() == high.len(), "party varies for {}", r.trainer_id);
        let mut members = Vec::new();
        for (a, b) in low.iter().zip(&high) {
            ensure!(
                a.species.id == b.species.id && a.level <= b.level,
                "variant needed for {}",
                r.trainer_id
            );
            self.species.insert(a.species.id.clone());
            members.push(json!({"species": a.species.id, "low": a.level, "high": b.level}));
        }
        // Only show the authored party separately when battle setup changes it.
        let base = &trainer.party;
        let mut authored = Vec::new();
        if base.len() != members.len()
            || base.iter().zip(&members).any(|(slot, mon)| {
                mon["species"] != slot.species
                    || mon["low"] != slot.level
                    || mon["high"] != slot.level
            })
        {
            for slot in base {
                let name = self.names.get(&slot.species).context("inactive authored species")?;
                authored.push(json!({"name": name, "level": slot.level}));
            }
        }
        Ok(json!({"id": r.trainer_id, "kind": kind, "members": members, "authored": authored}))
    }

    fn add(
        &mut self,
        view: &str,
        section: &str,
        actor: &ObjectEvent,
        point: (u64, u64),
        r: &TrainerBattleRequest,
        role: &str,
        teams: Vec<Value>,
    ) -> Result<()> {
        let data = self.runtime.data();
        let id = &r.trainer_id;
        let trainer = data.trainers.get(id).context("missing trainer")?;
        let class = &trainer.trainer_class;
        let portrait = self.runtime.trainer_portrait(id, class);
        self.portraits.insert(portrait.clone());
        let direction = actor
            .sightline_direction_override
            .as_deref()
            .or_else(|| {
                actor
                    .spritemovedata
                    .strip_prefix("SPRITEMOVEDATA_STANDING_")
            })
            .unwrap_or(if actor.spritemovedata.contains("PATROL") {
                "PATROL"
            } else {
                "MOVING"
            });
        let name = data
            .trainer_class_names
            .get(class)
            .context("trainer class")?
            .replace('#', "Poké");
        let mut card = json!({
            "id": if role == "friend" { &actor.script } else { id },
            "view": view, "section": section, "object": actor.script,
            "local": [actor.x, actor.y], "x": point.0, "y": point.1, "direction": direction,
            "range": actor.radius, "portrait": portrait, "classId": class, "class": name,
            "name": trainer.name, "double": is_double_trainer(class, id),
            "role": role, "teams": teams,
        });
        if let Some(tiers) = self.invitations.remove(id) {
            card["field"] = json!(tiers);
        }
        if role == "field" && data.maps[section].scripts.contains_key(&format!("MnCityAsk_{id}")) {
            card["invitation"] = json!(true);
        }
        self.cards.push(card);
        Ok(())
    }

    fn collect(&mut self, map: &Value, section: &Value) -> Result<()> {
        let data = self.runtime.data();
        let view = map["id"].as_str().context("view")?;
        let name = section["map"].as_str().context("section")?;
        let room = data.maps.get(name).context("room")?;
        let left = section["x"].as_u64().context("section x")?;
        let top = section["y"].as_u64().context("section y")?;
        ensure!(
            section["width"] == room.attributes.width * 2
                && section["height"] == room.attributes.height * 2
        );
        let pin = |x: u16, y: u16| (left + u64::from(x), top + u64::from(y));
        for actor in &room.objects {
            let point = pin(actor.x, actor.y);
            if actor.object_type == "OBJECTTYPE_TRAINER" {
                let r = room
                    .trainer_scripts
                    .get(&actor.script)
                    .context("trainer script")?;
                let role = if northstar_friend::PRACTICE.contains(&r.event_flag.as_str()) {
                    "practice"
                } else {
                    "field"
                };
                let team = self.team(r, "first")?;
                self.add(view, name, actor, point, r, role, vec![team])?;
            } else if let Some(stop) = northstar_friend::STOPS
                .iter()
                .skip(2)
                .find(|s| s.actor == actor.script)
            {
                let prefix = format!("MN_JOSIE_{}_", stop.name.to_ascii_uppercase());
                let mut teams = Vec::new();
                let mut first = None;
                for battle in &room.scripted_trainer_battles {
                    let r = &battle.request;
                    if let Some(starter) = r.trainer_id.strip_prefix(&prefix) {
                        first.get_or_insert(r);
                        teams.push(self.team(r, starter)?);
                    }
                }
                ensure!(teams.len() == 3, "missing story variant at {name}");
                self.add(
                    view,
                    name,
                    actor,
                    point,
                    first.context("story")?,
                    "friend",
                    teams,
                )?;
            }
        }
        let Some(door) = room
            .events
            .warps
            .iter()
            .find(|w| w.target_map_constant.ends_with("_GYM"))
        else {
            return Ok(());
        };
        let gym_name = format!("{name}Gym");
        let gym = data.maps.get(&gym_name).context("gym")?;
        ensure!(gym.attributes.map_constant.as_ref() == Some(&door.target_map_constant));
        let leader = gym
            .objects
            .iter()
            .find(|o| o.script.ends_with("GymLeader"))
            .context("leader")?;
        let battles = &gym.scripted_trainer_battles;
        let r = &battles
            .iter()
            .find(|b| b.source_script == leader.script)
            .context("leader request")?
            .request;
        let mut teams = vec![self.team(r, "first")?];
        for battle in battles {
            let variant = &battle.request;
            if variant.trainer_id == format!("{}_WORKSHOP", r.trainer_id) {
                teams.push(self.team(variant, "workshop")?);
            } else if variant.trainer_id == format!("{}_REMATCH", r.trainer_id) {
                teams.push(self.team(variant, "rematch")?);
            }
        }
        self.add(
            view,
            &gym_name,
            leader,
            pin(door.x, door.y),
            r,
            "leader",
            teams,
        )
    }
}

pub(super) struct PackIndex {
    routes: BTreeMap<u64, usize>,
    outdoor: BTreeSet<(String, String)>,
    trainers: TrainerCatalog,
}

pub(super) fn pack_index(manifest: &Value, pack: &GameDataSet) -> Result<PackIndex> {
    let mut routes = BTreeMap::new();
    let mut outdoor = BTreeSet::new();
    for view in manifest["maps"].as_array().context("views")? {
        let mut count = 0;
        for section in view["sections"].as_array().context("sections")? {
            let key = section["map"].as_str().context("map name")?;
            for actor in &pack.maps[key].objects {
                if actor.object_type == "OBJECTTYPE_TRAINER" {
                    ensure!(
                        outdoor.insert((key.to_owned(), actor.script.clone())),
                        "duplicate map post"
                    );
                    count += 1;
                }
            }
        }
        if let Some(n) = view["route"].as_u64() {
            routes.insert(n, count);
        }
    }
    Ok(PackIndex {
        routes,
        outdoor,
        trainers: pack.trainers.clone(),
    })
}

// The reviewed route report distinguishes a minimum path from the trainers
// common to every path. A trainer on one witness alone need not be required.
fn walking_routes(release: &Value, cards: &mut [Value]) -> Result<()> {
    let Some(expected) = release.get("guidePathsSha256") else {
        return Ok(());
    };
    let dir = PathBuf::from(env::var("NORTHSTAR_GUIDE_PATHS")?);
    let first = dir.join("first.json");
    let intercepts = read(&dir.join("intercepts.json"))?;
    ensure!(
        *expected == digest(&first)?
            && intercepts["commit"] == release["guideSource"]
            && intercepts["pack"] == release["raw"],
        "walking evidence belongs to a different release"
    );
    let paths = read(&first)?;
    let mut seen = BTreeSet::new();
    for leg in paths.as_array().context("walking routes")? {
        if leg["mode"] != "foot" || leg["leg"] != "main" || leg["result"].is_null() {
            continue;
        }
        let n = leg["route"].as_u64().context("route number")?;
        ensure!(seen.insert(n), "ambiguous main crossing for Route {n}");
        let result = &leg["result"];
        let ids = result["ids"].as_array().context("first battles")?;
        let required = result["required"].as_array().context("required battles")?;
        let trace = result["witness"].as_array().context("witness path")?;
        let view = format!("route-{n}");
        ensure!(
            !trace.is_empty()
                && result["minimum"] == ids.len()
                && required.iter().all(|id| ids.contains(id))
                && ids.iter().all(|id| cards.iter().any(|p| p["view"] == view && p["id"] == *id)),
            "inconsistent main crossing for Route {n}"
        );
        for post in cards.iter_mut().filter(|p| p["view"] == view) {
            if !matches!(post["role"].as_str(), Some("practice" | "field")) {
                continue;
            }
            if required.contains(&post["id"]) {
                let id = post["id"].as_str().context("trainer id")?;
                let hit = &intercepts["posts"][id];
                // Older unchanged posts may have no recorded sight probe.
                if hit.is_null() {
                    continue;
                }
                let actor = &hit["actor"];
                ensure!(
                    hit["room"] == post["section"]
                        && actor["script"] == id
                        && actor["x"] == post["local"][0]
                        && actor["y"] == post["local"][1]
                        && actor["radius"] == post["range"]
                        && hit["sight"].as_array().is_some_and(|tiles| {
                            tiles.iter().any(|tile| tile[2] == id && tile[3].is_null())
                        }),
                    "sight evidence changed for {id}"
                );
                post["walk"] = json!("required");
            } else if !ids.contains(&post["id"]) && post["role"] != "practice" {
                post["walk"] = json!("optional");
            }
        }
    }
    ensure!(!seen.is_empty(), "no main crossings in reviewed report");
    Ok(())
}

// Keep the aggregate coverage receipt outside the public web bundle.
fn coverage(index: &Value, mut pack: PackIndex) -> Result<Value> {
    let posts = index["posts"].as_array().context("posts")?;
    let (mut teams, mut same, mut levels, mut substitutions) = (0, 0, 0, 0);
    let (mut placed, mut friends, mut leaders, mut contacts) = (0, 0, 0, 0);
    for post in posts {
        let map = post["section"].as_str().context("post map")?;
        let object = post["object"].as_str().context("post script")?;
        match post["role"].as_str() {
            Some("friend") => friends += 1,
            Some("leader") => leaders += 1,
            _ => {
                ensure!(
                    pack.outdoor.remove(&(map.to_owned(), object.to_owned())),
                    "unmatched trainer {object}"
                );
                placed += 1;
            }
        }
        contacts += usize::from(post["field"].is_array());
        for team in post["teams"].as_array().context("teams")? {
            teams += 1;
            let id = team["id"].as_str().context("battle ID")?;
            let trainer = pack
                .trainers
                .get(id)
                .with_context(|| format!("missing {id}"))?;
            ensure!(
                post["classId"] == trainer.trainer_class && post["name"] == trainer.name,
                "identity changed for {id}"
            );
            let members = team["members"].as_array().context("members")?;
            for (i, m) in members.iter().enumerate() {
                match trainer.party.get(i) {
                    Some(p)
                        if m["species"] == p.species
                            && m["low"] == p.level
                            && m["high"] == p.level =>
                    {
                        same += 1
                    }
                    Some(p) if m["species"] == p.species => levels += 1,
                    _ => substitutions += 1,
                }
            }
        }
    }
    ensure!(
        pack.outdoor.is_empty(),
        "missing outdoor trainers: {:?}",
        pack.outdoor
    );
    Ok(json!({
        "renderer": index["source"], "edition": index["edition"], "version": index["version"],
        "rawSha256": index["rawSha256"], "guidePathsSha256": index["guidePathsSha256"],
        "packSha256": index["packSha256"], "contentSha256": index["contentSha256"],
        "posts": posts.len(), "outdoorTrainerObjects": placed, "scriptedFriendStops": friends,
        "leaderDoors": leaders, "phoneContacts": contacts, "routeTrainerObjects": pack.routes,
        "partyVariants": teams, "slots": same + levels + substitutions,
        "matchesPackAtBothEndpoints": same, "runtimeLevelAdjustments": levels,
        "runtimeSpeciesOrOrderAdjustments": substitutions,
        "endpointPolicy": "One temporary Kindlit, level 1 and level 100. No battle turns. Story lineups can adapt to other parties.",
        "portraits": index["portraits"].as_array().context("portraits")?.len(),
        "activeSpecies": index["dex"].as_object().context("dex")?.len()
    }))
}

pub(super) fn export(
    runtime: &CrystalRuntime,
    original: PackIndex,
    manifest: &Value,
    release: &Value,
    output: &Path,
) -> Result<Value> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let capture = &manifest["capture"];
    let data = runtime.data();
    ensure!(
        !data.minnesota_trainer_scaling && !data.trainer_rematches,
        "unexpected battle policy"
    );
    let names = roster(&root.join("planning/minnesota/pokemon"))?;
    let mut guide = Guide {
        runtime,
        names: &names,
        levels: [endpoint(data, 1)?, endpoint(data, 100)?],
        portraits: BTreeSet::new(),
        species: BTreeSet::new(),
        invitations: invitations(data)?,
        cards: Vec::new(),
    };
    for map in manifest["maps"].as_array().context("maps")? {
        for section in map["sections"].as_array().context("sections")? {
            guide
                .collect(map, section)
                .with_context(|| format!("map {}", map["id"]))?;
        }
    }
    let mut ids = BTreeSet::new();
    for card in &guide.cards {
        ensure!(
            ids.insert(card["id"].as_str().context("post ID")?),
            "duplicate post {}",
            card["id"]
        );
    }
    ensure!(guide.invitations.is_empty(), "unmapped invitations");
    walking_routes(release, &mut guide.cards)?;
    let portraits: Vec<_> = guide.portraits.into_iter().collect();
    let species: Vec<_> = guide.species.into_iter().collect();
    let mut dex = BTreeMap::new();
    for (i, id) in species.iter().enumerate() {
        let mon = &data.pokemon[id];
        let name = names
            .get(id)
            .with_context(|| format!("inactive species {id}"))?;
        let mut types = vec![&mon.type1, &mon.type2];
        types.dedup();
        dex.insert(id, json!({"name": name, "types": types, "cell": i}));
    }
    let trainers = output.join("trainer-portraits.png");
    let partners = output.join("trainer-teams.png");
    art::sheet(runtime, &portraits, true, &trainers)?;
    art::sheet(runtime, &species, false, &partners)?;
    let index = json!({
        "schema": 1, "source": capture["source"], "packSha256": capture["packSha256"],
        "rawSha256": capture["rawSha256"],
        "guidePathsSha256": release["guidePathsSha256"],
        "contentSha256": capture["contentSha256"], "edition": capture["hostedEdition"],
        "version": capture["hostedVersion"], "columns": art::COLUMNS,
        "portraitSha256": digest(&trainers)?, "teamSha256": digest(&partners)?,
        "portraits": portraits, "dex": dex, "posts": guide.cards,
    });
    let receipt = coverage(&index, original)?;
    fs::write(
        output.join("guide-coverage.json"),
        serde_json::to_vec_pretty(&receipt)?,
    )?;
    fs::write(output.join("trainers.json"), serde_json::to_vec(&index)?)?;
    eprintln!(
        "{} posts, {} slots, {} portraits, {} species",
        guide.cards.len(),
        receipt["slots"],
        portraits.len(),
        species.len()
    );
    Ok(index)
}
