//! One camera-sized cel above the live field and the opening battle slide.
//! The battle controller owns the timing, including waits for 3D preparation.

mod art;
mod duel;
mod faceoff;
#[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
mod field_camera;
mod gym_vs;
mod landscape;
mod lift_bridge;
#[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
mod lookahead;
mod moonrise;
mod wild;

use bevy::asset::RenderAssetUsages;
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

#[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
pub(super) use field_camera::park_covered_field;

/// Suppress the LCD replacement, its opaque surround and the modeled field flashes together.
pub(super) fn uses_field(shell: &BevyRuntimeShell) -> bool {
    shell.visible_battle_transition.is_some()
        && shell
            .battle_origin
            .active
            .as_ref()
            .is_some_and(|origin| origin.source.map_name.starts_with("Mn"))
}

/// Keep the selected VS scene and portrait art through resizes and 3D preparation.
#[derive(Default)]
pub(super) struct TrainerIntros {
    last: Option<(u64, Intro)>,
    remaining: Vec<Intro>,
    loobit: Option<image::RgbaImage>,
    matchup: Option<(u64, Option<gym_vs::Matchup>)>,
}

impl TrainerIntros {
    fn choose(&mut self, origin: &BattlePresentationOrigin) -> Intro {
        if let Some((generation, intro)) = self.last
            && generation == origin.generation
        {
            return intro;
        }
        if self.remaining.is_empty() {
            self.remaining.extend(Intro::ROTATION);
        }
        // Use the frozen encounter frame, never gameplay randomness or render time.
        let mut index = (origin.source.frame % self.remaining.len() as u64) as usize;
        if self
            .last
            .is_some_and(|(_, last)| last == self.remaining[index])
        {
            // The last scene is available again only at the start of a new rotation.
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
    entry: Option<gym_vs::Card>,
    intros: &mut TrainerIntros,
) -> Style {
    if transition.trainer_battle {
        // Signature cards only use this fallback if their portraits are missing.
        // They never consume an ordinary trainer's turn in the rotation.
        let theme = match entry {
            Some(gym_vs::Card::Relay(_)) => Intro::TeamIce,
            Some(_) => Intro::Compass,
            None => intros.choose(origin),
        };
        Style::Duel(theme)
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

/// Only ordinary Minnesota wild encounters get the playful compact opener.
/// Static legendary encounters and all classic/nonregional timings stay
/// untouched. The controller and renderer both use this exact clock.
pub(super) fn native_wild_duration(
    origin: &BattlePresentationOrigin,
    transition: &VisibleBattleTransition,
) -> Option<u16> {
    (!transition.trainer_battle
        && origin.kind == BattleOriginKind::Wild
        && origin.source.map_name.starts_with("Mn")
        && origin.battle_type != "BATTLETYPE_TUTORIAL")
        .then_some(56)
}

pub(super) fn duration(shell: &BevyRuntimeShell, transition: &VisibleBattleTransition) -> u16 {
    shell
        .battle_origin
        .active
        .as_deref()
        .and_then(|origin| native_wild_duration(origin, transition))
        .unwrap_or_else(|| visible_battle_transition_total_frames(transition))
}

pub(super) fn preparation_hold_frame(
    shell: &BevyRuntimeShell,
    transition: &VisibleBattleTransition,
) -> u16 {
    if let Some(short) = shell
        .battle_origin
        .active
        .as_deref()
        .and_then(|origin| native_wild_duration(origin, transition))
    {
        return short.saturating_sub(2);
    }
    let prefix = if transition.trainer_battle { 4 } else { 3 };
    prefix + 74
}

const REVEAL_FRAMES: u8 = 20;

/// Presentation time blocked at the wild reveal, excluding preparation
/// that overlapped the scheduled intro. Dropping the hold closes its span.
#[derive(Default)]
pub(super) struct WildHold {
    ticks: u64,
    #[cfg(feature = "voxel-view")]
    trace: Option<crystal_voxel_view::loading_trace::Span>,
}

impl WildHold {
    pub(super) fn finish(&mut self) {
        if self.ticks != 0 {
            *self = Self::default();
        }
    }

    pub(super) fn advance(&mut self, ticks: u32) {
        #[cfg(feature = "voxel-view")]
        if self.ticks == 0 {
            self.trace = crystal_voxel_view::loading_trace::span("battle.wild_hold", || {
                serde_json::json!({})
            });
        }
        self.ticks = self.ticks.saturating_add(u64::from(ticks));
    }
}

fn entry_card(shell: &BevyRuntimeShell) -> Option<gym_vs::Card> {
    let origin = shell.battle_origin.active.as_deref()?;
    let battle = shell.battle_message_scene.as_deref()?.battle.as_ref()?;
    let crate::RuntimeBattleKind::Trainer { trainer_id, .. } = &battle.kind else {
        return None;
    };
    if !origin.source.map_name.starts_with("Mn") {
        return None;
    }
    // Ordinary trainers use the full animated VS scene and introduce themselves
    // on the battlefield. Only signature encounters have a separate VS card.
    gym_vs::Card::for_battle(trainer_id, &origin.source.map_name)
}

/// End the short matchup at its authored beat, or early on a fresh A/B
/// press after the strike lands. The caller uses the normal trainer handoff.
pub(super) fn gym_cut_requested(
    shell: &BevyRuntimeShell,
    confirm: bool,
    cel: Option<&Cel>,
) -> bool {
    // A VS animation always runs to completion, including when portrait
    // art is missing. Only a settled signature card can be dismissed.
    let Some(cel) = cel.filter(|c| c.card.is_some()) else {
        return false;
    };
    let offset = if !cel.still { gym_vs::PRELUDE } else { 0 };
    shell.visible_battle_transition.is_some_and(|transition| {
        let frame = transition.frame.saturating_sub(offset);
        if matches!(cel.card, Some(gym_vs::Card::Lena)) {
            // Let the photo settle for a full second, even with a held confirm.
            return transition.trainer_battle && frame >= gym_vs::SETTLED + 60;
        }
        transition.trainer_battle && gym_cut_due(frame, confirm)
    }) && entry_card(shell).is_some()
}

fn gym_cut_due(frame: u16, confirm: bool) -> bool {
    if confirm {
        frame >= gym_vs::SETTLED
    } else {
        frame.saturating_add(1) >= gym_vs::CUT_AT
    }
}

fn load_matchup(
    shell: &BevyRuntimeShell,
    card: gym_vs::Card,
    art: &mut super::RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Option<gym_vs::Matchup> {
    let snapshot = shell.battle_message_scene.as_deref()?;
    let battle = snapshot.battle.as_ref()?;
    let crate::RuntimeBattleKind::Trainer {
        trainer_class,
        trainer_name,
        ..
    } = &battle.kind
    else {
        return None;
    };
    let root = &shell.asset_root;
    let player_id = super::player_creator::battle_id(art, root, images, snapshot);
    let opponent_id = format!(
        "battle-trainer:{}",
        super::battle_trainer_portrait(battle, trainer_class)
    );
    let player = super::northstar_cast::battle_frame(art, root, player_id, images).ok()?;
    let leader = super::northstar_cast::battle_frame(art, root, &opponent_id, images).ok()?;
    let partner = card.partner().and_then(|species| {
        super::pokemon_frame_for_art(
            art,
            root,
            species,
            super::PokemonSpriteSide::Front,
            false,
            images,
        )
    });
    let portrait = |frame: super::SpriteFrame| {
        let image = images.get(&frame.handle)?;
        let size = image.texture_descriptor.size;
        let rgba = image.data.as_ref()?;
        if size.width == 0
            || size.height == 0
            || rgba.len() != (size.width * size.height * 4) as usize
        {
            return None;
        }
        Some(gym_vs::Portrait {
            width: size.width as i32,
            height: size.height as i32,
            rgba: rgba.clone(),
        })
    };
    let name: String = snapshot.trainer.player_name.chars().take(7).collect();
    let challenger = trainer_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == ' ')
        .collect::<String>()
        .to_ascii_uppercase();
    let challenger = challenger
        .trim()
        .chars()
        .rev()
        .take(11)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    Some(gym_vs::Matchup {
        challenger,
        name: if name.trim().is_empty() {
            "PLAYER".into()
        } else {
            name
        },
        player: portrait(player)?,
        leader: portrait(leader)?,
        partner: partner.and_then(portrait),
    })
}

#[derive(Component, PartialEq, Clone, Copy)]
pub(super) struct Cel {
    generation: u64,
    style: Style,
    card: Option<gym_vs::Card>,
    size: UVec2,
    frame: u16,
    duration: u16,
    hold_ticks: u64,
    reveal: u8,
    still: bool,
}

impl Cel {
    fn paint(self, walker: Option<&image::RgbaImage>) -> Vec<u8> {
        art::paint(
            (self.size.x as i32, self.size.y as i32),
            self.style,
            f32::from(self.frame) / f32::from(self.duration),
            f32::from(self.reveal) / f32::from(REVEAL_FRAMES),
            self.still,
            self.hold_ticks,
            walker,
        )
    }

    fn image(self, intros: &TrainerIntros, prepared: Option<Vec<u8>>) -> Image {
        #[cfg(feature = "voxel-view")]
        let _trace = crystal_voxel_view::loading_trace::span("battle.overlay", || {
            serde_json::json!({
                "frame": self.frame, "hold_ticks": self.hold_ticks, "reveal": self.reveal,
                "width": self.size.x, "height": self.size.y, "prefetched": prepared.is_some()
            })
        });
        let pixels = if let (Some(card), Some((_, Some(matchup)))) = (self.card, &intros.matchup) {
            art::paint_card(
                self.size.x as i32,
                self.size.y as i32,
                card,
                matchup,
                self.frame,
                self.still,
            )
        } else {
            prepared.unwrap_or_else(|| self.paint(intros.loobit.as_ref()))
        };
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
        super::prepare_lcd_texture(&mut image);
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
        if !uses_field(shell) {
            return None;
        }
        let still = reduced
            || previous.map_or_else(northstar_opening::prefers_reduced_motion, |cel| cel.still);
        let duration = duration(shell, &transition) - 1;
        // A still reaches full opacity a third of the way in. Reuse that image
        // through the rest of the entrance, including any preparation hold.
        let frame = if still {
            transition.frame.min(duration.div_ceil(3))
        } else {
            transition.frame
        };
        let entry = entry_card(shell);
        let card = entry.filter(|_| {
            intros
                .matchup
                .as_ref()
                .is_some_and(|(generation, art)| *generation == origin.generation && art.is_some())
        });
        return Some(Cel {
            generation: origin.generation,
            style: style(origin, transition, entry, intros),
            card,
            size,
            frame: if card.is_some() {
                if still {
                    gym_vs::SETTLED
                } else {
                    frame.min(gym_vs::PRELUDE + gym_vs::SETTLED)
                }
            } else {
                frame
            },
            duration,
            hold_ticks: if still { 0 } else { shell.wild_entry_hold.ticks },
            reveal: 0,
            still,
        });
    }
    // Only reveal a scene we actually painted. A restored battle or a skipped
    // entry must never acquire a new overlay during its slide.
    let cel = previous?;
    if cel.card.is_some() {
        // A matchup cuts cleanly to tick zero of the ordinary trainer entry.
        // Do not obscure that first beat with the standard star reveal.
        return None;
    }
    let reveal = shell
        .visible_battle_sliding_intro
        .filter(|frame| *frame < REVEAL_FRAMES)?;
    Some(Cel {
        frame: cel.duration,
        hold_ticks: 0,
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
    mut art: ResMut<super::RenderedTilesetArt>,
    mut overlay: Query<(Entity, &mut Cel, &mut Sprite)>,
    mut intros: Local<TrainerIntros>,
    #[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
    mut lookahead: Local<lookahead::Frames>,
    #[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
    settings: Option<Res<crystal_voxel_view::VoxelViewSettings>>,
) {
    let mut current = overlay.single_mut().ok();
    if current.is_none() && !uses_field(&shell) {
        #[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
        if !lookahead.is_empty() {
            lookahead.clear();
        }
        return;
    }
    if shell.visible_battle_transition.is_some()
        && let Some(card) = entry_card(&shell)
        && let Some(origin) = &shell.battle_origin.active
        && intros
            .matchup
            .as_ref()
            .is_none_or(|(generation, _)| *generation != origin.generation)
    {
        intros.matchup = Some((
            origin.generation,
            load_matchup(&shell, card, &mut art, &mut images),
        ));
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
        #[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
        lookahead.clear();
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
    let landing = matches!(
        shell.pending_overworld_step_boundary,
        Some(PendingOverworldStepBoundary::WildBattle)
    );
    if !landing && let Some((_, cel, sprite)) = current.as_mut() {
        if sprite.custom_size != Some(extent) {
            sprite.custom_size = Some(extent);
        }
        if **cel == next {
            return;
        }
    }
    #[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
    let prepared = if settings.as_ref().is_some_and(|settings| settings.enabled)
        && shell.battle_origin.active.as_ref().is_some_and(|origin| {
            origin.kind == BattleOriginKind::Wild && origin.battle_type != "BATTLETYPE_TUTORIAL"
        })
    {
        lookahead.advance(next, landing)
    } else {
        lookahead.clear();
        None
    };
    #[cfg(any(not(feature = "voxel-view"), target_arch = "wasm32"))]
    let prepared = None;
    // Frame zero may be ready during the last step. The field still owns
    // the display until the controller dispatches the landing boundary.
    if landing {
        if let Some((entity, _, _)) = current {
            commands.entity(entity).despawn();
        }
        return;
    }
    if let Some((_, mut cel, sprite)) = current {
        if let Some(mut image) = images.get_mut(&sprite.image) {
            *image = next.image(&intros, prepared);
        }
        *cel = next;
    } else {
        commands.spawn((
            next,
            Sprite {
                image: images.add(next.image(&intros, prepared)),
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
    use super::gym_vs::Card;
    use super::{
        BattleOriginContact, BattleOriginKind, BattlePresentationOrigin, Intro, MovementMode,
        Style, TrainerIntros, VisibleBattleTransition, style,
    };

    #[test]
    fn gym_card_cuts_after_the_strike_or_at_the_fixed_deadline() {
        use super::{
            gym_cut_due,
            gym_vs::{CUT_AT, SETTLED},
        };
        assert!(!gym_cut_due(SETTLED - 1, true));
        assert!(!gym_cut_due(SETTLED, false));
        assert!(gym_cut_due(SETTLED, true));
        assert!(!gym_cut_due(CUT_AT - 2, false));
        assert!(gym_cut_due(CUT_AT - 1, false));
    }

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
    fn ordinary_trainers_show_all_four_vs_scenes_even_on_one_route() {
        let mut intros = TrainerIntros::default();
        let mut origin = encounter();
        origin.kind = BattleOriginKind::Trainer;
        origin.source.map_name = "MnR01C00R00".into();
        let entry = Card::for_battle("MN_R01_T02", &origin.source.map_name);
        assert_eq!(entry, None);
        let transition = VisibleBattleTransition {
            frame: 0,
            stronger_enemy: false,
            cave_environment: false,
            trainer_battle: true,
        };
        let mut last = None;
        for frame in 0..4 {
            origin.source.frame = frame;
            let mut expected = vec![
                Intro::Moonrise,
                Intro::Faceoff,
                Intro::LiftBridge,
                Intro::Compass,
            ];
            for _ in 0..4 {
                let scene = style(&origin, transition, entry, &mut intros);
                assert_ne!(Some(scene), last, "repeat across rotations");
                assert_eq!(
                    style(&origin, transition, entry, &mut intros),
                    scene,
                    "the same battle must keep its scene"
                );
                last = Some(scene);
                expected.retain(|&intro| Style::Duel(intro) != scene);
                origin.generation += 1;
                assert_eq!(
                    style(&origin, transition, Some(Card::Relay(0)), &mut intros),
                    Style::Duel(Intro::TeamIce)
                );
                origin.generation += 1;
            }
            assert!(expected.is_empty(), "missing VS scenes: {expected:?}");
        }
    }

    #[test]
    fn only_ordinary_minnesota_wild_gets_a_shorter_entry_clock() {
        let mut origin = encounter();
        let mut t = VisibleBattleTransition {
            frame: 0,
            stronger_enemy: false,
            cave_environment: false,
            trainer_battle: false,
        };
        assert_eq!(super::native_wild_duration(&origin, &t), Some(56));
        t.cave_environment = true;
        assert_eq!(super::native_wild_duration(&origin, &t), Some(56));
        origin.battle_type = "BATTLETYPE_TUTORIAL".into();
        assert_eq!(super::native_wild_duration(&origin, &t), None);
        origin.battle_type = "BATTLETYPE_NORMAL".into();
        origin.kind = BattleOriginKind::StaticWild;
        assert_eq!(super::native_wild_duration(&origin, &t), None);
        origin.kind = BattleOriginKind::Wild;
        origin.source.map_name = "Route1".into();
        assert_eq!(super::native_wild_duration(&origin, &t), None);
        origin.source.map_name = "MnR01C00R00".into();
        t.trainer_battle = true;
        assert_eq!(super::native_wild_duration(&origin, &t), None);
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
        assert_eq!(style(&origin, transition, None, &mut intros), Style::Aurora);
        transition.stronger_enemy = true;
        assert_eq!(style(&origin, transition, None, &mut intros), Style::Eclipse);
        transition.cave_environment = true;
        assert_eq!(style(&origin, transition, None, &mut intros), Style::Geode);
        origin.source.mode = MovementMode::Surf;
        assert_eq!(style(&origin, transition, None, &mut intros), Style::Beacon);
        origin.source.mode = MovementMode::Normal;
        origin.contact = Some(BattleOriginContact::FishingWaterTarget {
            map_id: origin.source.map_name.clone(),
            tile: origin.source.tile.moved(origin.source.facing),
        });
        assert_eq!(style(&origin, transition, None, &mut intros), Style::Beacon);
        origin.contact = None;
        origin.kind = BattleOriginKind::StaticWild;
        assert_eq!(style(&origin, transition, None, &mut intros), Style::Eclipse);
        assert!(intros.last.is_none());
    }
}
