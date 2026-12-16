//! Extra room at the edges of the immersive camera. Each pair of images
//! represents one sprite at one point on the visible battle timeline.
use anyhow::{Context, Result};
use bevy::prelude::{Assets, Component, Handle, Image, Rect, Sprite, Vec2};
use crystal_core::battle::damage::Weather;
use crystal_core::models::Pokemon;
use crystal_runtime::{RuntimeBattleKind, RuntimeBattleSnapshot, RuntimeShellSnapshot};

use super::super::{
    AssetRoot, RenderedTilesetArt, SOURCE_TILE_SIZE, TILE_SIZE, battle_party_icon_frames,
    northstar_window, visible_pokemon_is_shiny,
};
use super::{
    CORAL, GOLD, LAKE, MINT, NIGHT, PAPER, Panel, Readout, SKY, SLATE, ball, battle_status_token,
    button, emblem, gender_mark, health, plate, status,
};

const WIDTH: usize = 154;
const HEIGHT: usize = 43;
pub(in crate::bevy_shell) const PAIR_WIDTH: f32 = (WIDTH * 2) as f32;
pub(in crate::bevy_shell) const MOVES_WIDTH: usize = 344;

#[derive(Component)]
pub(in crate::bevy_shell) struct Adaptive {
    classic: (Handle<Image>, Vec2),
    expanded: (Handle<Image>, Vec2),
    region: Option<Rect>,
}

impl Adaptive {
    pub(super) fn new(
        sprite: &Sprite,
        wide: Panel,
        images: &mut Assets<Image>,
        slot: &mut Option<Handle<Image>>,
    ) -> Self {
        let height = wide.pixels.len() / (wide.width * 4);
        let size = Vec2::new(wide.width as f32, height as f32);
        Self::pair(sprite, wide.texture(images, slot), size)
    }

    pub(in crate::bevy_shell) fn moves(sprite: &Sprite, expanded: Handle<Image>) -> Self {
        Self::pair(sprite, expanded, Vec2::new(MOVES_WIDTH as f32, 88.))
    }

    fn pair(sprite: &Sprite, expanded: Handle<Image>, pixels: Vec2) -> Self {
        let size = sprite
            .custom_size
            .expect("battle sprites have a source size");
        Self {
            classic: (sprite.image.clone(), size),
            expanded: (expanded, pixels * (TILE_SIZE / SOURCE_TILE_SIZE as f32)),
            region: sprite.rect,
        }
    }

    pub(in crate::bevy_shell) fn is_move_board(&self) -> bool {
        self.region.is_some()
    }

    pub(in crate::bevy_shell) fn apply(&self, sprite: &mut Sprite, expanded: bool) {
        let (image, size) = if expanded {
            &self.expanded
        } else {
            &self.classic
        };
        if sprite.image != *image {
            sprite.image = image.clone();
            sprite.custom_size = Some(*size);
            sprite.rect = if expanded { None } else { self.region };
        }
    }
}

#[cfg(test)]
#[test]
fn minnesota_battle_expansion_keeps_the_enemy_portrait_square() {
    let mut images = Assets::default();
    let (mut sprite, _) = Panel::new(80, 30).sprite(&mut images, &mut None, 8., 2., 3.7);
    let original = sprite.image.clone();
    let layout = Adaptive::new(&sprite, Panel::new(WIDTH, HEIGHT), &mut images, &mut None);
    layout.apply(&mut sprite, true);
    let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
    assert_eq!(
        sprite.custom_size,
        Some(Vec2::new(WIDTH as f32, HEIGHT as f32) * scale)
    );
    layout.apply(&mut sprite, false);
    assert_eq!(sprite.image, original);
    assert_eq!(sprite.custom_size, Some(Vec2::new(80., 30.) * scale));
}

// Use the original palette and keep the HUD visible through transparent pixels.
fn draw_icon(panel: &mut Panel, rgba: &[u8]) {
    for (i, &[red, green, blue, alpha]) in rgba.as_chunks::<4>().0.iter().take(256).enumerate() {
        if alpha != 0 {
            panel.rect(7 + i % 16, 5 + i / 16, 1, 1, [red, green, blue]);
        }
    }
}

pub(super) fn card(
    data: &Readout<'_>,
    snapshot: &RuntimeShellSnapshot,
    battle: &RuntimeBattleSnapshot,
    art: &mut RenderedTilesetArt,
    root: &AssetRoot,
    images: &mut Assets<Image>,
) -> Result<Panel> {
    let mon = data.mon;
    let accent = if data.player.is_some() { MINT } else { CORAL };
    let mut panel = plate(WIDTH, HEIGHT, accent);
    // A metal bezel around the actual party icon. Keep both combatants at
    // native aspect ratio, regardless of the compact card they replace.
    for row in 0usize..20 {
        let inset = 4usize.saturating_sub(row.min(19 - row));
        panel.rect(4 + inset, 3 + row, 22 - 2 * inset, 1, accent);
        if row > 0 && row < 19 {
            panel.rect(5 + inset, 3 + row, 20 - 2 * inset, 1, LAKE);
        }
    }
    let frames = battle_party_icon_frames(snapshot, mon, art, root, images)?;
    let pixels = images
        .get(&frames[0].handle)
        .and_then(|image| image.data.as_deref())
        .context("missing battle card walking sprite")?;
    draw_icon(&mut panel, pixels);
    if visible_pokemon_is_shiny(mon) {
        northstar_window::star(&mut panel, 6, 6, GOLD);
    }
    let nickname = mon
        .nickname
        .to_uppercase()
        .chars()
        .take(10)
        .collect::<String>();
    panel.title(28, 5, &nickname, PAPER);
    gender_mark(&mut panel, mon, 29 + nickname.chars().count() * 7, 5);
    status(&mut panel, mon, 105, 4);
    let level = format!("L{}", data.level);
    let level_x = 150 - level.len() * 6;
    panel.label(level_x, 5, &level, accent);

    let mut x = 28;
    for kind in data.types.into_iter().filter(|kind| !kind.is_empty()) {
        let color = emblem(&mut panel, x, 15, kind);
        panel.label(x + 9, 15, kind, color);
        x += 15 + kind.len() * 6;
    }
    panel.rect(3, 32, WIDTH - 6, 8, [11, 23, 45]);
    if let Some((hp, fill)) = data.player {
        health(&mut panel, mon, data.pixels, 25, 80);
        let numbers = format!("{}/{}", hp.min(999), mon.max_hp.min(999));
        panel.label(149 - numbers.len() * 6, 24, &numbers, PAPER);
        panel.label(5, 33, "XP", SKY);
        panel.rect(19, 35, 80, 3, SLATE);
        let progress = fill * 80 / 64;
        panel.rect(19, 35, progress, 3, SKY);
        panel.rect(19, 37, progress, 1, [82, 119, 232]);
        team(
            &mut panel,
            snapshot.party.slots.iter().map(|s| &s.pokemon),
            battle.active_player_party_index,
        );
    } else {
        health(&mut panel, mon, data.pixels, 25, 129);
        if let RuntimeBattleKind::Trainer { trainer_name, .. } = &battle.kind {
            let trainer = trainer_name
                .to_uppercase()
                .chars()
                .take(13)
                .collect::<String>();
            panel.label(5, 33, &trainer, accent);
            team(
                &mut panel,
                battle.enemy_party.iter(),
                battle.active_enemy_party_index,
            );
        } else {
            panel.label(5, 33, "WILD", accent);
            if data.caught {
                ball(&mut panel, 104, 33, CORAL);
                panel.label(113, 33, "CAUGHT", PAPER);
            } else if let Some(no) = snapshot
                .pokemon
                .iter()
                .find(|p| p.species_id == mon.species.id)
                .and_then(|p| p.minnesota_dex_number)
            {
                panel.label(107, 33, &format!("DEX {no:03}"), SKY);
            }
        }
    }
    Ok(panel)
}

fn team<'a>(panel: &mut Panel, members: impl Iterator<Item = &'a Pokemon>, active: Option<usize>) {
    for i in 0..6 {
        panel.rect(104 + i * 8, 35, 3, 3, SLATE);
    }
    for (index, mon) in members.take(6).enumerate() {
        let x = 102 + index * 8;
        if mon.hp == 0 || mon.is_egg {
            panel.rect(x + 1, 36, 5, 1, CORAL);
            continue;
        }
        let color = if battle_status_token(mon.status.as_deref()).is_some() {
            GOLD
        } else {
            MINT
        };
        ball(panel, x, 33, color);
        if Some(index) == active {
            panel.rect(x, 40, 7, 1, GOLD);
        }
    }
}

pub(super) fn commands(
    snapshot: &RuntimeShellSnapshot,
    battle: &RuntimeBattleSnapshot,
    entries: &[String],
    canvas: Option<&[u8]>,
) -> Panel {
    let mut panel = plate(WIDTH * 2, 48, MINT);
    // A moving cursor keeps the same small landscape from the LCD encounter.
    // Cover the wide crop with an opaque caption strip for all time palettes.
    panel.rect(4, 4, 112, 29, LAKE);
    if let Some(scene) = canvas.and_then(|bytes| bytes.get(..160 * 60 * 4)) {
        for y in 0..29 {
            let src = (y + 6) * 160 * 4 + 22 * 4;
            let dst = ((y + 4) * panel.width + 4) * 4;
            panel.pixels[dst..dst + 112 * 4].copy_from_slice(&scene[src..src + 112 * 4]);
        }
    } else {
        northstar_window::star(&mut panel, 60, 20, GOLD);
    }
    // Cut the postcard corners into the bezel, keeping every scene legible.
    for i in 0..3 {
        panel.rect(4, 4 + i, 3 - i, 1, NIGHT);
        panel.rect(113 + i, 4 + i, 3 - i, 1, NIGHT);
    }
    let mut chip = |x: usize, text: &str, ink| {
        panel.rect(x, 6, text.len() * 6 + 4, 11, NIGHT);
        panel.label(x + 2, 8, text, ink);
    };
    if let Some(view) = &snapshot.competitive_battle {
        let turn = view.turn.saturating_add(1);
        let turn = if turn > 999 {
            "999+".to_owned()
        } else {
            turn.to_string()
        };
        chip(6, &format!("TURN {turn}"), PAPER);
        let weather = match view.weather {
            Weather::None => None,
            Weather::Rain => Some(("RAIN", SKY)),
            Weather::Sun => Some(("SUN", GOLD)),
            Weather::Sandstorm => Some(("SAND", GOLD)),
        };
        if let Some((weather, color)) = weather {
            let remaining = format!("{weather} {}", view.weather_turns.min(99));
            chip(110 - remaining.len() * 6, &remaining, color);
        }
    } else {
        chip(
            6,
            if matches!(battle.kind, RuntimeBattleKind::Trainer { .. }) {
                "TRAINER"
            } else {
                "WILD"
            },
            PAPER,
        );
    }
    let focus = entries.iter().position(|s| s.starts_with('>')).unwrap_or(0);
    let hint = match focus {
        0 if battle.commands.player_forced_struggle => "STRUGGLE",
        0 if battle.commands.player_fight_automatic => "CONTINUE MOVE",
        0 => "CHOOSE A MOVE",
        1 if battle.commands.switch_party_indices.is_empty() => "VIEW YOUR TEAM",
        1 => "SWITCH OR INSPECT",
        2 if !battle.commands.can_use_items => "ITEMS LOCKED",
        2 => "USE AN ITEM",
        _ if battle.player_cannot_escape || battle.player_wrapped => "TRAPPED",
        _ if !battle.commands.can_run => "CANNOT RUN",
        _ => "TRY TO ESCAPE",
    };
    panel.rect(4, 33, 112, 12, [10, 21, 42]);
    panel.rect(4, 33, 112, 1, MINT);
    panel.label(60 - hint.len() * 3, 36, hint, PAPER);
    for (i, entry) in entries.iter().take(4).enumerate() {
        button(&mut panel, i, entry, 120, WIDTH - 63);
    }
    panel
}
