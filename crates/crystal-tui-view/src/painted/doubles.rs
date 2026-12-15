//! Painted doubles use the same portrait grid for commands and finite replays.

use crystal_runtime::{RuntimeBattleSnapshot, RuntimeDoublePicture, RuntimeShellSnapshot};
use ratatui::{buffer::Buffer, layout::Rect, style::Color};

use super::{GOLD, GREEN, INK, PAPER, PaintedRenderer, health, paint_effect_at, put, rgb};
use crate::VisibleBattleReplayPiece;

/// Presentation of one battler at a sampled frame, in source field pixels.
#[derive(Debug, Clone, Copy)]
pub struct DoubleReplayPose {
    pub offset: [f32; 2],
    /// A scale of zero hides the picture while retaining its health display.
    pub scale: f32,
    /// Amount of white mixed into the portrait, from zero to one.
    pub flash: f32,
    pub hp: u16,
    /// The picture drops behind its own baseline during a knockout.
    pub fainting: bool,
}

/// A release or impact particle projected by the shared battle presentation.
#[derive(Debug, Clone, Copy)]
pub struct DoubleReplayParticle {
    pub center: [f32; 2],
    pub color: [u8; 3],
    pub radius: u8,
}

/// A compact visual sample. Positions are foes left to right, then allies.
/// Only the painted view uses it. Snapshots and commands stay on live state.
#[derive(Debug, Clone)]
pub struct DoubleReplayFrame {
    slots: [Option<Battler>; 4],
    centers: [[f32; 2]; 4],
    pub actor: Option<usize>,
    pub targets: [bool; 4],
    pub poses: [DoubleReplayPose; 4],
    pub particles: Vec<DoubleReplayParticle>,
}

#[derive(Debug, Clone)]
struct Battler {
    label: String,
    picture: Picture,
    max_hp: u16,
}

#[derive(Debug, Clone)]
enum Picture {
    Hidden,
    Substitute,
    Pokemon(String),
}

impl DoubleReplayFrame {
    /// Captures the visible lineup at the given source field centers. Hide
    /// allies during the opponent's opening. Returns `None` outside doubles.
    pub fn capture(
        snapshot: &RuntimeShellSnapshot,
        centers: [[f32; 2]; 4],
        hide_allies: bool,
    ) -> Option<Self> {
        let battle = snapshot.battle.as_ref().filter(|battle| battle.is_double)?;
        let mut frame = Self::from_battle(snapshot, battle, centers);
        if hide_allies {
            frame.slots[2..].fill(None);
        }
        Some(frame)
    }

    fn from_battle(
        snapshot: &RuntimeShellSnapshot,
        battle: &RuntimeBattleSnapshot,
        centers: [[f32; 2]; 4],
    ) -> Self {
        let formation = battle.double_formation(&snapshot.party);
        let slots = std::array::from_fn(|position| {
            let mon = formation[position]?;
            let picture = match battle.double_picture(position, mon) {
                RuntimeDoublePicture::Hidden => Picture::Hidden,
                RuntimeDoublePicture::Substitute => Picture::Substitute,
                RuntimeDoublePicture::Pokemon { species, .. } => Picture::Pokemon(species.to_owned()),
            };
            Some(Battler {
                label: format!("{} L{}", mon.nickname, mon.level),
                picture,
                max_hp: mon.max_hp,
            })
        });
        let target = battle.double_target_position();
        Self {
            slots,
            centers,
            actor: Some(battle.double_actor_position()),
            targets: std::array::from_fn(|position| Some(position) == target),
            poses: std::array::from_fn(|position| DoubleReplayPose {
                offset: [0.0; 2],
                scale: 1.0,
                flash: 0.0,
                hp: formation[position].map_or(0, |mon| mon.hp),
                fainting: false,
            }),
            particles: Vec::new(),
        }
    }
}

struct SlotLayout {
    portrait: Rect,
    hud: Rect,
}

impl SlotLayout {
    fn new(area: Rect, position: usize) -> Self {
        let width = area.width / 2;
        let height = area.height / 2;
        let x = area.x + width * (position % 2) as u16;
        let y = area.y + height * (position / 2) as u16;
        let mut hud = Rect::new(x, y, width.saturating_sub(1), height.min(3));
        let mut portrait = Rect::new(x, y, width, height);
        if width >= 28 {
            portrait.width = (width - 18).min(height * 2);
            hud.x += portrait.width;
            hud.width -= portrait.width;
            hud.y += height.saturating_sub(3) / 2;
        } else {
            portrait.height = height.saturating_sub(3);
            hud.y += portrait.height;
            let columns = width.min(portrait.height * 2);
            portrait.x += (width - columns) / 2;
            portrait.width = columns;
        }
        portrait.height = portrait.height.min(portrait.width.div_ceil(2));
        Self { portrait, hud }
    }

    fn center(&self) -> [f32; 2] {
        [
            f32::from(self.portrait.x) + f32::from(self.portrait.width) * 0.5,
            f32::from(self.portrait.y) + f32::from(self.portrait.height) * 0.5,
        ]
    }

    // One portrait spans about one partner spacing on the source field.
    fn scale(&self) -> [f32; 2] {
        [f32::from(self.portrait.width) / 40.0, f32::from(self.portrait.height) / 40.0]
    }

    fn motion_rect(&self, area: Rect, pose: DoubleReplayPose) -> Rect {
        let base = self.portrait;
        let [sx, sy] = self.scale();
        let width = ((f32::from(base.width) * pose.scale).round() as u16).min(area.width);
        let height = ((f32::from(base.height) * pose.scale).round() as u16).min(area.height);
        let x = self.center()[0] - f32::from(width) * 0.5 + pose.offset[0] * sx;
        let y = f32::from(base.bottom()) - f32::from(height) + pose.offset[1] * sy;
        let limit = if pose.fainting { base.bottom() } else { area.bottom() - height };
        Rect::new(
            (x.round() as u16).clamp(area.x, area.right() - width),
            (y.round() as u16).clamp(area.y, limit),
            width,
            height,
        )
    }
}

impl PaintedRenderer {
    pub(super) fn double_battle(
        &mut self,
        b: &mut Buffer,
        snapshot: &RuntimeShellSnapshot,
        battle: &RuntimeBattleSnapshot,
        area: Rect,
    ) {
        if area.width < 2 || area.height < 2 {
            return;
        }
        let layout = std::array::from_fn(|position| SlotLayout::new(area, position));
        let replay = self.replay_frame.take();
        let live;
        let board = if let Some(sample) = replay.as_ref().and_then(|frame| frame.doubles.as_ref()) {
            sample
        } else {
            live = DoubleReplayFrame::from_battle(snapshot, battle, [[0.0; 2]; 4]);
            &live
        };
        for (position, slot) in layout.iter().enumerate() {
            let Some(mon) = &board.slots[position] else { continue };
            let pose = board.poses[position];
            let mut portrait = slot.motion_rect(area, pose);
            if portrait.width == 0 || portrait.height == 0 {
                continue;
            }
            let back = position >= 2;
            let path = match &mon.picture {
                Picture::Hidden => continue,
                Picture::Substitute => "gfx/sprites/monster.png".to_owned(),
                Picture::Pokemon(species) => Self::portrait_path(species, back),
            };
            let bottom = if pose.fainting { slot.portrait.bottom() } else { area.bottom() };
            self.portrait_asset_clipped(b, &path, back, portrait, bottom);
            if pose.flash > 0.0 {
                portrait.height = portrait.height.min(bottom.saturating_sub(portrait.y));
                flash(b, portrait, pose.flash);
            }
        }
        if let Some(frame) = &replay {
            paint_effects(b, area, board, &layout, &frame.pieces);
        }
        // Effects can cross the whole field. Preserve all four readable labels.
        for (position, slot) in layout.iter().enumerate() {
            let Some(mon) = &board.slots[position] else { continue };
            let hud = slot.hud;
            let (marker, color) = if board.targets[position] {
                (">", GOLD)
            } else if board.actor == Some(position) {
                ("*", GREEN)
            } else {
                (" ", INK)
            };
            let hp = board.poses[position].hp;
            for y in hud.y..hud.bottom() {
                for x in hud.x..hud.right() {
                    b[(x, y)].set_symbol(" ").set_bg(PAPER);
                }
            }
            let label: String = format!("{marker}{}", mon.label).chars().take(hud.width.into()).collect();
            put(b, hud.x, hud.y, &label, color);
            if hud.height >= 3 {
                health(b, Rect::new(hud.x, hud.y + 1, hud.width, 2), hp, mon.max_hp);
            } else if hud.height == 2 {
                put(b, hud.x, hud.y + 1, &format!("HP {hp}/{}", mon.max_hp), color);
            }
        }
        self.replay_frame = replay;
    }
}

fn flash(b: &mut Buffer, area: Rect, amount: f32) {
    let tint = |c: u8| (f32::from(c) + amount * f32::from(255 - c)).round() as u8;
    for y in area.y..area.bottom() {
        for x in area.x..area.right() {
            let cell = &mut b[(x, y)];
            if let Color::Rgb(r, g, b) = cell.fg {
                cell.set_fg(Color::Rgb(tint(r), tint(g), tint(b)));
            }
        }
    }
}

// The graphical field has staggered rows, the terminal has a rectangular
// grid. Blend the four local translations with inverse distance weights so
// an effect tracks the correct portrait while travelling between rows.
fn project(
    point: [f32; 2],
    centers: [[f32; 2]; 4],
    layout: &[SlotLayout; 4],
) -> [f32; 2] {
    let [sx, sy] = layout[0].scale();
    let mut sums = [0.0; 2];
    let mut total = 0.0;
    for ([x, y], slot) in centers.into_iter().zip(layout) {
        let [cx, cy] = slot.center();
        let dx = point[0] - x;
        let dy = point[1] - y;
        let weight = 1.0 / (dx * dx + dy * dy).max(0.001);
        sums[0] += (cx + dx * sx) * weight;
        sums[1] += (cy + dy * sy) * weight;
        total += weight;
    }
    [sums[0] / total, sums[1] / total]
}

fn paint_effects(
    b: &mut Buffer,
    area: Rect,
    board: &DoubleReplayFrame,
    layout: &[SlotLayout; 4],
    pieces: &[VisibleBattleReplayPiece],
) {
    let [sx, sy] = layout[0].scale();
    for piece in pieces {
        for &center in &piece.projected_centers {
            let [cx, cy] = project(center, board.centers, layout);
            paint_effect_at(b, area, piece, |x, y| {
                let dx = f32::from(x) - f32::from(piece.width) * 0.5;
                let dy = f32::from(y) - f32::from(piece.height) * 0.5;
                ((cx + dx * sx * 0.75).round() as i32, (cy + dy * sy * 0.75).round() as i32)
            });
        }
    }
    for particle in &board.particles {
        let [x, y] = project(particle.center, board.centers, layout);
        let x = x.round() as i32;
        let y = y.round() as i32;
        if (i32::from(area.x)..i32::from(area.right())).contains(&x)
            && (i32::from(area.y)..i32::from(area.bottom())).contains(&y)
        {
            let symbol = if particle.radius > 1 { "*" } else { "·" };
            put(b, x as u16, y as u16, symbol, rgb(particle.color));
        }
    }
}
