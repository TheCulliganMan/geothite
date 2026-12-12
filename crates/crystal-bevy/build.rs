//! Prepare graphical follower poses and reserve stack space for graphical startup.

use std::path::PathBuf;

#[path = "build/follower_poses.rs"]
mod follower_poses;

fn main() -> anyhow::Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var_os("CARGO_FEATURE_BEVY_SHELL").is_some() {
        println!("cargo:rerun-if-changed=build/follower_poses.rs");
        let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?).join("../..");
        let out = PathBuf::from(std::env::var("OUT_DIR")?);
        follower_poses::compile(&root, &out)?;
    }
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        // The default 1 MiB WebAssembly stack is smaller than nested startup,
        // snapshot and script calls on the complete regional game. Reserve a
        // bounded 16 MiB before the heap so those calls cannot overwrite it.
        println!("cargo:rustc-link-arg-bin=crystal-bevy=-zstack-size=16777216");
    }
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
        && std::env::var("PROFILE").as_deref() == Ok("debug")
    {
        // Initializing the crowded State Fair in an unoptimized renderer can
        // exhaust the 1 MiB main stack. RUST_MIN_STACK covers spawned threads
        // only. MSVC reserves address space here and commits pages on demand.
        println!("cargo:rustc-link-arg-bin=crystal-bevy=/STACK:67108864");
        println!("cargo:rustc-link-arg-examples=/STACK:67108864");
    }
    Ok(())
}
