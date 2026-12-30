//! Outdoor whitewater follows the local bed and borrows a local water clock.
//! Its foam footprint belongs to the original drawing, not the donor UV.

use crystal_render_api::VisualWorldFrame;

use crate::minnesota;

/// Store aeration as inverse alpha, as for the cave cascade. A short upstream
/// lip and a longer downstream plume join neighboring water under one sheet.
/// Only authenticated water fragments consume this channel.
pub(super) fn paint(frame: &VisualWorldFrame, pixels: &mut [u8], width: usize) {
    let height = frame.grid_size.y as usize * 8;
    for tile in &frame.tiles {
        if !minnesota::rapids(&tile.source) {
            continue;
        }
        let left = tile.column as usize * 8;
        let top = tile.row as usize * 8;
        let right = left + 8;
        let bottom = top + 8;
        for y in top.saturating_sub(5)..(bottom + 17).min(height) {
            let upstream = top as f32 - (y as f32 + 0.5);
            let downstream = y as f32 + 0.5 - bottom as f32;
            let along = (upstream / 5.).max(downstream / 17.).max(0.);
            for x in left.saturating_sub(5)..(right + 5).min(width) {
                let west = left as f32 - (x as f32 + 0.5);
                let east = x as f32 + 0.5 - right as f32;
                let across = west.max(east).max(0.) / 5.;
                let radius = (along * along + across * across).min(1.);
                let opacity = (255. * radius * (2. - radius)).round() as u8;
                let a = &mut pixels[(y * width + x) * 4 + 3];
                *a = (*a).min(opacity);
            }
        }
    }
}
