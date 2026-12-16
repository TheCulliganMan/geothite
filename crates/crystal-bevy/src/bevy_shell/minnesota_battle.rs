//! Minnesota's classic and immersive views share the same presentation sprites.
use anyhow::{Context, Result};
use bevy::prelude::{Assets, Commands, Component, Image};
use crystal_core::battle::damage::Weather;
use crystal_core::battle::turn::{self, BattlePokemonGender};
use crystal_core::models::Pokemon;
use crystal_core::systems::experience::GrowthRateCatalog;
use crystal_runtime::{RuntimeBattleKind, RuntimeBattleSnapshot, RuntimeShellSnapshot};

use super::battle_panel::{BattlePanels, CORAL, GOLD, Ink, LAKE, MINT, NIGHT, PAPER, Panel};
use super::{
    AssetRoot, BattleCommandMarker, BattleHudMarker, RenderedTilesetArt, VisibleBattleExpTween,
    VisibleBattleHpTween, battle_exp_pixels, battle_hud_hp_pixels, keepsakes_tactics,
    source_type_display_name, visible_hp_zone, visible_pokemon_is_shiny,
};

pub(super) mod dialogue;
pub(super) mod double_board;
pub(super) mod doubles;
pub(super) mod pack;
mod pack_art;
pub(super) mod restore;
#[cfg(feature = "voxel-view")]
pub(super) mod wide;

const SKY: Ink = [131, 201, 255];
const EDGE: Ink = [9, 18, 36];
const SLATE: Ink = [61, 92, 115];
const SUN: Ink = [255, 230, 152];
const PLAYER_WIDTH: usize = 84;
const ENEMY_WIDTH: usize = 80;
pub(super) const COMBINED_WIDTH: f32 = (PLAYER_WIDTH + ENEMY_WIDTH) as f32;

/// These sprites already include a backing, including at native 3D scale.
#[derive(Component)]
pub(super) struct Plate;

/// The visible timeline can lag the resolved turn during attacks and rewards.
pub(super) struct HudFrame<'a> {
    pub(super) messages: usize,
    pub(super) enemy_pending: bool,
    pub(super) player_pending: bool,
    pub(super) trainer_exit: bool,
    pub(super) hp: Option<&'a VisibleBattleHpTween>,
    pub(super) exp: Option<&'a VisibleBattleExpTween>,
}

#[expect(
    clippy::too_many_arguments,
    reason = "The sprite painter shares the shell's asset cache"
)]
pub(super) fn spawn_hud(
    commands: &mut Commands,
    snapshot: &RuntimeShellSnapshot,
    battle: &RuntimeBattleSnapshot,
    frame: HudFrame<'_>,
    growth: &GrowthRateCatalog,
    art: &mut RenderedTilesetArt,
    _root: &AssetRoot,
    images: &mut Assets<Image>,
) -> Result<()> {
    let HudFrame {
        messages,
        enemy_pending,
        player_pending,
        trainer_exit,
        hp,
        exp,
    } = frame;
    let trainer = matches!(battle.kind, RuntimeBattleKind::Trainer { .. });
    let tutorial = battle.battle_type == "BATTLETYPE_TUTORIAL";
    let party = !enemy_pending
        && !player_pending
        && if trainer {
            messages >= 3 || trainer_exit
        } else {
            messages >= if tutorial { 1 } else { 2 }
        };
    let mut spawn = |side: usize, panel: Panel, x, y, _readout: Option<Readout<'_>>| -> Result<()> {
        let (sprite, transform) =
            panel.sprite(images, &mut art.battle_panels.sides[side], x, y, 3.7);
        #[cfg(feature = "voxel-view")]
        let wide = if let Some(data) = _readout {
            let card = wide::card(&data, snapshot, battle, art, _root, images)?;
            Some(wide::Adaptive::new(
                &sprite,
                card,
                images,
                &mut art.battle_panels.wide_sides[side],
            ))
        } else {
            None
        };
        let _entity = commands
            .spawn((
                sprite,
                transform,
                BattleHudMarker,
                BattleCommandMarker,
                Plate,
            ))
            .id();
        #[cfg(feature = "voxel-view")]
        if let Some(wide) = wide {
            commands.entity(_entity).insert(wide);
        }
        Ok(())
    };
    if party {
        spawn(
            0,
            roster(snapshot.party.slots.iter().map(|s| &s.pokemon)),
            84.,
            73.,
            None,
        )?;
        if trainer {
            spawn(1, roster(battle.enemy_party.iter()), 14., 9., None)?;
            return Ok(());
        }
    }
    if !enemy_pending && (player_pending || !trainer || messages < 2) {
        let enemy = &battle.enemy_pokemon;
        let caught = !trainer
            && snapshot
                .progression
                .pokedex_caught_species
                .contains(&enemy.species.id);
        let data = Readout {
            mon: enemy,
            level: enemy.level,
            pixels: hp.map(|t| t.enemy_pixels),
            player: None,
            caught,
            types: types(snapshot, enemy, battle.enemy_transformed_species.as_deref()),
        };
        spawn(
            1,
            nameplate(&data, ENEMY_WIDTH, 30, CORAL),
            8.,
            2.,
            Some(data),
        )?;
    }
    if enemy_pending || (!party && !player_pending && !tutorial && messages == 0) {
        let player = &snapshot
            .party
            .slots
            .iter()
            .find(|s| Some(s.index) == battle.active_player_party_index)
            .context("Minnesota battle HUD requires an active party member")?
            .pokemon;
        let level = exp.map_or(player.level, |t| t.level);
        let value = hp.map_or(player.hp, |t| t.player_hp);
        let fill = battle_exp_pixels(player, growth, exp.map(|t| t.pixels))?.clamp(0, 64) as usize;
        let data = Readout {
            mon: player,
            level,
            pixels: hp.map(|t| t.player_pixels),
            player: Some((value, fill)),
            caught: false,
            types: types(
                snapshot,
                player,
                battle.player_transformed_species.as_deref(),
            ),
        };
        let panel = nameplate(&data, PLAYER_WIDTH, 38, MINT);
        spawn(0, panel, 73., 57., Some(data))?;
    }
    Ok(())
}

pub(super) fn plate(width: usize, height: usize, accent: Ink) -> Panel {
    let mut panel = Panel::new(width, height);
    // Recessed lower edge and split enamel rim. Keep the cut corners clear
    // so the backdrop shows through at both LCD and immersive scales.
    for row in 0..height {
        let end = row.min(height - row - 1);
        let inset = [5, 3, 2, 1].get(end).copied().unwrap_or(0);
        panel.rect(inset, row, width - inset * 2, 1, EDGE);
        if end > 0 {
            panel.rect(
                inset + 1,
                row,
                width - inset * 2 - 2,
                1,
                match row {
                    1 => SLATE,
                    2..=10 => [30, 48, 79],
                    _ if row >= height - 2 => EDGE,
                    _ => NIGHT,
                },
            );
        }
    }
    panel.rect(6, 1, width / 3, 1, accent);
    for x in [8, 12, 16] {
        panel.rect(width / 3 + x, 1, 2, 1, accent);
    }
    panel.rect(width - 24, 1, 18, 1, accent);
    for y in 2..5 {
        panel.rect(5 - y, y, 2, 1, accent);
        panel.rect(width - 7 + y, y, 2, 1, accent);
    }
    panel
}

struct Readout<'a> {
    mon: &'a Pokemon,
    level: u8,
    pixels: Option<u16>,
    /// Numeric HP and the 64-tick experience gauge are visible to the owner.
    player: Option<(u16, usize)>,
    caught: bool,
    types: [&'a str; 2],
}

fn types<'a>(
    snapshot: &'a RuntimeShellSnapshot,
    mon: &'a Pokemon,
    transformed: Option<&str>,
) -> [&'a str; 2] {
    let (a, b) = transformed
        .and_then(|id| snapshot.pokemon.iter().find(|p| p.species_id == id))
        .map_or((&mon.species.type1, &mon.species.type2), |p| {
            (&p.type1, &p.type2)
        });
    [
        source_type_display_name(a).unwrap_or("???"),
        if a == b || b.is_empty() {
            ""
        } else {
            source_type_display_name(b).unwrap_or("???")
        },
    ]
}

fn emblem(panel: &mut Panel, x: usize, y: usize, name: &str) -> Ink {
    let (color, rows) = keepsakes_tactics::type_icon(name);
    for (dy, bits) in rows.into_iter().enumerate() {
        for dx in 0..7 {
            if bits & (64 >> dx) != 0 {
                panel.rect(x + dx, y + dy, 1, 1, color);
            }
        }
    }
    color
}

fn name(panel: &mut Panel, mon: &Pokemon, x: usize, gender: usize) {
    let nickname = mon
        .nickname
        .to_uppercase()
        .chars()
        .take(10)
        .collect::<String>();
    panel.label(x, 4, &nickname, PAPER);
    gender_mark(panel, mon, gender, 4);
}

fn gender_mark(panel: &mut Panel, mon: &Pokemon, gender: usize, y: usize) {
    match turn::battle_pokemon_gender(mon) {
        Some(BattlePokemonGender::Male) => panel.label(gender, y, "♂", SKY),
        Some(BattlePokemonGender::Female) => panel.label(gender, y, "♀", CORAL),
        None => {}
    }
}

pub(super) fn battle_status_token(status: Option<&str>) -> Option<&'static str> {
    match status {
        Some("TOXIC") => Some("PSN"),
        other => super::battle_status_token(other),
    }
}

fn status(panel: &mut Panel, mon: &Pokemon, x: usize, y: usize) {
    if let Some(status) = battle_status_token(mon.status.as_deref()) {
        let color = match status {
            "PSN" => [217, 162, 255],
            "BRN" => CORAL,
            "PAR" => GOLD,
            _ => SKY,
        };
        panel.rect(x, y, 21, 9, color);
        panel.label(x + 2, y + 1, status, NIGHT);
    }
}

fn nameplate(data: &Readout<'_>, width: usize, height: usize, accent: Ink) -> Panel {
    let mut panel = plate(width, height, accent);
    name(&mut panel, data.mon, 4, width - 9);
    let prefix = if data.level >= 100 { "L" } else { "LV" };
    panel.label(4, 13, &format!("{prefix}{}", data.level), accent);
    status(&mut panel, data.mon, 34, 12);
    for (i, kind) in data
        .types
        .into_iter()
        .enumerate()
        .filter(|(_, kind)| !kind.is_empty())
    {
        emblem(&mut panel, width - 20 + i * 9, 13, kind);
    }
    if data.caught {
        ball(&mut panel, 63, 4, CORAL);
    }
    if visible_pokemon_is_shiny(data.mon) {
        panel.rect(29, 16, 5, 1, GOLD);
        panel.rect(31, 14, 1, 5, GOLD);
    }
    health(&mut panel, data.mon, data.pixels, 22, 56);
    if let Some((value, fill)) = data.player {
        let numbers = format!("{}/{}", value.min(999), data.mon.max_hp.min(999));
        panel.label(79 - numbers.len() * 6, 28, &numbers, PAPER);
        panel.label(5, 28, "XP", SKY);
        // Preserve all 64 ticks of the EXP animation in a compact gauge.
        panel.rect(19, 30, 16, 4, SLATE);
        panel.rect(19, 30, fill / 4, 4, SKY);
        panel.rect(19 + fill / 4, 34 - fill % 4, 1, fill % 4, SKY);
    }
    panel
}

fn health(panel: &mut Panel, mon: &Pokemon, pixels: Option<u16>, y: usize, length: usize) {
    let fill = pixels
        .unwrap_or_else(|| battle_hud_hp_pixels(mon.hp, mon.max_hp))
        .min(48);
    let (ink, shade) = match visible_hp_zone(fill) {
        0 => (CORAL, [214, 67, 65]),
        1 => (GOLD, [223, 134, 55]),
        _ => (MINT, [44, 176, 156]),
    };
    // The gauge follows the existing 48-step clock, including the last HP.
    panel.rect(5, y, 11, 1, ink);
    panel.rect(5, y + 2, 11, 1, ink);
    panel.rect(5, y, 1, 5, ink);
    panel.rect(9, y, 1, 5, ink);
    panel.rect(11, y, 1, 5, ink);
    panel.rect(15, y, 1, 3, ink);
    panel.rect(6, y, 3, 1, NIGHT);
    panel.rect(10, y, 1, 3, NIGHT);
    panel.rect(18, y - 1, length + 2, 7, EDGE);
    panel.rect(19, y, length, 5, SLATE);
    let width = (usize::from(fill) * length).div_ceil(48);
    panel.rect(19, y, width, 3, ink);
    panel.rect(19, y + 3, width, 2, shade);
    if width > 0 {
        let gleam = ink.map(|v| v.saturating_add(48));
        panel.rect(19, y, width, 1, gleam);
        panel.rect(18 + width, y, 1, 4, PAPER);
    }
    for x in [1, 2, 3].map(|i| 19 + length * i / 4) {
        panel.rect(x, y, 1, 2, EDGE);
        panel.rect(x, y + 4, 1, 1, EDGE);
    }
}

fn ball(panel: &mut Panel, x: usize, y: usize, ink: Ink) {
    for (row, left) in [2, 1, 0, 0, 0, 1, 2].into_iter().enumerate() {
        let color = match row {
            0..=2 => ink,
            3 => EDGE,
            _ => PAPER,
        };
        panel.rect(x + left, y + row, 7 - left * 2, 1, color);
    }
    panel.rect(x + 2, y + 2, 3, 3, EDGE);
    panel.rect(x + 3, y + 3, 1, 1, PAPER);
}

fn roster<'a>(party: impl Iterator<Item = &'a Pokemon>) -> Panel {
    let mut panel = plate(66, 15, MINT);
    for i in 0..6 {
        panel.rect(6 + i * 10, 6, 3, 3, SLATE);
    }
    for (i, mon) in party.take(6).enumerate() {
        let color = if mon.hp == 0 {
            SLATE
        } else if battle_status_token(mon.status.as_deref()).is_some() {
            GOLD
        } else {
            MINT
        };
        ball(&mut panel, 4 + i * 10, 4, color);
    }
    panel
}

pub(super) fn spawn_commands(
    commands: &mut Commands,
    snapshot: &RuntimeShellSnapshot,
    battle: &RuntimeBattleSnapshot,
    entries: &[String],
    panels: &mut BattlePanels,
    images: &mut Assets<Image>,
) {
    if battle.is_double {
        let board = double_board::commands(entries, battle.choosing_partner);
        bottom(commands, board, panels, images);
        return;
    }
    let mut panel = plate(160, 48, MINT);
    // A tiny night sky and shoreline frame the current turn or weather.
    for (x, y) in [(6, 7), (13, 14), (32, 8), (39, 13), (12, 4)] {
        panel.rect(x, y, 1, 1, SKY);
    }
    for d in 0..6 {
        let half = [4, 2, 1, 0, 0, 0][d];
        panel.rect(23 - half, 10 - d, 2 * half + 1, 1, GOLD);
        panel.rect(23 - half, 10 + d, 2 * half + 1, 1, GOLD);
    }
    panel.rect(22, 9, 3, 3, PAPER);
    let info = if let Some(view) = &snapshot.competitive_battle {
        match view.weather {
            Weather::None => format!("TURN {}", view.turn.saturating_add(1)),
            Weather::Rain => format!("RAIN {}", view.weather_turns),
            Weather::Sun => format!("SUN {}", view.weather_turns),
            Weather::Sandstorm => format!("SAND {}", view.weather_turns),
        }
    } else if matches!(battle.kind, RuntimeBattleKind::Trainer { .. }) {
        "TRAINER".to_owned()
    } else {
        "WILD".to_owned()
    };
    let text = if info.len() > 7 {
        info.replace("TURN ", "T")
            .chars()
            .take(7)
            .collect::<String>()
    } else {
        info
    };
    panel.label(24 - text.len() * 3, 19, &text, PAPER);
    for (x, h) in [(2usize, 9), (7, 5), (12, 3), (33, 4), (38, 7), (43, 11)] {
        for dy in 0..h {
            let half = dy / 3;
            panel.rect(x.saturating_sub(half), 36 - h + dy, half * 2 + 1, 1, LAKE);
        }
    }
    panel.rect(2, 36, 43, 1, SLATE);
    for (x, y, w) in [
        (13, 39, 12),
        (27, 39, 4),
        (19, 42, 10),
        (9, 42, 6),
        (19, 45, 5),
    ] {
        panel.rect(x, y, w, 1, if y == 42 { LAKE } else { SLATE });
    }
    for (i, entry) in entries.iter().take(4).enumerate() {
        button(&mut panel, i, entry, 47, 54);
    }
    let (sprite, transform) = panel.sprite(images, &mut panels.command, 0., 96., 3.5);
    #[cfg(feature = "voxel-view")]
    let adaptive = {
        let scene = panels
            .canvas
            .as_ref()
            .and_then(|handle| images.get(handle))
            .and_then(|image| image.data.as_deref());
        let large = wide::commands(snapshot, battle, entries, scene);
        wide::Adaptive::new(&sprite, large, images, &mut panels.wide_command)
    };
    commands.spawn((
        sprite,
        transform,
        BattleCommandMarker,
        #[cfg(feature = "voxel-view")]
        adaptive,
    ));
}

fn button(panel: &mut Panel, index: usize, entry: &str, left: usize, width: usize) {
    let label = entry.trim_start_matches(['>', ' ']);
    let label = if label == "<PKMN>" { "PARTY" } else { label };
    let selected = entry.starts_with('>');
    let (x, y) = (left + index % 2 * (width + 2), 4 + index / 2 * 21);
    let (face, edge, fg) = if selected {
        (GOLD, SUN, NIGHT)
    } else {
        (LAKE, SLATE, PAPER)
    };
    panel.rect(x + 2, y, width - 4, 19, face);
    panel.rect(x, y + 2, width, 15, face);
    panel.rect(x + 1, y + 1, width - 2, 17, face);
    panel.rect(x + 2, y, width - 4, 1, edge);
    panel.rect(
        x + 2,
        y + 18,
        width - 4,
        1,
        if selected { [208, 131, 53] } else { EDGE },
    );
    let wide = width >= 80;
    let shade = if selected {
        [243, 162, 59]
    } else {
        [23, 51, 77]
    };
    panel.rect(x + 2, y + 14, width - 4, 4, shade);
    // Give each action its own colored tab and inset icon. Selection has
    // both a different silhouette and an arrow for players with low vision.
    let tab = [CORAL, MINT, GOLD, SKY][index];
    if wide {
        for row in 1..18 {
            let end = 28 - row / 2;
            panel.rect(x + 2, y + row, end - 2, 1, EDGE);
            panel.rect(x + end, y + row, 1, 1, if selected { SUN } else { tab });
        }
        panel.rect(x + 2, y + 3, 1, 13, tab);
        command_icon(panel, x + 6, y + 3, index);
        panel.title(x + 33, y + 6, label, fg);
    } else {
        command_icon(panel, x + 3, y + 3, index);
        panel.label(x + 18, y + 6, label, fg);
    }
    if selected {
        let radius = if wide { 4 } else { 2 };
        for dx in 0..=radius {
            let half = radius - dx;
            panel.rect(
                x + width - radius * 2 - 1 + dx,
                y + 9 - half,
                1,
                2 * half + 1,
                NIGHT,
            );
        }
    } else if wide {
        for dy in 0..9 {
            let tip = x + width - 4 - dy / 2;
            panel.rect(tip, y + 9 + dy, 2, 1, SLATE);
            panel.rect(tip - 4, y + 9 + dy, 2, 1, SLATE);
        }
    }
}

// Keep the icons readable against both the focused and resting button colors.
fn command_icon(panel: &mut Panel, x: usize, y: usize, index: usize) {
    let rows = match index {
        0 => [
            "      #      ",
            "  #   #   #  ",
            "  ## #r# ##  ",
            "   #r#r#r#   ",
            "   #rrwrr#   ",
            "  ##rwgwr##  ",
            "##rrwgggwrr##",
            "  ##rwgwr##  ",
            "   #rrwrr#   ",
            "   #r#r#r#   ",
            "  ## #r# ##  ",
            "  #   #   #  ",
            "      #      ",
        ],
        1 => [
            "     ###     ",
            "    #wmm#    ",
            "    #mmm#    ",
            "    #####    ",
            "    #www#    ",
            "  ###hhh###  ",
            " #wbb###wrr# ",
            "#bbbb###rrrr#",
            "###w#####w###",
            "#wwwww#wwwww#",
            " #hhh# #hhh# ",
            "  ###   ###  ",
            "             ",
        ],
        2 => [
            "    #####    ",
            "   #wwwww#   ",
            "  #########  ",
            " #rgggggggr# ",
            " #ggwwggggg# ",
            " #rggg#gggr# ",
            "###rr#w#rr###",
            "#r####w####r#",
            "#g#gg###gg#g#",
            "#g#rrrrrrr#g#",
            "#r#ggggggg#r#",
            " ##rrrrrrr## ",
            "  #########  ",
        ],
        _ => [
            "             ",
            "      ##     ",
            "     #bb###  ",
            "  ## #bwww#  ",
            "    #bbwrr#  ",
            "### #bwwrr## ",
            "   #bbwbrrr# ",
            "  #bwwbrrrw# ",
            "##wwbbrrrww# ",
            "#bbbbrrwwww# ",
            "#wwwwww####  ",
            " ######      ",
            "             ",
        ],
    };
    for (dy, row) in rows.iter().enumerate() {
        for (dx, c) in row.bytes().enumerate() {
            let ink = match c {
                b'#' => EDGE,
                b'w' => PAPER,
                b'h' => SLATE,
                b'r' => CORAL,
                b'g' => GOLD,
                b'm' => MINT,
                b'b' => SKY,
                _ => continue,
            };
            panel.rect(x + dx, y + dy, 1, 1, ink);
        }
    }
}

fn bottom(
    commands: &mut Commands,
    panel: Panel,
    panels: &mut BattlePanels,
    images: &mut Assets<Image>,
) {
    commands.spawn((
        panel.sprite(images, &mut panels.command, 0., 96., 3.5),
        BattleCommandMarker,
    ));
}

/// Older Minnesota packs have move metadata but no damage or matchup previews.
pub(super) fn spawn_moves(
    commands: &mut Commands,
    snapshot: &RuntimeShellSnapshot,
    battle: &RuntimeBattleSnapshot,
    selected: usize,
    swap: Option<usize>,
    scope: Option<[&str; 2]>,
    panels: &mut BattlePanels,
    images: &mut Assets<Image>,
) -> Result<()> {
    let mut panel = Panel::new(160, 48);
    panel.rect(0, 0, 160, 48, NIGHT);
    panel.rect(0, 0, 160, 1, MINT);
    panel.rect(106, 1, 54, 47, LAKE);
    for index in 0..=battle.player_moves.len() {
        let y = index * 9 + 3;
        let ink = if selected == index {
            panel.rect(2, y - 1, 102, 9, GOLD);
            panel.label(5, y, ">", NIGHT);
            NIGHT
        } else {
            PAPER
        };
        if swap == Some(index) {
            panel.rect(3, y - 1, 9, 9, MINT);
            panel.label(5, y, "+", NIGHT);
        }
        if let Some(learned) = battle.player_moves.get(index) {
            let name = super::battle_move_display_name(snapshot, &learned.name);
            let label = name.to_uppercase().chars().take(15).collect::<String>();
            panel.label(13, y, &label, ink);
        } else {
            panel.label(13, y, "CANCEL", ink);
        }
    }
    if let Some(learned) = battle.player_moves.get(selected) {
        let data = snapshot
            .moves
            .iter()
            .find(|m| m.move_id == learned.name)
            .context("Minnesota move is missing catalog metadata")?;
        let kind = super::source_type_display_name(&data.move_type)?;
        panel.label(109, 5, kind, MINT);
        let max = crystal_core::models::max_move_pp(data.pp, learned.pp_ups);
        panel.label(
            109,
            16,
            &format!("PP {}/{}", learned.current_pp, max),
            PAPER,
        );
        if battle.player_disabled_move.as_deref() == Some(&learned.name) {
            panel.label(109, 29, "DISABLED", CORAL);
        } else if learned.current_pp == 0 {
            panel.label(109, 29, "NO PP", CORAL);
        } else if let Some([first, second]) = scope.filter(|_| swap.is_none()) {
            panel.label(109, 28, first, GOLD);
            panel.label(109, 37, second, PAPER);
        } else {
            panel.label(
                109,
                28,
                if swap.is_some() { "SWAP TO" } else { "SELECT" },
                GOLD,
            );
            panel.label(
                109,
                37,
                if swap.is_some() { "A PICK" } else { "TO SWAP" },
                PAPER,
            );
        }
    } else {
        panel.label(109, 20, "B BACK", GOLD);
    }
    bottom(commands, panel, panels, images);
    Ok(())
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{Assets, Image};

    use super::{GOLD, LAKE, Panel, button, plate};

    fn pixel(panel: &Panel, width: usize, x: usize, y: usize) -> &[u8] {
        let i = (y * width + x) * 4;
        &panel.pixels[i..i + 4]
    }

    #[test]
    fn focus_follows_the_two_by_two_command_grid_and_reuses_the_image() {
        let mut images = Assets::<Image>::default();
        let mut slot = None;
        for focus in 0..4 {
            let mut panel = Panel::new(160, 48);
            for (i, label) in ["FIGHT", "PARTY", "PACK", "RUN"].iter().enumerate() {
                let entry = format!("{}{label}", if i == focus { ">" } else { " " });
                button(&mut panel, i, &entry, 47, 54);
                let x = 47 + (i % 2) * 56;
                let y = 4 + (i / 2) * 21;
                let fill = if i == focus { GOLD } else { LAKE };
                assert_eq!(pixel(&panel, 160, x + 3, y + 3)[..3], fill);
                assert_eq!(
                    pixel(&panel, 160, x + 53, y + 18)[3],
                    0,
                    "corner must be clear"
                );
            }
            let previous = slot.clone();
            let handle = panel.texture(&mut images, &mut slot);
            if let Some(previous) = previous {
                assert_eq!(
                    handle, previous,
                    "cursor redraw replaced the texture handle"
                );
            }
        }
        assert_eq!(images.len(), 1);
    }

    #[test]
    fn nameplates_have_clear_corners_and_opaque_content() {
        for (w, h) in [(80, 30), (84, 38), (66, 15)] {
            let panel = plate(w, h, GOLD);
            assert_eq!(pixel(&panel, w, 0, 0)[3], 0);
            assert_eq!(pixel(&panel, w, w - 1, h - 1)[3], 0);
            for y in 2..h - 2 {
                for x in 2..w - 2 {
                    assert_eq!(pixel(&panel, w, x, y)[3], 255);
                }
            }
        }
    }
}
