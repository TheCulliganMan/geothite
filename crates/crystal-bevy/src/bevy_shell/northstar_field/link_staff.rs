//! Link Club personnel use the same full-color anatomy, face silhouettes,
//! uniform detailing and directional gait as the rest of the Northstar cast.
use crystal_render_api::northstar_cast::Design;

pub use crystal_render_api::northstar_cast::LINK_TRADE as TRADE;
pub use crystal_render_api::northstar_cast::LINK_BATTLE as BATTLE;
pub use crystal_render_api::northstar_cast::LINK_TIME as TIME;

pub fn design(map: &str, script: &str) -> Option<&'static Design> {
    if map != "Pokecenter2F" {
        return None;
    }
    match script {
        "LinkReceptionistScript_Trade" => Some(&TRADE),
        "LinkReceptionistScript_Battle" => Some(&BATTLE),
        "LinkReceptionistScript_TimeCapsule" => Some(&TIME),
        _ => None,
    }
}
