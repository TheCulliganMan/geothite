//! Small formations in the attacker's frame. The VM supplies the release
//! clock and all contact art. Only the space between the bodies is dressed.

use std::f32::consts::{PI, TAU};

use bevy::prelude::{Transform, Vec3};
use crystal_render_api::VisualBattleCue;

use super::Trail;
use super::formation::{Cel, Mark, Motion};
use crate::battle_view;

#[derive(Clone, Copy)]
pub(in crate::battle_view) enum Signature {
    Rivet,
    Flare,
    Bank,
    Star,
    Echo,
    Tag,
    Herd,
    Chord,
    Veil,
    Stomp,
    Fang,
    Trail,
}

impl Signature {
    pub(in crate::battle_view) fn for_move(cue: &VisualBattleCue) -> Option<Self> {
        if !cue.damaging {
            return None;
        }
        Some(match cue.move_id.as_ref() {
            "HIVE_RIVET" => Self::Rivet,
            "SAP_FLARE" => Self::Flare,
            "BANK_SHOT" => Self::Bank,
            "POLE_STAR" => Self::Star,
            "LOON_ECHO" => Self::Echo,
            "GREY_TAG" => Self::Tag,
            "HERD_ROLL" => Self::Herd,
            "BOG_CHORD" => Self::Chord,
            "TILE_VEIL" => Self::Veil,
            "RUNE_STOMP" => Self::Stomp,
            "PATINA_FANG" => Self::Fang,
            "PAW_TRAIL" => Self::Trail,
            _ => return None,
        })
    }

    /// Orbit, dip (degrees), and the point in the cue where the camera
    /// crosses the establishing angle. Keep a high view of ground markings.
    pub(in crate::battle_view) fn shot(self) -> (f32, f32, f32) {
        match self {
            Self::Rivet | Self::Fang => (9., 5., 0.48),
            Self::Flare | Self::Star => (11., 7., 0.53),
            Self::Bank | Self::Tag => (13., 3., 0.37),
            Self::Echo | Self::Chord => (8., 4., 0.50),
            Self::Herd => (9., 8., 0.45),
            Self::Veil => (12., 4., 0.51),
            Self::Stomp | Self::Trail => (10., 1., 0.44),
        }
    }

    pub(super) fn formation(self, frame: u16, progress: f32) -> Formation {
        // First traveling cel and first hit star in the corresponding pack
        // script. Pole Star gathers light well before the bolt leaves.
        let (launch, hit, main, accent) = match self {
            Self::Rivet => (13., 37., "ELECTRIC", "ICE"),
            Self::Flare => (17., 41., "FIRE", "ELECTRIC"),
            Self::Bank => (10., 34., "ICE", "WATER"),
            Self::Star => (29., 37., "ICE", "ELECTRIC"),
            Self::Echo => (13., 41., "PSYCHIC", "ICE"),
            Self::Tag => (10., 31., "NORMAL", "FIRE"),
            Self::Herd => (13., 37., "ELECTRIC", "WATER"),
            Self::Chord => (16., 40., "POISON", "GRASS"),
            Self::Veil => (17., 41., "PSYCHIC", "FAIRY"),
            Self::Stomp => (13., 34., "NORMAL", "FIRE"),
            Self::Fang => (13., 37., "FIRE", "GRASS"),
            Self::Trail => (13., 37., "FAIRY", "ICE"),
        };
        Formation {
            signature: self,
            // The original twelve programs last 62–74 frames. Retain their
            // exact puck bank, arc and strike timing with older external packs.
            // The extended cuts all run longer and share their VM cue phases.
            flight: (f32::from(frame) <= progress * 75.)
                .then(|| (f32::from(frame) - launch) / (hit - launch)),
            progress,
            main: battle_view::element_index(main),
            accent: battle_view::element_index(accent),
        }
    }
}

/// The common source frame and materials for all 32 retained particles.
#[derive(Clone, Copy)]
pub(super) struct Formation {
    signature: Signature,
    flight: Option<f32>,
    progress: f32,
    main: usize,
    accent: usize,
}

impl Formation {
    pub(super) fn sample(&self, path: &Trail, index: usize) -> Option<(Transform, usize)> {
        let Some(flight) = self.flight else {
            let motion = match self.signature {
                Signature::Rivet | Signature::Herd => Motion::Volley,
                Signature::Flare | Signature::Tag => Motion::Arch,
                Signature::Bank | Signature::Fang => Motion::Rush,
                Signature::Echo => Motion::Echo,
                Signature::Trail | Signature::Stomp => Motion::Stamp,
                Signature::Veil | Signature::Star | Signature::Chord => Motion::Fan,
            };
            let cel = Cel::new(index, self.progress, motion)?;
            let mark = self.signature.mark(cel.t, index, cel.row, index % 8);
            return cel.present(mark, path, [self.main, self.accent]);
        };
        let group = (index / 8) as f32;
        let bead = index % 8;
        let age = match self.signature {
            Signature::Star => (flight + 2.5) / 3.5,
            // Each stamp lands where it appears. Show the next while the
            // previous one is still luminous so the trail reads at 30 Hz.
            Signature::Stomp | Signature::Trail => (flight - 0.19 * group) / 0.58,
            Signature::Bank | Signature::Tag => flight - 0.022 * bead as f32,
            Signature::Echo => (flight - 0.09 * group) / 0.87,
            Signature::Chord => flight - 0.055 * (index % 3) as f32,
            Signature::Fang | Signature::Veil => flight,
            _ => flight - 0.045 * group,
        };
        if !(-0.12..1.08).contains(&age) {
            return None;
        }
        let fade = ((age + 0.12) * 4.).min((1.08 - age) * 5.).min(1.);
        if fade <= 0. {
            return None;
        }
        let mark = self.signature.mark(age.clamp(0., 1.), index, group, bead);
        mark.place(path, [self.main, self.accent], fade)
    }
}

impl Signature {
    fn mark(self, t: f32, index: usize, group: f32, bead: usize) -> Mark {
        let along = 0.09 + 0.66 * t;
        let arch = (PI * t).sin();
        let lane = group - 1.5;
        let b = bead as f32;
        match self {
            Self::Rivet => {
                // Six flat edges spin down onto the central shaft.
                let (s, c) = (TAU * b / 6. + PI * t + group).sin_cos();
                let center = Vec3::new(along, lane * 0.32 * arch, lane * 0.2 * (TAU * t).sin());
                if bead < 6 {
                    let radius = 0.28 - 0.16 * t * t;
                    let rim = Vec3::new(0., c, s) * radius;
                    Mark::new(
                        center + rim,
                        Vec3::new(0., -s, c),
                        0.074,
                        radius * 0.65,
                        false,
                    )
                } else {
                    Mark::new(
                        center - Vec3::X * (b - 6.) * 0.06,
                        Vec3::X,
                        0.086,
                        0.24,
                        true,
                    )
                }
            }
            Self::Flare => {
                // Each scale of the rising pine cone peels away as a cinder.
                let (s, c) = (TAU * b / 8. + 0.8 * group + 2.1 * t).sin_cos();
                let radius = 0.09 + 0.58 * t * t + 0.16 * arch;
                let lift = 1.07 * arch + 0.22 * t;
                let center = Vec3::new(along, lift + radius * c, radius * s);
                Mark::new(
                    center,
                    Vec3::new(1., 0.9 - 1.6 * t + c, s),
                    0.103,
                    0.23,
                    bead.is_multiple_of(3),
                )
            }
            Self::Bank => {
                // Round the corner low, leaving a spray of ice at the turn.
                let bank = t - 0.375;
                let edge = 0.58 - 1.5 * bank.abs();
                let spray = (PI * bank.max(0.) * 1.6).sin() * b / 7.;
                let offset = Vec3::new(
                    along - 0.09 * spray,
                    -0.46 + 0.61 * bank.abs() + 0.09 * lane + spray * 0.67,
                    edge + spray * 0.22 * lane,
                );
                let axis = Vec3::new(1., 0.26 * bank.signum(), -0.59 * bank.signum());
                Mark::new(
                    offset,
                    axis,
                    0.11 - b * 0.009,
                    0.26 - b * 0.018,
                    group == 1.,
                )
            }
            Self::Star => {
                // Fold a curtain of light into a high, fixed pole, then
                // run the compressed shards down a fork of lightning.
                let focus = (1.4 * t).min(1.);
                let bolt = ((t - 5. / 7.) * 3.5).max(0.);
                let ripple = (b * 0.88 + TAU * t).sin();
                let kink = (bolt * TAU * 1.5).sin();
                let x = 0.2 + (b - 3.5) * 0.042 * (1. - focus) + 0.53 * bolt;
                let y = (0.62 + ripple * 0.25 * (1. - focus)) * (1. - bolt);
                let axis = Vec3::new(0.32 * ripple + bolt, 1. - 1.6 * bolt, lane * 0.29);
                let center = Vec3::new(
                    x,
                    y + 0.21 * kink + 0.17 * lane,
                    0.17 * ripple + 0.35 * lane * kink,
                );
                Mark::new(
                    center,
                    axis,
                    0.07,
                    0.27,
                    bead.is_multiple_of(2) != (bolt > 0.),
                )
            }
            Self::Echo => {
                let (s, c) = (TAU * b / 8. + group * 0.31 - t).sin_cos();
                let radius = 0.17 + 0.58 * t;
                let center = Vec3::new(along + 0.04 * s, 0.12 + radius * c, radius * s);
                Mark::new(
                    center,
                    Vec3::new(0.32 * c, -s, c),
                    0.072,
                    0.55 * radius,
                    bead < 2,
                )
            }
            Self::Tag => {
                let vault = ((t - 0.4) / 0.6).max(0.);
                let stride = (PI * 5. * t).sin() * (1. - vault);
                let lift = 0.27 * stride.abs() + 0.93 * (PI * vault).sin();
                let center = Vec3::new(
                    along - 0.008 * b,
                    -0.35 + lift + lane * 0.13,
                    0.45 * stride + b * 0.035 * arch,
                );
                Mark::new(
                    center,
                    Vec3::new(1., 0.63 - vault, stride),
                    0.12 - b * 0.01,
                    0.23,
                    bead < 2,
                )
            }
            Self::Herd => {
                // Horn tips curve upwards on each side of the rushing brow.
                let horn = (b - 3.5) / 3.5;
                let bounce = (TAU * 2.1 * t + group).sin().abs() * 0.27;
                let y = -0.24 + bounce + 0.43 * horn.powi(4);
                let center = Vec3::new(
                    along + 0.043 * horn.abs(),
                    y,
                    lane * (0.36 + arch * 0.16) + horn * 0.24,
                );
                Mark::new(
                    center,
                    Vec3::new(1., horn.powi(4), horn),
                    0.093,
                    0.23,
                    horn.abs() < 0.5,
                )
            }
            Self::Chord => {
                // Three note heads with independently rising stems.
                let voice = (index % 3) as f32 - 1.;
                let note = (index / 3) as f32;
                let wave = (TAU * t + voice).sin() * arch;
                let (s, c) = (TAU * t).sin_cos();
                let center = Vec3::new(
                    along,
                    0.12 + voice * 0.53 * c + wave * 0.22,
                    0.56 * voice * s,
                );
                if note < 8. {
                    let (s, c) = (TAU * note / 8.).sin_cos();
                    let radius = 0.13 + 0.091 * arch;
                    let offset = Vec3::new(c * 0.031, s * radius, -c * 0.09);
                    Mark::new(center + offset, Vec3::new(-s, c, 0.), 0.067, 0.09, false)
                } else {
                    let stem = Vec3::new(0.03, 0.16 + (note - 8.) * 0.17, -0.09);
                    Mark::new(center + stem, Vec3::Y, 0.063, 0.12, true)
                }
            }
            Self::Veil => {
                let side = if index < 16 { -1. } else { 1. };
                let row = ((index / 4) % 4) as f32 - 1.5;
                let tile = (index % 4) as f32;
                let spread = (0.12 + 0.21 * tile) * (0.16 + arch);
                let (s, c) = (TAU * t).sin_cos();
                let axis = Vec3::new(side * arch, 1., -side * 0.7);
                let center = Vec3::new(
                    along - 0.024 * tile,
                    0.18 + row * 0.23 + side * s * spread * 0.55,
                    side * c * spread,
                );
                Mark::new(
                    center,
                    axis,
                    0.123,
                    0.194,
                    (index + index / 4).is_multiple_of(2),
                )
            }
            Self::Stomp => {
                let side = if bead.is_multiple_of(2) { -1. } else { 1. };
                let row = (bead / 2) as f32;
                let branch = (bead / 2 + index / 8).is_multiple_of(2);
                let tilt = if branch { 1. } else { -1. };
                let center = Vec3::new(
                    0.15 + 0.18 * group + side * 0.014,
                    -0.56 + row * 0.19 + arch * 0.38,
                    side * (0.14 + 0.1 * arch),
                );
                Mark::new(
                    center,
                    Vec3::new(side, 0.85 * tilt, side),
                    0.082,
                    0.23,
                    branch,
                )
            }
            Self::Fang => {
                let side = if index < 16 { -1. } else { 1. };
                let row = ((index / 8) % 2) as f32 - 0.5;
                let opening = 0.16 + 0.52 * arch;
                let lag = if side < 0. { arch * 0.09 } else { 0. };
                let offset = Vec3::new(
                    along - 0.024 * b * t - lag,
                    side * (opening + 0.01 * b),
                    0.31 * row,
                );
                let tooth = 0.18 + 0.16 * (1. - b / 7.);
                Mark::new(
                    offset,
                    Vec3::new(0.22, -side, -row * 0.26),
                    0.106,
                    tooth,
                    bead.is_multiple_of(3),
                )
            }
            Self::Trail => {
                // A larger pad behind three toes. The two banks of prints
                // close together as they reach the final stride.
                let side = if bead < 4 { -1. } else { 1. };
                let pad = bead.is_multiple_of(4);
                let toe = if pad { 0. } else { (bead % 4) as f32 - 2. };
                let x = 0.11 + 0.18 * group + 0.026 * side + if pad { 0. } else { 0.038 };
                let center = Vec3::new(
                    x,
                    -0.48 + 0.16 * group + 0.34 * arch + toe * 0.083,
                    side * (0.68 - 0.16 * group) + toe * 0.14,
                );
                let width = if pad { 0.165 } else { 0.073 };
                Mark::new(
                    center,
                    Vec3::new(1., 0.24, -side * 0.36),
                    width,
                    width * 1.3,
                    !pad,
                )
            }
        }
    }
}
