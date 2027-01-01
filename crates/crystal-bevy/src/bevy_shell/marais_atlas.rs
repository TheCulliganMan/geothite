//! Share waterfront fronts and legendary landmarks with the live and
//! preloaded 3D atlases. Preserve source handles and geometry donors.

use bevy::asset::{Assets, Handle};
use bevy::image::Image;
use bevy::math::IVec2;

use super::{
    ResolvedRenderSource, VisualWorldWindow, building_pixels, compose_visual_world_tiles,
    place_pixels, resolved_visual_render_source_at, source_window,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Usage {
    /// A preload or the LCD owns these pixels.
    #[default]
    Shared,
    /// Reuse the allocation, but repaint missing rows and blended artwork.
    Repaint,
    /// Unmodified source tiles at this grid origin can also scroll in place.
    Plain(IVec2),
}

pub(super) enum Reuse<'a> {
    Owned {
        handle: Handle<Image>,
        slide: Option<&'a source_window::Slide>,
    },
    ReadOnly {
        handle: &'a Handle<Image>,
        slide: &'a source_window::Slide,
    },
}

pub(super) fn compose(
    tiles: &[crystal_render_api::VisualTile],
    sources: &[ResolvedRenderSource<'_>],
    window: VisualWorldWindow,
    snow: bool,
    existing: Option<Reuse<'_>>,
    images: &mut Assets<Image>,
) -> (Handle<Image>, Usage) {
    let width = window.size.x as usize;
    let height = window.size.y as usize;
    let (texture, complete) = compose_visual_world_tiles(
        sources.first().map_or("", |source| source.map.map_name.as_str()),
        tiles.iter().map(|tile| &tile.texture), width, height, existing, images,
    );
    let Some(mut image) = images.get_mut(&texture) else {
        return (texture, Usage::Shared);
    };
    let Some(rgba) = image.data.as_deref_mut() else {
        return (texture, Usage::Shared);
    };
    let mut painted = place_pixels::legends::paint(
        sources, window.origin.to_array(), [width, height], rgba, snow, None,
    );
    for source in sources.iter().filter(|s| s.map.map_name == "MnGrandMarais") {
        for (x, y, w, h, rgb) in
            building_pixels::waterfront(source.map, source.tileset, &source.art_key.time_of_day)
        {
            // Only the complete five elevations with corresponding 3D
            // meshes are eligible. The keeper's door has its own source.
            // The compass and palette hang lower than the shop signs in
            // the classic illustration. Lift only their 16px panel in 3D.
            let sign = match (x, y, w, h) {
                (8, 8, 96, 64) => [32, 19],
                (16, 24, 64, 64) => [16, 20],
                (28 | 40, 12, 64, 64) | (52, 24, 64, 64) => [16, 16],
                _ => continue,
            };
            if rgb.len() != w * h {
                continue;
            }
            let origin = IVec2::new(source.origin_x + x, source.origin_y + y);
            let local = origin - window.origin;
            let size = IVec2::new(w as i32 / 8, h as i32 / 8);
            // A connected neighbor can own part of the source rectangle. A
            // partial drawing cannot produce a facade, so leave it intact.
            if local.min_element() < 0 || (local + size).cmpgt(window.size.as_ivec2()).any() {
                continue;
            }
            let owned = (origin.y..origin.y + size.y).all(|row| {
                (origin.x..origin.x + size.x).all(|col| {
                    std::ptr::eq(
                        source,
                        resolved_visual_render_source_at(sources, col, row).0,
                    )
                })
            });
            if owned {
                painted = true;
                stamp(rgba, width * 8, local * 8, w, &rgb, sign);
            }
        }
    }
    let usage = if complete && !painted {
        Usage::Plain(window.origin)
    } else {
        Usage::Repaint
    };
    (texture, usage)
}

// The hipped roofs use solid materials. Only the shop signs and the wall
// beneath each eave sample the atlas in minnesota_architecture::marais.
fn stamp(
    rgba: &mut [u8],
    stride: usize,
    origin: IVec2,
    width: usize,
    rgb: &[[u8; 3]],
    [left, top]: [usize; 2],
) {
    for y in 16..61 {
        let (columns, source_y) = if y < 32 {
            (left..left + 16, top + y - 16)
        } else {
            (4..width - 4, y)
        };
        let first = (origin.y as usize + y) * stride + origin.x as usize + columns.start;
        let dest = &mut rgba[first * 4..(first + columns.len()) * 4];
        let row = &rgb[source_y * width..][..width];
        for (pixel, x) in dest.chunks_exact_mut(4).zip(columns) {
            // Continue the fascia behind a lifted sign, including the
            // two-pixel wooden frame. Leave the door trim below it intact.
            let behind_sign = (32..top + 16).contains(&y) && (left - 2..left + 18).contains(&x);
            pixel[..3].copy_from_slice(&row[if behind_sign { left - 3 } else { x }]);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::IVec2;

    use super::stamp;

    #[test]
    fn only_wall_and_trade_emblem_replace_source_rgb() {
        let stride = 160;
        let offset = IVec2::new(24, 16);
        for (width, sign) in [(96, [32, 19]), (64, [16, 20]), (64, [16, 16])] {
            let mut atlas = vec![199; stride * 88 * 4];
            let art: Vec<_> = (0..64 * width)
                .map(|i| [(i % width) as u8, (i / width) as u8, 222])
                .collect();
            stamp(&mut atlas, stride, offset, width, &art, sign);
            for (i, pixel) in atlas.chunks_exact(4).enumerate() {
                let x = (i % stride) as i32 - offset.x;
                let y = (i / stride) as i32 - offset.y;
                let [left, top] = sign.map(|n| n as i32);
                let emblem = (left..left + 16).contains(&x) && (16..32).contains(&y);
                let fascia = (left - 2..left + 18).contains(&x) && (32..top + 16).contains(&y);
                let front = (4..width as i32 - 4).contains(&x) && (32..61).contains(&y);
                let expected = if emblem {
                    [x as u8, (top + y - 16) as u8, 222, 199]
                } else if fascia {
                    [(left - 3) as u8, y as u8, 222, 199]
                } else if front {
                    [x as u8, y as u8, 222, 199]
                } else {
                    [199; 4]
                };
                assert_eq!(pixel, expected);
            }
        }
    }
}
