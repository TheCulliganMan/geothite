//! Regional art, move programs and progression for the Keepsakes roster.

use anyhow::{Result, ensure};

use crate::{CompiledGamePack, LoadedCompiledGamePack};

const PARENTS: [(&str, &str); 2] = [
    (
        "f4b3bbc3b451154a7361fe32f3829b6025ae9d91541385c8fdbce4b34041c583",
        "c692079fe22b516afe71424914b11eaf518ccb6ed6107d2902d64cf7dd494640",
    ),
    (
        "7b236778d5c0a09d944e176475e6fbc6f5cd32564275bc52c091cb1edf903e72",
        "9fd25d570876ab444f53ec3f7f891309cb6e87fc211dec1cd66711b249c77c2c",
    ),
];

/// Builds the Battles revision for both editions and inherits their checkpoint policy.
///
/// # Errors
/// Rejects other parents, incompatible move tables, missing art, and discrepancies
/// between the independently updated hosted edition and the standard overlays.
pub fn build_northstar_battles_revision(
    raw_parent: &LoadedCompiledGamePack,
    hosted_parent: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    crate::northstar_journey_revision::build_pair(
        raw_parent,
        hosted_parent,
        PARENTS,
        16,
        "northstar-battles-v1",
        install,
    )
}

fn install(pack: &mut CompiledGamePack) -> Result<()> {
    install_moves(pack)?;
    crate::northstar_portraits::apply(pack)?;
    crate::northstar_field_sprites::apply(pack)?;
    crate::northstar_party_icons::apply(pack)
}

/// Bring a Keepsakes-derived battle catalog up to date without replacing its portraits.
pub(crate) fn install_moves(pack: &mut CompiledGamePack) -> Result<()> {
    crate::northwoods_starter_signatures::install_starter_moves(pack)?;
    crate::northstar_move_balance::install(pack)?;
    crate::minnesota_signature_animations::install_northstar_animations(
        &mut pack.data,
        &mut pack.runtime_files,
    )?;
    crate::northstar_battle_motion::install(&mut pack.data)?;
    let labels = &pack.data.battle_animation_table[1..];
    ensure!(
        labels.len() == pack.report.moves
            && labels
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                == labels.len(),
        "every move needs its own animation"
    );
    Ok(())
}
