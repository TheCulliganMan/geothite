//! Prepare Minnesota portrait identities and dialogue for the runtime.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

#[path = "src/authored_dialogue/pages.rs"]
mod pages;

#[path = "build/cast_sources.rs"]
mod cast_sources;

#[path = "build/scenery.rs"]
mod scenery;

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

// A player can open the first letter or receive Mom's reply at any station.
// Give the pack builder and existing Basin packs the same pages for each box.
fn prepare_postcards(story: &Value, characters: &mut Value, out: &Path) -> Result<()> {
    let post = &story["last_post"];
    let shared = post["shared"].as_object().context("Last Post letters")?;
    let cards = post["cards"].as_object().context("Last Post stations")?;
    let mut voices = story["voices"].clone();
    for (id, card) in cards {
        let map = card["map"].as_str().context("Last Post station map")?;
        let prefix = format!("MnLastPost{id}");
        let mut lines = shared.clone();
        for key in ["Question", "Hint", "Card"] {
            lines.insert(key.to_owned(), card[key].clone());
        }
        for (next, other) in cards {
            if next != id {
                lines.insert(format!("Missing{next}"), other["Missing"].clone());
            }
        }
        for (suffix, pages) in lines {
            let label = format!("{prefix}{suffix}Text");
            voices["dialogue"][map][&label] = pages.clone();
            characters[map][label] = pages;
        }
        // Voices adds this extra page before the native menu. Its script
        // already exists in Basin, where only the text needs replacing.
        voices["cards"][map] = card["AskStory"].clone();
        characters[map][format!("{prefix}AskStoryText")] = card["AskStory"].clone();
    }
    fs::write(out.join("voices.json"), serde_json::to_vec(&voices)?)?;
    Ok(())
}

// Keep the helper's name in the old pack's own text_ram instruction.
// Basin skips the mine's partner menu, but a returning trainer can still
// have a ladder rescue on their save. Rope thank-yous use regional_talk.
fn prepare_partners(story: &Value, characters: &mut Value) -> Result<()> {
    for map in [
        "MnMinneapolisDispatchOffice",
        "MnLakeItasca",
        "MnBoundaryIntake",
        "MnLeagueHallOfFame",
    ] {
        let entries = story["beacon_dialogue"][map].as_object().context("partner dialogue")?;
        for (label, pages) in entries {
            if label.starts_with("MnAssist")
                || matches!(
                    label.as_str(),
                    "MnCrewLadderText" | "MnHonorCellText" | "MnHonorBankText" | "MnHonorLadderText"
                )
            {
                ensure!(characters[map].get(label).is_none(), "duplicate helper {label}");
                characters[map][label] = pages.clone();
            }
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build/cast_sources.rs");
    println!("cargo:rerun-if-changed=src/cast_pixels.rs");
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?).join("../..");
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    println!("cargo:rerun-if-changed=build/scenery.rs");
    scenery::prepare(&root, &out)?;
    let story_path = root.join("planning/minnesota/story.json");
    println!("cargo:rerun-if-changed={}", story_path.display());
    println!("cargo:rerun-if-changed=src/authored_dialogue/pages.rs");
    let story: serde_json::Value = serde_json::from_slice(&fs::read(story_path)?)?;
    // The Basin scenes and the opening share native page boundaries. Keep
    // the rest of the story source out of the runtime dialogue table.
    let mut characters = story["character_dialogue"].clone();
    // These two clues are baked into the Gallery by different pack revisions.
    // Refresh the active archive from the same pages as a new pack.
    let gallery = "MnDriftlessLampGallery";
    characters[gallery]["MnLampEastShelfText"] =
        story["beacon_dialogue"][gallery]["MnLampEastShelfText"].clone();
    characters[gallery]["MnLampCacheBagFullText"] =
        story["voices"]["dialogue"][gallery]["MnLampCacheBagFullText"].clone();
    prepare_postcards(&story, &mut characters, &out)?;
    prepare_partners(&story, &mut characters)?;
    let returns = story["postgame_starter_dialogue"]
        .as_object()
        .context("return visits to the field stations")?;
    for (map, labels) in returns {
        for (label, pages) in labels.as_object().context("research offers")? {
            ensure!(characters[map].get(label).is_none(), "duplicate offer {label}");
            characters[map][label] = pages.clone();
        }
    }
    let characters: BTreeMap<String, BTreeMap<String, Vec<pages::AuthoredDialoguePage>>> =
        serde_json::from_value(characters)?;
    let mut dialogue = BTreeMap::new();
    for (map, entries) in characters {
        let mut room = BTreeMap::new();
        for (label, lines) in entries {
            let text = pages::compile(&lines).with_context(|| format!("{map}/{label}"))?;
            room.insert(label, text);
        }
        dialogue.insert(map, room);
    }
    fs::write(out.join("character_dialogue.json"), serde_json::to_vec(&dialogue)?)?;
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
    // The three-stop Detroit survey reuses its pack-authoring pages on
    // existing maps. Only the four directions are refreshed at runtime.
    let mut scenes = story["scene_dialogue"].clone();
    // Existing packs use these street signs and a separate fair introduction.
    for (map, label) in [
        ("MnStateFairgrounds", "MnFairCareHostText"),
        ("MnMinneapolis", "MN_MP_SUPPLYCOOP_SIGNText"),
        ("MnRochester", "MnRCClinicSignText"),
        ("MnWinona", "MnWClinicSignText"),
    ] {
        scenes[label] = story["dialogue_overhaul"]["texts"][map][label].clone();
    }
    // Keep each road recruit's lines beside its team. Pairs of lines are
    // explicit pages, just as in the angler, ranger and miner encounters.
    let mut recruits = story["route_recruits"].clone();
    for row in recruits.as_array_mut().context("road recruits")? {
        let row = row.as_object_mut().context("road recruit")?;
        for (field, suffix) in [
            ("seen", "Seen"),
            ("won", "Won"),
            ("lost", "Lost"),
            ("after", "ReturnText"),
        ] {
            let id = row["id"].as_str().context("road trainer id")?;
            let label = format!("{id}{suffix}");
            ensure!(scenes.get(&label).is_none(), "duplicate trainer text {label}");
            let lines: Vec<String> = serde_json::from_value(
                row.remove(field).with_context(|| format!("missing {label}"))?,
            )?;
            scenes[label] = serde_json::to_value(lines.chunks(2).collect::<Vec<_>>())?;
        }
    }
    for label in [
        "MnDetroitNotesMissingText",
        "MnDetroitPineNoteText",
        "MnDetroitWetlandNoteText",
        "MnDetroitPrairieNoteText",
    ] {
        ensure!(scenes.get(label).is_none(), "duplicate Detroit cue {label}");
        scenes[label] =
            story["dialogue_overhaul"]["texts"]["MnDetroitLakesRangerCabin"][label].clone();
    }
    for (file, room) in [
        ("ryan.json", cabin),
        ("adena_text.json", adena),
        ("mill_clinic.json", mill),
        ("stillroot.json", story["stillroot_grove"].clone()),
        ("mankato_valley.json", story["mankato_valley_dialogue"].clone()),
        ("neighborhood_homes.json", story["neighborhood_home_dialogue"].clone()),
        ("workshops.json", story["workshop_dialogue"].clone()),
        ("league_lobby.json", league),
        ("boundary_landing.json", story["boundary_landing"].clone()),
        ("duluth.json", story["duluth_neighborhoods"].clone()),
        ("duluth_visits.json", story["duluth_landmarks"].clone()),
        ("st_cloud.json", story["st_cloud_neighborhoods"].clone()),
        ("town_neighbors.json", story["town_neighbors"].clone()),
        ("rescue_dialogue.json", story["rescue_dialogue"].clone()),
        ("ice_broadcast.json", story["ice_broadcast"].clone()),
        ("scene_dialogue.json", scenes),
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
    type Edits = BTreeMap<String, (String, Vec<pages::AuthoredDialoguePage>)>;
    let mut rooms: BTreeMap<String, Edits> =
        serde_json::from_value(story["regional_talk"].clone())?;
    // Existing packs contain flattened scripts. Retain their exact source
    // fingerprints, but compile the replacement from the current authoring
    // pages on every change. A rumor can append a clue to a shared greeting.
    type Inherited = BTreeMap<String, (String, Vec<String>)>;
    let inherited: BTreeMap<String, Inherited> =
        serde_json::from_value(story["inherited_talk"].clone())?;
    for (map, labels) in inherited {
        let room = rooms.entry(map.clone()).or_default();
        for (label, (original, paths)) in labels {
            let mut lines = Vec::new();
            for path in paths {
                let source = story.pointer(&path)
                    .with_context(|| format!("missing dialogue for {map}/{label} at {path}"))?;
                let pages: Vec<pages::AuthoredDialoguePage> =
                    serde_json::from_value(source.clone())?;
                lines.extend(pages);
            }
            ensure!(
                room.insert(label.clone(), (original, lines)).is_none(),
                "duplicate inherited dialogue in {map}/{label}"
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
    fs::write(out.join("route_recruits.json"), serde_json::to_vec(&recruits)?)?;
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
    // Lena joined after Cast, with only one native bank and a transparent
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
    // Only embed the corrected battle grids. The native and walking banks
    // already live in the pack, and their masks and palettes are unchanged.
    let path = npcs.join("route-variety-v1/wardrobes.json");
    println!("cargo:rerun-if-changed={}", path.display());
    let wardrobes: Vec<Value> = serde_json::from_slice(&fs::read(path)?)?;
    let mut colors = String::from("&[\n");
    for wardrobe in wardrobes {
        let Some(hash) = wardrobe["previous_portrait_sha256"].as_str() else {
            continue;
        };
        let id = wardrobe["id"].as_str().context("wardrobe portrait id")?;
        let art = serde_json::to_string(&wardrobe["portrait"])?;
        cast_pixels::portrait(id, art.as_bytes())?;
        colors.push_str(&format!("({id:?}, {hash:?}, {art:?}),\n"));
    }
    colors.push_str("]\n");
    fs::write(out.join("wardrobe_colors.rs"), colors)?;
    Ok(())
}
