//! The water in Halden's court borrows the field animation, with the pool
//! and dry banks distinguished by their exact quarters of the same block.
use super::{Kit, plans};
use crate::mesh::park_fountain_basin;
use bevy::math::Vec3;
use crystal_render_api::{VisualTile, VisualWorldFrame};

pub(crate) const MAP: &str = "MnLeagueRoom4";
const OUTLETS: [usize; 3] = [5, 8, 14];
const LANDING: f32 = 14.6;
pub(super) const LEVEL: f32 = -3.2;

/// Select the live 3D water drawing only on Halden's original pool plots.
/// The room size is in metatiles and the position in eight-pixel glyphs.
/// The LCD, collision and the map's scripted gate retain their own drawings.
pub fn league_pool_source(
    map: &str,
    bank: &str,
    size: [usize; 2],
    [x, z]: [i32; 2],
    block: u16,
) -> bool {
    if map != MAP || x < 0 || z < 0 {
        return false;
    }
    plans().iter().any(|p| {
        p.map == map
            && p.bank == bank
            && [p.width / 2, p.height / 2] == size
            && p.cell(x as usize / 2, z as usize / 2) == Some((block, b'Q'))
    })
}

pub(crate) fn live(map: &str, tile: &VisualTile) -> bool {
    let s = &tile.source;
    map == MAP
        && s.tileset_id.as_ref() == "mn_live_water"
        && s.metatile_id == 0
        && tile
            .animation_frames
            .as_ref()
            .is_some_and(|frames| frames.len() == 4 && frames.contains(&tile.texture))
}

pub(super) fn outlet(x: usize, z: usize) -> bool {
    matches!(x, 1 | 24) && OUTLETS.contains(&z)
}

pub(super) fn spray(k: &mut Kit<'_>) {
    let west = k.plot.x == 1;
    let at = |x: f32, y, z| Vec3::from_array(k.point([if west { x } else { 16. - x }, y, z]));
    let scale = k.scale[1];
    // Start inside the brass lip. Gravity takes each stream just below
    // the actual recessed surface so the two meshes meet on every camera.
    let streams = std::array::from_fn::<_, 5, _>(|i| {
        let z = 3.4 + i as f32 * 2.3;
        (at(9.65, 10.3, z), at(LANDING, LEVEL - 0.3, z))
    });
    for (i, (start, end)) in streams.into_iter().enumerate() {
        let phase = ((i * 3 + k.plot.z + k.plot.x) % 19) as f32;
        park_fountain_basin::spillway(&mut k.mesh.solid, start, end, scale, phase);
    }
}

/// Put spray into the shared cascade mask. Coordinates follow the original
/// room through a cropped view, and dry bank texels are never overwritten.
pub(crate) fn impacts(frame: &VisualWorldFrame, pixels: &mut [u8], width: u32, height: u32) {
    if frame.map_id.as_ref() != MAP {
        return;
    }
    let origin = frame.grid_origin * 8;
    for x in [1, 24] {
        let cx = x * 16 - origin.x;
        let landing = cx as f32 + if x == 1 { LANDING } else { 16. - LANDING };
        for row in OUTLETS {
            let cz = row as i32 * 16 + 8 - origin.y;
            let center = landing.floor() as i32;
            if !(0..width as i32).contains(&center)
                || !(0..height as i32).contains(&cz)
                || pixels[(cz as usize * width as usize + center as usize) * 4] != 255
            {
                continue;
            }
            for v in (cz - 15).max(0)..(cz + 15).min(height as i32) {
                for u in (center - 11).max(0)..(center + 12).min(width as i32) {
                    let i = (v as usize * width as usize + u as usize) * 4;
                    if pixels[i] != 255 {
                        continue;
                    }
                    let dx = u as f32 + 0.5 - landing;
                    let dz = ((v as f32 + 0.5 - cz as f32).abs() - 4.6).max(0.);
                    let t = (1. - dx.hypot(dz) / 10.).clamp(0., 1.);
                    let alpha = ((1. - t * t * (3. - 2. * t)) * 255.).round() as u8;
                    pixels[i + 3] = pixels[i + 3].min(alpha);
                }
            }
        }
    }
}
