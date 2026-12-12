//! Build the intake revision from the two Northstar Gyms archives.

#[path = "northstar_fair/publish.rs"]
mod publish;

fn main() -> anyhow::Result<()> {
    publish::pair("GYMS", crystal_assets::build_northstar_intake)
}
