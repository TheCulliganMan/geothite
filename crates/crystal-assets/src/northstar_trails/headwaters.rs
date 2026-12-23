//! Street and trail changes on the Voucher maps, with the original walking
//! squares, event positions and map connections retained for returning players.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};

use super::{Access, Stroke, layout, revision};
use crate::minnesota_runtime_policy::POSTGAME_STARTERS;
use crate::northstar_echoes_art::boundary_shore;
use crate::{
    CompiledGamePack, LoadedCompiledGamePack, authored_town_publication, northstar_friend,
    northstar_journey_revision, northstar_postgame_starters,
};

const MAPS: &str = include_str!("../../../../planning/minnesota/routes/headwaters-v01.json");

/// Builds standard and hosted Headwaters packs with postgame starter access.
///
/// # Errors
/// Rejects unexpected Voucher parents, changed terrain or event scripts,
/// inaccessible discoveries and differences between the two editions.
pub fn build_northstar_headwaters(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        northstar_friend::VOUCHER_PAIR,
        38,
        northstar_friend::HEADWATERS,
        install,
    )
}

fn install(pack: &mut CompiledGamePack) -> Result<()> {
    ensure!(
        pack.data
            .story_event_script_constants
            .global
            .insert(POSTGAME_STARTERS.into(), 1)
            .is_none(),
        "starter access already installed"
    );
    northstar_postgame_starters::install(pack)?;
    let plans: BTreeMap<String, Vec<Stroke>> = serde_json::from_str(MAPS)?;
    for (name, strokes) in plans {
        let mut map = pack.data.maps.get(&name).with_context(|| name.clone())?.clone();
        let access = match name.as_str() {
            "MnRochester" | "MnMankato" | "MnEly" => Access::Ponds,
            _ => Access::Land,
        };
        map.blocks = layout(pack, &map, &strokes, access)
            .with_context(|| format!("Headwaters terrain in {name}"))?;
        match name.as_str() {
            "MnRochester" => revision::discovery(
                pack,
                &mut map,
                "ROCHESTER_CLOCK",
                "POTION",
                [39, 18],
                [10, 26],
                [11, 26],
            )?,
            "MnEly" => revision::discovery(
                pack,
                &mut map,
                "ELY_POOL",
                "REVIVE",
                [24, 0],
                [10, 6],
                [11, 6],
            )?,
            _ => {}
        }
        authored_town_publication::replace(pack, map)?;
    }
    Ok(())
}

/// Build both coastal editions from the published Headwaters pair.
///
/// # Errors
/// Rejects stale parents, incompatible shore geometry and hosted overlay drift.
pub fn build_northstar_shores(
    standard: &LoadedCompiledGamePack,
    hosted: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        standard,
        hosted,
        northstar_friend::HEADWATERS_PAIR,
        39,
        northstar_friend::SHORES,
        install_headwaters_shores,
    )
}

/// Apply the coastal revision to an installed Headwaters parent before deriving
/// its new identity. Keep the original parent reproducible for save migration.
///
/// # Errors
/// Rejects a changed lodge footprint, an incompatible donor bank or changed
/// channel geometry. Apply once to a fresh working copy of each parent.
fn install_headwaters_shores(pack: &mut CompiledGamePack) -> Result<()> {
    crate::install_marais_coast(pack)?;
    boundary_shore::restore_channels(pack)
}
