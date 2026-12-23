//! Build and verify paired Northstar editions without replacing an existing pack.

use std::path::PathBuf;
use std::process::Command;

use anyhow::{Result, ensure};

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let mut paths = args.as_slice();
    let build = match paths.first().and_then(|flag| flag.to_str()) {
        Some("--shores") => {
            paths = &paths[1..];
            crystal_assets::build_northstar_shores
        }
        Some("--headwaters") => {
            paths = &paths[1..];
            crystal_assets::build_northstar_headwaters
        }
        Some("--voucher") => {
            paths = &paths[1..];
            crystal_assets::build_northstar_voucher
        }
        Some("--trails") => {
            paths = &paths[1..];
            crystal_assets::build_northstar_trails
        }
        Some("--lakecountry") => {
            paths = &paths[1..];
            crystal_assets::build_lakecountry_revision
        }
        Some("--polish") => {
            paths = &paths[1..];
            crystal_assets::build_northstar_polish
        }
        Some("--beacon") => {
            paths = &paths[1..];
            crystal_assets::build_northstar_beacon
        }
        Some("--current") => {
            paths = &paths[1..];
            crystal_assets::build_northstar_current
        }
        Some("--halls") => {
            paths = &paths[1..];
            crystal_assets::build_northstar_halls
        }
        Some("--lifeline") => {
            paths = &paths[1..];
            crystal_assets::build_northstar_lifeline
        }
        Some("--voices") => {
            paths = &paths[1..];
            crystal_assets::build_northstar_voices
        }
        Some("--early-routes") => {
            paths = &paths[1..];
            crystal_assets::build_northstar_early_routes
        }
        Some("--route-one") => {
            paths = &paths[1..];
            crystal_assets::build_northstar_route_one
        }
        Some("--field-notes") => {
            paths = &paths[1..];
            crystal_assets::build_northstar_field_notes
        }
        Some("--visits") => {
            paths = &paths[1..];
            crystal_assets::build_northstar_dialogue_visits
        }
        Some("--encounters") => {
            paths = &paths[1..];
            crystal_assets::build_northstar_encounters
        }
        _ => crystal_assets::build_northstar_dialogue_revision,
    };
    let [raw_parent, hosted_parent, raw, hosted] = paths else {
        anyhow::bail!(
            "usage: pack_northstar_dialogue_revision [--shores|--headwaters|--voucher|--trails|--lakecountry|--polish|--beacon|--current|--visits|--encounters|--field-notes|--voices|--lifeline|--halls|--route-one|--early-routes] RAW_PARENT HOSTED_PARENT RAW_OUTPUT HOSTED_OUTPUT"
        );
    };
    ensure!(raw != hosted, "separate output paths required");
    for output in [raw, hosted] {
        ensure!(
            !output.try_exists()?
                && Command::new("git")
                    .args(["check-ignore", "--quiet", "--"])
                    .arg(output)
                    .status()?
                    .success(),
            "choose a fresh ignored pack output for {}",
            output.display()
        );
    }
    let editions = build(
        &crystal_assets::read_loaded_verified_compiled_game_pack(raw_parent)?,
        &crystal_assets::read_loaded_verified_compiled_game_pack(hosted_parent)?,
    )?;
    for (pack, output) in editions.into_iter().zip([raw, hosted]) {
        ensure!(!output.try_exists()?, "file exists at {}", output.display());
        pack.write_preserving_storage(output)?;
        let readback = crystal_assets::read_verified_compiled_game_pack(output)?;
        ensure!(
            readback == pack,
            "readback differs for {}",
            output.display()
        );
        println!("{} {}", output.display(), readback.identity()?.content_hash);
    }
    Ok(())
}
