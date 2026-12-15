//! A native 20x11 FIGHT panel. The move cursor, previews and all actions still
//! belong to the normal battle controller. Start inspects the field in either layout.
#[path = "keepsakes_move_notes.rs"]
mod notes;
pub(super) use notes::effect_note;
#[cfg(test)]
pub(super) use notes::text as move_note;

use anyhow::{Context, Result};
use bevy::prelude::{Assets, Commands, Handle, Image, Rect, Sprite, Transform, default};
use crystal_core::battle::damage::MoveCategory;
use crystal_core::battle::turn::BattleMovePreview;
use crystal_core::models::max_move_pp;
use crystal_runtime::{RuntimeBattleSnapshot, RuntimeMoveCatalogSnapshot, RuntimeShellSnapshot};

use super::battle_panel::{BattlePanels, CORAL, GOLD, Ink, LAKE, MINT, NIGHT, PAPER, Panel};
use super::{
    BattleCommandMarker, BevyRuntimeShell, SOURCE_TILE_SIZE, TILE_SIZE, battle_hud_hp_pixels,
    battle_move_display_name, battle_move_menu_state, battle_window_center,
    competitive_summary_source_marker, keepsakes_enabled, mark_runtime_presentation_dirty,
    source_type_display_name, visible_hp_zone,
};

const RUST: Ink = [146, 52, 39];
const PINE: Ink = [16, 94, 81];
const SKY: Ink = [131, 201, 255];
const SLATE: Ink = [61, 92, 115];
const SHADOW: Ink = [9, 18, 36];

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum View {
    List,
    Info,
    Field,
}

pub(super) fn show(shell: &mut BevyRuntimeShell, snapshot: &RuntimeShellSnapshot, view: View) {
    if (keepsakes_enabled(snapshot) || super::minnesota_map_active(snapshot))
        && snapshot.competitive_battle.is_some()
        && shell.battle_tactics != view
    {
        shell.battle_tactics = view;
        mark_runtime_presentation_dirty(shell);
    }
}

pub(super) fn can_inspect(shell: &BevyRuntimeShell, snapshot: &RuntimeShellSnapshot) -> bool {
    shell.battle_move_cursor.is_some()
        && shell.battle_move_swap_origin.is_none()
        && shell.battle_messages.is_empty()
        && snapshot.competitive_battle.is_some()
        && super::minnesota_map_active(snapshot)
}

/// A and B both leave the inspection panel without choosing a hidden move.
pub(super) fn close_field(shell: &mut BevyRuntimeShell) -> bool {
    if shell.battle_move_cursor.is_none() || shell.battle_tactics != View::Field {
        return false;
    }
    shell.battle_tactics = View::List;
    mark_runtime_presentation_dirty(shell);
    true
}

pub(super) fn spawn(
    commands: &mut Commands,
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    battle: &RuntimeBattleSnapshot,
    panels: &mut BattlePanels,
    images: &mut Assets<Image>,
) -> Result<()> {
    let boards = draw(snapshot, shell, battle)?;
    #[cfg(feature = "voxel-view")]
    let wide = boards
        .expanded
        .map(|board| board.texture(images, &mut panels.wide_command));
    #[cfg(not(feature = "voxel-view"))]
    let wide = None;
    spawn_panel(
        commands,
        boards.compact.texture(images, &mut panels.command),
        wide,
    );
    #[cfg(feature = "location-tester")]
    commands.spawn((BattleCommandMarker, super::CompetitiveMoveMenuMarker));
    Ok(())
}

fn spawn_panel(commands: &mut Commands, image: Handle<Image>, _wide: Option<Handle<Image>>) {
    // The classic LCD needs the HP summary above the eleven-row board.
    // Keep it on the same texture but separate its sprite, so the 3D view
    // can use its existing player HUD and size the board independently.
    let part = |rect: Rect| {
        let size = rect.size() / SOURCE_TILE_SIZE as f32;
        let top = 4.0 + rect.min.y / SOURCE_TILE_SIZE as f32;
        let (x, y) = battle_window_center(0.0, top, size.x, size.y);
        (
            Sprite {
                image: image.clone(),
                rect: Some(rect),
                custom_size: Some(size * TILE_SIZE),
                ..default()
            },
            Transform::from_xyz(x, y, 6.2),
            BattleCommandMarker,
        )
    };
    commands.spawn((
        part(Rect::new(0.0, 0.0, 96.0, 24.0)),
        competitive_summary_source_marker(),
    ));
    let board = part(Rect::new(0.0, 24.0, 160.0, 112.0));
    #[cfg(feature = "voxel-view")]
    if let Some(wide) = _wide {
        let layout = super::minnesota_battle::wide::Adaptive::moves(&board.0, wide);
        commands.spawn((board, layout));
        return;
    }
    commands.spawn(board);
}

#[cfg(all(test, feature = "voxel-view"))]
#[test]
fn keepsakes_panel_separates_classic_summary_from_immersive_move_board() {
    use bevy::prelude::{Vec2, World};

    use super::{COMPETITIVE_MOVE_BOARD_HEIGHT_TILES, ImmersiveBattleReplaced};

    let mut world = World::new();
    spawn_panel(&mut world.commands(), Handle::default(), None);
    world.flush();
    let mut parts = world.query::<(&Sprite, &Transform, Option<&ImmersiveBattleReplaced>)>();
    let mut seen = [false; 2];
    for (sprite, transform, summary) in parts.iter(&world) {
        let (rect, top, width, height) = if summary.is_some() {
            (Rect::new(0.0, 0.0, 96.0, 24.0), 4.0, 12.0, 3.0)
        } else {
            (
                Rect::new(0.0, 24.0, 160.0, 112.0),
                7.0,
                20.0,
                COMPETITIVE_MOVE_BOARD_HEIGHT_TILES,
            )
        };
        let (x, y) = battle_window_center(0.0, top, width, height);
        assert_eq!(sprite.rect, Some(rect));
        assert_eq!(
            sprite.custom_size,
            Some(Vec2::new(width, height) * TILE_SIZE)
        );
        assert_eq!(transform.translation.truncate(), Vec2::new(x, y));
        seen[usize::from(summary.is_some())] = true;
    }
    assert_eq!(seen, [true, true], "the classic view needs both slices");
}

struct Entry<'a> {
    data: &'a RuntimeMoveCatalogSnapshot,
    preview: &'a BattleMovePreview,
    name: String,
    pp: u8,
    max_pp: u8,
    unavailable: Option<&'static str>,
    priority: i16,
}

pub(super) fn fixed_damage(effect: &str) -> bool {
    matches!(
        effect,
        "STATIC_DAMAGE" | "LEVEL_DAMAGE" | "SUPER_FANG" | "PSYWAVE"
    )
}

impl Entry<'_> {
    fn uses(&self) -> String {
        format!("{:>2}/{:>2}", self.pp, self.max_pp)
    }

    fn fixed(&self) -> bool {
        fixed_damage(&self.data.effect)
    }

    fn matchup(&self) -> (&'static str, &'static str, Ink) {
        if self.preview.category == MoveCategory::Status {
            return ("--", "STATUS", LAKE);
        }
        if self.preview.power.is_none() {
            return ("?", "CONDITIONAL", LAKE);
        }
        let ratio = self.preview.effectiveness;
        if ratio.numerator == 0 {
            return ("X0", "IMMUNE X0", RUST);
        }
        if self.fixed() {
            return ("FIX", "FIXED", LAKE);
        }
        match (ratio.numerator, ratio.denominator) {
            (4, 1) => ("X4", "STRONG X4", PINE),
            (2, 1) => ("X2", "STRONG X2", PINE),
            (1, 1) => ("X1", "NEUTRAL X1", LAKE),
            (1, 2) => ("X1/2", "WEAK X1/2", RUST),
            (1, 4) => ("X1/4", "WEAK X1/4", RUST),
            _ => ("?", "VARIES", LAKE),
        }
    }

    fn damage(&self) -> String {
        if self.preview.category == MoveCategory::Status {
            return "STATUS MOVE".into();
        }
        if self.preview.effectiveness.numerator == 0 && self.preview.power.is_some() {
            return "NO DAMAGE".into();
        }
        self.preview.damage_on_hit.map_or_else(
            || "VARIES".into(),
            |[low, high]| {
                if low == high {
                    format!("{low}/HIT")
                } else {
                    format!("{low}-{high}/HIT")
                }
            },
        )
    }

    fn note(&self) -> String {
        notes::text(self.data, self.preview)
    }
}

#[cfg(test)]
pub(super) fn render(
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    battle: &RuntimeBattleSnapshot,
) -> Result<Vec<u8>> {
    Ok(draw(snapshot, shell, battle)?.compact.pixels)
}

struct Boards {
    compact: Panel,
    #[cfg(feature = "voxel-view")]
    expanded: Option<Panel>,
}

fn draw(
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    battle: &RuntimeBattleSnapshot,
) -> Result<Boards> {
    let (active, selected, _, _) = battle_move_menu_state(snapshot, shell, battle)?;
    let view = snapshot
        .competitive_battle
        .as_ref()
        .context("missing battle preview")?;
    let mut rows = Vec::new();
    for (i, learned) in battle.player_moves.iter().enumerate() {
        let data = snapshot
            .moves
            .iter()
            .find(|m| m.move_id == learned.name)
            .context("missing move metadata")?;
        let preview = view
            .moves
            .get(i)
            .filter(|m| m.move_id == learned.name)
            .context("move preview out of order")?;
        rows.push(Entry {
            name: battle_move_display_name(snapshot, &learned.name).to_uppercase(),
            pp: learned.current_pp,
            max_pp: max_move_pp(data.pp, learned.pp_ups),
            unavailable: if battle.player_disabled_move.as_deref() == Some(&learned.name) {
                Some("DISABLED")
            } else if learned.current_pp == 0 {
                Some("NO PP")
            } else {
                None
            },
            priority: i16::from(preview.priority) - i16::from(view.base_priority),
            data,
            preview,
        });
    }
    let mut panel = Panel::new(160, 112);
    let mon = &active.pokemon;
    let status = super::minnesota_battle::battle_status_token(mon.status.as_deref());
    panel.summary(&mon.nickname, status, mon.hp, mon.max_hp);
    let swap = shell.battle_move_swap_origin;
    if shell.battle_tactics == View::Field && can_inspect(shell, snapshot) {
        panel.field(view);
        panel.label(65, 28, "B BACK", MINT);
        return Ok(Boards {
            compact: panel,
            #[cfg(feature = "voxel-view")]
            expanded: None,
        });
    }
    let info = shell.battle_tactics == View::Info && swap.is_none();
    if info {
        panel.details(rows.get(selected), selected, rows.len());
    } else {
        panel.list(&rows, selected, swap, battle);
    }
    #[cfg(feature = "voxel-view")]
    let expanded = super::minnesota_map_active(snapshot).then(|| {
        let mut companion = Panel::new(160, 112);
        if info || swap.is_some() {
            companion.field(view);
        } else {
            companion.details(rows.get(selected), selected, rows.len());
            companion.rect(2, 102, 104, 9, NIGHT);
            companion.label(4, 103, "UP/DOWN MOVE", PAPER);
        }
        let (left, right) = if info {
            (&companion, &panel)
        } else {
            (&panel, &companion)
        };
        let field_hint = (!info && swap.is_none()).then_some(14 + rows.len() * 11);
        two_columns(left, right, field_hint)
    });
    // The wide layout already has a companion column for the field chart.
    if can_inspect(shell, snapshot) {
        if info {
            panel.rect(42, 102, 65, 9, NIGHT);
            panel.label(41, 103, "START FIELD", MINT);
        } else {
            let y = 36 + rows.len() * 11;
            panel.rect(53, y, 107, 10, NIGHT);
            panel.label(54, y + 2, "START FIELD", MINT);
            panel.label(
                121,
                y + 2,
                if selected == rows.len() {
                    "> HELP"
                } else {
                    "> INFO"
                },
                SKY,
            );
        }
    }
    Ok(Boards {
        compact: panel,
        #[cfg(feature = "voxel-view")]
        expanded,
    })
}

#[cfg(feature = "voxel-view")]
fn two_columns(left: &Panel, right: &Panel, field_hint: Option<usize>) -> Panel {
    use super::minnesota_battle::wide::MOVES_WIDTH;
    const PAD: usize = 6;
    let mut board = super::minnesota_battle::plate(MOVES_WIDTH, 88, MINT);
    for (x, panel) in [(PAD, left), (MOVES_WIDTH - 160 - PAD, right)] {
        for y in 0..88 {
            let from = (y + 24) * 160 * 4;
            let dest = (y * MOVES_WIDTH + x) * 4;
            board.pixels[dest..dest + 640].copy_from_slice(&panel.pixels[from..from + 640]);
        }
    }
    let center = MOVES_WIDTH / 2;
    board.rect(center - 1, 3, 1, 82, SLATE);
    board.rect(center - 1, 10, 1, 68, MINT);
    board.rect(center - 2, 39, 3, 11, NIGHT);
    super::northstar_window::star(&mut board, center - 1, 44, GOLD);
    if let Some(y) = field_hint {
        board.rect(PAD + 115, y, 44, 7, NIGHT);
        board.label(PAD + 116, y, "> FIELD", MINT);
    }
    board
}

impl Panel {
    fn field(&mut self, view: &crystal_runtime::RuntimeCompetitiveBattleSnapshot) {
        use crystal_core::battle::damage::Weather;
        use crystal_core::models::pokemon::Stat;

        self.rect(0, 24, 160, 88, NIGHT);
        self.rect(0, 24, 160, 1, MINT);
        let turn = view.turn.saturating_add(1).min(9999);
        self.label(4, 28, &format!("TURN {turn}"), PAPER);
        let weather = match view.weather {
            Weather::None => "CLEAR".to_owned(),
            Weather::Sun => format!("SUN {}", view.weather_turns),
            Weather::Rain => format!("RAIN {}", view.weather_turns),
            Weather::Sandstorm => format!("SAND {}", view.weather_turns),
        };
        self.label(156 - weather.len() * 6, 28, &weather, GOLD);
        for (side, (team, stages, accent)) in [
            ("YOU", &view.player_boosts, MINT),
            ("FOE", &view.enemy_boosts, CORAL),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 38 + 37 * side;
            self.rect(1, y, 158, 11, LAKE);
            self.label(4, y + 2, team, accent);
            let mut x = 29;
            for (name, turns) in ["REF", "LGT", "SAFE"].into_iter().zip(view.screens[side]) {
                if turns > 0 {
                    self.label(x, y + 2, &format!("{name}{}", turns.min(9)), GOLD);
                    x += 30;
                }
            }
            if x == 29 {
                self.label(x, y + 2, "NO SCREENS", SKY);
            }
            if view.spikes[side] {
                self.label(120, y + 2, "SPIKES", CORAL);
            }
            for (i, (stat, name)) in [
                (Stat::Attack, "ATK"),
                (Stat::Defense, "DEF"),
                (Stat::SpecialAttack, "SPA"),
                (Stat::SpecialDefense, "SPD"),
                (Stat::Speed, "SPE"),
                (Stat::Accuracy, "ACC"),
                (Stat::Evasion, "EVA"),
            ]
            .into_iter()
            .enumerate()
            {
                let x = 5 + i * 22;
                let value = stages.get(&stat).copied().unwrap_or_default();
                self.label(x, y + 14, name, PAPER);
                if value == 0 {
                    self.rect(x + 5, y + 27, 7, 2, SLATE);
                } else {
                    let ink = if value > 0 { MINT } else { CORAL };
                    self.label(x + 3, y + 24, &format!("{value:+}"), ink);
                }
            }
        }
    }

    fn summary(&mut self, nickname: &str, status: Option<&str>, hp: u16, max_hp: u16) {
        // The upper-right 8x3 tiles belong to the opponent.
        self.rect(0, 0, 96, 24, NIGHT);
        self.rect(0, 0, 96, 1, SLATE);
        self.rect(5, 0, 29, 1, MINT);
        self.rect(36, 0, 3, 1, MINT);
        let name = nickname.to_uppercase().chars().take(10).collect::<String>();
        self.label(5, 3, &name, PAPER);
        if let Some(status) = status {
            self.rect(70, 2, 22, 9, CORAL);
            self.label(73, 3, status, NIGHT);
        } else {
            self.label(78, 3, "HP", MINT);
        }
        let ticks = battle_hud_hp_pixels(hp, max_hp);
        let ink = match visible_hp_zone(ticks) {
            0 => CORAL,
            1 => GOLD,
            _ => MINT,
        };
        let width = (usize::from(ticks) * 40).div_ceil(48);
        self.rect(5, 14, 40, 5, SLATE);
        self.rect(5, 14, width, 5, ink);
        for x in [15, 25, 35] {
            self.rect(x, 14, 1, 2, NIGHT);
        }
        self.label(50, 13, &format!("{hp:>3}/{max_hp}"), PAPER);
    }

    fn list(
        &mut self,
        rows: &[Entry<'_>],
        selected: usize,
        swap: Option<usize>,
        battle: &RuntimeBattleSnapshot,
    ) {
        self.rect(0, 24, 160, 88, NIGHT);
        self.rect(0, 24, 160, 1, MINT);
        if let Some(origin) = swap {
            self.label(4, 27, &format!("SWAP MOVE {} WITH", origin + 1), GOLD);
        } else {
            self.title(4, 27, "MOVE", PAPER);
            self.rect(37, 26, 40, 9, LAKE);
            self.label(40, 27, "SELECT", GOLD);
            self.label(80, 27, "SWAP", PAPER);
        }
        self.label(111, 27, "PP", MINT);
        self.label(139, 27, "FOE", MINT);
        for (index, entry) in rows.iter().enumerate() {
            self.move_row(
                entry,
                36 + index * 11,
                index == selected,
                swap == Some(index),
            );
        }

        // Cancel follows the final learned move even on a one-move partner.
        let y = 36 + rows.len() * 11;
        let cancel = selected == rows.len();
        if cancel {
            self.rect(1, y, 62, 10, GOLD);
            self.label(3, y + 2, ">", NIGHT);
        }
        self.label(16, y + 2, "CANCEL", if cancel { NIGHT } else { SKY });
        if let Some(origin) = swap {
            let hint = if cancel || origin == selected {
                "SELECT CLEAR"
            } else {
                "SELECT SWAP"
            };
            self.label(84, y + 2, hint, GOLD);
            self.rect(0, 90, 160, 1, SLATE);
            if let Some(source) = rows.get(origin) {
                self.label(4, 92, "FROM", MINT);
                self.label(36, 92, &source.name, PAPER);
            }
            self.label(4, 103, "TO", GOLD);
            self.label(
                36,
                103,
                rows.get(selected).map_or("CANCEL", |row| row.name.as_str()),
                PAPER,
            );
            return;
        }
        self.rect(70, y + 1, 9, 9, LAKE);
        self.label(72, y + 2, "B", GOLD);
        self.label(84, y + 2, "BACK", PAPER);
        self.label(117, y + 2, if cancel { "> HELP" } else { "> INFO" }, MINT);
        self.rect(0, 90, 160, 1, SLATE);
        if let Some(row) = rows.get(selected) {
            self.identity(row, 92);
            self.label(4, 103, &row.damage(), PAPER);
            if let Some(reason) = row.unavailable {
                self.label(108, 103, reason, CORAL);
            } else if battle.enemy_substitute_hp > 0 {
                self.label(101, 103, "FOE DECOY", GOLD);
            } else if let Some(bounds) = row.preview.damage_on_hit {
                self.label(88, 103, "FOE", CORAL);
                let enemy = &battle.enemy_pokemon;
                self.forecast(enemy.hp, enemy.max_hp, bounds);
            }
        } else {
            self.label(4, 92, "BACK TO COMMANDS", GOLD);
            self.label(4, 103, "RIGHT FOR THE MOVE GUIDE", PAPER);
        }
    }

    fn move_row(&mut self, row: &Entry<'_>, y: usize, selected: bool, origin: bool) {
        let (face, ink, trim) = if selected {
            (GOLD, NIGHT, [255, 230, 152])
        } else if origin {
            (MINT, NIGHT, PAPER)
        } else {
            (LAKE, PAPER, SLATE)
        };
        self.rect(2, y, 156, 10, face);
        self.rect(1, y + 1, 158, 8, face);
        self.rect(3, y, 154, 1, trim);
        if origin || selected {
            self.label(2, y + 2, if origin { "+" } else { ">" }, NIGHT);
        }
        self.rect(7, y + 1, 8, 9, SHADOW);
        let (_, hue) = self.move_icon(row, 7, y + 2);
        if !selected && !origin {
            self.rect(2, y + 2, 2, 6, hue);
        }
        self.label(
            16,
            y + 2,
            &row.name.chars().take(15).collect::<String>(),
            ink,
        );
        if let Some(reason) = row.unavailable {
            self.rect(107, y + 1, 51, 9, RUST);
            self.label(109, y + 2, reason, PAPER);
            return;
        }

        let low = row.pp <= row.max_pp / 4;
        let pp_ink = match (low, selected || origin) {
            (true, true) => RUST,
            (true, false) => GOLD,
            _ => ink,
        };
        // Keep five digits clear of the multiplier and the final name glyph.
        let pp_x = if row.name.chars().count() >= 15 {
            106
        } else {
            102
        };
        self.label(pp_x, y + 2, &row.uses(), pp_ink);
        let width = 27 * usize::from(row.pp.min(row.max_pp)) / usize::from(row.max_pp.max(1));
        self.rect(pp_x + 1, y + 10, 27, 1, SHADOW);
        self.rect(
            pp_x + 1,
            y + 10,
            width.max(1),
            1,
            if low { CORAL } else { MINT },
        );

        let (ratio, _, accent) = row.matchup();
        let background = if accent == LAKE { NIGHT } else { accent };
        self.rect(136, y + 1, 24, 9, background);
        self.label(148 - ratio.len() * 3, y + 2, ratio, PAPER);
    }

    // Project one non-critical hit onto the same 48 ticks as the visible foe bar.
    // Mint remains, gold is roll-dependent, coral is lost even on the lowest roll.
    fn forecast(&mut self, hp: u16, max_hp: u16, [low, high]: [u16; 2]) {
        self.rect(109, 104, 48, 5, SLATE);
        for (damage, color) in [(0, CORAL), (low, GOLD), (high, MINT)] {
            let fill = battle_hud_hp_pixels(hp.saturating_sub(damage), max_hp);
            self.rect(109, 104, usize::from(fill), 5, color);
        }
        for x in [121, 133, 145] {
            self.rect(x, 104, 1, 2, NIGHT);
        }
    }

    fn move_icon<'a>(&mut self, row: &'a Entry<'_>, x: usize, y: usize) -> (&'a str, Ink) {
        let name = source_type_display_name(&row.preview.move_type).unwrap_or("???");
        let (color, icon) = type_icon(name);
        for (line, bits) in icon.into_iter().enumerate() {
            for col in 0..7 {
                if bits & (64 >> col) != 0 {
                    self.rect(x + col, y + line, 1, 1, color);
                }
            }
        }
        (name, color)
    }

    fn identity(&mut self, row: &Entry<'_>, y: usize) {
        let (name, color) = self.move_icon(row, 4, y);
        self.label(14, y, name, color);
        let kind = match row.preview.category {
            MoveCategory::Special => "SPECIAL",
            MoveCategory::Physical => "PHYSICAL",
            MoveCategory::Status => "STATUS",
        };
        self.label(68, y, kind, PAPER);
        if row.preview.stab && row.preview.power.is_some() && !row.fixed() {
            self.rect(126, y - 1, 32, 9, GOLD);
            self.label(130, y, "STAB", NIGHT);
        }
    }

    fn details(&mut self, entry: Option<&Entry<'_>>, index: usize, count: usize) {
        self.rect(0, 24, 160, 88, NIGHT);
        self.rect(0, 24, 160, 12, LAKE);
        self.rect(0, 24, 160, 1, MINT);
        self.rect(0, 48, 160, 52, PAPER);
        self.rect(0, 100, 160, 1, SLATE);
        self.label(4, 103, "< LIST", MINT);
        self.label(51, 103, "^v MOVE", PAPER);
        let Some(row) = entry else {
            self.label(4, 27, "MOVE GUIDE", GOLD);
            for (x, ink, label) in [
                (4, MINT, "HP LEFT"),
                (59, GOLD, "ROLL"),
                (103, CORAL, "HP LOST"),
            ] {
                self.rect(x, 39, 5, 5, ink);
                self.label(x + 8, 38, label, PAPER);
            }
            for (i, (key, meaning)) in [
                ("STAB", "SAME TYPE BONUS X1.5"),
                ("PRI", "HIGHER MOVES FIRST"),
                ("FOE", "TYPE MULTIPLIER"),
                ("/HIT", "RANGE BEFORE CRITS"),
                ("", "AND DECOYS"),
            ]
            .into_iter()
            .enumerate()
            {
                self.label(4, 51 + 10 * i, key, PINE);
                self.label(38, 51 + 10 * i, meaning, NIGHT);
            }
            self.label(116, 103, "A BACK", GOLD);
            return;
        };
        self.rect(2, 26, 21, 9, MINT);
        self.label(4, 27, &format!("{}/{}", index + 1, count), NIGHT);
        self.label(
            26,
            27,
            &row.name.chars().take(16).collect::<String>(),
            PAPER,
        );
        self.label(128, 27, &row.uses(), GOLD);
        self.identity(row, 38);
        let power = if row.preview.category == MoveCategory::Status || row.fixed() {
            "--".into()
        } else {
            row.preview
                .power
                .map_or_else(|| "?".into(), |p| p.to_string())
        };
        self.label(3, 50, &format!("PWR{power:>3}"), NIGHT);
        self.rect(42, 48, 77, 11, [204, 245, 223]);
        self.label(45, 50, &format!("BASE ACC {}%", row.preview.accuracy), PINE);
        self.label(124, 50, &format!("PRI{:+}", row.priority), NIGHT);
        let (_, summary, ink) = row.matchup();
        self.rect(0, 59, 160, 11, LAKE);
        self.rect(0, 59, 72, 11, ink);
        for dy in 0..11 {
            self.rect(72, 59 + dy, 6 - dy / 2, 1, ink);
        }
        self.label(4, 61, summary, PAPER);
        if row.preview.category != MoveCategory::Status {
            let hit = row.damage();
            self.label(157 - hit.len() * 6, 61, &hit, GOLD);
        }
        for (line, text) in super::wrap_boot_text_for_box(&row.note(), 25, 3)
            .iter()
            .enumerate()
        {
            self.label(4, 72 + line * 9, text, NIGHT);
        }
        if let Some(reason) = row.unavailable {
            self.label(107, 103, reason, CORAL);
        } else {
            self.rect(119, 102, 38, 9, GOLD);
            self.label(123, 103, "A USE", NIGHT);
        }
    }
}

/// Return the light ink and seven pixel rows for a displayed uppercase type.
pub(super) fn type_icon(name: &str) -> (Ink, [u8; 7]) {
    match name {
        "NORMAL" => ([238, 216, 188], [28, 34, 65, 73, 65, 34, 28]),
        "FIRE" => ([255, 144, 98], [8, 25, 59, 63, 107, 73, 62]),
        "WATER" => ([106, 203, 255], [8, 8, 28, 62, 95, 79, 62]),
        "GRASS" => ([158, 228, 122], [7, 31, 59, 54, 110, 88, 64]),
        "ELECTRIC" => ([255, 222, 91], [14, 28, 56, 127, 14, 28, 56]),
        "ICE" => ([170, 240, 255], [73, 42, 28, 127, 28, 42, 73]),
        "FIGHTING" => ([247, 146, 106], [20, 62, 127, 95, 127, 62, 62]),
        "FLYING" => ([175, 215, 255], [15, 30, 56, 126, 112, 120, 64]),
        "POISON" => ([232, 149, 255], [8, 28, 54, 127, 34, 62, 28]),
        "GROUND" => ([230, 179, 111], [8, 28, 54, 99, 0, 127, 62]),
        "ROCK" => ([228, 209, 147], [28, 34, 77, 93, 99, 34, 28]),
        "BUG" => ([206, 230, 104], [34, 28, 62, 107, 42, 107, 28]),
        "GHOST" => ([188, 165, 255], [28, 62, 107, 107, 127, 127, 85]),
        "STEEL" => ([195, 210, 230], [28, 62, 99, 107, 99, 62, 28]),
        "PSYCHIC" => ([255, 143, 187], [0, 28, 34, 93, 34, 28, 0]),
        "DRAGON" => ([164, 161, 255], [34, 54, 127, 93, 62, 28, 20]),
        "DARK" => ([193, 178, 197], [28, 48, 96, 96, 113, 62, 28]),
        "FAIRY" => ([255, 178, 222], [8, 42, 28, 119, 28, 42, 8]),
        _ => (PAPER, [28, 34, 2, 4, 8, 0, 8]),
    }
}

#[cfg(test)]
mod tests {
    use super::{CORAL, GOLD, Ink, MINT, Panel, SLATE};

    #[test]
    fn keepsakes_tactics_forecast_shows_one_hit_on_the_hud_scale() {
        let mut panel = Panel::new(160, 112);
        let sample = |panel: &Panel, tick: usize| -> Ink {
            let start = (107 * 160 + 109 + tick) * 4;
            panel.pixels[start..start + 3]
                .try_into()
                .expect("one RGB pixel")
        };
        panel.forecast(36, 48, [8, 14]);
        for tick in 0..48 {
            let expected = match tick {
                0..22 => MINT,
                22..28 => GOLD,
                28..36 => CORAL,
                _ => SLATE,
            };
            assert_eq!(sample(&panel, tick), expected, "HP tick {tick}");
        }
        panel.forecast(1, 384, [0, 0]);
        assert_eq!(sample(&panel, 0), MINT);
        assert_eq!(sample(&panel, 1), SLATE);
        panel.forecast(1, 384, [10, 20]);
        assert_eq!(sample(&panel, 0), CORAL);
        assert_eq!(sample(&panel, 1), SLATE);
    }

    #[test]
    fn keepsakes_tactics_guide_and_summary_respect_the_classic_cutout() {
        let mut panel = Panel::new(160, 112);
        panel.summary("BOREALYNX", Some("PAR"), 234, 300);
        panel.details(None, 4, 4);
        for (i, pixel) in panel.pixels.as_chunks::<4>().0.iter().enumerate() {
            let visible = i / 160 >= 24 || i % 160 < 96;
            assert_eq!(pixel[3], if visible { 255 } else { 0 }, "pixel {i}");
        }
    }
}
