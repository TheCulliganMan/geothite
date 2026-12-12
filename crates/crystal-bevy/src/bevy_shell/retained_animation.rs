//! Repeated tiles share one immutable animation family per loaded source
//! drawing. Preserve cell order and resolve the source clock once per family.

use std::collections::HashMap;

use anyhow::Result;
use bevy::prelude::{Handle, Image, UVec2};
use crystal_render_api::VisualTile;

pub(super) fn atlas_handles(size: UVec2, enabled: bool, retained: bool) -> Vec<Handle<Image>> {
    if enabled && !retained {
        Vec::with_capacity(size.x as usize * size.y as usize)
    } else {
        Vec::new()
    }
}

pub(super) struct Groups(Vec<Vec<usize>>);

impl Groups {
    pub(super) fn bind(tiles: &[VisualTile], animated: &[usize]) -> Self {
        let mut groups = Vec::<Vec<usize>>::new();
        let mut slots = HashMap::new();
        for &index in animated {
            let tile = &tiles[index];
            let family = tile
                .animation_frames
                .as_ref()
                .expect("indices selected from the same animated tile grid");
            // The art loader allocates a separate Arc for each source
            // animation, including palette and time variants. Compare the
            // allocation, never the glyph number or pixel content. A source
            // override with a different starting texture remains separate.
            let key = (family.as_ptr(), tile.texture.id());
            let slot = slots.entry(key).or_insert_with(|| {
                groups.push(Vec::new());
                groups.len() - 1
            });
            groups[*slot].push(index);
        }
        Self(groups)
    }

    pub(super) fn refresh(
        &self,
        tiles: &mut [VisualTile],
        mut resolve: impl FnMut(&VisualTile) -> Result<Handle<Image>>,
    ) -> Result<bool> {
        let mut changed = false;
        for group in &self.0 {
            let first = &tiles[group[0]];
            let texture = resolve(first)?;
            if first.texture != texture {
                changed = true;
                for &index in group {
                    tiles[index].texture.clone_from(&texture);
                }
            }
        }
        Ok(changed)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use bevy::asset::uuid::Uuid;
    use bevy::prelude::{Handle, Image, UVec2};
    use crystal_render_api::{VisualTile, VisualTileSource};

    use super::{Groups, atlas_handles};

    fn image(id: u128) -> Handle<Image> {
        Handle::Uuid(Uuid::from_u128(id), std::marker::PhantomData)
    }

    #[test]
    fn retained_windows_do_not_reserve_a_second_atlas() {
        let size = UVec2::splat(216);
        assert_eq!(atlas_handles(size, true, true).capacity(), 0);
        assert_eq!(atlas_handles(size, false, false).capacity(), 0);
        assert!(atlas_handles(size, true, false).capacity() >= 216 * 216);
    }

    #[test]
    fn same_glyph_and_starting_texture_can_have_different_source_clocks() {
        let water: Arc<[_]> = [image(1), image(2)].into();
        let other: Arc<[_]> = [image(1), image(3)].into();
        let mut tiles: Vec<_> = (0..128)
            .map(|column| VisualTile {
                column,
                row: 1,
                texture: image(1),
                animation_frames: match column {
                    0 => None,
                    1 => Some(Arc::clone(&other)),
                    _ => Some(Arc::clone(&water)),
                },
                priority: false,
                source: VisualTileSource {
                    tileset_id: "fixture".into(),
                    metatile_id: 0x35,
                    tile_index: 0x14,
                    subtile_column: (column % 4) as u8,
                    subtile_row: 1,
                },
            })
            .collect();
        let groups = Groups::bind(&tiles, &(1..tiles.len()).collect::<Vec<_>>());
        for tick in [0_usize, 1, 2, 3, 4, 11, 200, 204] {
            let phase = |column| if column == 1 { tick / 2 % 2 } else { tick % 2 };
            let mut calls = 0;
            let changed = groups
                .refresh(&mut tiles, |tile| {
                    calls += 1;
                    let family = tile
                        .animation_frames
                        .as_ref()
                        .expect("animated representative");
                    Ok(family[phase(tile.column)].clone())
                })
                .expect("valid source frames");
            assert_eq!(calls, 2);
            assert_eq!(changed, !matches!(tick, 0 | 204));
            assert_eq!(tiles[0].texture, image(1));
            for tile in &tiles[1..] {
                let family = tile.animation_frames.as_ref().expect("retained animation");
                assert_eq!(tile.texture, family[phase(tile.column)]);
            }
        }
    }
}
