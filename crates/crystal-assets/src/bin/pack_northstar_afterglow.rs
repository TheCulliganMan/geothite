#[path = "northstar_fair/publish.rs"]
mod publish;

fn main() -> anyhow::Result<()> {
    publish::pair(
        "GRANDSTAND",
        crystal_assets::build_northstar_afterglow_revision,
    )
}
