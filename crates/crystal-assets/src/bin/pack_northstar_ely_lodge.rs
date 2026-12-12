//! Build the two Ely lodge editions from their verified Northstar Gyms parents.

#[path = "northstar_fair/publish.rs"]
mod publish;

fn main() -> anyhow::Result<()> {
    publish::pair("GYMS", crystal_assets::build_northstar_ely_lodge)
}
