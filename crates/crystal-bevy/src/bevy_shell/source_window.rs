//! Select a resident spatial basis before resolving or hashing its source maps.
//! Content invalidation is a separate decision after the selected basis
//! contributors have been resolved; changed content can rebuild in place.
use super::VisualWorldWindow;

mod slide;
pub(super) use slide::Slide;

// Keep this below the resident halo's 32-cell movement reserve. The renderer
// retains another 16 cells while a replacement window finishes publication.
const SCROLL_RESERVE: i32 = 16;

/// Destruction releases an image handle and a source ID for every cell.
/// Bound the outstanding storage even if the worker pool is fully occupied.
pub(super) fn retire(tiles: Vec<crystal_render_api::VisualTile>) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::sync::atomic::{AtomicUsize, Ordering};

        static PENDING: AtomicUsize = AtomicUsize::new(0);
        if tiles.len() >= 4096
            && let Some(pool) = bevy::tasks::AsyncComputeTaskPool::try_get()
            && PENDING.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |count| {
                (count < 2).then_some(count + 1)
            }).is_ok()
        {
            pool.spawn(async move {
                let _trace = crystal_voxel_view::loading_trace::span("world.release_tiles", || {
                    serde_json::json!({"cells": tiles.len()})
                });
                drop(tiles);
                PENDING.fetch_sub(1, Ordering::Relaxed);
            }).detach();
            return;
        }
    }
    drop(tiles);
}

pub(super) fn select(
    previous: Option<VisualWorldWindow>,
    desired: VisualWorldWindow,
    same_map_valid_basis: bool,
) -> (VisualWorldWindow, bool) {
    let compact = desired.size == bevy::prelude::UVec2::splat(80);
    // Compact sources snap in fours. Rebase on each snap so the mesh
    // can use 24 cells of the same combined 28-cell movement budget.
    let reserve = if compact { 4 } else { SCROLL_RESERVE };
    if same_map_valid_basis
        && (desired.size.min_element() >= 152 || compact)
        && let Some(previous) = previous
        && previous.size == desired.size
        && (previous.origin - desired.origin).abs().max_element() < reserve
    {
        (previous, true)
    } else {
        (desired, false)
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
