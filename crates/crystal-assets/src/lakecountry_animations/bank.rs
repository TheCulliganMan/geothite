//! Translate small and large drawings into the pack's existing object layout.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::design::{self, Ink, Motif};
use super::{choreography, motifs};
use crate::{GameDataSet, ModpackAudioKind, minnesota_signature_animations};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Picture(pub(super) Motif, pub(super) Ink);

#[derive(Default)]
pub(super) struct Bank {
    // Each entry contains one or four centered pieces and their anchor offsets.
    objects: BTreeMap<(Picture, bool), Vec<(String, i32, i32)>>,
    tiles: BTreeMap<String, ([u8; 384], Picture, i32)>,
}

impl Bank {
    pub(super) fn parts(&mut self, picture: Picture, large: bool) -> &[(String, i32, i32)] {
        self.objects.entry((picture, large)).or_insert_with(|| {
            let mut parts = Vec::new();
            for (i, pixels) in motifs::draw(picture.0).tiles(large).into_iter().enumerate() {
                if pixels.iter().all(|&p| p == 0) {
                    continue;
                }
                let motif = match picture.0 {
                    Motif::Cel(scene, phase) => format!("{scene:?}_{phase}"),
                    Motif::Burst(phase) => format!("BURST_{phase}"),
                    other => format!("{other:?}"),
                };
                let name = format!(
                    "LC_{motif}_{:?}_{}",
                    picture.1,
                    if large { i + 1 } else { 0 }
                )
                .to_ascii_uppercase();
                let (x, y) = if large {
                    ([-12, 12][i % 2], [-8, 8][i / 2])
                } else {
                    (0, 0)
                };
                self.tiles.insert(name.clone(), (pixels, picture, y));
                parts.push((name, x, y));
            }
            parts
        })
    }
}

pub(crate) fn install(data: &mut GameDataSet, files: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
    let mut bank = Bank::default();
    let mut scripts = BTreeSet::new();
    for (id, mov) in &data.moves {
        let index = usize::from(mov.source_index);
        if index <= 251 {
            continue;
        }
        let design =
            design::for_move(id).with_context(|| format!("missing choreography for {id}"))?;
        ensure!(
            design.motion.hits_foe() == (mov.power > 0),
            "incorrect contact target for {id}"
        );
        for (phase, cue) in [("cast", design.cast), ("impact", design.impact)] {
            ensure!(
                data.audio.iter().any(|asset| {
                    asset.id == cue
                        && asset.kind == ModpackAudioKind::SoundEffect
                        && asset.sfx_priority.is_some()
                        && asset.pcm_frame_count.is_some_and(|frames| frames > 0)
                        && asset.loop_start_sample.is_none()
                        && asset.loop_end_sample.is_none()
                }),
                "{id} needs a playable one-shot {phase} sound effect {cue}"
            );
        }
        let program = choreography::program(&design, &mut bank);
        let label = data
            .battle_animation_table
            .get(index)
            .context("regional animation slot")?;
        ensure!(scripts.insert(label), "duplicate regional program {label}");
        data.battle_animations.insert(label.clone(), program);
    }
    ensure!(
        scripts.len() == 40 + design::NEW_MOVES.len(),
        "incomplete Lake Country catalog"
    );
    let mut bundle: Value = serde_json::from_str(&data.battle_anim_bundle)?;
    remove_unused_art(data, &mut bundle, files)?;
    for (name, (tile, Picture(motif, ink), offset)) in bank.tiles {
        minnesota_signature_animations::install_pose(
            &mut bundle,
            files,
            &name,
            ink.palette(),
            &tile,
        )?;
        // Projectiles turn with their trajectory. A bell, bird or mountain
        // should stay upright. Mirror the shared centre and retain each
        // quadrant's signed offset from it, even on the opponent's turn.
        if !matches!(
            motif,
            Motif::Needle
                | Motif::Shard
                | Motif::Shear
                | Motif::Slug
                | Motif::Rail
                | Motif::Claw
                | Motif::Bolt
                | Motif::Hook
                | Motif::Crescent
        ) {
            let object = &mut bundle["objects"][format!("BATTLE_ANIM_OBJ_MN_{name}")];
            object["flags"] = 33.into();
            object["fix_y"] = (144 + 2 * offset).into();
        }
    }
    data.battle_anim_bundle = serde_json::to_string(&bundle)?;
    Ok(())
}

// Some earlier regional art is still used by Mirror Move. Imported objects
// also share graphics with the base game. Retire only unreferenced objects
// and their private tile banks, leaving those shared dependencies intact.
fn remove_unused_art(
    data: &GameDataSet,
    bundle: &mut Value,
    files: &mut BTreeMap<String, Vec<u8>>,
) -> Result<()> {
    let used = data
        .battle_animations
        .values()
        .flatten()
        .filter_map(|line| {
            line.strip_prefix("anim_obj ")?
                .split_once(',')
                .map(|(id, _)| id)
        })
        .collect::<BTreeSet<_>>();
    let objects = bundle["objects"]
        .as_object_mut()
        .context("battle object bank")?;
    objects.retain(|id, _| !id.starts_with("BATTLE_ANIM_OBJ_MN_") || used.contains(id.as_str()));
    let referenced = objects
        .values()
        .filter_map(|obj| obj["gfx_id"].as_str().map(String::from))
        .collect::<BTreeSet<_>>();
    let graphics = bundle["gfx_table"]
        .as_object_mut()
        .context("graphics table")?;
    graphics.retain(|id, _| !id.starts_with("BATTLE_ANIM_GFX_MN_") || referenced.contains(id));
    let sources = graphics
        .values()
        .filter_map(|entry| entry[1].as_str().map(String::from))
        .collect::<BTreeSet<_>>();
    bundle["gfx_sources"]
        .as_object_mut()
        .context("graphics sources")?
        .retain(|id, path| {
            if let Some(path) = path.as_str()
                && (path.starts_with("gfx/battle_anims/minnesota_")
                    || path.starts_with("gfx/battle_anims/northwoods_starter_"))
                && !sources.contains(id)
            {
                files.remove(path);
                return false;
            }
            true
        });
    Ok(())
}
