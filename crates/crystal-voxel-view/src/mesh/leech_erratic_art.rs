//! Each site has a different split, stone palette and glacial wear.
//! The thin snow cover follows its own upper facets in winter.

use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};
use crystal_core::northstar::leech_erratic as source;

use crate::mesh::{SurfaceMeshData, housewares};
use crate::model_storage::{include_model, pieces};

pub(super) const SNOW: [f32; 4] = [0.83, 0.91, 0.97, 1.];

pub(super) struct Erratic {
    rock: &'static pieces::Piece,
    drift: &'static pieces::Piece,
}

impl Erratic {
    pub(super) fn for_origin(origin: [i32; 2]) -> Option<Self> {
        static KIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        let kit = KIT.get_or_init(|| {
            pieces::read(include_model!("models/northstar_furnishings/erratics.glb"), 75_000)
        }).as_ref()?;
        let [west, east, south] = source::ITASCA_ORIGINS;
        let (rock, drift) = if origin == source::ORIGIN {
            ("Island", "IslandSnow")
        } else if origin == west {
            ("West", "WestSnow")
        } else if origin == east {
            ("East", "EastSnow")
        } else if origin == south {
            ("South", "SouthSnow")
        } else {
            return None;
        };
        Some(Self { rock: kit.get(rock)?, drift: kit.get(drift)? })
    }

    pub(super) fn place(&self, out: &mut SurfaceMeshData, at: Vec3, scale: Vec3, snow: bool) {
        housewares::place(out, self.rock, at, scale, Quat::IDENTITY, false);
        if snow {
            self.drift.append_finished(out, at, scale, Quat::IDENTITY, |_, normal, ink, _, finish| {
                let color = if normal.y > 0.88 { Vec3::from_slice(&SNOW) } else { ink };
                (color, finish)
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn winter_keeps_the_solid_rock_and_adds_a_shallow_cap() {
        for (_, origin) in source::SITES {
            let stone = Erratic::for_origin(origin).expect("native erratic");
            let mut bare = SurfaceMeshData::default();
            let mut winter = SurfaceMeshData::default();
            let corner = Vec3::new(0., 0., 4.);
            let unit = Vec3::splat(0.125);
            stone.place(&mut bare, corner, unit, false);
            stone.place(&mut winter, corner, unit, true);
            assert!(winter.positions.starts_with(&bare.positions));
            assert!(winter.positions.len() > bare.positions.len());
            assert!(winter.positions.iter().all(|&[x, h, z]| {
                (0.0..4.).contains(&x) && (0.0..4.).contains(&z) && (0.0..1.82).contains(&h)
            }));
            assert!(winter.colors[bare.colors.len()..].contains(&SNOW));
        }
    }
}
