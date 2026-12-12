#[path = "northstar_fair/publish.rs"]
mod publish;

fn main() -> anyhow::Result<()> {
    publish::pair("GYMS", crystal_assets::build_northstar_treasures)
}
