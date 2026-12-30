//! Minnesota water takes its light from the live palette. The basin sets the
//! absorption of that light and the amount of open water exposed to wind.

use bevy::prelude::{IVec2, Vec3, Vec4};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use crate::minnesota;
use crate::minnesota::habitat::Habitat;

/// Authored Headwaters pier panels in movement coordinates, shore to tip.
/// Each panel spans four source cells. The decking and optics share this run.
pub(crate) fn fishing_pier(map: &str) -> &'static [[i32; 2]] {
    match map {
        "MnMilleLacs" => &[[20, 22], [22, 22], [24, 22], [26, 22], [28, 22]],
        "MnLeechLake" => &[[34, 20], [36, 20], [38, 20], [40, 20]],
        _ => &[],
    }
}

/// A promenade panel needs all sixteen dry cells on its owning map.
pub(crate) fn supports_panel(frame: &VisualWorldFrame, map: &str, tile: &VisualTile) -> bool {
    frame.source_map_at(tile.column, tile.row) == map
        && !crate::cave_water::live_outdoor_water(tile, map)
        && !matches!(tile.source.metatile_id, 0x35 | 0x76 | 0x79 | 0x7a)
}

// The vertical cedar fascia stops waves but doesn't create a sandbar.
// Keep its contact channel intact and take depth from the real lake bank.
pub(super) fn pier_depth(
    frame: &VisualWorldFrame,
    cells: &[Option<&VisualTile>],
    land: &mut [f32],
) {
    if frame.source_regions.is_empty() {
        pier_depth_on(frame, &frame.map_id, IVec2::ZERO, cells, land);
    }
    for region in frame.source_regions.iter() {
        pier_depth_on(frame, &region.map_id, region.origin, cells, land);
    }
}

fn pier_depth_on(
    frame: &VisualWorldFrame,
    map: &str,
    origin: IVec2,
    cells: &[Option<&VisualTile>],
    land: &mut [f32],
) {
    let cols = frame.grid_size.x as usize;
    let width = cols * super::SAMPLES;
    for &parcel in fishing_pier(map) {
        let local = IVec2::from_array(parcel) * 2 + origin - frame.grid_origin;
        let (Ok(x), Ok(y)) = (usize::try_from(local.x), usize::try_from(local.y)) else {
            continue;
        };
        if x + 4 > cols || y + 4 > frame.grid_size.y as usize {
            continue;
        }
        if !(0..16).all(|i| {
            cells[(y + i / 4) * cols + x + i % 4]
                .is_some_and(|tile| supports_panel(frame, map, tile))
        }) {
            continue;
        }
        for row in y * super::SAMPLES..(y + 4) * super::SAMPLES {
            let start = row * width + x * super::SAMPLES;
            land[start..start + 4 * super::SAMPLES].fill(super::REACH);
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Basin {
    Superior,
    Pond,
    Shield,
    BoundaryWaters,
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
        // Iron Descent's habitat describes the high ground, while its only
        // water is the open stretch of Superior below the road.
        if crystal_core::northstar::winter_water::superior_descent(map) {
            return Some(Self::Superior);
        }
        Some(match minnesota::chunk(map).unwrap_or(map) {
            "MnBoundaryWaters" | "MnBoundarySafari" | "MnPreservePineEntry" => Self::BoundaryWaters,
            "MnR19" => Self::Shield,
            "MnR04" => Self::Pond,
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
            // Formal stone-bottomed rose garden pools are sheltered from the
            // open lake swell. Ripples are shorter, wash is almost absent.
            Self::Pond => Vec4::new(1.38, 0.081, 0.035, 0.36),
            Self::Shield => Vec4::new(0.93, 0.16, 0.25, 0.42),
            Self::BoundaryWaters => Vec4::new(0.84, 0.086, 0.069, 0.445),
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
            Self::Pond => Vec3::new(0.018, 0.14, 0.24),
            Self::Shield => Vec3::new(0.008, 0.14, 0.29),
            Self::BoundaryWaters => Vec3::new(0.009, 0.077, 0.158),
            Self::Marsh => Vec3::new(0.034, 0.145, 0.14),
            Self::River => Vec3::new(0.013, 0.17, 0.235),
            Self::Lake => Vec3::new(0.012, 0.15, 0.35),
        };
        let water = scatter * deep.z + Vec3::new(0.19 * deep.x, 0.30 * deep.y, 0.09 * deep.y);
        let silver = foam * Vec3::new(0.74, 0.91, 0.98) + deep * 0.02;
        let role = match self {
            Self::Pond => 3.,
            // A lake with tea-colored shallows and a wooded horizon.
            Self::BoundaryWaters => 5.,
            _ => 4.,
        };
        // Foam roles above four select the whitewater impact atlas.
        // Only the depth swatch identifies the boreal lake palette.
        [water.extend(role), silver.extend(role.min(4.))]
    }
}

#[cfg(test)]
mod pool_tests {
    use super::*;
    #[test]
    fn formal_pool_uses_sheltered_waves_and_not_open_lake_shelf_material() {
        let b = Basin::for_map("MnR04C00R00").unwrap();
        let p = b.style();
        assert!(p.y < Basin::Lake.style().y * 0.5 && p.z < 0.05);
        assert_eq!(b.palette(Vec3::ONE, Vec3::ONE)[0].w, 3.);
        assert_eq!(Basin::Superior.palette(Vec3::ONE, Vec3::ONE)[0].w, 4.);
    }
}
