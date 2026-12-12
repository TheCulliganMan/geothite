//! Minnesota water takes its light from the live palette. The basin sets the
//! absorption of that light and the amount of open water exposed to wind.

use bevy::prelude::{Vec3, Vec4};

use crate::minnesota;
use crate::minnesota::habitat::Habitat;

#[derive(Clone, Copy)]
pub(crate) enum Basin {
    Superior,
    Shield,
    Marsh,
    River,
    Lake,
}

impl Basin {
    /// Choose one continuous wind field for the retained water sheet. Use
    /// the same exposure on both sides of a multi-chunk landscape, even
    /// where its shoreline vegetation transitions between habitats.
    pub(crate) fn for_map(map: &str) -> Option<Self> {
        if !minnesota::outdoors(map) {
            return None;
        }
        Some(match minnesota::chunk(map).unwrap_or(map) {
            "MnBoundarySafari" | "MnBoundaryWaters" | "MnR19" => Self::Shield,
            "MnWinona" | "MnMinneapolis" | "MnStPaul" | "MnStCloud" => Self::River,
            _ => match Habitat::at(map, [0.; 2]) {
                Habitat::Superior => Self::Superior,
                Habitat::Granite | Habitat::Iron | Habitat::Pine => Self::Shield,
                Habitat::Fen | Habitat::Tamarack | Habitat::Thicket => Self::Marsh,
                Habitat::Bottomland | Habitat::Bluffs => Self::River,
                Habitat::Lakes | Habitat::Town | Habitat::Prairie => Self::Lake,
            },
        })
    }

    /// Spatial frequency, wave slope, breaking wash and sky exposure.
    pub(crate) fn style(self) -> Vec4 {
        match self {
            Self::Superior => Vec4::new(0.72, 0.24, 0.54, 0.56),
            Self::Shield => Vec4::new(0.93, 0.16, 0.25, 0.42),
            Self::Marsh => Vec4::new(1.18, 0.085, 0.06, 0.28),
            Self::River => Vec4::new(0.97, 0.17, 0.31, 0.36),
            Self::Lake => Vec4::new(0.85, 0.19, 0.33, 0.47),
        }
    }

    /// Transform the current linear source swatches into deep water and
    /// reflected light. No constant fill, so darker art stays dark at night.
    pub(crate) fn palette(self, deep: Vec3, foam: Vec3) -> [Vec4; 2] {
        // The outdoor sheets can have a pure blue depth swatch. Scatter
        // some of that channel back into green, more so over silt and peat.
        let scatter = match self {
            Self::Superior => Vec3::new(0.011, 0.10, 0.39),
            Self::Shield => Vec3::new(0.008, 0.14, 0.29),
            Self::Marsh => Vec3::new(0.034, 0.145, 0.14),
            Self::River => Vec3::new(0.013, 0.17, 0.235),
            Self::Lake => Vec3::new(0.012, 0.15, 0.35),
        };
        let water = scatter * deep.z + Vec3::new(0.19 * deep.x, 0.30 * deep.y, 0.09 * deep.y);
        let silver = foam * Vec3::new(0.74, 0.91, 0.98) + deep * 0.02;
        [water.extend(4.), silver.extend(4.)]
    }
}
