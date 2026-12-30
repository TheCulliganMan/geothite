//! Each site has a different split, stone palette and glacial wear.
//! The thin snow cover follows its own upper facets in winter.

use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};
use crystal_core::northstar::leech_erratic as source;

use crate::mesh::{SurfaceMeshData, housewares};
use crate::model_storage::{include_model, pieces};

pub(super) const SNOW: [f32; 4] = [0.83, 0.91, 0.97, 1.];

#[derive(Clone, Copy)]
pub(in crate::mesh) struct Erratic {
    rock: &'static pieces::Piece,
    drift: &'static pieces::Piece,
}

impl Erratic {
    pub(super) fn for_origin(origin: [i32; 2]) -> Option<Self> {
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
        Self::named(rock, drift)
    }

    pub(in crate::mesh) fn trail(map: &str, [x, y]: [i32; 2]) -> Option<Self> {
        let phase = (x / 4 * 31 + y / 4 * 71).rem_euclid(5);
        let (stone, cap) = if map == "MnR17C00R00" {
            ("Granite", "GraniteSnow")
        } else if map == "MnR17C00R01" && y == 20 {
            ("Greenstone", "GreenstoneSnow")
        } else if map == "MnR17C00R01" {
            ("Sawtooth", "SawtoothSnow")
        } else if map == "MnR20C00R01" {
            ("Tamarack", "TamarackSnow")
        } else if map == "MnR18C00R00" {
            ("Mille", "MilleSnow")
        } else if map.starts_with("MnR09") && phase != 0 {
            ("Range", "RangeSnow")
        } else if map.starts_with("MnR11") && phase % 2 == 0 {
            ("Agate", "AgateSnow")
        } else if map.starts_with("MnR13") && phase % 2 == 1 {
            ("Sawtooth", "SawtoothSnow")
        } else {
            match phase {
                0 => ("Greenstone", "GreenstoneSnow"),
                1 => ("Sawtooth", "SawtoothSnow"),
                2 => ("Granite", "GraniteSnow"),
                3 => ("Agate", "AgateSnow"),
                _ => ("East", "EastSnow"),
            }
        };
        Self::named(stone, cap)
    }

    fn named(rock: &str, drift: &str) -> Option<Self> {
        static KIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        let kit = KIT.get_or_init(|| {
            pieces::read(include_model!("models/northstar_furnishings/erratics.glb"), 150_000)
        }).as_ref()?;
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
