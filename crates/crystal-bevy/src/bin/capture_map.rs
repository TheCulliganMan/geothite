//! Run the location renderer without pulling Cargo's example dependencies into the build.

#[path = "../../examples/render_at_location.rs"]
mod render_at_location;

fn main() -> anyhow::Result<()> {
    render_at_location::main()
}
