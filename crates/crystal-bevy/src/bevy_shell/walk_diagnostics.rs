//! Optional delayed pass counters for native measured walks.
use std::collections::BTreeMap;

use bevy::app::{App, Last};
use bevy::diagnostic::DiagnosticsStore;
use bevy::ecs::system::{Local, Res};
use bevy::platform::time::Instant;
use crystal_voxel_view::loading_trace;

pub(super) fn install(app: &mut App) {
    // Leave Metal counter buffers to Instruments.
    #[cfg(not(target_os = "macos"))]
    app.add_plugins(bevy::render::diagnostic::RenderDiagnosticsPlugin);
    app.add_systems(Last, record);
}

fn record(store: Res<DiagnosticsStore>, mut seen: Local<BTreeMap<String, Instant>>) {
    drop(loading_trace::span("gpu.receipt", || {
        let mut values = serde_json::Map::new();
        for diagnostic in store.iter() {
            let Some(sample) = diagnostic.measurement() else {
                continue;
            };
            let path = diagnostic.path().as_str();
            if path.starts_with("render/") && seen.get(path) != Some(&sample.time) {
                seen.insert(path.to_owned(), sample.time);
                values.insert(path.to_owned(), sample.value.into());
            }
        }
        values.into()
    }));
}
