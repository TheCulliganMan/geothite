//! Project the selected battle snapshot onto the shared doubles board.
use anyhow::{Context, Result};
use bevy::prelude::{Assets, Commands, Component, Handle, Image};
use crystal_core::battle::doubles::{self, DoubleTarget, MoveTargets};
use crystal_runtime::{RuntimeBattleSnapshot, RuntimeDoublePicture, RuntimeShellSnapshot};

use super::super::double_motion::DoubleClip;
use super::super::northstar_battle_motion::IdlePartner;
use super::super::{
    AssetRoot, BattleBattlerMarker, BevyRuntimeShell, PokemonSpriteSide, RenderedTilesetArt,
    battle_move_display_name, battle_substitute_frames, northstar_battle_motion, northstar_opening,
    pokemon_asset_id_for_dvs, pokemon_frame_for_art, visible_dvs_are_shiny,
};
use super::double_board::{self, Focus, Readout};
use super::{BattlePanels, Panel, battle_status_token, bottom};

// The board is a single texture. Keep the gauges and substitutes on a
// clean underlay so a moving wing never erases a neighbouring partner.
#[derive(Component)]
pub(in crate::bevy_shell) struct IdleBoard {
    image: Handle<Image>,
    underlay: Panel,
    partners: Vec<(usize, Focus, IdlePartner)>,
}

impl IdleBoard {
    pub(in crate::bevy_shell) fn draw(&mut self, millis: Option<u64>, images: &mut Assets<Image>) {
        let mut changed = false;
        for (_, _, partner) in &mut self.partners {
            changed |= partner.sample(millis);
        }
        if !changed {
            return;
        }
        let mut panel = Panel {
            width: self.underlay.width,
            pixels: self.underlay.pixels.clone(),
        };
        draw_partners(&mut panel, &self.partners, images);
        if let Some(mut image) = images.get_mut(&self.image) {
            image.data = Some(panel.pixels);
        }
    }
}

fn draw_partners(
    panel: &mut Panel,
    partners: &[(usize, Focus, IdlePartner)],
    images: &Assets<Image>,
) {
    for (slot, focus, partner) in partners {
        if let Some((original, cel)) = partner.pixels(images) {
            double_board::portrait(
                panel,
                *slot,
                *focus,
                original,
                Some(cel),
                if *slot < 2 { 56 } else { 48 },
                Default::default(),
            );
        }
    }
}

pub(in crate::bevy_shell) fn spawn_field(
    commands: &mut Commands,
    snapshot: &RuntimeShellSnapshot,
    battle: &RuntimeBattleSnapshot,
    show_player: bool,
    clip: Option<&DoubleClip>,
    art: &mut RenderedTilesetArt,
    root: &AssetRoot,
    images: &mut Assets<Image>,
) -> Result<()> {
    let mut panel = Panel::new(160, 96);
    let mut partners = Vec::new();
    let actor = battle.double_actor_position();
    let target = battle.double_target_position();
    let reduced = snapshot.trainer.options.battle_scene == crystal_core::state::BattleScene::Off
        || northstar_opening::prefers_reduced_motion();
    let animated_clip = clip.filter(|_| !reduced);
    for (position, mon) in battle
        .double_formation(&snapshot.party)
        .into_iter()
        .enumerate()
    {
        let Some(mon) = mon else { continue };
        let ally = position >= 2;
        if ally && !show_player {
            continue;
        }
        let focus = if let Some(clip) = clip {
            if clip.actor == Some(position) {
                Focus::Actor
            } else if clip.targets[position] {
                Focus::Target
            } else {
                Focus::Idle
            }
        } else if target == Some(position) {
            Focus::Target
        } else if actor == position && mon.hp != 0 {
            Focus::Actor
        } else {
            Focus::Idle
        };
        double_board::gauge(
            &mut panel,
            position,
            &Readout {
                name: &mon.nickname,
                level: mon.level,
                hp: clip.map_or(mon.hp, |c| c.hp(position)),
                max_hp: mon.max_hp,
                status: battle_status_token(mon.status.as_deref()),
                focus,
            },
        );
        let side = if ally {
            PokemonSpriteSide::Back
        } else {
            PokemonSpriteSide::Front
        };
        let mut pose = clip.map(|c| c.pose(position)).unwrap_or_default();
        if reduced {
            // Keep the handoff and script visibility cuts, but show each
            // occupant at rest. HP and narration still follow the live clip.
            if pose.scale < 0.5 || clip.is_some_and(|c| c.fainted[position] && c.progress() >= 0.5) {
                continue;
            }
            pose = Default::default();
        }
        let mut drawing = None;
        let frame = match battle.double_picture(position, mon) {
            RuntimeDoublePicture::Hidden => continue,
            RuntimeDoublePicture::Substitute => {
                battle_substitute_frames(art, root, images)?[usize::from(ally)].clone()
            }
            RuntimeDoublePicture::Pokemon { species, dvs } => {
                let id = pokemon_asset_id_for_dvs(species, dvs);
                let frame = pokemon_frame_for_art(
                    art, root, &id, side, visible_dvs_are_shiny(dvs), images,
                ).with_context(|| format!("missing doubles portrait {id} {side:?}"))?;
                if let Some(clip) = animated_clip {
                    drawing = northstar_battle_motion::Sheet::partner(
                        &mut art.battle_panels.partner_sheets[position],
                        &frame.handle,
                        &id,
                        position,
                        clip,
                        images,
                    );
                } else if clip.is_none() && !reduced && mon.hp > 0
                    && let Some(partner) = IdlePartner::new(
                        &mut art.battle_panels.partner_sheets[position],
                        &frame.handle,
                        &id,
                        position,
                        images,
                    )
                {
                    partners.push((position, focus, partner));
                    continue;
                }
                frame
            }
        };
        let image = images
            .get(&frame.handle)
            .context("missing doubles portrait")?;
        let pixels = image
            .data
            .as_deref()
            .context("missing doubles portrait pixels")?;
        let cel = drawing.and_then(|(sheet, range)| images.get(&sheet)?.data.as_deref()?.get(range));
        double_board::portrait(
            &mut panel,
            position,
            if clip.is_some() { Focus::Idle } else { focus },
            pixels,
            cel,
            image.texture_descriptor.size.width as usize,
            pose,
        );
    }
    if let Some(clip) = animated_clip {
        double_board::sparks(&mut panel, clip.particles());
    }
    let underlay = (!partners.is_empty()).then(|| Panel {
        width: panel.width,
        pixels: panel.pixels.clone(),
    });
    draw_partners(&mut panel, &partners, images);
    let (sprite, transform) = panel.sprite(images, &mut art.battle_panels.doubles, 0., 0., 3.0);
    let mut entity = commands.spawn((transform, BattleBattlerMarker));
    if let Some(underlay) = underlay {
        entity.insert(IdleBoard {
            image: sprite.image.clone(),
            underlay,
            partners,
        });
    }
    entity.insert(sprite);
    Ok(())
}

pub(in crate::bevy_shell) fn target_entries(
    snapshot: &RuntimeShellSnapshot,
    battle: &RuntimeBattleSnapshot,
) -> Vec<String> {
    let formation = battle.double_formation(&snapshot.party);
    let partner = 2 + usize::from(!battle.choosing_partner);
    let mut entries = Vec::new();
    for (position, target, label) in [
        (0, DoubleTarget::Opponent, "FOE 1"),
        (1, DoubleTarget::OtherOpponent, "FOE 2"),
        (partner, DoubleTarget::Partner, "ALLY "),
    ] {
        if let Some(mon) = formation[position].filter(|mon| mon.hp > 0) {
            let cursor = if battle.double_target == Some(target) {
                '>'
            } else {
                ' '
            };
            let name: String = mon.nickname.to_uppercase().chars().take(10).collect();
            entries.push(format!("{cursor}{label} {name}"));
        }
    }
    entries
}

pub(in crate::bevy_shell) fn spawn_targets(
    commands: &mut Commands,
    snapshot: &RuntimeShellSnapshot,
    battle: &RuntimeBattleSnapshot,
    selected: usize,
    panels: &mut BattlePanels,
    images: &mut Assets<Image>,
) -> Result<()> {
    let learned = battle
        .player_moves
        .get(selected)
        .context("no move for doubles target")?;
    let name = battle_move_display_name(snapshot, &learned.name);
    let panel = double_board::targets(&name, &target_entries(snapshot, battle));
    bottom(commands, panel, panels, images);
    Ok(())
}

pub(in crate::bevy_shell) fn scope(
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    battle: &RuntimeBattleSnapshot,
    selected: usize,
) -> Option<[&'static str; 2]> {
    if !battle.is_double {
        return None;
    }
    let actor = battle.double_formation(&snapshot.party)[battle.double_actor_position()]?;
    let learned = battle.player_moves.get(selected)?;
    let data = shell.runtime.data().moves.get(&learned.name)?;
    Some(match doubles::move_targets(data, actor) {
        MoveTargets::Selected => ["CHOOSE", "TARGET"],
        MoveTargets::AllOpponents => ["ALL FOES", ""],
        MoveTargets::Others => ["ALL BUT", "USER"],
        MoveTargets::Automatic => ["AUTO", "TARGET"],
    })
}
