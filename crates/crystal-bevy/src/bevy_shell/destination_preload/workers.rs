//! One independent prediction per doorway and outdoor stream. A job has no
//! access to live images, input, or the mutable game session.

use std::sync::Arc;

use anyhow::{Context, Result, ensure};
use bevy::asset::AssetId;
use bevy::image::Image;
use bevy::platform::time::Instant;
use bevy::tasks::{AsyncComputeTaskPool, Task, futures::check_ready};
use crystal_assets::AssetRoot;
use crystal_render_api::VisualWorldFrame;
use crystal_voxel_view::loading_trace;

use super::{projection, render_sources};
use crate::bevy_shell::{BevyRuntimeShell, ResolvedRenderSource, TilesetArt, VisualWorldWindow};

#[derive(PartialEq, Eq)]
struct Key {
    root: AssetRoot,
    window: VisualWorldWindow,
    drawing: u64,
    previous: Option<AssetId<Image>>,
    // Identical palettes can be reloaded with new animation handles.
    sheets: Vec<AssetId<Image>>,
}

struct Job {
    key: Key,
    task: Task<Result<projection::Grid>>,
}

#[derive(Default)]
pub(super) struct Slot(Option<Job>);

impl Slot {
    pub(super) fn active(&self) -> bool {
        self.0.is_some()
    }

    pub(super) fn ready(&self) -> bool {
        self.0.as_ref().is_some_and(|job| job.task.is_finished())
    }

    pub(super) fn clear(&mut self) {
        if let Some(mut job) = self.0.take()
            && job.task.is_finished()
            && let Some(Ok(grid)) = check_ready(&mut job.task)
        {
            grid.retire();
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn project(
        &mut self,
        pool: &'static AsyncComputeTaskPool,
        runtime: &BevyRuntimeShell,
        snapshot: &Arc<crate::RuntimeShellSnapshot>,
        view: projection::View,
        sources: &[ResolvedRenderSource<'_>],
        sheets: Vec<Arc<TilesetArt>>,
        previous: Option<&Arc<VisualWorldFrame>>,
        period: &str,
        drawing: u64,
        kind: &'static str,
    ) -> Result<Option<projection::Grid>> {
        // Finish the bounded outstanding job before admitting a replacement.
        // A new target always wins at publication, even after a rapid reversal.
        if self.0.is_some() && !self.ready() {
            return Ok(None);
        }
        let key = Key {
            root: runtime.asset_root.clone(),
            window: view.window,
            drawing,
            previous: previous.map(|old| old.map_texture.id()),
            sheets: sheets.iter().map(|art| {
                art.tile_handles.first().map(|handle| handle.id()).context("empty tileset")
            }).collect::<Result<_>>()?,
        };
        if self.0.as_ref().is_some_and(|job| job.key != key) {
            self.clear();
        }
        if let Some(mut job) = self.0.take() {
            if let Some(result) = check_ready(&mut job.task) {
                return result.map(Some);
            }
            self.0 = Some(job);
            return Ok(None);
        }

        let snapshot = Arc::clone(snapshot);
        let map = sources.first().context("empty predicted terrain")?.map.map_name.clone();
        let keys: Vec<_> = sources.iter().map(|source| source.art_key.clone()).collect();
        let period = period.to_owned();
        let root = key.root.clone();
        let game = runtime.shell.runtime().clone();
        let previous = previous.cloned();
        let queued = Instant::now();
        let task = pool.spawn(async move {
            loading_trace::projection_started(queued, &map, kind);
            let _work = loading_trace::span("world.project_preload", || {
                serde_json::json!({"map": map, "kind": kind, "cells": view.window.size.element_product()})
            });
            let primary = snapshot.maps.iter().find(|entry| entry.map_name == map)
                .context("missing predicted map")?;
            let sources = render_sources(&snapshot, primary, view.window, &period)?;
            ensure!(
                sources.iter().map(|source| &source.art_key).eq(keys.iter()),
                "predicted tileset order changed for {map}"
            );
            projection::build(
                view, &root, &game, &snapshot, &sources, &sheets, previous.as_deref(),
            )
        });
        self.0 = Some(Job { key, task });
        Ok(None)
    }
}
