//! Short, source-timed trails for the Minnesota battle rigs. The local axes
//! come from the two fitted bodies, so a shot or a mirrored encounter keeps
//! the release at the user's hands. Only the original script can show a hit.
use std::f32::consts::{PI, TAU};

use bevy::prelude::{Mesh, Quat, Transform, Vec3};
use crystal_render_api::{VisualBattleCue, VisualBattleCueKind, VisualBattleFrame};

use crate::battle_layout::BattleSceneLayout;
use crate::mesh::SurfaceMeshData;

#[path = "battle_lakelight.rs"]
mod lakelight;
pub(super) use lakelight::Signature;

/// A pair of tapered pyramids, shared by the whole pool. The brighter ridge
/// is ahead of center, leaving a longer, translucent tail.
pub(super) fn crystal() -> Mesh {
    let mut mesh = SurfaceMeshData::default();
    let belt = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z].map(|p| p + Vec3::Y * 0.35);
    for (i, &a) in belt.iter().enumerate() {
        let b = belt[(i + 1) % belt.len()];
        let tint = if i.is_multiple_of(2) { 1. } else { 0.68 };
        for (tip, u, v, alpha) in [(Vec3::Y, b, a, 0.94), (Vec3::NEG_Y, a, b, 0.04)] {
            let index = mesh.colors.len();
            super::triangle(&mut mesh, tip, u, v, [tint, tint, tint, 0.86]);
            mesh.colors[index] = [1.4, 1.4, 1.4, alpha];
        }
    }
    mesh.into_mesh()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Gesture {
    Claw,
    Rail,
    Siphon,
    Jaw,
    Drill,
    Wake,
    Bloom,
    Frost,
    Bolt,
    Ember,
    Stream,
    Gather,
}

impl Gesture {
    fn for_move(cue: &VisualBattleCue) -> Option<Self> {
        if !cue.damaging {
            return Some(Self::Gather);
        }
        Some(match cue.move_id.as_ref() {
            "PADDLE_SWEEP" => Self::Wake,
            "SLIPPER_WALTZ" => Self::Bloom,
            "RIMEBRAND" => Self::Claw,
            "MAGNETIC_RAIL" => Self::Rail,
            "BOG_SIPHON" => Self::Siphon,
            "TIP_UP_STRIKE" => Self::Jaw,
            "PIKE_DRILL" => Self::Drill,
            _ => match cue.element.as_ref() {
                "FIRE" => Self::Ember,
                "ELECTRIC" => Self::Bolt,
                "GRASS" | "BUG" | "FAIRY" => Self::Bloom,
                "WATER" => Self::Wake,
                "ICE" => Self::Frost,
                "DRAGON" | "GHOST" | "PSYCHIC" | "POISON" | "DARK" | "FLYING" => Self::Stream,
                // Physical contact moves keep their authored smears and poses.
                _ => return None,
            },
        })
    }
}

#[derive(Clone, Copy)]
enum Pattern {
    Sweep {
        gesture: Gesture,
        phase: f32,
        color: usize,
        accent: usize,
    },
    Signature(lakelight::Formation),
}

pub(super) struct Trail {
    start: Vec3,
    span: Vec3,
    lateral: Vec3,
    size: f32,
    pattern: Pattern,
}

impl Trail {
    pub(super) fn from_frame(
        frame: &VisualBattleFrame,
        layout: &BattleSceneLayout,
        reduced: bool,
    ) -> Option<Self> {
        if reduced
            || !frame.active
            || frame.preparing
            || frame.use_source_scene
            || !frame.map_id.starts_with("Mn")
            || frame.capture.is_some()
        {
            return None;
        }
        let [cue] = frame.cues.as_slice() else {
            return None;
        };
        if cue.kind != VisualBattleCueKind::Move || !(0.04..0.96).contains(&cue.progress) {
            return None;
        }
        let source = frame.source.as_ref()?;
        if source.battler_rows.iter().any(Option::is_some) || frame.uses_source_scanlines() {
            return None;
        }
        let user = cue.side.index();
        let actor = frame.battlers[user].as_ref()?;
        if !actor.visible
            || !actor.allow_species_model
            || !crate::is_regional_species(actor.model_id())
        {
            return None;
        }
        let pattern = if let Some(signature) = Signature::for_move(cue) {
            Pattern::Signature(signature.formation(source.frame))
        } else {
            let gesture = Gesture::for_move(cue)?;
            let color = super::element_index(&cue.element);
            let accent = match gesture {
                Gesture::Wake | Gesture::Bolt | Gesture::Drill | Gesture::Rail => 5,
                Gesture::Siphon => 7,
                Gesture::Frost | Gesture::Jaw => 2,
                Gesture::Bloom if color == 8 => 0,
                Gesture::Bloom => 8,
                Gesture::Ember | Gesture::Claw => 4,
                _ => 0,
            };
            Pattern::Sweep {
                gesture,
                phase: (cue.progress - 0.04) / 0.92,
                color,
                accent,
            }
        };
        let start =
            layout.hit_anchors[user] + layout.source_displacement(source.battler_offsets[user]);
        let span = layout.hit_anchors[1 - user] - start;
        let lateral = span.cross(Vec3::Y).try_normalize()?;
        let size = (layout.hit_anchors[user].y - layout.origins[user].y)
            .clamp(0.45, 1.55)
            .min(span.length() * 0.24);
        Some(Self {
            start,
            span,
            lateral,
            size,
            pattern,
        })
    }

    // Every curve ends in open air, before the far body's anchor. A held
    // frame is stationary. No wall-clock noise or per-frame buffers.
    fn point(&self, gesture: Gesture, u: f32, strand: f32) -> Vec3 {
        let arch = (PI * u).sin();
        let turn = u * TAU + strand * 2.094_395;
        let (s, c) = turn.sin_cos();
        let (forward, rise, across) = match gesture {
            // Three hot claw tips climb together and fan out in the downswing.
            Gesture::Claw => (
                0.08 + 0.72 * u,
                -0.14 + arch * (0.92 + 0.44 * u) + strand * 0.16,
                0.26 * arch + strand * (0.09 + 0.26 * u),
            ),
            Gesture::Rail => (0.09 + 0.71 * u * u, strand * (0.44 - 0.38 * u), 0.),
            // Stagger the returning pulses behind the leading needle.
            Gesture::Siphon => {
                let travel = if strand < 0. { u } else { 1. - u };
                (0.11 + 0.64 * travel, 0.22 * c * arch, 0.28 * s * arch)
            }
            Gesture::Jaw => (
                0.08 + 0.68 * u,
                -0.29 + 0.57 * u.powi(3) + strand * 0.21 * arch,
                0.23 * strand,
            ),
            Gesture::Drill => {
                let (spin, lift) = (turn + TAU * u).sin_cos();
                let radius = 0.40 - 0.31 * u;
                (0.04 + 0.76 * u, lift * radius, spin * radius)
            }
            Gesture::Wake => (
                0.06 + 0.74 * u,
                -0.38 + arch * u * (1.46 + 0.42 * strand) + 0.29 * u,
                0.56 * (u * TAU).sin() + strand * 0.23,
            ),
            Gesture::Frost => (
                0.07 + 0.69 * u,
                (strand * 0.46 + 0.28) * arch + 0.19 * u,
                strand * (0.12 + 0.42 * arch),
            ),
            Gesture::Bolt => {
                let kink = ((u * 8.).fract() - 0.5).abs() - 0.25;
                (0.08 + 0.7 * u, kink * arch + strand * 0.15, 0.16 * c)
            }
            Gesture::Bloom => (0.06 + 0.68 * u, 0.27 * arch + 0.47 * c, 0.56 * s),
            Gesture::Ember => (0.04 + 0.71 * u, 0.54 * arch + 0.28 * c, 0.32 * s),
            Gesture::Stream => (0.05 + 0.74 * u, 0.19 * arch + 0.21 * c, 0.4 * s),
            Gesture::Gather => (0., -0.63 + 1.59 * u, s * (0.92 - 0.26 * u)),
        };
        let along = if gesture == Gesture::Gather {
            self.lateral.cross(Vec3::Y) * c * (0.92 - 0.26 * u) * self.size
        } else {
            self.span * forward
        };
        self.start + along + (self.lateral * across + Vec3::Y * rise) * self.size
    }

    pub(super) fn sample(&self, index: usize) -> Option<(Transform, usize)> {
        let (gesture, phase, color, accent) = match self.pattern {
            Pattern::Signature(formation) => return formation.sample(self, index),
            Pattern::Sweep {
                gesture,
                phase,
                color,
                accent,
            } => (gesture, phase, color, accent),
        };
        // Three staggered sweeps. The last eight slots shed shorter droplets
        // or petals that carry their initial momentum, then fall under gravity.
        let loose = index >= 24;
        let lane = ((index / 8) % 3) as f32 - 1.;
        let bead = (index % 8) as f32 / 8.;
        let delay = if loose {
            0.08 + 0.22 * bead
        } else {
            (lane + 1.) * 0.035 + bead * 0.24
        };
        let age = match gesture {
            Gesture::Siphon if lane < 0. => (phase - delay * 0.37) / 0.31,
            Gesture::Siphon => (phase - 0.23 - delay) / 0.49,
            Gesture::Rail | Gesture::Jaw | Gesture::Drill => (phase - 0.21 - delay) / 0.50,
            _ => (phase - delay) / 0.70,
        };
        if !(age > 0. && age < 1.) {
            return None;
        }
        let weight = (PI * age).sin();
        let u = age * age * (3. - 2. * age);
        let mut position = self.point(gesture, u, lane);
        let mut tangent =
            self.point(gesture, u + 0.014, lane) - self.point(gesture, u - 0.014, lane);
        let (radius, length) = if loose {
            let (s, c) = (bead * TAU).sin_cos();
            let lift = if matches!(gesture, Gesture::Ember | Gesture::Claw) {
                1.25
            } else {
                0.67
            };
            let velocity = self.lateral * s * 0.9 + Vec3::Y * (lift + c * 0.48);
            position += (velocity - Vec3::Y * age * 0.95) * (self.size * age);
            tangent += (velocity - Vec3::Y * age * 1.9) * self.size * 0.028;
            (0.065, 0.122)
        } else {
            let width = match gesture {
                Gesture::Bloom => 0.135,
                Gesture::Bolt | Gesture::Rail => 0.044,
                Gesture::Gather => 0.060,
                _ => 0.102,
            };
            (width * (1. - 0.61 * bead), 0.285 - 0.135 * bead)
        };
        let rotation = Quat::from_rotation_arc(Vec3::Y, tangent.try_normalize()?)
            * Quat::from_rotation_y(TAU * (age + bead));
        let scale = Vec3::new(radius, length, radius) * (weight * self.size);
        let pose = Transform::from_translation(position)
            .with_rotation(rotation)
            .with_scale(scale);
        let color = if loose || (lane == 0. && index.is_multiple_of(2)) {
            accent
        } else {
            color
        };
        Some((pose, color))
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::sync::Arc;

    use bevy::prelude::{App, Assets, Mesh, StandardMaterial, Transform, Visibility, With};
    use crystal_render_api::{
        VisualBattleCue, VisualBattleCueKind, VisualBattleFrame, VisualBattleSide,
    };
    use serde_json::Value;

    use super::super::{BattleParticle, PARTICLES, tests};
    use super::{BattleSceneLayout, Pattern, Trail};

    fn study(cue: VisualBattleCue) -> App {
        let mut app = tests::headless_battle_app();
        {
            let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
            frame.map_id = Arc::from("MnDevilsKettle");
            for (battler, id) in frame
                .battlers
                .iter_mut()
                .flatten()
                .zip(["VOYAGEAR", "KETTLURK"])
            {
                battler.species_id = Arc::from(id);
            }
            frame.source = Some(tests::source_test_frame(0xe4));
            frame.cues = vec![cue];
        }
        app
    }

    fn release() -> VisualBattleCue {
        VisualBattleCue {
            kind: VisualBattleCueKind::Move,
            move_id: Arc::from("PADDLE_SWEEP"),
            side: VisualBattleSide::Player,
            element: Arc::from("WATER"),
            progress: 0.5,
            damaging: true,
        }
    }

    pub(in crate::battle_view) fn sample(cue: VisualBattleCue) -> Option<(Transform, usize)> {
        let app = study(cue);
        let frame = app.world().resource::<VisualBattleFrame>();
        Trail::from_frame(frame, &BattleSceneLayout::default(), false)?.sample(0)
    }

    pub(in crate::battle_view) fn lakelight_catalog() -> Value {
        serde_json::from_str(include_str!(
            "../../../planning/minnesota/pokemon/lakelight-moves.json"
        ))
        .expect("authored Lakelight learnsets")
    }

    #[test]
    fn lakelight_formations_follow_the_learners_and_clear_before_recovery() {
        let app = study(release());
        let layout = BattleSceneLayout::default();
        let mut frame = app.world().resource::<VisualBattleFrame>().clone();
        let catalog = lakelight_catalog();
        let moves = catalog["moves"].as_array().expect("signature moves");
        assert_eq!(moves.len(), 12);
        for side in [VisualBattleSide::Player, VisualBattleSide::Enemy] {
            let mut studies = Vec::new();
            for entry in moves {
                let name = entry["id"].as_str().expect("move ID");
                let learner = entry["learners"][0]["runtime_name"]
                    .as_str()
                    .expect("learner");
                frame.battlers[side.index()]
                    .as_mut()
                    .expect("actor")
                    .species_id = Arc::from(learner);
                frame.cues[0].side = side;
                frame.cues[0].move_id = Arc::from(name);
                frame.cues[0].element = Arc::from(entry["battle"]["type"].as_str().expect("type"));
                let mut colors = 0_u16;
                let mut reach = 0_f32;
                let mut visible = 0;
                let mut midflight = Vec::new();
                for tick in 4..=58 {
                    frame.cues[0].progress = f32::from(tick) / 70.;
                    frame.source.as_mut().expect("source clock").frame = tick;
                    assert!(Trail::from_frame(&frame, &layout, true).is_none());
                    let path = Trail::from_frame(&frame, &layout, false).expect("regional move");
                    assert!(matches!(path.pattern, Pattern::Signature(_)), "{name}");
                    let mut count = 0;
                    for slot in 0..PARTICLES {
                        let Some((pose, color)) = path.sample(slot) else {
                            continue;
                        };
                        assert_eq!(path.sample(slot), Some((pose, color)), "held {name}");
                        assert!(pose.is_finite() && pose.translation.y > 0., "{name}");
                        assert!(pose.scale.min_element() > 0. && color < 9);
                        let travel = (pose.translation - path.start).dot(path.span)
                            / path.span.length_squared();
                        assert!((0.0..0.85).contains(&travel), "{name} escaped the stage");
                        reach = reach.max(travel);
                        colors |= 1 << color;
                        count += 1;
                        if tick == 24 {
                            midflight.push(pose);
                        }
                    }
                    if tick >= 48 {
                        assert_eq!(count, 0, "{name} carried into recovery");
                    }
                    visible += usize::from(count >= 8);
                }
                assert_eq!(colors.count_ones(), 2, "{name} lost its accent");
                assert!(reach > 0.65 && visible >= 16, "short release for {name}");
                assert!(
                    !midflight.is_empty() && !studies.contains(&midflight),
                    "{name}"
                );
                studies.push(midflight);
            }
        }
    }

    #[test]
    fn bank_shot_turns_on_the_low_puck_cel_even_when_the_camera_holds() {
        let app = study(release());
        let layout = BattleSceneLayout::default();
        let mut frame = app.world().resource::<VisualBattleFrame>().clone();
        frame.cues[0].move_id = Arc::from("BANK_SHOT");
        frame.cues[0].element = Arc::from("ICE");
        for side in [VisualBattleSide::Player, VisualBattleSide::Enemy] {
            frame.cues[0].side = side;
            let [before, bank, after] = [16, 19, 22].map(|tick| {
                frame.source.as_mut().expect("source clock").frame = tick;
                let path = Trail::from_frame(&frame, &layout, false).expect("puck");
                let (head, _) = path.sample(0).expect("leading ice streak");
                let center = head.translation - path.start;
                (center.y, center.dot(path.lateral))
            });
            assert!(bank.0 < before.0 && bank.0 < after.0);
            assert!(bank.1 > before.1 && bank.1 > after.1);
        }
    }

    #[test]
    fn motion_follows_only_a_visible_regional_move() {
        let app = study(release());
        let layout = BattleSceneLayout::default();
        let mut frame = app.world().resource::<VisualBattleFrame>().clone();
        assert!(Trail::from_frame(&frame, &layout, true).is_none());
        for t in [0., 0.02, 0.98, 1.] {
            frame.cues[0].progress = t;
            assert!(Trail::from_frame(&frame, &layout, false).is_none());
        }
        frame.cues[0].progress = 0.5;
        let sample = |frame: &VisualBattleFrame| {
            Trail::from_frame(frame, &layout, false).and_then(|path| path.sample(0))
        };
        let first = sample(&frame).expect("mid-sweep");
        assert_eq!(sample(&frame), Some(first));
        frame.cues[0].kind = VisualBattleCueKind::Impact;
        assert!(sample(&frame).is_none());
        frame.cues[0].kind = VisualBattleCueKind::Move;
        frame.map_id = Arc::from("Route29");
        assert!(sample(&frame).is_none());
    }

    #[test]
    fn signature_moves_follow_fitted_bodies_in_both_directions() {
        let app = study(release());
        let layout = BattleSceneLayout::default();
        let mut frame = app.world().resource::<VisualBattleFrame>().clone();
        for side in [VisualBattleSide::Player, VisualBattleSide::Enemy] {
            frame.cues[0].side = side;
            let mut poses = Vec::new();
            let moves = [
                "PADDLE_SWEEP",
                "RIMEBRAND",
                "SLIPPER_WALTZ",
                "MAGNETIC_RAIL",
                "BOG_SIPHON",
                "TIP_UP_STRIKE",
                "PIKE_DRILL",
            ];
            for name in moves {
                frame.cues[0].move_id = Arc::from(name);
                for tick in 1..100 {
                    frame.cues[0].progress = tick as f32 / 100.;
                    let Some(path) = Trail::from_frame(&frame, &layout, false) else {
                        continue;
                    };
                    for i in 0..PARTICLES {
                        let Some((pose, color)) = path.sample(i) else {
                            continue;
                        };
                        assert!(pose.is_finite() && pose.translation.y > 0.);
                        assert!(pose.scale.min_element() > 0.);
                        assert!(color < 9);
                        let along = (pose.translation - path.start).dot(path.span)
                            / path.span.length_squared();
                        assert!(along < 0.9, "release crossed into the target anchor");
                        if tick == 50 && i == 9 {
                            assert!(!poses.contains(&pose));
                            poses.push(pose);
                        }
                    }
                }
            }
            assert_eq!(poses.len(), moves.len());
        }
    }

    #[test]
    fn retained_pool_reuses_gpu_assets_and_clears_on_the_first_quiet_frame() {
        let mut app = study(release());
        let visible = |app: &mut App| {
            let world = app.world_mut();
            world
                .query_filtered::<&Visibility, With<BattleParticle>>()
                .iter(world)
                .filter(|v| **v == Visibility::Visible)
                .count()
        };
        let assets = |app: &App| {
            (
                app.world().resource::<Assets<Mesh>>().len(),
                app.world().resource::<Assets<StandardMaterial>>().len(),
            )
        };
        app.update();
        app.update();
        assert!(visible(&mut app) >= 16);
        let warm = assets(&app);
        for tick in 0..60 {
            app.world_mut().resource_mut::<VisualBattleFrame>().cues[0].progress =
                tick as f32 / 60.;
            app.update();
            assert_eq!(assets(&app), warm);
        }
        app.world_mut().resource_mut::<VisualBattleFrame>().cues[0].progress = 0.45;
        app.update();
        assert!(visible(&mut app) > 0);
        app.insert_resource(crate::ReducedMotion(true));
        app.update();
        assert_eq!(visible(&mut app), 0);
        app.insert_resource(crate::ReducedMotion(false));
        app.world_mut()
            .resource_mut::<VisualBattleFrame>()
            .cues
            .clear();
        app.update();
        assert_eq!(visible(&mut app), 0);
    }
}
