#[path = "northstar_fair/publish.rs"]
mod publish;

fn main() -> anyhow::Result<()> {
    publish::pair(
        "KEEPSAKES",
        crystal_assets::build_northstar_grandstand_revision,
    )
}
