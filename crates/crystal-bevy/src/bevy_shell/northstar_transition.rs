//! One camera-sized cel above the live field and the opening battle slide.
//! The battle controller owns both clocks, including pauses for 3D preparation.

mod art;
mod duel;
mod faceoff;
mod landscape;
mod lift_bridge;
mod moonrise;

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::{
    Assets, Commands, Component, Entity, Image, Local, Projection, Query, Res, ResMut, Sprite,
    Transform, UVec2, Vec2, With,
};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crystal_core::world::encounters::EncounterSurface;
use crystal_core::world::movement::MovementMode;
use crystal_render_api::BattleFlashMode;

use super::{
    BattleOriginContact, BattleOriginKind, BattlePresentationOrigin, BevyRuntimeShell,
    MainCameraMarker, PLAYFIELD_HEIGHT, PLAYFIELD_WIDTH, PendingOverworldStepBoundary,
    VisibleBattleTransition, northstar_opening, visible_battle_transition_total_frames,
};
use art::Style;
use duel::Intro;

/// Suppress the LCD replacement, its opaque surround and the modeled field flashes together.
pub(super) fn uses_field(shell: &BevyRuntimeShell) -> bool {
    shell.visible_battle_transition.is_some()
        && shell
            .battle_origin
            .active
            .as_ref()
            .is_some_and(|origin| origin.source.map_name.starts_with("Mn"))
}

/// Only trainer encounters draw from this rotation. Keep the choice through
/// resizes, preparation holds and repeated presentation of the same battle.
#[derive(Default)]
pub(super) struct TrainerIntros {
    last: Option<(u64, Intro)>,
    remaining: Vec<Intro>,
    loobit: Option<image::RgbaImage>,
}

impl TrainerIntros {
    fn choose(&mut self, origin: &BattlePresentationOrigin) -> Intro {
        if let Some((generation, intro)) = self.last
            && generation == origin.generation
        {
            return intro;
        }
        if self.remaining.is_empty() {
            self.remaining.extend(Intro::ALL);
        }
        // The encounter frame is frozen with the origin. It varies the order
        // without consuming game randomness or depending on render speed.
        let mut index = (origin.source.frame % self.remaining.len() as u64) as usize;
        if self
            .last
            .is_some_and(|(_, last)| last == self.remaining[index])
        {
            // The previous choice is available again only after a refill.
            index = (index + 1) % self.remaining.len();
        }
        let intro = self.remaining.swap_remove(index);
        self.last = Some((origin.generation, intro));
        intro
    }
}

fn style(
    origin: &BattlePresentationOrigin,
    transition: VisibleBattleTransition,
    intros: &mut TrainerIntros,
) -> Style {
    if transition.trainer_battle {
        Style::Duel(intros.choose(origin))
    } else if origin.kind == BattleOriginKind::StaticWild {
        Style::Eclipse
    } else if matches!(
        origin.contact,
        Some(
            BattleOriginContact::FishingWaterTarget { .. }
                | BattleOriginContact::OverworldEncounter {
                    surface: EncounterSurface::Water,
                    ..
                }
        )
    ) || origin.battle_type == "BATTLETYPE_FISH"
        || matches!(
            origin.source.mode,
            MovementMode::Surf | MovementMode::SurfPika
        )
    {
        Style::Beacon
    } else if transition.cave_environment {
        Style::Geode
    } else if transition.stronger_enemy {
        Style::Eclipse
    } else {
        Style::Aurora
    }
}

const REVEAL_FRAMES: u8 = 20;

#[derive(Component, PartialEq, Clone, Copy)]
pub(super) struct Cel {
    generation: u64,
    style: Style,
    size: UVec2,
    frame: u16,
    duration: u16,
    reveal: u8,
    still: bool,
}

impl Cel {
    fn image(self, loobit: Option<&image::RgbaImage>) -> Image {
        let progress = f32::from(self.frame) / f32::from(self.duration);
        let reveal = f32::from(self.reveal) / f32::from(REVEAL_FRAMES);
        let pixels = art::paint(
            self.size.x as i32,
            self.size.y as i32,
            self.style,
            progress,
            reveal,
            self.still,
            loobit,
        );
        let mut image = Image::new(
            Extent3d {
                width: self.size.x,
                height: self.size.y,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        image.sampler = ImageSampler::nearest();
        image
    }
}

fn next_cel(
    shell: &BevyRuntimeShell,
    previous: Option<Cel>,
    size: UVec2,
    reduced: bool,
    intros: &mut TrainerIntros,
) -> Option<Cel> {
    let origin = shell.battle_origin.active.as_deref()?;
    let previous = previous.filter(|cel| cel.generation == origin.generation);
    if let Some(transition) = shell.visible_battle_transition {
        if !uses_field(shell)
            || matches!(
                shell.pending_overworld_step_boundary,
                Some(PendingOverworldStepBoundary::WildBattle)
            )
        {
            return None;
        }
        let still = reduced
            || previous.map_or_else(northstar_opening::prefers_reduced_motion, |cel| cel.still);
        let duration = visible_battle_transition_total_frames(&transition) - 1;
        // A still reaches full opacity a third of the way in. Reuse that image
        // through the rest of the entrance, including any preparation hold.
        let frame = if still {
            transition.frame.min(duration.div_ceil(3))
        } else {
            transition.frame
        };
        return Some(Cel {
            generation: origin.generation,
            style: style(origin, transition, intros),
            size,
            frame,
            duration,
            reveal: 0,
            still,
        });
    }
    // Only reveal a scene we actually painted. A restored battle or a skipped
    // entry must never acquire a new overlay during its slide.
    let cel = previous?;
    let reveal = shell
        .visible_battle_sliding_intro
        .filter(|frame| *frame < REVEAL_FRAMES)?;
    Some(Cel {
        frame: cel.duration,
        size,
        reveal,
        ..cel
    })
}

/// Keep one nearest-sampled image through the handoff. No gameplay state, RNG
/// or wall-clock time is sampled to advance the illustration.
pub(super) fn sync(
    mut commands: Commands,
    shell: Res<BevyRuntimeShell>,
    cameras: Query<&Projection, With<MainCameraMarker>>,
    flashes: Option<Res<BattleFlashMode>>,
    mut images: ResMut<Assets<Image>>,
    mut overlay: Query<(Entity, &mut Cel, &mut Sprite)>,
    mut intros: Local<TrainerIntros>,
) {
    let current = overlay.single_mut().ok();
    if current.is_none() && !uses_field(&shell) {
        return;
    }
    let extent = match cameras.single() {
        Ok(Projection::Orthographic(camera)) if camera.area.size().min_element() > 0.0 => {
            camera.area.size()
        }
        _ => Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT),
    };
    // Keep square texels in portrait and landscape and bound work on ultrawide displays.
    let scale = (144.0 / extent.min_element()).min(512.0 / extent.max_element());
    let size = (extent * scale).round().max(Vec2::ONE).as_uvec2();
    let reduced = flashes.as_deref() == Some(&BattleFlashMode::Reduced);
    let Some(next) = next_cel(
        &shell,
        current.as_ref().map(|(_, cel, _)| **cel),
        size,
        reduced,
        &mut intros,
    ) else {
        if let Some((entity, _, _)) = current {
            commands.entity(entity).despawn();
        }
        return;
    };
    // Decode the installed walker once per scene, including across resizes.
    if next.style == Style::Duel(Intro::Moonrise)
        && current
            .as_ref()
            .is_none_or(|(_, cel, _)| cel.generation != next.generation)
    {
        intros.loobit = super::pokemon_overworld_art::walker(&shell.asset_root, "LOOBIT", false);
    }
    if let Some((_, mut cel, mut sprite)) = current {
        if sprite.custom_size != Some(extent) {
            sprite.custom_size = Some(extent);
        }
        if *cel != next {
            if let Some(mut image) = images.get_mut(&sprite.image) {
                *image = next.image(intros.loobit.as_ref());
            }
            *cel = next;
        }
    } else {
        commands.spawn((
            next,
            Sprite {
                image: images.add(next.image(intros.loobit.as_ref())),
                custom_size: Some(extent),
                ..Default::default()
            },
            Transform::from_xyz(0.0, 0.0, 90.0),
        ));
    }
}

#[cfg(test)]
mod tests {
    use crystal_core::world::map::{Direction, TilePosition};
    use crystal_core::world::session::OverworldSnapshot;

    use super::super::BattleOriginVisualStep;
    use super::{
        BattleOriginContact, BattleOriginKind, BattlePresentationOrigin, Intro, MovementMode, Style,
        TrainerIntros, VisibleBattleTransition, style,
    };

    fn encounter() -> BattlePresentationOrigin {
        BattlePresentationOrigin {
            generation: 1,
            source: OverworldSnapshot {
                map_name: "MnEly".into(),
                tile: TilePosition::new(6, 4),
                facing: Direction::Up,
                mode: MovementMode::Normal,
                frame: 0,
            },
            kind: BattleOriginKind::Wild,
            battle_type: "BATTLETYPE_NORMAL".into(),
            contact: None,
            authoritative_step: None,
            visual_step: BattleOriginVisualStep {
                walk_from: None,
                walk_ticks_remaining: 0,
                walk_total_ticks: 0,
                ledge_jump: None,
            },
        }
    }

    #[test]
    fn trainer_intros_hold_for_one_battle_and_vary_across_rematches() {
        let mut intros = TrainerIntros::default();
        let mut origin = encounter();
        origin.kind = BattleOriginKind::Trainer;
        let mut previous = None;
        for frame in 0..4 {
            origin.source.frame = frame;
            let mut seen = Vec::new();
            for _ in Intro::ALL {
                let intro = intros.choose(&origin);
                assert_eq!(intros.choose(&origin), intro, "same encounter");
                assert_ne!(Some(intro), previous, "repeat across rotations");
                assert!(!seen.contains(&intro), "repeat within a rotation");
                seen.push(intro);
                previous = Some(intro);
                origin.generation += 1;
            }
        }
    }

    #[test]
    fn encounter_context_selects_the_illustration() {
        let mut origin = encounter();
        let mut intros = TrainerIntros::default();
        let mut transition = VisibleBattleTransition {
            frame: 0,
            stronger_enemy: false,
            cave_environment: false,
            trainer_battle: false,
        };
        assert_eq!(style(&origin, transition, &mut intros), Style::Aurora);
        transition.stronger_enemy = true;
        assert_eq!(style(&origin, transition, &mut intros), Style::Eclipse);
        transition.cave_environment = true;
        assert_eq!(style(&origin, transition, &mut intros), Style::Geode);
        origin.source.mode = MovementMode::Surf;
        assert_eq!(style(&origin, transition, &mut intros), Style::Beacon);
        origin.source.mode = MovementMode::Normal;
        origin.contact = Some(BattleOriginContact::FishingWaterTarget {
            map_id: origin.source.map_name.clone(),
            tile: origin.source.tile.moved(origin.source.facing),
        });
        assert_eq!(style(&origin, transition, &mut intros), Style::Beacon);
        origin.contact = None;
        origin.kind = BattleOriginKind::StaticWild;
        assert_eq!(style(&origin, transition, &mut intros), Style::Eclipse);
        assert!(
            intros.last.is_none(),
            "wild battles leave the rotation alone"
        );
        origin.kind = BattleOriginKind::Trainer;
        transition.trainer_battle = true;
        assert!(matches!(
            style(&origin, transition, &mut intros),
            Style::Duel(_)
        ));
    }
}
