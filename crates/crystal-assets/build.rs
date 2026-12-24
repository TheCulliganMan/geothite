//! Prepare Minnesota portrait identities and dialogue for the runtime.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use anyhow::{Result, ensure};
use serde::Deserialize;
use sha2::{Digest, Sha256};

#[path = "src/authored_dialogue/pages.rs"]
mod pages;

#[path = "build/cast_sources.rs"]
mod cast_sources;

#[path = "src/cast_pixels.rs"]
#[expect(dead_code, reason = "only portrait decoding is needed at build time")]
mod cast_pixels;

#[derive(Deserialize)]
struct Portrait {
    id: String,
    palette_rgb555: [u16; 4],
    battle_rows: Vec<String>,
}

impl Portrait {
    fn fingerprint(&self) -> Result<[u8; 32]> {
        let palette = cast_sources::palette_rgba(self.palette_rgb555);
        let mut hash = Sha256::new();
        for color in palette {
            hash.update(&color[..3]);
        }
        ensure!(
            self.battle_rows.len() == 56,
            "invalid height for {}",
            self.id
        );
        for row in &self.battle_rows {
            ensure!(row.len() == 56, "invalid width for {}", self.id);
            for ink in row.bytes() {
                let index = match ink {
                    b'.' => 0,
                    b'1'..=b'3' => usize::from(ink - b'0'),
                    _ => anyhow::bail!("invalid ink in {}", self.id),
                };
                hash.update(palette[index]);
            }
        }
        Ok(hash.finalize().into())
    }
}

fn main() -> Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build/cast_sources.rs");
    println!("cargo:rerun-if-changed=src/cast_pixels.rs");
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?).join("../..");
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    let story_path = root.join("planning/minnesota/story.json");
    println!("cargo:rerun-if-changed={}", story_path.display());
    println!("cargo:rerun-if-changed=src/authored_dialogue/pages.rs");
    let story: serde_json::Value = serde_json::from_slice(&fs::read(story_path)?)?;
    let mut cabin = story["cabin_challenge"]["MnRyansHouse"].clone();
    cabin["MN_RYANText"] =
        story["dialogue_overhaul"]["texts"]["MnRyansHouse"]["MN_RYANText"].clone();
    let guest = "MN_SMALL_INTERIOR_RYAN_CABIN_GUESTInteriorText";
    let adena = serde_json::json!({
        (guest): story["dialogue_overhaul"]["texts"]["MnRyansHouse"][guest]
    });
    let residents = root.join("planning/minnesota/revisions/ryans-cabin-timber-v01/residents.json");
    println!("cargo:rerun-if-changed={}", residents.display());
    let art: serde_json::Value = serde_json::from_slice(&fs::read(residents)?)?;
    fs::write(out.join("adena.json"), serde_json::to_vec(&art["adena"])?)?;
    // The mill clinic is added at runtime, after the pack dialogue pass.
    let mill = story["mill_clinic_dialogue"]["MnMinneapolisMillPokecenter1F"].clone();
    let mut league = story["league_lobby_dialogue"]["MnLeagueLobby"].clone();
    league["MnElyPrepareOutsideText"] =
        story["voices"]["dialogue"]["MnLeagueLobby"]["MnElyPrepareOutsideText"].clone();
    for (file, room) in [
        ("ryan.json", cabin),
        ("adena_text.json", adena),
        ("mill_clinic.json", mill),
        ("stillroot.json", story["stillroot_grove"].clone()),
        ("mankato_valley.json", story["mankato_valley_dialogue"].clone()),
        ("neighborhood_homes.json", story["neighborhood_home_dialogue"].clone()),
        ("league_lobby.json", league),
        ("boundary_landing.json", story["boundary_landing"].clone()),
        ("duluth.json", story["duluth_neighborhoods"].clone()),
        ("duluth_visits.json", story["duluth_landmarks"].clone()),
        ("st_cloud.json", story["st_cloud_neighborhoods"].clone()),
        ("town_neighbors.json", story["town_neighbors"].clone()),
        ("rescue_dialogue.json", story["rescue_dialogue"].clone()),
        ("ice_broadcast.json", story["ice_broadcast"].clone()),
        ("brainerd.json", story["brainerd_neighborhood"].clone()),
    ] {
        let lines: BTreeMap<String, Vec<pages::AuthoredDialoguePage>> =
            serde_json::from_value(room)?;
        let dialogue = lines
            .into_iter()
            .map(|(label, text)| Ok((label, pages::compile(&text)?)))
            .collect::<Result<BTreeMap<_, _>>>()?;
        fs::write(out.join(file), serde_json::to_vec(&dialogue)?)?;
    }
    // Only replace the exact telephone script inherited from Trails. A newer
    // edition or a custom pack can supply its own ending to the rescue.
    let clinic = |section: &str| {
        let text = story[section]["MnRochesterPokecenter1F"]["MnLifeCutText"].clone();
        let pages: Vec<pages::AuthoredDialoguePage> = serde_json::from_value(text)?;
        pages::compile(&pages)
    };
    let rescue = [
        clinic("trail_ice_dialogue")?,
        clinic("clinic_rescue_dialogue")?,
    ];
    fs::write(out.join("clinic.json"), serde_json::to_vec(&rescue)?)?;
    // Lines are authored as native pages. Validate them at build time.
    let talk = root.join("planning/minnesota/talk.json");
    println!("cargo:rerun-if-changed={}", talk.display());
    type Edits = BTreeMap<String, (String, Vec<pages::AuthoredDialoguePage>)>;
    let mut rooms: BTreeMap<String, Edits> = serde_json::from_slice(&fs::read(talk)?)?;
    let regional: BTreeMap<String, Edits> =
        serde_json::from_value(story["regional_talk"].clone())?;
    for (map, edits) in regional {
        let room = rooms.entry(map.clone()).or_default();
        for (label, edit) in edits {
            ensure!(
                room.insert(label, edit).is_none(),
                "duplicate regional dialogue in {map}"
            );
        }
    }
    type Invitations = BTreeMap<String, Vec<pages::AuthoredDialoguePage>>;
    let invitations: BTreeMap<String, Invitations> =
        serde_json::from_value(story["city_invitations"].clone())?;
    let mut greetings = BTreeSet::new();
    let mut questions = BTreeMap::new();
    for (map, entries) in invitations {
        let mut room = BTreeMap::new();
        for (id, pages) in entries {
            let words = pages
                .iter()
                .flat_map(|page| &page.lines)
                .flat_map(|line| line.split_ascii_whitespace())
                .map(str::to_ascii_lowercase)
                .collect::<Vec<_>>();
            ensure!(greetings.insert(words), "duplicate city greeting for {map}/{id}");
            room.insert(id, pages::compile(&pages)?);
        }
        questions.insert(map, room);
    }
    fs::write(out.join("route_recruits.json"), serde_json::to_vec(&story["route_recruits"])?)?;
    fs::write(out.join("city_invitations.json"), serde_json::to_vec(&questions)?)?;
    let compile_talk = |name: &str, rooms: BTreeMap<String, Edits>| -> Result<()> {
        let mut compiled = BTreeMap::new();
        for (map, changes) in rooms {
            let mut scripts = BTreeMap::new();
            for (label, (original, pages)) in changes {
                scripts.insert(label, (original, pages::compile(&pages)?));
            }
            compiled.insert(map, scripts);
        }
        fs::write(out.join(name), serde_json::to_vec(&compiled)?)?;
        Ok(())
    };
    compile_talk("talk.json", rooms)?;
    compile_talk(
        "boundary_directions.json",
        serde_json::from_value(story["boundary_directions"].clone())?,
    )?;
    compile_talk("fair_gate.json", serde_json::from_value(story["fair_gate_dialogue"].clone())?)?;
    let npcs = root.join("planning/minnesota/npcs");
    let mut portraits = BTreeMap::new();
    for path in cast_sources::originals(&root)? {
        let old: Portrait = cast_sources::read(&path)?;
        // Tamarack has her own revision history, including retired color sheets.
        if old.id == "mn_prof_tamarack" {
            continue;
        }
        let id = old
            .id
            .replace("mn_city_cyclist_", "mn_portrait_city_cyclist_");
        let indexed: Portrait =
            cast_sources::read(&npcs.join(format!("northstar-v01/cast/{id}.json")))?;
        ensure!(indexed.id == id, "unexpected portrait for {id}");
        let hashes = vec![old.fingerprint()?, indexed.fingerprint()?];
        ensure!(portraits.insert(id, hashes).is_none(), "duplicate portrait");
    }
    // Josie joined after Cast, with only one native bank and a transparent
    // companion made from the same three visible inks.
    let friend: Portrait =
        cast_sources::read(&npcs.join(
            "regional-trainers-v01/field-repairs/11-trail-photographer/native-pixels-v2.json",
        ))?;
    let hash = friend.fingerprint()?;
    portraits.insert(friend.id, vec![hash]);

    let updated = npcs.join("northstar-v03/portraits");
    println!("cargo:rerun-if-changed={}", updated.display());
    let mut source = String::from("&[\n");
    for (id, hashes) in portraits {
        let file = format!("{id}.json");
        let previous = npcs.join("northstar-v02/portraits").join(&file);
        let current = updated.join(&file);
        // Only the latest drawing is bundled. Preserve the exact RGBA
        // fingerprint of the superseded color sheet for existing packs.
        let mut color_hash: Option<[u8; 32]> = None;
        let path = if current.is_file() {
            if previous.is_file() {
                println!("cargo:rerun-if-changed={}", previous.display());
                let pixels = cast_pixels::portrait(&id, &fs::read(previous)?)?;
                color_hash = Some(Sha256::digest(pixels.as_flattened()).into());
            }
            current
        } else {
            previous
        };
        println!("cargo:rerun-if-changed={}", path.display());
        cast_pixels::portrait(&id, &fs::read(&path)?)?;
        source.push_str(&format!(
            "Revision {{ id: {id:?}, hashes: &{hashes:?}, color_hash: {color_hash:?}, art: include_bytes!({path:?}) }},\n"
        ));
    }
    source.push_str("]\n");
    fs::write(out.join("trainer_portraits.rs"), source)?;
    Ok(())
}
