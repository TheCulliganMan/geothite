//! Thirty-two retained facets, animated in the attacker's coordinate system.
//! All phases are fractions of the presented VM cue. Nothing here advances
//! the clock, creates a hit or changes the visibility of source art.

use std::f32::consts::{PI, TAU};

use bevy::prelude::{Quat, Transform, Vec3};
use crystal_render_api::VisualBattleCue;

use super::Trail;
use crate::battle_view;

#[path = "battle_lakecountry.rs"]
mod lakecountry;
#[path = "battle_north_shore_moves.rs"]
mod north_shore;
#[path = "battle_northwoods.rs"]
mod northwoods;

#[derive(Clone, Copy)]
pub(super) struct Formation {
    draw: fn(Cel) -> Mark,
    colors: [usize; 2],
    pub(super) motion: Motion,
    progress: f32,
}

impl Formation {
    pub(super) fn for_move(cue: &VisualBattleCue) -> Option<Self> {
        let id = cue.move_id.as_ref();
        let (draw, motion, main, accent) = northwoods::design(id)
            .or_else(|| lakecountry::design(id))
            .or_else(|| north_shore::design(id))?;
        Some(Self {
            draw,
            motion,
            colors: [main, accent].map(battle_view::element_index),
            progress: cue.progress,
        })
    }

    pub(super) fn sample(self, path: &Trail, index: usize) -> Option<(Transform, usize)> {
        let cel = Cel::new(index, self.progress, self.motion)?;
        cel.present((self.draw)(cel), path, self.colors)
    }
}

type Design = (fn(Cel) -> Mark, Motion, &'static str, &'static str);

/// Staging connects the windup and disintegration to the camera sweep.
/// Ground markings need a higher vantage point than a lofted projectile.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Motion {
    Rush,
    Arch,
    Stamp,
    Fan,
    Volley,
    Echo,
    Draw,
    Ward,
    Weather,
    Trap,
}

impl Motion {
    pub(super) fn shot(self) -> (f32, f32, f32) {
        match self {
            Self::Rush => (13., 3., 0.40),
            Self::Arch => (10., 8., 0.52),
            Self::Stamp => (9., 1., 0.42),
            Self::Fan => (14., 6., 0.48),
            Self::Volley => (10., 4., 0.45),
            Self::Echo => (8., 4., 0.53),
            Self::Draw => (10., 5., 0.58),
            Self::Ward => (6., 2., 0.56),
            Self::Weather => (6., 7., 0.50),
            Self::Trap => (8., 1., 0.54),
        }
    }
}

/// Four staggered ranks of eight. The same indices carry a continuous
/// trajectory through gathering, travel and the final drift or return.
#[derive(Clone, Copy)]
pub(super) struct Cel {
    pub(super) t: f32,
    pub(super) row: f32,
    bead: f32,
    lane: f32,
    side: f32,
    arch: f32,
    along: f32,
    charge: f32,
    recovery: f32,
    motion: Motion,
}

impl Cel {
    pub(super) fn new(index: usize, progress: f32, motion: Motion) -> Option<Self> {
        let row = (index / 8) as f32;
        let bead = (index % 8) as f32;
        let delay = match motion {
            Motion::Rush | Motion::Draw => 0.012 * bead,
            Motion::Echo | Motion::Volley => 0.039 * row,
            Motion::Stamp => 0.081 * row,
            Motion::Arch => 0.017 * row + 0.007 * bead,
            Motion::Trap => 0.027 * row,
            Motion::Fan | Motion::Ward | Motion::Weather => 0.,
        };
        let start = 0.20 + delay;
        let end = match motion {
            Motion::Stamp => start + 0.16,
            Motion::Ward | Motion::Weather | Motion::Trap => 0.82,
            _ => 0.60 + delay * 0.55,
        };
        let charge = ((start - progress) / 0.18).max(0.);
        let recovery = ((progress - end) / (0.92 - end).min(0.3)).max(0.);
        if charge >= 1. || recovery >= 1. {
            return None;
        }
        let time = ((progress - start) / (end - start)).clamp(0., 1.);
        let t = match motion {
            Motion::Rush => time * (0.55 + 0.45 * time),
            Motion::Fan => time * time * (3. - 2. * time),
            // Even while fading up or down the dome turns and the skateway
            // keeps passing underfoot.
            Motion::Ward | Motion::Weather => ((progress - 0.04) / 0.88).clamp(0., 1.),
            _ => time,
        };
        Some(Self {
            t,
            row,
            bead,
            lane: row - 1.5,
            side: if row < 2. { -1. } else { 1. },
            arch: (PI * t).sin().max(0.),
            along: 0.14 + 0.58 * t,
            charge,
            recovery,
            motion,
        })
    }

    /// Sine and cosine for a ring of eight, tilted by the supplied angle.
    fn ring(self, turn: f32) -> (f32, f32) {
        (self.bead * TAU / 8. + turn).sin_cos()
    }

    /// A tapered streamer with its head on bead zero.
    fn streamer(self, center: Vec3, axis: Vec3, width: f32) -> Mark {
        let scale = 1. - 0.096 * self.bead;
        Mark::new(
            center,
            axis,
            width * scale,
            0.09 + 0.22 * scale,
            self.bead < 2.,
        )
    }

    pub(super) fn present(
        self,
        mut mark: Mark,
        path: &Trail,
        colors: [usize; 2],
    ) -> Option<(Transform, usize)> {
        let gather = self.charge;
        let drift = self.recovery;
        if gather > 0. && !matches!(self.motion, Motion::Stamp | Motion::Ward | Motion::Weather) {
            // Fold the actual profile into the casting gesture. On release
            // each facet arrives at the first point of its own path.
            let (s, c) = self.ring(0.7 * self.row - 3.2 * gather);
            let radius = (0.45 + self.row * 0.13) * gather;
            let y = match self.motion {
                Motion::Rush => -0.24 + 0.28 * c,
                Motion::Arch => 0.55 + 0.45 * c,
                _ => c,
            };
            let origin = Vec3::new(0.1 + 0.032 * self.lane, y * radius, s * radius);
            mark.offset = mark.offset.lerp(origin, gather);
            mark.axis += Vec3::new(0.32, s, -c) * gather;
        }
        if drift > 0. && !matches!(self.motion, Motion::Ward | Motion::Weather | Motion::Trap) {
            // Let the outer shards peel away as the source program lands.
            // Draining moves reverse into a corkscrew towards the caster.
            let (s, c) = self.ring(self.row * 0.79 + drift * TAU);
            if self.motion == Motion::Draw {
                let turn = drift * drift * (3. - 2. * drift);
                let radius = 0.14 + 0.38 * (PI * drift).sin();
                mark.offset = mark
                    .offset
                    .lerp(Vec3::new(0.08, radius * c, radius * s), turn);
                mark.axis = Vec3::new(-1., -s * 0.4, c * 0.4);
                mark.accent = self.row != 0.;
            } else {
                let lift = match self.motion {
                    Motion::Arch => 0.96,
                    Motion::Stamp => 0.4,
                    Motion::Rush => 0.65,
                    _ => 0.77,
                };
                let v = Vec3::new(-0.053 * self.row, lift + 0.57 * c, s);
                mark.offset += (v - Vec3::Y * drift * 1.2) * drift;
                mark.axis += Vec3::new(4. * v.x, v.y - 2.4 * drift, v.z) * drift;
            }
        }
        let fade = (1. - gather * gather) * (1. - drift * drift);
        if self.motion == Motion::Ward {
            let distance = mark.offset.x;
            mark.offset.x = 0.;
            let (mut pose, color) = mark.place(path, colors, fade)?;
            pose.translation += path.lateral.cross(Vec3::NEG_Y) * (distance * path.size);
            return Some((pose, color));
        }
        mark.place(path, colors, fade)
    }
}

// X is a fraction of the battler separation. Y and Z use body heights.
// The shorter actor's feet remain clear even in mismatched encounters.
pub(super) struct Mark {
    offset: Vec3,
    axis: Vec3,
    width: f32,
    length: f32,
    accent: bool,
}

impl Mark {
    pub(super) fn new(offset: Vec3, axis: Vec3, width: f32, length: f32, accent: bool) -> Self {
        Self {
            offset,
            axis,
            width,
            length,
            accent,
        }
    }

    pub(super) fn place(
        self,
        path: &Trail,
        colors: [usize; 2],
        fade: f32,
    ) -> Option<(Transform, usize)> {
        let forward = path.lateral.cross(Vec3::NEG_Y);
        let axis = forward * self.axis.x + Vec3::Y * self.axis.y + path.lateral * self.axis.z;
        let along = self.offset.x.clamp(-0.20, 0.82);
        let rise = if self.offset.y < 0. {
            path.size
                .min(path.clearance[0] + along.max(0.) * (path.clearance[1] - path.clearance[0]))
        } else {
            path.size
        };
        let center = path.start
            + path.span * along
            + Vec3::Y * self.offset.y.max(-0.82) * rise
            + path.lateral * self.offset.z * path.size;
        let transform = Transform::from_translation(center)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, axis.try_normalize()?))
            .with_scale(Vec3::new(self.width, self.length, self.width) * (path.size * fade));
        Some((transform, colors[usize::from(self.accent)]))
    }
}
