//! One retained result per level-gaining award. The battle and even the
//! recipient's species may already have changed when the result is shown.
use std::cmp::Ordering;

use bevy::prelude::{Assets, Commands, Image, Sprite, Transform, default};
use crystal_assets::AssetRoot;
use crystal_core::models::Pokemon;
use crystal_core::models::pokemon::CalculatedStats;
use crystal_core::systems::battle_rewards::BattleRewardOutcome;
use crystal_runtime::RuntimeShellSnapshot;

use super::battle_panel::{CORAL, GOLD, Ink, LAKE, MINT, NIGHT, PAPER, Panel};
use super::northstar_journal::glyph;
use super::northstar_lcd::{CINNAMON, CREAM};
use super::{
    BattleCommandMarker, BevyRuntimeShell, PLAYFIELD_LEFT, PLAYFIELD_TOP, PokemonSpriteSide,
    RenderedTilesetArt, SOURCE_TILE_SIZE, TILE_SIZE, battle_padded_frontpic, menu_pokemon,
    northstar_opening, pokemon_asset_id_for_dvs, pokemon_frame_for_art, visible_pokemon_is_shiny,
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct VisibleBattleLevelStats {
    pub(super) trigger_message: String,
    pub(super) triggered: bool,
    pub(super) active: bool,
    pub(super) frames_before_input: u8,
    pub(super) nickname: String,
    pub(super) frontpic: String,
    pub(super) shiny: bool,
    pub(super) level_before: u8,
    pub(super) level_after: u8,
    pub(super) before: CalculatedStats,
    pub(super) after: CalculatedStats,
}

pub(super) fn stage(
    shell: &mut BevyRuntimeShell,
    scene: &RuntimeShellSnapshot,
    outcome: &BattleRewardOutcome,
) {
    stage_after(shell, scene, outcome, &[]);
}

/// A double knockout can grant two levels in separate, consecutive awards.
pub(super) fn stage_after(
    shell: &mut BevyRuntimeShell,
    scene: &RuntimeShellSnapshot,
    outcome: &BattleRewardOutcome,
    earlier: &[BattleRewardOutcome],
) {
    let recipients = &outcome.recipient_outcomes;
    let member = |index| scene.party.slots.iter().find(|slot| slot.index == index);
    let mut enqueue =
        |pokemon: &Pokemon, nickname: &str, level_before, level_after, before, after| {
            shell.battle_level_stats.push_back(VisibleBattleLevelStats {
                trigger_message: format!("{nickname} grew to\nlevel {level_after}!"),
                triggered: false,
                active: false,
                frames_before_input: 0,
                nickname: nickname.to_owned(),
                frontpic: pokemon_asset_id_for_dvs(&pokemon.species.id, pokemon.dvs),
                shiny: visible_pokemon_is_shiny(pokemon),
                level_before,
                level_after,
                before,
                after,
            });
        };
    for (i, award) in recipients.iter().enumerate() {
        if award.level_after <= award.level_before {
            continue;
        }
        let index = award.party_index;
        let Some(slot) = member(index) else { continue };
        // A battler holding Exp. Share can earn two consecutive awards.
        let before = recipients[..i]
            .iter()
            .rev()
            .chain(earlier.iter().rev().flat_map(|award| award.recipient_outcomes.iter().rev()))
            .find(|previous| previous.party_index == index)
            .map_or_else(
                || CalculatedStats::from(&slot.pokemon),
                |previous| previous.stats_after,
            );
        enqueue(
            &slot.pokemon,
            &award.nickname,
            award.level_before,
            award.level_after,
            before,
            award.stats_after,
        );
    }
    // Single-recipient rewards need not carry a separate party breakdown.
    if recipients.is_empty()
        && outcome.level_after > outcome.level_before
        && let Some(index) = scene
            .battle
            .as_ref()
            .and_then(|b| b.active_player_party_index)
        && let Some(slot) = member(index)
        && let Some(after) = outcome.evolution.cancel_snapshot.as_deref().or_else(|| {
            shell
                .shell
                .session()
                .state()
                .storage
                .party
                .pokemon
                .get(index)?
                .as_ref()
        })
    {
        enqueue(
            &slot.pokemon,
            &slot.pokemon.nickname,
            outcome.level_before,
            outcome.level_after,
            CalculatedStats::from(&slot.pokemon),
            CalculatedStats::from(after),
        );
    }
}

impl VisibleBattleLevelStats {
    pub(super) fn sparkle_step(&self) -> usize {
        usize::from(self.frames_before_input / 4)
    }

    fn rows(&self) -> [(&'static str, u16, u16); 6] {
        let (old, new) = (self.before, self.after);
        [
            ("MAX HP", old.max_hp, new.max_hp),
            ("ATTACK", old.attack, new.attack),
            ("DEFENSE", old.defense, new.defense),
            ("SPCL.ATK", old.special_attack, new.special_attack),
            ("SPCL.DEF", old.special_defense, new.special_defense),
            ("SPEED", old.speed, new.speed),
        ]
    }

    pub(super) fn text(&self) -> String {
        // The 80x24 text client's dialogue panel has four content lines.
        let [hp, attack, defense, special_attack, special_defense, speed] =
            self.rows().map(|(label, old, new)| {
                let gain = i32::from(new) - i32::from(old);
                format!("{label} {new} ({gain:+})")
            });
        format!(
            "{} LV {} → {}\n{hp:<16} · {speed}\n{attack:<16} · {special_attack}\n{defense:<16} · {special_defense}",
            self.nickname, self.level_before, self.level_after
        )
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    stats: &VisibleBattleLevelStats,
    art: &mut RenderedTilesetArt,
    root: &AssetRoot,
    images: &mut Assets<Image>,
) {
    let reduced_motion = northstar_opening::prefers_reduced_motion();
    let panel = render(stats, reduced_motion);
    commands.spawn((
        panel.sprite(images, &mut art.battle_panels.level_up, 0., 0., 4.0),
        BattleCommandMarker,
    ));
    spawn_portrait(commands, &stats.frontpic, stats.shiny, art, root, images);
}

pub(super) fn spawn_portrait(
    commands: &mut Commands,
    frontpic: &str,
    shiny: bool,
    art: &mut RenderedTilesetArt,
    root: &AssetRoot,
    images: &mut Assets<Image>,
) {
    // Art is optional. A missing front picture must never hide earned stats.
    let Some(frame) =
        pokemon_frame_for_art(art, root, frontpic, PokemonSpriteSide::Front, shiny, images)
    else {
        return;
    };
    let frame = battle_padded_frontpic(art, images, &frame).unwrap_or(frame);
    let frame = art.portraits.present(frame, images);
    let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
    let mut portrait = commands.spawn((
        Sprite {
            image: frame.handle,
            custom_size: Some(frame.size * scale),
            ..default()
        },
        Transform::from_xyz(
            PLAYFIELD_LEFT + 33. * scale,
            PLAYFIELD_TOP - 30. * scale,
            4.1,
        ),
        BattleCommandMarker,
    ));
    if !northstar_opening::prefers_reduced_motion() {
        portrait.insert(menu_pokemon::Portrait);
    }
}

const SKY: Ink = [145, 208, 255];
const DIM: Ink = [160, 185, 210];
const DEEP: Ink = [10, 20, 42];

fn render(stats: &VisibleBattleLevelStats, reduced_motion: bool) -> Panel {
    let mut panel = Panel::new(160, 144);
    panel.rect(0, 0, 160, 144, NIGHT);
    sunrise(
        &mut panel,
        if reduced_motion {
            0
        } else {
            stats.sparkle_step()
        },
    );
    headline(&mut panel, stats);
    panel.rect(0, 61, 160, 1, GOLD);
    for (i, (name, old, new)) in stats.rows().into_iter().enumerate() {
        let top = 63 + i * 11;
        panel.rect(0, top, 160, 11, if i % 2 == 0 { PAPER } else { CREAM });
        panel.rect(0, top, 15, 11, if i % 2 == 0 { LAKE } else { NIGHT });
        let gain = i32::from(new) - i32::from(old);
        let (ink, fill) = match gain.cmp(&0) {
            Ordering::Greater => (MINT, [18, 65, 72]),
            Ordering::Less => (CORAL, [73, 35, 53]),
            Ordering::Equal => (DIM, LAKE),
        };
        let y = top + 2;
        stat_icon(&mut panel, i, y);
        panel.label(18, y, name, NIGHT);
        panel.label(73, y, &format!("{old:>3}"), LAKE);
        panel.label(95, y, "→", CINNAMON);
        panel.title(102, y, &format!("{new:>3}"), NIGHT);
        panel.rect(128, top + 1, 28, 9, fill);
        panel.rect(127, top + 2, 30, 7, fill);
        let change = format!("{gain:+}");
        panel.title(142 - change.len() * 7 / 2, y, &change, ink);
    }
    panel.rect(0, 130, 160, 14, DEEP);
    if stats.frames_before_input == 0 {
        panel.rect(7, 136, 31, 1, LAKE);
        panel.rect(121, 136, 31, 1, LAKE);
        for x in [39, 119] {
            panel.rect(x - 1, 136, 3, 1, SKY);
            panel.rect(x, 135, 1, 3, SKY);
        }
        panel.rect(48, 133, 11, 8, GOLD);
        panel.rect(49, 132, 9, 10, GOLD);
        panel.label(51, 133, "A", NIGHT);
        panel.label(63, 133, "CONTINUE", PAPER);
    }
    panel
}

fn stat_icon(panel: &mut Panel, index: usize, y: usize) {
    let (ink, rows) = [
        (CORAL, [54, 127, 127, 127, 62, 28, 8]),
        (GOLD, [3, 7, 14, 28, 56, 24, 38]),
        (SKY, [8, 62, 121, 121, 58, 28, 8]),
        ([255, 156, 196], [8, 42, 28, 119, 28, 42, 8]),
        ([181, 164, 255], [8, 28, 54, 99, 54, 28, 8]),
        (MINT, [6, 12, 24, 63, 6, 12, 24]),
    ][index];
    for (row, bits) in rows.into_iter().enumerate() {
        for x in 0..7 {
            if bits & (64 >> x) != 0 {
                panel.rect(6 + x, y + row, 1, 1, ink);
            }
        }
    }
}

fn headline(panel: &mut Panel, stats: &VisibleBattleLevelStats) {
    // Tight, forward-slanted lettering with a warm bevel on the bottom.
    for (x, letter) in [67, 78, 89, 100, 111, 126, 137, 149]
        .into_iter()
        .zip(b"LEVELUP!")
    {
        large_glyph(panel, x, 6, *letter);
    }
    let name = stats.nickname.to_uppercase();
    let len = name.chars().count();
    if len <= 13 {
        panel.title(111 - len * 7 / 2, 27, &name, PAPER);
    } else if len <= 15 {
        panel.label(111 - len * 3, 27, &name, PAPER);
    } else {
        let short = name.chars().take(14).chain(['…']).collect::<String>();
        panel.label(66, 27, &short, PAPER);
    }
    let old = format!("LV {}", stats.level_before);
    let new = stats.level_after.to_string();
    let left = 111 - (old.len() * 6 + 18 + new.len() * 12) / 2;
    panel.label(left, 45, &old, SKY);
    let arrow = left + old.len() * 6 + 3;
    for dy in 0usize..9 {
        panel.rect(arrow, 44 + dy, 10 - dy.abs_diff(4), 1, MINT);
        if dy.abs_diff(4) > 1 {
            panel.rect(arrow, 44 + dy, 5, 1, NIGHT);
        }
    }
    for (i, digit) in new.bytes().enumerate() {
        large_glyph(panel, arrow + 15 + i * 12, 41, digit);
    }
}

fn large_glyph(panel: &mut Panel, x: usize, y: usize, c: u8) {
    let rows = match c {
        b'L' => [8, 8, 8, 8, 8, 8, 15],
        b'E' => [15, 8, 8, 14, 8, 8, 15],
        b'V' => [9, 9, 9, 9, 9, 6, 6],
        b'U' => [9, 9, 9, 9, 9, 9, 6],
        b'P' => [14, 9, 9, 14, 8, 8, 8],
        b'!' => [8, 8, 8, 8, 8, 0, 8],
        _ => glyph(c),
    };
    let width = if c.is_ascii_digit() { 5 } else { 4 };
    for (row, bits) in rows.into_iter().enumerate() {
        for col in 0..width {
            if bits & (1 << (width - 1 - col)) == 0 {
                continue;
            }
            let left = x + 2 * col + if width == 4 { (6 - row) / 2 } else { 0 };
            let top = y + 2 * row;
            let face = if row < 3 { [255, 235, 150] } else { GOLD };
            panel.rect(left, top + 2, 3, 2, [150, 73, 38]);
            panel.rect(left, top, 3, 2, face);
        }
    }
}

pub(super) fn sunrise(panel: &mut Panel, drift: usize) {
    // The sun and lake sit behind the portrait. Fade the shoreline into
    // the dark sky before it reaches the name and level.
    for y in 0usize..49 {
        for x in 0usize..66 {
            let dx = x.abs_diff(33);
            let dy = y.abs_diff(32);
            let radius = dx * dx + dy * dy;
            let sky = match radius {
                0..=440 if y < 29 => [255, 218, 134],
                0..=440 => [255, 237, 166],
                441..=490 => GOLD,
                491..=600 => [72, 185, 182],
                601..=780 => [41, 127, 148],
                781..=970 => [33, 83, 115],
                971..=1160 => [25, 52, 84],
                _ => NIGHT,
            };
            panel.rect(x, y, 1, 1, sky);
        }
    }
    for (x, height) in [(2, 15), (8, 10), (13, 6), (52, 7), (57, 13), (63, 9)] {
        for y in 0..height {
            let half = (y / 3).min(x);
            panel.rect(x - half, 49 - height + y, 2 * half + 1, 1, NIGHT);
        }
    }
    for (y, half) in [32, 30, 32, 25, 28, 22, 24, 28, 21, 18, 20]
        .into_iter()
        .enumerate()
    {
        panel.rect(33 - half, 49 + y, half * 2, 1, LAKE);
    }
    for (x, y, width) in [
        (17, 49, 33),
        (25, 50, 16),
        (21, 52, 24),
        (15, 54, 9),
        (42, 54, 7),
        (6, 51, 7),
        (54, 51, 4),
        (9, 56, 4),
        (49, 57, 8),
    ] {
        panel.rect(x, y, width, 1, if y < 51 { GOLD } else { MINT });
    }
    panel.rect(12, 56, 42, 2, DEEP);
    panel.rect(19, 55, 28, 4, DEEP);
    for (x, y, r, ink) in [
        (7, 14, 2, GOLD),
        (16, 4, 1, PAPER),
        (42, 18, 2, [255; 3]),
        (29, 6, 2, MINT),
        (46, 6, 0, GOLD),
        (53, 9, 3, GOLD),
        (5, 30, 1, MINT),
        (60, 25, 2, PAPER),
        (14, 39, 2, PAPER),
        (49, 42, 1, GOLD),
        (62, 4, 0, PAPER),
        (20, 21, 1, [255; 3]),
        (9, 34, 0, GOLD),
    ] {
        let y = y + drift;
        panel.rect(x - r, y, 1 + r * 2, 1, ink);
        panel.rect(x, y - r, 1, 1 + r * 2, ink);
        if r == 3 {
            panel.rect(x - 1, y - 1, 3, 3, ink);
            panel.rect(x, y, 1, 1, PAPER);
        }
    }
}

#[cfg(test)]
mod tests {
    use crystal_core::models::pokemon::CalculatedStats;

    use super::{GOLD, MINT, VisibleBattleLevelStats, render};

    #[test]
    fn level_100_keeps_the_gains_readable_through_the_input_delay() {
        let before = CalculatedStats {
            max_hp: 399,
            attack: 250,
            defense: 180,
            special_attack: 205,
            special_defense: 160,
            speed: 100,
        };
        let mut stats = VisibleBattleLevelStats {
            trigger_message: String::new(),
            triggered: true,
            active: true,
            frames_before_input: 30,
            nickname: "A VERY LONG NAME".into(),
            frontpic: "borealynx".into(),
            shiny: false,
            level_before: 99,
            level_after: 100,
            before,
            after: CalculatedStats {
                max_hp: 402,
                ..before
            },
        };
        let opening = render(&stats, false);
        let still = render(&stats, true);
        stats.frames_before_input = 1;
        assert_eq!(still.pixels, render(&stats, true).pixels);
        assert_ne!(opening.pixels, still.pixels);

        stats.frames_before_input = 0;
        let ready = render(&stats, true);
        let rows = 61 * 160 * 4..130 * 160 * 4;
        assert_eq!(opening.pixels[rows.clone()], ready.pixels[rows]);
        let has_ink = |pixels: &[u8], x, y, width: usize, color| {
            (y..y + 7).any(|row: usize| {
                let offset = (row * 160 + x) * 4;
                pixels[offset..offset + width * 4]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|p| p[..3] == color)
            })
        };
        assert!(
            has_ink(&ready.pixels, 140, 42, 13, GOLD),
            "third level digit"
        );
        assert!(has_ink(&ready.pixels, 127, 65, 30, MINT), "HP gain");
        assert!(
            !has_ink(&ready.pixels, 127, 76, 30, MINT),
            "unchanged attack"
        );
        assert!(!has_ink(&still.pixels, 48, 133, 11, GOLD));
        assert!(has_ink(&ready.pixels, 48, 133, 11, GOLD), "confirm key");
    }
}
