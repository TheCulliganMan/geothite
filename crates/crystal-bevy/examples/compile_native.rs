//! Verified offline import. Keep the printed digest separate from writable content.
use std::path::PathBuf;

use anyhow::{Context, Result, ensure};

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1).map(PathBuf::from);
    let input = args.next().context("expected source .crystalpack")?;
    let output = args.next().context("expected destination .geo3d")?;
    ensure!(
        args.next().is_none() && output.extension().is_some_and(|s| s == "geo3d"),
        "usage: compile_native INPUT.crystalpack OUTPUT.geo3d"
    );
    println!(
        "{}",
        crystal_runtime::compile_native(&input, &output, crystal_bevy::bevy_shell::compile_grades)?
    );
    Ok(())
}
