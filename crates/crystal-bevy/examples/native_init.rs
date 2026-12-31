//! Isolate verified pack initialization from graphics and OS process startup.
use std::path::PathBuf;
use std::time::Instant;

use anyhow::{Context, Result};
use crystal_assets::AssetRoot;
use crystal_runtime::StreamingPack;

#[cfg(target_os = "windows")]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<()> {
    let path = PathBuf::from(std::env::args_os().nth(1).context("expected a pack")?)
        .canonicalize()?;
    let root = AssetRoot::new(path.parent().context("pack directory")?);
    for iteration in 0..5 {
        let start = Instant::now();
        let source = StreamingPack::open(&path)?;
        let opened = start.elapsed();
        let runtime = source.into_runtime(&root)?;
        let elapsed = start.elapsed();
        println!("{} open {:.3} ms full {:.3} ms maps {}", iteration,
            opened.as_secs_f64() * 1000., elapsed.as_secs_f64() * 1000., runtime.data().maps.len());
    }
    Ok(())
}
