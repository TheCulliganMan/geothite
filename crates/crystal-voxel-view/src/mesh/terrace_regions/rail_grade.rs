//! Hold the Winona terminus to a single ballast level. The river is only
//! one tree belt away and the wet bank rounds off at different heights.
//! Projecting those heights through the station bent the sleepers and rails
//! and let the ballast surface cut through them.

use std::sync::Arc;

use bevy::math::{IVec2, Vec2};
use crystal_render_api::{VisualTerraceDatum, glacier_line};

use super::TerraceSourceRegion;
use crate::mesh::{city_railway, terrace_datum};

pub(super) fn fit(regions: &[TerraceSourceRegion], datum: &mut Option<Arc<VisualTerraceDatum>>) {
    let Some(data) = datum else { return };
    let Some(region) = regions.iter().find(|r| r.map == "MnWinona") else { return };
    let Some(&(origin, _, _)) = region.cells.first() else { return };
    let [west, east, _] = glacier_line::PLATFORMS[4];
    let width = 4 * (east - west);
    // The passenger line and the eastern stop occupy the first three
    // rows of their drawings. Leave the river and station doors alone.
    let complete = region.cells.iter().filter(|(p, s, _)| {
        let at = *p - origin;
        (0..width).contains(&at.x) && (0..3).contains(&at.y)
            && city_railway::track_cell(&region.map, at, s)
    }).count();
    if complete != 3 * width as usize {
        return;
    }
    let eastbound = (glacier_line::STATIONS[4][0] - west as f32) * 4.;
    let platform = origin.as_vec2() + Vec2::new(eastbound, 3.5);
    let Some(level) = terrace_datum::sample(Some(data.as_ref()), platform) else { return };
    let data = Arc::make_mut(data);
    let heights = Arc::make_mut(&mut data.levels);
    // Tie all owners of a corner to the same vertex. Let the dry verges
    // take up the slope instead of rolling the track sideways. Ground,
    // rigid viaduct spans and moving bogies all read this same datum.
    for (z, blend) in [(-3, 0.16), (-2, 0.5), (-1, 0.84), (0, 1.), (1, 1.),
        (2, 1.), (3, 1.), (4, 0.84), (5, 0.5), (6, 0.16)]
    {
        for x in 0..=width {
            let at = origin + IVec2::new(x, z) - data.origin;
            for (k, d) in [IVec2::ZERO, IVec2::Y, IVec2::ONE, IVec2::X].into_iter().enumerate() {
                let q = at - d;
                if q.min_element() >= 0 && q.as_uvec2().cmplt(data.size).all() {
                    let v = &mut heights[q.y as usize * data.size.x as usize + q.x as usize][k];
                    *v += blend * (level - *v);
                }
            }
        }
    }
}
