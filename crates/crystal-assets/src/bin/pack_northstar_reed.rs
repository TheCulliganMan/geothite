//! Publish the standard and hosted Reed dialogue archives from Northstar Gyms.

#[path = "northstar_fair/publish.rs"]
mod publish;

fn main() -> anyhow::Result<()> {
    publish::pair("GYMS", crystal_assets::build_northstar_reed_dialogue)
}
