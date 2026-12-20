//! Select a cel only for intact classic battlers. The move script keeps
//! control of the anchor, clipping, palette effects and split scanlines.

use bevy::asset::{AssetId, RenderAssetUsages};
use bevy::prelude::{
    Assets, Commands, Component, Handle, Image, Local, Query, Rect, Res, ResMut, Sprite, Time,
    Transform, Vec2, Without,
};
use crystal_core::battle::turn::BattleSide;
use crystal_core::state::BattleScene;
use crystal_runtime::RuntimeShellSnapshot;

use super::choreography::{self, Cel, Chart};
use super::sheet::Sheet;
use super::trainer::{Frames, Trainer};
use super::{Impact, eyes};
use crate::bevy_shell::minnesota_battle::doubles::IdleBoard;
use crate::bevy_shell::{
    BattleBattlerMarker, BevyRuntimeShell, PokemonSpriteSide, SOURCE_TILE_SIZE, TILE_SIZE,
    VisibleSendOutAnimation, minnesota_map_active, northstar_opening,
    visible_wild_entrance_animation_active,
};

const WILD_ENTRY_MS: u64 = 680;

// A finished turn can already have removed the battle from the current
// snapshot. Its retained page still owns the last attack or replacement.
pub(super) fn scene(shell: &BevyRuntimeShell) -> Option<&RuntimeShellSnapshot> {
    shell
        .battle_message_scene
        .as_deref()
        .filter(|snapshot| snapshot.battle.is_some())
        .or_else(|| {
            shell
                .cached_snapshot
                .as_ref()
                .map(|(_, snapshot)| snapshot.as_ref())
        })
}

#[derive(Component)]
pub(in crate::bevy_shell) struct Battler {
    source: Handle<Image>,
    species: &'static str,
    chart: &'static Chart,
    back: bool,
    blinks: bool,
    phase: u64,
    visible_height: Option<f32>,
}

#[derive(Default)]
struct Drawing {
    cel: Cel,
    light: Option<u32>,
}

impl Battler {
    pub(in crate::bevy_shell) fn new(
        species: &str,
        side: PokemonSpriteSide,
        source: &Handle<Image>,
    ) -> Option<Self> {
        let (species, chart) = choreography::lookup(species)?;
        let back = side == PokemonSpriteSide::Back;
        let phase = species
            .bytes()
            .fold(if back { 19 } else { 0 }, |seed, byte| {
                (seed * 31 + u64::from(byte)) % 89
            });
        Some(Self {
            source: source.clone(),
            species,
            chart,
            back,
            blinks: !eyes::placement(species, back).is_empty(),
            phase: phase * 43,
            visible_height: None,
        })
    }

    fn drawing(&self, shell: &BevyRuntimeShell, millis: u64, wild_start: Option<u64>) -> Drawing {
        let still = Drawing::default();
        if self.visible_height.is_some() {
            return Drawing {
                cel: Cel::Flinch,
                light: None,
            };
        }
        if shell.visible_capture_animation.is_some()
            || shell.visible_trainer_exit_animation.is_some()
        {
            return still;
        }
        let cel = if let Some(release) = &shell.visible_send_out_animation {
            // PicResize owns the first six ticks. The last smoke rings part
            // during anticipation. Shiny stars then get a clean silhouette.
            let end = VisibleSendOutAnimation::NORMAL_FRAMES;
            if self.back != (release.side == BattleSide::Player)
                || !(6..end).contains(&release.frame)
            {
                return still;
            }
            self.chart
                .action
                .entry(f32::from(release.frame - 6) / f32::from(end - 6))
        } else if let Some(animation) = shell.visible_move_animations.front().filter(|a| a.started)
        {
            let Some(snapshot) = scene(shell) else {
                return still;
            };
            if animation.player_move != self.back {
                return Impact::sample(snapshot, animation).map_or(still, Drawing::hit);
            }
            Cel::attack(animation, snapshot)
        } else if !self.back
            && let Some(start) = wild_start
            && millis < start + WILD_ENTRY_MS
        {
            self.chart
                .action
                .entry(millis.saturating_sub(start) as f32 / WILD_ENTRY_MS as f32)
        } else if shell.visible_frontpic_animation.is_some() {
            Cel::Rest
        } else {
            self.chart.action.idle(millis + self.phase, self.blinks)
        };
        Drawing { cel, light: None }
    }
}

// The knees buckle, briefly catch, then give way. Keep the original
// fourteen ticks and apply exactly the same crop to the closed-eye cel.
pub(in crate::bevy_shell) fn fall(
    commands: &mut Commands,
    species: &str,
    side: PokemonSpriteSide,
    source: &Handle<Image>,
    anchor: Vec2,
    size: Vec2,
    tick: u16,
) {
    const DROP: [u8; 14] = [0, 2, 4, 4, 3, 4, 6, 10, 16, 23, 31, 40, 49, 56];
    let Some(&drop) = DROP.get(usize::from(tick)) else {
        return;
    };
    let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
    let height = size.y / scale - f32::from(drop);
    if height <= 0. {
        return;
    }
    let visible = Vec2::new(size.x, height * scale);
    let center = anchor + Vec2::new(size.x * 0.5, visible.y * 0.5 - size.y);
    let mut entity = commands.spawn((
        Sprite {
            image: source.clone(),
            rect: Some(Rect::new(0., 0., size.x / scale, height)),
            custom_size: Some(visible),
            ..Default::default()
        },
        Transform::from_translation(center.extend(3.)),
        BattleBattlerMarker,
    ));
    if let Some(mut actor) = Battler::new(species, side, source) {
        actor.visible_height = Some(height);
        entity.insert(actor);
    }
}

impl Drawing {
    fn hit(hit: Impact) -> Self {
        Self {
            cel: hit.reaction(),
            light: (hit.age < 5).then(|| hit.element.colors()[if hit.age < 2 { 2 } else { 1 }]),
        }
    }
}

#[derive(Default)]
struct Pictures {
    source: Option<AssetId<Image>>,
    sheet: Option<Sheet>,
    highlight: Option<(Cel, u32, Handle<Image>)>,
}

impl Pictures {
    fn frame(
        &mut self,
        actor: &Battler,
        drawing: Drawing,
        images: &mut Assets<Image>,
    ) -> Option<(Handle<Image>, Option<Rect>)> {
        if drawing.cel == Cel::Rest {
            return None;
        }
        if self.source != Some(actor.source.id()) {
            self.source = Some(actor.source.id());
            self.highlight = None;
        }
        let sheet = Sheet::get(
            &mut self.sheet,
            &actor.source,
            actor.species,
            actor.back,
            actor.chart,
            RenderAssetUsages::default(),
            images,
        )?;
        let Some(light) = drawing.light else {
            let (image, rect) = sheet.region(drawing.cel);
            return Some((image, Some(rect)));
        };
        if let Some((cel, color, handle)) = &self.highlight
            && (*cel, *color) == (drawing.cel, light)
        {
            return Some((handle.clone(), None));
        }
        let mut image = images.get(&actor.source)?.clone();
        let width = image.width() as usize;
        let pixels = image.data.as_deref_mut()?;
        pixels.copy_from_slice(sheet.pixels(drawing.cel, images)?);
        rim_light(pixels.as_chunks_mut::<4>().0, width, light);
        let handle = images.add(image);
        self.highlight = Some((drawing.cel, light, handle.clone()));
        Some((handle, None))
    }
}

// Limit the elemental contact flash to the silhouette and two adjacent pixels.
fn rim_light(pixels: &mut [[u8; 4]], width: usize, light: u32) {
    let [_, r, g, b] = light.to_be_bytes();
    for i in 0..pixels.len() {
        if pixels[i][3] == 0 {
            continue;
        }
        let x = i % width;
        let edge = (1..=3).find(|&d| {
            x < d
                || x + d >= width
                || i < d * width
                || pixels[i - d][3] == 0
                || pixels[i + d][3] == 0
                || pixels[i - d * width][3] == 0
        });
        if let Some(d) = edge {
            for (channel, target) in pixels[i].iter_mut().zip([r, g, b]) {
                *channel = ((usize::from(*channel) * d + usize::from(target) * (4 - d)) / 4) as u8;
            }
        }
    }
}

#[derive(Default)]
pub(in crate::bevy_shell) struct Cache {
    sides: [Pictures; 2],
    trainer: Frames,
    motion_sample: Option<u64>,
    still: bool,
    wild_start: Option<u64>,
}

pub(in crate::bevy_shell) fn animate(
    time: Res<Time>,
    shell: Res<BevyRuntimeShell>,
    mut sprites: Query<(&Battler, &mut Sprite)>,
    mut trainers: Query<(&Trainer, &mut Sprite), Without<Battler>>,
    mut boards: Query<&mut IdleBoard>,
    mut images: ResMut<Assets<Image>>,
    mut cache: Local<Cache>,
    #[cfg(feature = "voxel-view")] settings: Option<Res<crystal_voxel_view::VoxelViewSettings>>,
) {
    let battle = scene(&shell).is_some_and(|snapshot| {
        minnesota_map_active(snapshot)
            && snapshot.trainer.options.battle_scene == BattleScene::On
            && snapshot.battle.is_some()
    });
    #[cfg(feature = "voxel-view")]
    let battle = battle && !settings.is_some_and(|s| s.enabled);
    let active = battle
        && shell.visible_battle_transition.is_none()
        && shell.visible_battle_sliding_intro.is_none();
    if !active && cache.motion_sample.is_some() {
        *cache = Cache::default();
    }
    if sprites.is_empty() && boards.is_empty() && trainers.is_empty() {
        return;
    }
    let now = time.elapsed();
    let millis = now.as_millis() as u64;
    if active && cache.motion_sample != Some(now.as_secs()) {
        cache.motion_sample = Some(now.as_secs());
        cache.still = northstar_opening::prefers_reduced_motion();
    }
    for mut board in &mut boards {
        board.draw((active && !cache.still).then_some(millis), &mut images);
    }
    for (trainer, mut sprite) in &mut trainers {
        let image = if active && !cache.still {
            cache.trainer.frame(trainer, &shell, millis, &mut images)
        } else {
            trainer.source.clone()
        };
        // The slide owns the texture crop, even as the wrist changes.
        if sprite.image != image {
            sprite.image = image;
        }
    }
    // Wild opponents have no ball throw. Start on the first colour frame
    // after the slide (or the shiny sequence) and finish over the cry/text.
    // This never holds the interpreter or takes ownership of a button.
    if active
        && shell.visible_frontpic_animation.is_some()
        && visible_wild_entrance_animation_active(&shell)
    {
        cache.wild_start.get_or_insert(millis);
    }
    for (actor, mut sprite) in &mut sprites {
        let frame = if active && !cache.still {
            let drawing = actor.drawing(&shell, millis, cache.wild_start);
            cache.sides[usize::from(actor.back)].frame(actor, drawing, &mut images)
        } else {
            None
        };
        let (image, mut rect) = frame.unwrap_or_else(|| (actor.source.clone(), None));
        if let Some(height) = actor.visible_height {
            let width = if actor.back { 48. } else { 56. };
            let region = rect.get_or_insert(Rect::new(0., 0., width, height));
            region.max.y = region.min.y + height;
        }
        if sprite.image != image || sprite.rect != rect {
            sprite.image = image;
            sprite.rect = rect;
        }
    }
}
