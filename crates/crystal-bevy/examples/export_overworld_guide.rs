//! Publish map-linked trainer cards from the verified Headwaters runtime.
//! Use throwaway party endpoints only. No controller, player save or battle turn.

#[path = "export_overworld_guide/art.rs"]
mod art;
#[path = "export_overworld_guide/encounters.rs"]
mod encounters;
#[path = "../src/guide_catalog.rs"]
mod guide_catalog;
#[path = "export_overworld_guide/review.rs"]
mod review;
#[path = "export_overworld_guide/world.rs"]
mod world;

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use crystal_assets::{
    AssetRoot, GameDataSet, northstar_friend, read_loaded_verified_compiled_game_pack,
};
use crystal_core::battle::double_trainers::is_double_trainer;
use crystal_core::battle::start::{TrainerBattleRequest, TrainerBattleStartStatus};
use crystal_core::map::ObjectEvent;
use crystal_core::models::{Dv, TrainerCatalog};
use crystal_core::state::GameState;
use crystal_runtime::CrystalRuntime;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn read(path: &Path) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn hash(path: &Path) -> Result<String> {
    Ok(format!("{:x}", Sha256::digest(fs::read(path)?)))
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
        Ok(json!({"id": r.trainer_id, "kind": kind, "members": members}))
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
        // The depot and waterworks reuse a legacy battle class for tactics.
        // Preserve its class ID but show the actual faction on Guide cards.
        let name = match (name.as_str(), id.as_str()) {
            ("ROCKET", "MN_RADIO_PAX" | "MN_RADIO_ROOK" | "MN_RADIO_MOSS") => "ICE AGENT",
            ("ROCKET", "MN_BASIN_GUARD" | "MN_BASIN_WATCH" | "MN_BASIN_KEEPER") => "LODE GUARD",
            ("ROCKET", "MN_BASIN_FOREMAN") => "LODE FOREMAN",
            ("ROCKET", _) if section == "MnBoundaryIntake"
                && matches!(trainer.name.as_str(), "ICE" | "LODE") => "TEAM",
            _ => name.as_str(),
        };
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
            } else if matches!(
                actor.script.as_str(),
                "MN_RADIO_PAX" | "MN_RADIO_ROOK" | "MN_RADIO_DAX" | "MN_RADIO_TOVA" | "MN_RADIO_BELL"
                    | "MN_RADIO_MOSS" | "MN_BASIN_GUARD" | "MN_BASIN_FOREMAN" | "MN_BASIN_WATCH"
                    | "MN_BASIN_KEEPER"
            ) {
                // These actors battle in their conversations. They have no
                // trainer sight line, and their script owns the victory flag.
                let battle = room
                    .scripted_trainer_battles
                    .iter()
                    .find(|b| b.source_script == actor.script && b.request.trainer_id == actor.script)
                    .with_context(|| format!("missing story battle for {}", actor.script))?;
                let team = self.team(&battle.request, "first")?;
                self.add(view, name, actor, point, &battle.request, "story", vec![team])?;
            } else if let Some(prefix) = guide_catalog::josie_team_prefix(&actor.script) {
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
        // Leaders belong to the actual gym room, not an exterior door.
        // Several rooms (including Gym Review Hall) warp to multiple gyms.
        if let Some(leader) = room.objects.iter().find(|o| o.script.ends_with("GymLeader")) {
            let battles = &room.scripted_trainer_battles;
            let r = &battles.iter()
                .find(|b| b.source_script == leader.script)
                .context("leader request")?.request;
            let mut teams = vec![self.team(r, "first")?];
            for battle in battles {
                let variant = &battle.request;
                if variant.trainer_id == format!("{}_WORKSHOP", r.trainer_id) {
                    teams.push(self.team(variant, "workshop")?);
                } else if variant.trainer_id == format!("{}_REMATCH", r.trainer_id) {
                    teams.push(self.team(variant, "rematch")?);
                }
            }
            self.add(view, name, leader, pin(leader.x, leader.y), r, "leader", teams)?;
        }
        Ok(())
    }
}

struct PackIndex {
    routes: BTreeMap<u64, usize>,
    outdoor: BTreeSet<(String, String)>,
    trainers: TrainerCatalog,
}

fn pack_index(manifest: &Value, pack: &GameDataSet) -> Result<PackIndex> {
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

// Keep the aggregate coverage receipt outside the public web bundle.
fn coverage(index: &Value, mut pack: PackIndex) -> Result<Value> {
    let posts = index["posts"].as_array().context("posts")?;
    let (mut teams, mut same, mut levels, mut substitutions) = (0, 0, 0, 0);
    let (mut placed, mut friends, mut leaders, mut contacts, mut story) = (0, 0, 0, 0, 0);
    for post in posts {
        let map = post["section"].as_str().context("post map")?;
        let object = post["object"].as_str().context("post script")?;
        match post["role"].as_str() {
            Some("friend") => friends += 1,
            Some("leader") => leaders += 1,
            Some("story") => story += 1,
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
        "missing mapped trainers: {:?}",
        pack.outdoor
    );
    Ok(json!({
        "renderer": index["source"], "edition": index["edition"], "version": index["version"],
        "packSha256": index["packSha256"], "contentSha256": index["contentSha256"],
        "posts": posts.len(), "trainerObjects": placed, "outdoorTrainerObjects": placed, "scriptedFriendStops": friends,
        "scriptedStoryTrainers": story,
        "leaderRooms": leaders, "leaderDoors": leaders, "phoneContacts": contacts, "routeTrainerObjects": pack.routes,
        "partyVariants": teams, "slots": same + levels + substitutions,
        "matchesPackAtBothEndpoints": same, "runtimeLevelAdjustments": levels,
        "runtimeSpeciesOrOrderAdjustments": substitutions,
        "endpointPolicy": "One temporary Kindlit, level 1 and level 100. No battle turns. Story lineups can adapt to other parties.",
        "portraits": index["portraits"].as_array().context("portraits")?.len(),
        "activeSpecies": index["dex"].as_object().context("dex")?.len()
    }))
}

fn main() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = PathBuf::from(env::var("NORTHSTAR_MAP_DIR")?);
    let manifest = read(&output.join("manifest.json"))?;
    let capture = &manifest["capture"];
    let release = read(&root.join("tools/northstar-release.json"))?;
    ensure!(
        capture["packSha256"] == release["hosted"]
            && capture["contentSha256"] == release["content"]
            && capture["hostedEdition"] == release["edition"]
            && capture["hostedVersion"] == release["version"],
        "map edition differs from the Northstar release"
    );
    let pack = PathBuf::from(env::var("MN_BADGE_TRAILS_PACK")?);
    ensure!(
        capture["source"] == env::var("NORTHSTAR_MAP_SOURCE")?
            && capture["packSha256"] == hash(&pack)?,
        "maps and trainers require the same renderer and pack"
    );
    let assets = AssetRoot::new(pack.parent().context("pack directory")?);
    let loaded = read_loaded_verified_compiled_game_pack(&pack)?;
    let runtime = CrystalRuntime::from_loaded_compiled_pack(&assets, loaded)?;
    ensure!(capture["contentSha256"] == runtime.pack_identity().content_hash);
    let data = runtime.data();
    ensure!(
        capture["catalogSha256"] == guide_catalog::fingerprint(&runtime, &manifest)?,
        "terrain and Guide data came from different effective runtime maps"
    );
    // The installed map overlays also supply trainers and their parties.
    let original = pack_index(&manifest, data)?;
    ensure!(
        !data.minnesota_trainer_scaling && !data.trainer_rematches,
        "unexpected battle policy"
    );
    let mut guide = Guide {
        runtime: &runtime,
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
    let names = roster(&root.join("planning/minnesota/pokemon"))?;
    // The native battle renderer owns both sheets, including runtime-only
    // portraits. Keep its cell order even for opponents without a team card.
    let motion = &capture["trainerMotion"];
    let portraits: Vec<String> = serde_json::from_value(motion["portraits"].clone())?;
    ensure!(
        motion["columns"] == art::COLUMNS
            && motion["cell"] == art::CELL
            && guide.portraits.iter().all(|id| portraits.contains(id)),
        "trainer cards disagree with the native portrait atlas"
    );
    let portrait_hash = hash(&output.join("trainer-portraits.png"))?;
    ensure!(
        motion["frontSha256"] == portrait_hash,
        "trainer fronts differ from the native capture"
    );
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
    fs::create_dir_all(&output)?;
    let partners = output.join("trainer-teams.png");
    art::teams(&runtime, &species, &partners)?;
    let speaking: BTreeMap<_, _> = portraits.iter().filter(|id| id.starts_with("mn_"))
        .map(|id| (id, crystal_assets::trainer_talking::focus(id).unwrap_or([0,0,56,56])))
        .collect();
    let index = json!({
        "schema": 1, "source": capture["source"], "packSha256": capture["packSha256"],
        "contentSha256": capture["contentSha256"], "edition": capture["hostedEdition"],
        "version": capture["hostedVersion"], "columns": art::COLUMNS,
        "portraitSha256": portrait_hash, "teamSha256": hash(&partners)?,
        "portraits": portraits, "talkingPortraits": speaking, "dex": dex, "posts": guide.cards,
    });
    let receipt = coverage(&index, original)?;
    fs::write(
        output.join("guide-coverage.json"),
        serde_json::to_vec_pretty(&receipt)?,
    )?;
    fs::write(output.join("trainers.json"), serde_json::to_vec(&index)?)?;
    encounters::export(data, &manifest, &names, &output)?;
    world::export(&runtime, &manifest, &output)?;
    review::export(data, &manifest, &index, &output)?;
    eprintln!(
        "{} posts, {} slots, {} portraits, {} species",
        guide.cards.len(),
        receipt["slots"],
        portraits.len(),
        species.len()
    );
    Ok(())
}
