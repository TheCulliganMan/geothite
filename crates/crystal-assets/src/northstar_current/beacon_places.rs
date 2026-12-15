//! Returning shores and the Twin Cities' small workshops and homes.
mod houses;
mod shore;
#[cfg(test)]
mod tests;

use anyhow::Result;
use serde_json::Value;

use crate::CompiledGamePack;

pub(super) fn install(pack: &mut CompiledGamePack, story: &Value) -> Result<()> {
    let pages = &story["beacon_places"];
    houses::install(pack, pages)?;
    shore::install(pack, pages)
}
