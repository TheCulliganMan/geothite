//! Extend the existing Route 18 lake south while retaining its northern map coordinates.
use anyhow::{Context, Result, ensure};
use crystal_core::map::BackgroundEvent;

use crate::grand_marais_modpack::authoring;
use crate::trainer_portrait_overrides::TrainerPortraitOverride;
use crate::{
    CompiledGamePack, LoadedCompiledGamePack, TRAINER_PORTRAIT_OVERRIDES_PATH,
    TrainerPortraitOverrides, authored_city_expansion_events, authored_town_publication,
    minnesota_native_npc, minnesota_trainers, northstar_journey_revision,
};

const MANIFEST: &str = "northstar-mille-lacs-basin-v1";
const WIDTH: usize = 40;
const OLD_HEIGHT: usize = 24;
const WEST: &str = "MnR18C00R00";
const EAST: &str = "MnR18C01R00";
const BASIN: &str =
    include_str!("../../../planning/minnesota/revisions/mille-lacs-basin/basin.txt");
const TRAINERS: &str =
    include_str!("../../../planning/minnesota/revisions/mille-lacs-basin/trainers.json");

/// Compose the expanded lake and optional anglers and swimmers into the 2305 editions.
///
/// The two Route 18 maps retain their identities, coordinate origins and east-west
/// connections. Former south buoys open into the new basin. The edition pair carries
/// forward saves from both Shores packs and their supported predecessors.
///
/// # Errors
///
/// Returns an error for mismatching Shores parents, occupied identities, incompatible
/// terrain or trainer art, or an invalid resulting pack.
pub fn build_mille_lacs_basin(
    raw: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        raw,
        hosted,
        [
            (
                "5c58497628cb82855a57bfa0b4003b95b102e864a32cb6d7290b8b129f0e95cd",
                "e8ff000c6027871d300343752d7016b10a98a0fce1e0a01079364e1c6562d8dd",
            ),
            (
                "c8b25ff92c9a7951c4d7f81deeb2d0a310dc2b997781b17bd09cd5646080dac0",
                "e2615e4cb2c9645031129f28627afe0b1ea2a4d501b29f696797e854e5af7f6a",
            ),
        ],
        40,
        MANIFEST,
        install,
    )
}

fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let shore: Vec<_> = BASIN.lines().map(str::as_bytes).collect();
    ensure!(
        shore.len() == 20 && shore.iter().all(|row| row.len() == WIDTH),
        "Mille Lacs basin dimensions"
    );
    let blocks = basin_blocks(&shore)?;
    for (name, start, width) in [(WEST, 0, 32), (EAST, 32, 8)] {
        let mut room = pack
            .data
            .maps
            .get(name)
            .with_context(|| name.to_owned())?
            .clone();
        ensure!(
            usize::from(room.attributes.width) == width
                && usize::from(room.attributes.height) == OLD_HEIGHT
                && room.attributes.tileset_name == "mn_r18_shore",
            "unexpected Route 18 footprint"
        );
        let old_edge = &mut room.blocks[(OLD_HEIGHT - 1) * width..];
        for (x, cell) in old_edge.iter_mut().enumerate() {
            let global_x = start + x;
            *cell = match (global_x, *cell) {
                (0, 0x38) => 0x34,
                (39, 0x3a) => 0x36,
                (1..=38, 0x39) => 0x35,
                _ => anyhow::bail!("unexpected old lake limit at {global_x}"),
            };
        }
        for row in blocks.chunks_exact(WIDTH) {
            room.blocks.extend_from_slice(&row[start..start + width]);
        }
        room.attributes.height += u16::try_from(shore.len())?;
        if name == WEST {
            const CACHE: &str = "MnMilleLacsNetBall";
            const FLAG: &str = "EVENT_MN_HIDDEN_MILLE_LACS_BASIN_NET_BALL";
            let [x, y] = [32, 66];
            authored_city_expansion_events::flags(pack, &[FLAG.to_owned()])?;
            room.events.bg_events.push(BackgroundEvent {
                x,
                y,
                event_type: "BGEVENT_ITEM".into(),
                script: CACHE.into(),
            });
            room.scripts.insert(
                CACHE.into(),
                serde_json::json!([authoring::command("hiddenitem", &["NET_BALL", FLAG])]),
            );
            room.script_field_pickups =
                crate::parse_script_field_pickups(name, &room.scripts, &room.objects)?;
            authoring::refresh_event_section(&mut room);
        }
        authored_town_publication::replace(pack, room)?;
    }

    install_field_art(pack)?;
    pack.identity = crate::derive_compiled_game_pack_identity_from_manifest(
        pack.format_version,
        &pack.data,
        &pack.audio_manifest,
        &pack.runtime_files,
        &pack.report,
    )?;
    *pack = minnesota_trainers::build_trainers(
        pack,
        TRAINERS,
        MANIFEST,
        pack.data.minnesota_trainer_scaling,
    )?;
    // The edition composer appends the manifest before adding hosted overlays.
    ensure!(
        pack.report.manifests.pop().as_deref() == Some(MANIFEST),
        "expected lake trainer manifest"
    );
    bind_portraits(pack)
}

fn basin_blocks(shore: &[&[u8]]) -> Result<Vec<u16>> {
    let last = shore.len() - 1;
    let mut result = Vec::with_capacity(shore.len() * WIDTH);
    for (y, row) in shore.iter().enumerate() {
        for (x, symbol) in row.iter().copied().enumerate() {
            let block = match symbol {
                b's' => 0x01,
                b'g' => 0x02,
                b'f' => 0x04,
                b't' => 0xc5,
                b'p' => 0x88,
                b'~' => {
                    let north = y > 0 && shore[y - 1][x] != b'~';
                    let west = x > 0 && row[x - 1] != b'~';
                    let east = x < WIDTH - 1 && row[x + 1] != b'~';
                    match (north, west, east) {
                        (true, true, _) => 0x54,
                        (true, false, true) => 0x55,
                        (true, false, false) => 0x76,
                        (false, true, _) => 0x58,
                        (false, false, true) => 0x59,
                        (false, false, false) => 0x35,
                    }
                }
                _ => anyhow::bail!("invalid lake terrain at {x},{y}"),
            };
            ensure!(
                (x > 0 && x < WIDTH - 1 && y < last) || symbol == b't',
                "lake must be enclosed in wooded banks"
            );
            result.push(block);
        }
    }
    Ok(result)
}

fn install_field_art(pack: &mut CompiledGamePack) -> Result<()> {
    for (stem, source) in [
        (
            "mn_portrait_fisher",
            include_str!(
                "../../../planning/minnesota/npcs/northstar-v01/cast/mn_portrait_fisher.json"
            ),
        ),
        (
            "mn_portrait_swimmer_f",
            include_str!(
                "../../../planning/minnesota/npcs/northstar-v01/cast/mn_portrait_swimmer_f.json"
            ),
        ),
    ] {
        for (path, bytes) in minnesota_native_npc::compile(source, None)? {
            if path.starts_with("gfx/sprites/") {
                pack.runtime_files.entry(path).or_insert(bytes);
            }
        }
        pack.data
            .sprite_palette_defaults
            .entry(format!("SPRITE_{}", stem.to_ascii_uppercase()))
            .or_insert(0);
    }
    Ok(())
}

fn bind_portraits(pack: &mut CompiledGamePack) -> Result<()> {
    let mut bindings =
        TrainerPortraitOverrides::from_runtime_files(&pack.runtime_files, &pack.data.trainers)?;
    for (id, trainer) in &pack.data.trainers.trainers {
        if id.starts_with("MN_EXTRA_LAKE_") {
            let portrait = match trainer.trainer_class.as_str() {
                "FISHER" => "mn_portrait_fisher",
                "SWIMMERF" => "mn_portrait_swimmer_f",
                class => anyhow::bail!("unexpected lake class {class}"),
            };
            bindings.trainers.insert(
                id.clone(),
                TrainerPortraitOverride {
                    trainer_class: trainer.trainer_class.clone(),
                    portrait: portrait.into(),
                },
            );
        }
    }
    pack.runtime_files
        .insert(TRAINER_PORTRAIT_OVERRIDES_PATH.into(), bindings.to_json()?);
    Ok(())
}
