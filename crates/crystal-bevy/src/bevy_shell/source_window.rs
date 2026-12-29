//! Select a resident spatial basis before resolving or hashing its source maps.
//! Content invalidation is a separate decision after the selected basis
//! contributors have been resolved; changed content can rebuild in place.
use super::VisualWorldWindow;

// Keep this below the resident halo's 32-cell movement reserve. The renderer
// retains another 16 cells while a replacement window finishes publication.
const SCROLL_RESERVE: i32 = 16;

pub(super) fn select(
    previous: Option<VisualWorldWindow>,
    desired: VisualWorldWindow,
    same_map_valid_basis: bool,
) -> (VisualWorldWindow, bool) {
    if same_map_valid_basis
        && desired.size.min_element() >= 192
        && let Some(previous) = previous
        && previous.size == desired.size
        && (previous.origin - desired.origin).abs().max_element() < SCROLL_RESERVE
    {
        (previous, true)
    } else {
        (desired, false)
    }
}

/// Exact contributors are retained as shared snapshots, not another hash.
/// The existing map key handles phase/flags and connection order; this
/// additionally authenticates source dimensions, environments, all metadata,
/// native collision catalog, and texture-cache generation. Normal movement
/// shares the same Arc values, avoiding deep copies or another full scan.
#[cfg(feature = "voxel-view")]
#[derive(Clone, PartialEq, Eq)]
pub(super) struct RebaseIdentity {
    pub(super) contributors: Vec<ContributorIdentity>,
    pub(super) tilesets: std::sync::Arc<Vec<crate::RuntimeTilesetCatalogSnapshot>>,
}

#[cfg(feature = "voxel-view")]
#[derive(Clone, PartialEq, Eq)]
pub(super) struct ContributorIdentity {
    pub(super) map: std::sync::Arc<crate::RuntimeMapCatalogSnapshot>,
    pub(super) origin: bevy::prelude::IVec2,
    pub(super) size: bevy::prelude::UVec2,
    pub(super) art: bevy::asset::AssetId<bevy::prelude::Image>,
}

/// Prior fully validated static visual cells, in the replacement atlas's
/// coordinates. The caller supplies the exact existing semantic-map identity
/// and source-art generation equality. The LCD is always scanned independently.
#[cfg(feature = "voxel-view")]
pub(super) struct StaticOverlap {
    slots: Vec<Option<crystal_render_api::VisualTile>>,
    pub(super) static_count: usize,
    pub(super) animated_count: usize,
    pub(super) reused: usize,
    width: usize,
}

#[cfg(feature = "voxel-view")]
impl StaticOverlap {
    pub(super) fn new(
        previous: VisualWorldWindow,
        next: VisualWorldWindow,
        tiles: &[crystal_render_api::VisualTile],
        same_source: bool,
    ) -> Option<Self> {
        if !same_source || previous.origin == next.origin
            || previous.size != next.size || next.size.min_element() < 192
            || !super::visual_tile_grid_is_complete(tiles, previous.size)
        {
            return None;
        }
        let dx = i64::from(next.origin.x) - i64::from(previous.origin.x);
        let dy = i64::from(next.origin.y) - i64::from(previous.origin.y);
        let width = next.size.x as usize;
        let height = next.size.y as usize;
        if dx.abs() >= width as i64 || dy.abs() >= height as i64 {
            return None;
        }
        let mut result = Self {
            slots: vec![None; width.checked_mul(height)?],
            static_count: 0,
            animated_count: 0,
            reused: 0,
            width,
        };
        for row in 0..height {
            let old_y = row as i64 + dy;
            if !(0..height as i64).contains(&old_y) { continue; }
            for col in 0..width {
                let old_x = col as i64 + dx;
                if !(0..width as i64).contains(&old_x) { continue; }
                let old = &tiles[old_y as usize * width + old_x as usize];
                // A new basis binds animation families afresh. Never copy an
                // old animated phase into the new terrain atlas.
                if old.animation_frames.is_some() {
                    result.animated_count += 1;
                    continue;
                }
                let mut tile = old.clone();
                tile.column = col as u32;
                tile.row = row as u32;
                result.slots[row * width + col] = Some(tile);
                result.static_count += 1;
            }
        }
        Some(result)
    }

    pub(super) fn take(&mut self, col: u32, row: u32) -> Option<crystal_render_api::VisualTile> {
        if col as usize >= self.width { return None; }
        let tile = self.slots.get_mut(row as usize * self.width + col as usize)?.take()?;
        self.reused += 1;
        Some(tile)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::{IVec2, UVec2};

    #[test]
    fn scrolling_reuses_the_wide_window_until_its_guard_band_is_used() {
        let previous = VisualWorldWindow {
            origin: IVec2::new(-96, -96),
            size: UVec2::splat(216),
        };
        for direction in [IVec2::X, -IVec2::X, IVec2::Y, -IVec2::Y, IVec2::ONE] {
            for steps in [0, 4, 8, 12] {
                let desired = VisualWorldWindow {
                    origin: previous.origin + direction * steps,
                    ..previous
                };
                assert_eq!(select(Some(previous), desired, true), (previous, true));
                assert_eq!(select(Some(previous), desired, false), (desired, false));
            }
            let desired = VisualWorldWindow {
                origin: previous.origin + direction * 16,
                ..previous
            };
            assert_eq!(select(Some(previous), desired, true), (desired, false));
        }
        let room = VisualWorldWindow {
            size: UVec2::splat(120),
            ..previous
        };
        assert_eq!(select(Some(room), room, true), (room, false));
        assert_eq!(select(None, previous, true), (previous, false));
    }
}

#[cfg(all(test, feature = "voxel-view"))]
mod overlap_tests {
    use super::*;
    use bevy::prelude::{Handle, IVec2, UVec2};
    use crystal_render_api::{VisualTile, VisualTileSource};

    fn authored(window: VisualWorldWindow, phase: u16) -> Vec<VisualTile> {
        (0..window.size.y).flat_map(|row| (0..window.size.x).map(move |column| {
            let point = window.origin + IVec2::new(column as i32, row as i32);
            let id = (point.x * 31 + point.y * 17).rem_euclid(1000) as u16;
            let animated = id % 11 == 0;
            let handle = |phase: u16| Handle::<bevy::prelude::Image>::Uuid(
                bevy::asset::uuid::Uuid::from_u128(u128::from(id) * 256 + u128::from(phase) + 1),
                std::marker::PhantomData);
            VisualTile {
                column, row,
                source: VisualTileSource { tileset_id: "native_fixture".into(),
                    metatile_id: id, subtile_column: point.x.rem_euclid(4) as u8,
                    subtile_row: point.y.rem_euclid(4) as u8,
                    tile_index: id + if animated { phase } else { 0 } },
                texture: handle(if animated { phase } else { 0 }),
                animation_frames: animated.then(|| vec![handle(0), handle(77)].into()),
                priority: id % 3 == 0,
            }
        })).collect()
    }

    #[test]
    fn rebase_identity_requires_exact_owner_catalog_placement_metadata_and_source_generation() {
        use std::sync::Arc;
        use crystal_core::map::{MapAttributes, MapConnection, MapEvents, MapSceneTable};
        let map = Arc::new(crate::RuntimeMapCatalogSnapshot {
            map_name: "Region".into(), id: "Region".into(),
            attributes: MapAttributes {
                tileset_name: "johto".into(), border_block: 0, width: 2, height: 2,
                connections: vec![MapConnection {
                    direction: "east".into(), target_map: "Neighbor".into(), offset: -2,
                }], time_of_day: Some("day".into()), phone_service: 0, phone_flag: false,
                environment: Some("ROUTE".into()), location: None, music: None,
                palette: None, fishing_group: None, map_constant: None,
                map_group_constant: None, blocks_label: None, map_scripts_label: None,
                map_events_label: None, connection_flags: None,
            },
            metadata: None, scenes: MapSceneTable::default(), events: MapEvents::default(),
            objects: Vec::new(), blocks: vec![1, 2, 3, 4],
        });
        let art = |id| Handle::<bevy::prelude::Image>::Uuid(
            bevy::asset::uuid::Uuid::from_u128(id), std::marker::PhantomData).id();
        let tilesets = Arc::new(vec![crate::RuntimeTilesetCatalogSnapshot {
            tileset_id: "johto".into(), collision: [("01".into(), vec!["FLOOR".into();4])].into(),
            palette_map: vec![1,2,3,4],
        }]);
        let base = RebaseIdentity {
            contributors: vec![ContributorIdentity { map, origin: IVec2::new(-8,-12), size: UVec2::new(8,8), art: art(1) }],
            tilesets,
        };
        // Same values in distinct snapshot allocations are semantically safe.
        let mut copy = base.clone();
        copy.contributors[0].map = Arc::new((*base.contributors[0].map).clone());
        copy.tilesets = Arc::new((*base.tilesets).clone());
        assert!(base == copy);
        for change in 0..10 {
            let mut changed = base.clone();
            match change {
                0 => Arc::make_mut(&mut changed.contributors[0].map).attributes.width = 4,
                1 => Arc::make_mut(&mut changed.contributors[0].map).attributes.environment = Some("WATER".into()),
                2 => Arc::make_mut(&mut changed.contributors[0].map).attributes.connections[0].offset = 2,
                3 => Arc::make_mut(&mut changed.contributors[0].map).blocks[0] = 9,
                4 => changed.contributors[0].origin.x += 1,
                5 => changed.contributors[0].size.y += 4,
                6 => changed.contributors[0].art = art(2),
                7 => Arc::make_mut(&mut changed.tilesets)[0].collision.get_mut("01").unwrap()[0] = "WATER".into(),
                8 => Arc::make_mut(&mut changed.tilesets)[0].palette_map[0] = 6,
                9 => changed.contributors.push(base.contributors[0].clone()),
                _ => unreachable!(),
            }
            assert!(base != changed, "reuse admitted altered contributor/catalog case {change}");
        }
    }

    #[test]
    fn static_overlap_matches_full_scan_for_signed_origins_and_never_reuses_animated_cells() {
        let mut state = 18713u32;
        for _ in 0..24 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let origin = IVec2::new((state % 301) as i32 - 150, ((state >> 10) % 301) as i32 - 150);
            let previous = VisualWorldWindow { origin, size: UVec2::splat(216) };
            let old = authored(previous, 0);
            let offset = IVec2::new((state % 193) as i32 - 96, ((state >> 17) % 193) as i32 - 96);
            let next = VisualWorldWindow { origin: origin + if offset == IVec2::ZERO { IVec2::X } else { offset }, ..previous };
            let mut overlap = StaticOverlap::new(previous, next, &old, true).unwrap();
            let full = authored(next, 77);
            let result: Vec<_> = full.iter().map(|tile| overlap.take(tile.column, tile.row).unwrap_or_else(||tile.clone())).collect();
            assert_eq!(result, full);
            let area = (216 - offset.x.abs()) * (216 - offset.y.abs());
            if offset != IVec2::ZERO { assert_eq!(overlap.static_count + overlap.animated_count, area as usize); }
            assert_eq!(overlap.reused, overlap.static_count);
            assert!(overlap.animated_count > 0);
            // Map content/flags/weather/connectors/art generation changed:
            // absence of exact semantic equality must never retain any cell.
            assert!(StaticOverlap::new(previous, next, &old, false).is_none());
            assert!(StaticOverlap::new(previous, previous, &old, true).is_none());
            assert!(StaticOverlap::new(previous, VisualWorldWindow { origin: origin + IVec2::new(216,0), ..previous }, &old, true).is_none());
            assert!(StaticOverlap::new(previous, VisualWorldWindow { size: UVec2::splat(212), ..next }, &old, true).is_none());
            let mut malformed = old;
            malformed[12].column = 0;
            assert!(StaticOverlap::new(previous, next, &malformed, true).is_none());
        }
    }
}