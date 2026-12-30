//! Authored rock benches share one origin with either snow or flowering prairie.
use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};

use crate::mesh::{GridGeometry, SurfaceMeshData};
use crate::model_storage::{include_model, pieces};
use crate::scenery_finish::{ATLAS_PAINT_UV, ATLAS_STONE_UV};

#[derive(Clone, Copy)]
pub(in crate::mesh) enum Bluff {
    SugarLoaf,
    Rim,
    Shelf,
    Canal,
    Narrows,
    Rail,
    Pool,
    Cut,
    Elbow,
    Chip,
    Flake,
}

impl Bluff {
    fn parts(self) -> Option<[&'static pieces::Piece; 3]> {
        static BEDS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static CANAL: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        static CUTS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        let [rock, plants, cap] = match self {
            Self::SugarLoaf => ["SugarLoaf", "Prairie", "SugarLoafSnow"],
            Self::Rim => ["Rim", "RimVerge", "RimSnow"],
            Self::Shelf => ["Shelf", "ShelfVerge", "ShelfSnow"],
            Self::Canal => ["Canal", "CanalVerge", "CanalSnow"],
            Self::Narrows => ["Narrows", "NarrowsVerge", "NarrowsSnow"],
            Self::Rail => ["Rail", "RailSumac", "RailSnow"],
            Self::Pool => ["Pool", "PoolSumac", "PoolSnow"],
            Self::Cut => ["Cut", "CutSumac", "CutSnow"],
            Self::Elbow => ["Elbow", "ElbowSumac", "ElbowSnow"],
            Self::Chip => ["Chip", "ChipSumac", "ChipSnow"],
            Self::Flake => ["Flake", "FlakeSumac", "FlakeSnow"],
        };
        let set = match self {
            Self::SugarLoaf | Self::Rim | Self::Shelf => BEDS.get_or_init(|| {
                super::geology(
                    include_model!("models/northstar_geology/bluffs.glb"),
                    360_000,
                    |name| matches!(name, "SugarLoaf" | "Rim" | "Shelf"),
                )
            }),
            Self::Canal | Self::Narrows => CANAL.get_or_init(|| {
                super::geology(
                    include_model!("models/northstar_geology/canalbend.glb"),
                    174_000,
                    |name| matches!(name, "Canal" | "Narrows"),
                )
            }),
            _ => CUTS.get_or_init(|| {
                super::geology(
                    include_model!("models/northstar_geology/rivercut.glb"),
                    186_000,
                    |name| matches!(name, "Rail" | "Pool" | "Cut" | "Elbow" | "Chip" | "Flake"),
                )
            }),
        }
        .as_ref()?;
        Some([set.get(rock)?, set.get(plants)?, set.get(cap)?])
    }

    pub(in crate::mesh) fn ready(self) -> bool {
        self.parts().is_some()
    }

    pub(in crate::mesh) fn append(
        self,
        surface: &mut SurfaceMeshData,
        grid: &GridGeometry,
        foot: Vec3,
        snow: bool,
    ) {
        let Some([rock, plants, cap]) = self.parts() else { return };
        let unit = Vec3::new(grid.tile_width, grid.tile_height, grid.tile_height) / 8.;
        rock.append(surface, foot, unit, Quat::IDENTITY, |_, _, ink, _| {
            (ink, ATLAS_STONE_UV)
        });
        let cover = if snow { cap } else { plants };
        cover.append(surface, foot, unit, Quat::IDENTITY, |_, _, ink, _| {
            (ink, ATLAS_PAINT_UV)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terraces_and_quarry_stay_inside_the_rock_strip_in_both_seasons() {
        let grid = GridGeometry {
            width: 4,
            height: 16,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for (bluff, depth, height) in [
            (Bluff::Rim, 4., 1.34),
            (Bluff::Shelf, 8., 1.34),
            (Bluff::Canal, 12., 3.),
            (Bluff::Narrows, 8., 1.5),
            (Bluff::SugarLoaf, 16., 5.8),
        ] {
            for snow in [false, true] {
                let mut surface = SurfaceMeshData::default();
                bluff.append(&mut surface, &grid, Vec3::Z * depth, snow);
                assert!(!surface.indices.is_empty());
                assert!(surface.positions.iter().all(|&[x, y, z]| {
                    (0.0..=4.).contains(&x)
                        && (0.0..=height).contains(&y)
                        && (0.0..=depth).contains(&z)
                }));
            }
        }
    }
}
