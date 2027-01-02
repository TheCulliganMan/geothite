//! Canonical static meshes stay raw JSON and articulated catalogs stay GLB in
//! Git. Only compiled artifacts are compressed; hierarchy and clips stay intact.
use flate2::{Compression, GzBuilder};
use sha2::{Digest, Sha256};
#[path = "src/model_storage/packing.rs"]
mod packing;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    env, fs,
    io::Write,
    path::{Path, PathBuf},
};

#[cfg(feature = "standalone-artwork")]
#[path = "src/npc_painting.rs"]
mod npc_painting;
#[cfg(feature = "standalone-artwork")]
#[path = "build/standalone_artwork.rs"]
mod standalone_artwork;

fn collect(directory: &Path, paths: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).expect("read model directory") {
        let entry = entry.expect("read model entry");
        let kind = entry.file_type().expect("read model type");
        assert!(!kind.is_symlink(), "model inputs cannot be symlinks");
        let path = entry.path();
        if kind.is_dir() {
            collect(&path, paths);
        } else if path
            .extension()
            .is_some_and(|ext| ext == "json" || ext == "glb")
        {
            paths.push(path);
        }
    }
}
fn write_changed(path: &Path, bytes: &[u8]) {
    if fs::read(path).ok().as_deref() != Some(bytes) {
        fs::create_dir_all(path.parent().expect("output parent")).expect("create output directory");
        fs::write(path, bytes).expect("write generated model");
    }
}

// Reserve one lazy rig slot per active species and pair it with its menu icon.
// The sculpt uses the installed pack's palette when the species first appears.
fn regional_species(out: &Path) {
    let roster: serde_json::Value =
        serde_json::from_str(include_str!("../../planning/minnesota/pokemon/roster.json"))
            .expect("Minnesota roster");
    let curation: serde_json::Value = serde_json::from_str(include_str!(
        "../../planning/minnesota/pokemon/roster-curation.json"
    ))
    .expect("Minnesota roster curation");
    let profiles: serde_json::Value = serde_json::from_str(include_str!(
        "../../planning/minnesota/pokemon/species-profiles.json"
    ))
    .expect("Minnesota species profiles");
    let mut icons = HashMap::new();
    for profile in profiles["species"].as_array().expect("regional profiles") {
        let id = profile["id"].as_str().expect("profile ID");
        icons.insert(id, &profile["menu_icon"]);
    }
    let excluded = |key: &str, id: &serde_json::Value| {
        curation[key]
            .as_array()
            .expect("curated exclusions")
            .iter()
            .any(|entry| entry["id"] == *id)
    };
    let mut entries = BTreeMap::new();
    for family in roster["families"].as_array().expect("regional families") {
        if excluded("retired_families", &family["id"]) {
            continue;
        }
        for member in family["members"].as_array().expect("family members") {
            if !excluded("removed_evolutions", &member["id"]) {
                let name = member["name"].as_str().expect("species name");
                assert!(name.bytes().all(|byte| byte.is_ascii_alphanumeric()));
                let id = member["id"].as_str().expect("species ID");
                let icon = icons
                    .get(id)
                    .and_then(|icon| icon.as_str())
                    .unwrap_or_else(|| panic!("missing menu icon for {name}"));
                assert!(icon.starts_with("ICON_"), "invalid menu icon for {name}");
                entries.insert(
                    (name.to_ascii_uppercase(), name.to_ascii_lowercase()),
                    icon.to_ascii_lowercase(),
                );
            }
        }
    }
    let (names, icons): (Vec<_>, Vec<_>) = entries.into_iter().unzip();
    assert_eq!(curation["active_species_count"], names.len());
    resident_palettes(out, &names);
    let mut figures = String::new();
    for (_, name) in &names {
        let file = format!("models/northstar_figures/{name}.glb");
        figures.push_str(&format!("crate::model_storage::include_model!({file:?}),\n"));
    }
    write_changed(
        &out.join("regional_species.rs"),
        format!(
            "const ROSTER: &[(&str, &str)] = &{names:?};\n\
             const MENU_ICONS: [&str; ROSTER.len()] = {icons:?};\n\
             #[cfg(not(target_arch = \"wasm32\"))]\n\
             static FIGURES: [crate::model_storage::Source<'static>; ROSTER.len()] = [\n{figures}];\n"
        )
        .as_bytes(),
    );
}

// The terrain worker receives no party or encounter artwork. Use the same
// authored pigments that supply the normal species bank for these exhibits.
fn resident_palettes(out: &Path, roster: &[(String, String)]) {
    let source: serde_json::Value = serde_json::from_str(include_str!(
        "../../planning/minnesota/pokemon/palettes.json"
    ))
    .expect("Minnesota species colors");
    let entries = source["pokemon"].as_object().expect("indexed palettes");
    let mut pigments = String::new();
    for name in [
        "Pikeling", "Jiglet", "Keypout", "Rillbow", "Pipboom", "Loobit", "Owletch", "Buttermuse",
        "Oatlet",
    ] {
        let token = name.to_ascii_lowercase();
        assert!(roster.iter().any(|(_, id)| id == &token), "retired {name}");
        let entry = entries.values().find(|e| e["name"] == name)
            .unwrap_or_else(|| panic!("missing palette for {name}"));
        let rgb5: [[u8; 3]; 4] = serde_json::from_value(entry["gbc_rgb5"].clone())
            .expect("four RGB5 colors");
        let rgb = rgb5.map(|row| row.map(|v| (v << 3) | (v >> 2)));
        pigments.push_str(&format!(
            "pub(super) const {}: (&str, [[u8; 3]; 4]) = ({token:?}, {rgb:?});\n",
            name.to_ascii_uppercase()
        ));
    }
    write_changed(&out.join("residents.rs"), pigments.as_bytes());
}

// Retain only source signatures. The map atlas always supplies the pixels.
// Equal 8px drawings in one palette share a glyph, in first-use order, just
// like Sheet::glyph in the pack author. The four glint letters have distinct
// phases, so the source characters uniquely identify the full animation.
fn gym_drawings(out: &Path) {
    let source = "../../planning/minnesota/gyms/spotlight.json";
    let halls = "../../planning/minnesota/gyms/halls.json";
    let panels = "../../planning/minnesota/gyms/interior-art.json";
    println!("cargo:rerun-if-changed={source}");
    println!("cargo:rerun-if-changed={halls}");
    println!("cargo:rerun-if-changed={panels}");
    let gallery: serde_json::Value =
        serde_json::from_slice(&fs::read(source).expect("Gym art")).expect("Gym motifs");
    let halls: serde_json::Value =
        serde_json::from_slice(&fs::read(halls).expect("Gym halls")).expect("Gym stations");
    let panels: serde_json::Value =
        serde_json::from_slice(&fs::read(panels).expect("Gym interiors")).expect("Gym panels");
    let mut replacements = Vec::new();
    let mut profiles = String::from("const COURSES: &[Course] = &[\n");
    // Original wall IDs at the three station locations, in physical order.
    for (slot, map, walls) in [
        (1, "MnRochesterGym", [0x08, 0x08, 0x18]),
        (2, "MnMankatoGym", [0x00, 0x0b, 0x0e]),
        (3, "MnMinneapolisGym", [0x07, 0x09, 0x10]),
        (4, "MnStPaulGym", [0x19, 0x0c, 0x0e]),
        (5, "MnStCloudGym", [0x09, 0x0a, 0x0e]),
        (6, "MnBrainerdGym", [0x20; 3]),
        (7, "MnBemidjiGym", [0x05; 3]),
        (8, "MnDuluthGym", [0x13, 0x06, 0x06]),
    ] {
        let room = &gallery["rooms"][map];
        let base = room["blocks"].as_object().expect("Gym blocks");
        let mut recipes: Vec<_> = (0..base.len())
            .map(|i| {
                base.get(&format!("{i:02x}"))
                    .expect("consecutive Gym blocks")
            })
            .collect();
        if slot != 6 {
            for placement in room["placements"].as_array().expect("Gym placements") {
                recipes.push(&placement["tiles"]);
                if let Some(signal) = placement.get("signal") {
                    recipes.push(&signal["lit"]);
                }
            }
        }
        let mut glyphs = HashMap::new();
        let mut blocks = Vec::new();
        for recipe in recipes {
            let mut tokens = recipe
                .as_str()
                .expect("Gym recipe")
                .split_ascii_whitespace();
            let block: [_; 4] = std::array::from_fn(|_| {
                let token = tokens.next().expect("Gym quadrant");
                let (name, palette) = token.split_once(':').expect("explicit Gym motif");
                let palette = palette.parse::<u8>().expect("Gym palette");
                let rows = &gallery["motifs"][name]["rows"];
                let mut ids = [0_u8; 4];
                for (part, id) in ids.iter_mut().enumerate() {
                    let x = part % 2 * 8;
                    let y = part / 2 * 8;
                    let pixels: [&str; 8] = std::array::from_fn(|dy| {
                        &rows[y + dy].as_str().expect("Gym scanline")[x..x + 8]
                    });
                    let next = glyphs.len();
                    *id = *glyphs
                        .entry((palette, pixels))
                        .or_insert_with(|| u8::try_from(next).expect("Gym glyph limit"));
                }
                (name, ids)
            });
            assert!(tokens.next().is_none(), "extra Gym quadrant");
            blocks.push(block);
        }
        // Brainerd keeps its original lake atlas. Its existing buildings,
        // water and beacons are handled by the Minnesota fixture renderer.
        let (bank, first_block, mut next) = if slot == 6 {
            ("mn_gym_6".to_owned(), 0x3c, 206_u8)
        } else {
            let next = u8::try_from(glyphs.len()).expect("Gym glyph limit");
            (format!("mn_gym_{slot}_spotlight"), 0, next)
        };
        for (i, name) in ["sun", "moon", "star"].into_iter().enumerate() {
            let point = &halls[map]["stations"][i];
            let x = point[0].as_u64().expect("station column");
            let y = point[1].as_u64().expect("station row");
            let quadrant = (y % 2 * 2 + x % 2) as usize;
            let mut block = if slot == 6 {
                // Only the two halves of shoreline wall 20 are reused.
                let upper = ("shore", [0, 1, 2, 3]);
                let lower = ("shore", [2, 3, 4, 5]);
                [upper, upper, lower, lower]
            } else {
                blocks[walls[i]]
            };
            // Each emblem reserves four fresh glyphs per palette. The
            // two variants differ only in the station's own quadrant.
            for _ in 0..2 {
                block[quadrant] = (name, [next, next + 1, next + 2, next + 3]);
                next = next.checked_add(4).expect("wall glyph limit");
                blocks.push(block);
            }
        }
        profiles.push_str(&format!(
            "Course {{ map: {map:?}, bank: {bank:?}, first_block: {first_block}, blocks: &{blocks:?} }},\n"
        ));
        // Panel drawings append after the wall marks. Match the complete
        // replacement quadrant just as strictly as the original signature.
        for panel in panels[map]["panels"].as_array().expect("room panels") {
            for (key, quadrants) in panel["targets"].as_object().expect("panel blocks") {
                let id = u16::from_str_radix(key, 16).expect("panel block id");
                for (offset, q) in quadrants.as_array().expect("quadrants").iter().enumerate() {
                    let q = q.as_u64().expect("quadrant") as usize;
                    let start = next + offset as u8 * 4;
                    replacements.push((map, id, q, [start, start + 1, start + 2, start + 3]));
                }
            }
            next = next
                .checked_add(4 * panel["inks"].as_array().expect("panel palettes").len() as u8)
                .expect("gym glyph budget");
        }
    }
    profiles.push_str("];\n");
    profiles.push_str(&format!(
        "const INTERIOR_PANELS: &[(&str, u16, usize, [u8; 4])] = &{replacements:?};\n"
    ));
    write_changed(&out.join("gym_drawings.rs"), profiles.as_bytes());
}
// A removed or renamed source must fail just like a clean build; an old Cargo
// output must never satisfy a now-invalid include_model! reference.
fn remove_obsolete(directory: &Path, expected: &HashSet<PathBuf>) {
    if !directory.exists() {
        return;
    }
    for entry in fs::read_dir(directory).expect("read generated model directory") {
        let entry = entry.expect("read generated model entry");
        let path = entry.path();
        let kind = entry.file_type().expect("generated model type");
        assert!(
            !kind.is_symlink(),
            "generated model outputs cannot be symlinks"
        );
        if kind.is_dir() {
            remove_obsolete(&path, expected);
        } else if !expected.contains(&path) {
            fs::remove_file(path).expect("remove obsolete generated model");
        }
    }
}
// Length-delimited input identity prevents stale independently cached worker
// artifacts from silently using another canonical catalog or CPU kernel.
fn hash_named(identity: &mut Sha256, name: &str, bytes: &[u8]) {
    identity.update((name.len() as u64).to_le_bytes());
    identity.update(name.as_bytes());
    identity.update((bytes.len() as u64).to_le_bytes());
    identity.update(bytes);
}
fn collect_rust(directory: &Path, paths: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).expect("read kernel directory") {
        let entry = entry.expect("read kernel entry");
        let kind = entry.file_type().expect("read kernel type");
        assert!(!kind.is_symlink(), "kernel inputs cannot be symlinks");
        let path = entry.path();
        if kind.is_dir() {
            collect_rust(&path, paths);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            paths.push(path);
        }
    }
}
fn finish_kernel_identity(root: &Path, out: &Path, mut identity: Sha256) {
    let workspace = root
        .parent()
        .and_then(Path::parent)
        .expect("workspace root");
    let mut paths = vec![
        root.join("build.rs"),
        root.join("Cargo.toml"),
        workspace.join("Cargo.toml"),
        workspace.join("Cargo.lock"),
        workspace.join("rust-toolchain.toml"),
        workspace.join("modpacks/voxel-view/profiles.json"),
        workspace.join("assets/terrain/painted-sandstone.png"),
        workspace.join("assets/terrain/painted-bedrock.png"),
        workspace.join("art/battles/arena-palettes.json"),
        workspace.join("planning/minnesota/pokemon/roster.json"),
        workspace.join("planning/minnesota/pokemon/roster-curation.json"),
        workspace.join("planning/minnesota/pokemon/palettes.json"),
        workspace.join("planning/minnesota/gyms/spotlight.json"),
        workspace.join("planning/minnesota/gyms/interior-art.json"),
        workspace.join("planning/minnesota/gyms/halls.json"),
    ];
    println!("cargo:rerun-if-changed={}", root.join("src").display());
    println!(
        "cargo:rerun-if-changed={}",
        workspace.join("crates/crystal-render-api/src").display()
    );
    collect_rust(&root.join("src"), &mut paths);
    collect_rust(&workspace.join("crates/crystal-render-api/src"), &mut paths);
    paths.sort();
    let mut observed = Vec::new();
    for path in paths {
        println!("cargo:rerun-if-changed={}", path.display());
        let before = fs::metadata(&path).expect("kernel input metadata");
        let bytes = fs::read(&path).expect("read kernel input");
        let after = fs::metadata(&path).expect("kernel input metadata after read");
        assert_eq!(
            (before.len(), before.modified().ok()),
            (after.len(), after.modified().ok()),
            "kernel input changed during identity capture; retry build"
        );
        let name = path
            .strip_prefix(workspace)
            .expect("kernel within workspace")
            .to_str()
            .expect("UTF-8 kernel path")
            .replace('\\', "/");
        hash_named(&mut identity, &name, &bytes);
        observed.push((path, after.len(), after.modified().ok()));
    }
    // Cargo/rustc do not provide a transaction over live source edits. Reject
    // edits observed during capture; final main/worker builds need one frozen
    // source snapshot, and runtime identity comparison rejects known mismatch.
    for (path, length, modified) in observed {
        let current = fs::metadata(path).expect("kernel input final metadata");
        assert_eq!(
            (length, modified),
            (current.len(), current.modified().ok()),
            "kernel snapshot changed during identity capture; retry build"
        );
    }
    for name in [
        "CARGO_CFG_TARGET_ARCH",
        "CARGO_CFG_TARGET_ENDIAN",
        "CARGO_CFG_TARGET_FEATURE",
        "CARGO_FEATURE_SCENERY_FULL_DETAIL",
    ] {
        println!("cargo:rerun-if-env-changed={name}");
        hash_named(
            &mut identity,
            name,
            env::var(name).unwrap_or_default().as_bytes(),
        );
    }
    let digest: [u8; 32] = identity.finalize().into();
    write_changed(
        &out.join("terrain_kernel_identity.rs"),
        format!("const TERRAIN_KERNEL_ID: [u8; 32] = {digest:?};\n").as_bytes(),
    );
}

fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = GzBuilder::new()
        .mtime(0)
        .operating_system(255)
        .write(Vec::new(), Compression::new(6));
    encoder.write_all(bytes).expect("compress build artifact");
    encoder.finish().expect("finish compression")
}

// Standalone scenery and character rigs use the same bounded decoder as
// the built-in models. Keep each asset independently addressable.
fn write_compressed_model(output: &Path, raw: &[u8]) -> [PathBuf; 2] {
    assert!(
        !raw.is_empty() && raw.len() <= 16 * 1024 * 1024,
        "invalid model size"
    );
    let gzip_path = PathBuf::from(format!("{}.gz", output.display()));
    let metadata_path = PathBuf::from(format!("{}.meta.json", output.display()));
    let identity = format!("{:x}", Sha256::digest(raw));
    let metadata_for = |payload: &[u8], reordered: bool| {
        serde_json::to_vec(&serde_json::json!({
            "storage": packing::FORMAT, "reordered": reordered,
            "bytes": raw.len(), "sha256": identity,
            "gzip_bytes": payload.len(), "gzip_sha256": format!("{:x}", Sha256::digest(payload))
        }))
        .expect("serialize generated identity")
    };
    // A terrain edit invalidates the kernel, not hundreds of untouched
    // models. Validate both inputs and compressed bytes before reuse.
    if let Ok(meta) = fs::read(&metadata_path)
        && let Ok(existing) = serde_json::from_slice::<serde_json::Value>(&meta)
        && let Some(reordered) = existing["reordered"].as_bool()
        && existing["sha256"].as_str() == Some(identity.as_str())
        && let Ok(payload) = fs::read(&gzip_path)
        && meta == metadata_for(&payload, reordered)
    {
        return [gzip_path, metadata_path];
    }
    let mut payload = gzip(raw);
    let mut reordered = false;
    if raw.starts_with(b"glTF") && env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("wasm32") {
        let mut planes = raw.to_vec();
        if packing::reorder(&mut planes, false) {
            let candidate = gzip(&planes);
            if candidate.len() < payload.len() {
                payload = candidate;
                reordered = true;
            }
        }
    }
    let metadata = metadata_for(&payload, reordered);
    write_changed(&gzip_path, &payload);
    write_changed(&metadata_path, &metadata);
    [gzip_path, metadata_path]
}

fn main() {
    println!("cargo:rerun-if-changed=src/model_storage/packing.rs");
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("crate root"));
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    #[cfg(feature = "standalone-artwork")]
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("wasm32") {
        standalone_artwork::compile(&root.join("../../assets/open-models"), &out);
    }
    regional_species(&out);
    gym_drawings(&out);
    println!("cargo:rerun-if-changed=models");
    let mut terrain_identity = env::var_os("CARGO_FEATURE_TERRAIN_WORKER").map(|_| {
        let mut identity = Sha256::new();
        identity.update(b"geothite-terrain-kernel-model-v1\0");
        identity
    });
    let mut paths = Vec::new();
    collect(&root.join("models"), &mut paths);
    paths.sort();
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        let native_figures = root.join("models/northstar_figures");
        paths.retain(|path| !path.starts_with(&native_figures));
    }
    let mut inventory = String::from(
        "const EMBEDDED_MODELS: &[(&str, crate::model_storage::Source<'static>)] = &[\n",
    );
    // Derive legacy rig bindings from the same canonical model inputs. Moving
    // a species to an authored GLB must not leave a stale JSON include behind.
    let mut legacy_rigs = String::from(
        "fn legacy_rig(species: &str) -> Option<&'static crate::species_rig::SpeciesRig> { match species {\n",
    );
    let mut expected_outputs = HashSet::new();
    for path in paths {
        println!("cargo:rerun-if-changed={}", path.display());
        let raw = fs::read(&path).expect("read raw model");
        if let Some(identity) = terrain_identity.as_mut() {
            let name = path
                .strip_prefix(&root)
                .expect("model within crate")
                .to_str()
                .expect("UTF-8 model path")
                .replace('\\', "/");
            hash_named(identity, &format!("canonical/{name}"), &raw);
        }
        if path.extension().is_some_and(|ext| ext == "glb") {
            assert!(raw.len() >= 20, "truncated canonical GLB");
            assert_eq!(&raw[..4], b"glTF", "canonical GLB magic");
            assert_eq!(
                u32::from_le_bytes(raw[4..8].try_into().unwrap()),
                2,
                "canonical GLB version"
            );
            assert_eq!(
                u32::from_le_bytes(raw[8..12].try_into().unwrap()) as usize,
                raw.len(),
                "canonical GLB length"
            );
        } else {
            let text = std::str::from_utf8(&raw).expect("UTF-8 model JSON");
            let json: serde_json::Value = serde_json::from_str(text).expect("raw model JSON");
            assert!(
                json.is_object() && json.get("storage").is_none(),
                "canonical JSON must be raw"
            );
        }
        let relative = path.strip_prefix(&root).expect("model within crate");
        let name = relative
            .to_str()
            .expect("UTF-8 model path")
            .replace('\\', "/");
        inventory.push_str(&format!(
            "({name:?}, crate::model_storage::include_model!({name:?})),\n"
        ));
        if let Some(species) = name
            .strip_prefix("models/battle_species/")
            .and_then(|name| name.strip_suffix(".mesh.json"))
        {
            assert!(
                species
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            );
            legacy_rigs.push_str(&format!(
                "{species:?} => {{ static RIG: OnceLock<crate::species_rig::SpeciesRig> = OnceLock::new(); Some(RIG.get_or_init(|| {{ let (mesh, anatomy) = parse_model(crate::model_storage::include_model!({name:?})).expect(\"valid named species mesh\"); crate::species_rig::motion::from_mesh({species:?}, mesh, anatomy) }})) }},\n"
            ));
        }
        expected_outputs.extend(write_compressed_model(&out.join(relative), &raw));
    }
    remove_obsolete(&out.join("models"), &expected_outputs);
    legacy_rigs.push_str("_ => None } }\n");
    write_changed(&out.join("legacy_species_rigs.rs"), legacy_rigs.as_bytes());
    inventory.push_str("];\n");
    write_changed(&out.join("model_inventory.rs"), inventory.as_bytes());
    if let Some(identity) = terrain_identity {
        finish_kernel_identity(&root, &out, identity);
    }
}
