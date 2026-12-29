//! One attachment, one cutaway range. Vertices stay in the terrain pass so
//! the same aperture, darkness and depth policy applies to wall and fitting.
use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};

use crate::mesh::SurfaceMeshData;
use crate::model_storage::{include_model, pieces};
use crate::scenery_finish::{ATLAS_FROST_UV, ATLAS_LIGHT_UV, ATLAS_PAINT_UV, ATLAS_STONE_UV};

#[derive(Clone, Copy)]
pub(in crate::mesh) enum Kit {
    Karst,
    Seeps,
    Ironworks,
    Survey,
    Glacier,
    Outcrop,
}

impl Kit {
    pub(in crate::mesh) fn piece(self, name: &str) -> Option<&'static pieces::Piece> {
        static KARST: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SEEPS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static IRONWORKS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static SURVEY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static GLACIER: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static OUTCROP: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        let group = match self {
            Self::Karst => KARST.get_or_init(|| {
                pieces::read(include_model!("models/northstar_geology/karst.glb"), 130_000)
            }),
            Self::Seeps => SEEPS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_geology/seeps.glb"), 240_000)
            }),
            Self::Ironworks => IRONWORKS.get_or_init(|| {
                pieces::read(include_model!("models/northstar_geology/ironworks.glb"), 260_000)
            }),
            Self::Survey => SURVEY.get_or_init(|| {
                pieces::read(include_model!("models/northstar_geology/survey.glb"), 160_000)
            }),
            Self::Glacier => GLACIER.get_or_init(|| {
                pieces::read(include_model!("models/northstar_geology/glaciers.glb"), 250_000)
            }),
            Self::Outcrop => OUTCROP.get_or_init(|| {
                pieces::read(include_model!("models/northstar_geology/outcrops.glb"), 170_000)
            }),
        };
        group.as_ref()?.get(name)
    }
}

pub(in crate::mesh) struct Mount {
    pub root: Vec3,
    pub scale: Vec3,
    pub turn: Quat,
    pub light: Vec3,
}

impl Mount {
    /// The nominal footprint is four source cells wide. Independent width
    /// and depth compensate for the slight tilt in non-square projections.
    pub(in crate::mesh) fn place(
        &self,
        out: &mut SurfaceMeshData,
        kit: Kit,
        name: &str,
    ) -> bool {
        let Some(piece) = kit.piece(name) else {
            return false;
        };
        let first = out.positions.len();
        let tint = self.light / self.light.max_element().max(0.01);
        piece.append(out, self.root, self.scale, self.turn, |local, normal, base, emission| {
            let lit = emission.max_element();
            if lit > 0. {
                // Blend crystal points toward the local mineral, leaving the
                // milky core intact. Only the small lit planes can self-light.
                let color = base.lerp(tint, 0.38) + emission * 0.12;
                return (color, [ATLAS_LIGHT_UV[0], (0.33 + 0.62 * lit).min(1.52)]);
            }
            let height = (local.y / self.scale.y).max(0.);
            let foot = (height * 1.67).min(1.);
            let incidence = (normal.dot(self.turn * Vec3::Z) * 0.19 + normal.y * 0.18).max(-0.26);
            let sky = (0.69 + incidence) * (0.70 + 0.30 * foot);
            let bounce = tint * (Vec3::splat(0.028) + base * 0.19) * (1. - (height - 2.1).abs() * 0.28).max(0.);
            let tag = match kit {
                Kit::Karst => ATLAS_STONE_UV,
                Kit::Outcrop => match name {
                    "SevenRays" | "BasinDial" | "Latched" | "Released" => ATLAS_PAINT_UV,
                    _ => ATLAS_STONE_UV,
                },
                Kit::Seeps | Kit::Ironworks | Kit::Survey => ATLAS_PAINT_UV,
                Kit::Glacier => ATLAS_FROST_UV,
            };
            (base * sky + bounce, tag)
        });
        out.cutaway_ranges.push(first..out.positions.len());
        true
    }
}
