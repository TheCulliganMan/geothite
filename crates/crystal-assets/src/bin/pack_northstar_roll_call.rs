//! Publish both Roll Call editions from the two verified Battles archives.

#[path = "northstar_fair/publish.rs"]
mod publish;

fn main() -> anyhow::Result<()> {
    publish::pair(
        "BATTLES",
        crystal_assets::build_northstar_roll_call_revision,
    )
}
