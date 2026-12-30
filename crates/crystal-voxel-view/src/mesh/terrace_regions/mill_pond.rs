//! The St. Anthony mill pond follows an elbow through two Route 5 sheets.
//! Its iron bridge crosses the current. Both sides belong to the upper pool.

use std::sync::Arc;

use bevy::math::IVec2;
use crystal_render_api::VisualTerraceDatum;

use super::{ST_ANTHONY, TerraceSourceRegion, ease};
use crate::profile::{JUMP_LEDGE_HEIGHT, SOURCE_TILE_HEIGHT};

// Half-open source-cell footprints in the final route sheet. Include
// the buoy lines and the water under all three bridge blocks. Negative
// rows are on the preceding sheet. Its fishing pier crosses all but the
// last step of the inlet. Seat the hinge and tip on the same level, since
// the pier fitter takes the lowest corner anywhere in the drawing.
const POOL: [[i32; 4]; 9] = [
    [104, -28, 128, -16],
    [100, -16, 128, -12],
    [108, -12, 128, -4],
    [112, -4, 128, 32],
    [80, 20, 128, 28],
    [64, 28, 84, 32],
    [52, 20, 68, 28],
    [40, 24, 128, 28],
    [28, 24, 40, 32],
];

// Local row of the bridge sheet's origin and height of the source sheet.
fn sheet(map: &str) -> Option<(i32, i32)> {
    match map {
        "MnR05C00R01" => Some((96, 96)),
        "MnR05C00R02" => Some((0, 32)),
        _ => None,
    }
}

fn wet(p: IVec2) -> bool {
    POOL.iter().any(|&[x, y, right, bottom]| {
        (x..right).contains(&p.x) && (y..bottom).contains(&p.y)
    })
}

pub(super) fn contains(map: &str, p: IVec2) -> bool {
    sheet(map).is_some_and(|(row, _)| wet(p - IVec2::new(0, row)))
}

const MARGIN: i32 = 8;

// Measure to the closed outline at vertices so all four corners of
// every wet cell stay level. Spread the grade into dry ground only.
fn weight(vertex: IVec2) -> f32 {
    let mut distance = MARGIN * MARGIN;
    for [x, y, right, bottom] in POOL {
        let nearest = vertex.clamp(IVec2::new(x, y), IVec2::new(right, bottom));
        distance = distance.min((vertex - nearest).length_squared());
    }
    1. - ease(0., MARGIN as f32, (distance as f32).sqrt())
}

pub(super) fn fit(regions: &[TerraceSourceRegion], datum: &mut Arc<VisualTerraceDatum>, bed: f32) {
    // The city may be outside the set of connected sheets when looking
    // south from the inlet. Keep the full pond in one coordinate system.
    let Some(origin) = regions.iter().find_map(|region| {
        let (row, height) = sheet(&region.map)?;
        let first = region.cells.first()?.0;
        let last = region.cells.last()?.0;
        (last - first == IVec2::new(127, height - 1)).then_some(first + IVec2::new(0, row))
    }) else {
        return;
    };
    let stage = bed + ST_ANTHONY.drops[0].height * SOURCE_TILE_HEIGHT / JUMP_LEDGE_HEIGHT;
    let data = Arc::make_mut(datum);
    let levels = Arc::make_mut(&mut data.levels);
    let stride = data.size.x as usize;
    for z in -28 - MARGIN..32 + MARGIN {
        for x in 28 - MARGIN..128 + MARGIN {
            let p = IVec2::new(x, z);
            let q = origin + p - data.origin;
            if q.min_element() < 0 || q.as_uvec2().cmpge(data.size).any() {
                continue;
            }
            let cell = &mut levels[q.y as usize * stride + q.x as usize];
            let corners = [IVec2::ZERO, IVec2::Y, IVec2::ONE, IVec2::X];
            for (height, corner) in cell.iter_mut().zip(corners) {
                *height += (stage - *height) * weight(p + corner);
            }
        }
    }
    if let Some(water) = &mut data.open_water {
        water.cells = water.cells.iter().copied().filter(|p| !wet(*p - origin)).collect();
    }
}
