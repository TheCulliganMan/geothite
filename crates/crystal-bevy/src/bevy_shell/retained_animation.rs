//! Repeated tiles share one immutable animation family per loaded source
//! drawing. Preserve cell order and resolve the source clock once per family.

use std::collections::HashMap;

use anyhow::Result;
use bevy::prelude::{Handle, Image};
use crystal_render_api::VisualTile;

#[derive(Default)]
pub(super) struct Groups {
    // Each offset addresses the sparse packet directly. The viewport's
    // animation index translates it to the corresponding full-grid cell.
    families: Vec<Vec<usize>>,
    changed: Vec<usize>,
    from_revision: Option<u64>,
}

impl Groups {
    pub(super) fn bind(tiles: &[VisualTile], animated: &[usize]) -> Self {
        let mut groups = Vec::<Vec<usize>>::new();
        let mut slots = HashMap::new();
        for (offset, &index) in animated.iter().enumerate() {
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
            groups[*slot].push(offset);
        }
        Self { families: groups, ..Self::default() }
    }

    pub(super) fn refresh(
        &mut self,
        tiles: &mut [VisualTile],
        animated: &[usize],
        revision: u64,
        mut resolve: impl FnMut(&VisualTile) -> Result<Handle<Image>>,
    ) -> Result<bool> {
        self.changed.clear();
        self.from_revision = None;
        for (slot, group) in self.families.iter().enumerate() {
            let first = &tiles[animated[group[0]]];
            let texture = resolve(first)?;
            if first.texture != texture {
                self.changed.push(slot);
                for &offset in group {
                    tiles[animated[offset]].texture.clone_from(&texture);
                }
            }
        }
        self.from_revision = (!self.changed.is_empty()).then_some(revision);
        Ok(self.from_revision.is_some())
    }

    /// Apply exactly one retained phase change. Rebuilt windows, missed
    /// publications and replacement packets require a complete comparison.
    pub(super) fn patch(
        &self,
        previous: Option<u64>,
        tiles: &[VisualTile],
        animated: &[usize],
        packet: &mut [VisualTile],
    ) -> bool {
        if self.from_revision.is_none() || self.from_revision != previous || packet.len() != animated.len() {
            return false;
        }
        for &slot in &self.changed {
            let group = &self.families[slot];
            let texture = &tiles[animated[group[0]]].texture;
            for &offset in group {
                packet[offset].texture.clone_from(texture);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use bevy::asset::uuid::Uuid;
    use bevy::prelude::{Handle, Image};
    use crystal_render_api::{VisualTile, VisualTileSource};

    use super::Groups;

    fn image(id: u128) -> Handle<Image> {
        Handle::Uuid(Uuid::from_u128(id), std::marker::PhantomData)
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
        let animated = (1..tiles.len()).collect::<Vec<_>>();
        let mut groups = Groups::bind(&tiles, &animated);
        let mut packet = tiles[1..].to_vec();
        let mut revision = 0;
        for tick in [0_usize, 1, 2, 3, 4, 11, 200, 204] {
            let phase = |column| if column == 1 { tick / 2 % 2 } else { tick % 2 };
            let mut calls = 0;
            let changed = groups
                .refresh(&mut tiles, &animated, revision, |tile| {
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
            assert!(!groups.patch(Some(revision + 1), &tiles, &animated, &mut packet));
            assert_eq!(groups.patch(Some(revision), &tiles, &animated, &mut packet), changed);
            assert_eq!(packet, tiles[1..]);
            if changed {
                revision += 1;
            }
            assert_eq!(tiles[0].texture, image(1));
            for tile in &tiles[1..] {
                let family = tile.animation_frames.as_ref().expect("retained animation");
                assert_eq!(tile.texture, family[phase(tile.column)]);
            }
        }
    }
}
