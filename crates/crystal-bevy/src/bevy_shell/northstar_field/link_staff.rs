//! Link Club personnel use the same full-color anatomy, face silhouettes,
//! uniform detailing and directional gait as the rest of the Northstar cast.
use crystal_render_api::northstar_cast::{Cut, Design, Hair, Hat, Mark, field_design};

pub const TRADE: Design = field_design(
    "mn_resident_receptionist_wardrobe_link_trade",
    true,
    [1.34, 0.95],
    [
        0xf0b58b, 0x613322, 0xb9384b, 0x482b46, 0xffefd5, 0xf9c74c, 0x302738,
    ],
    (Hair::Pony, Hat::None, Cut::Blazer, Mark::Badge),
);
pub const BATTLE: Design = field_design(
    "mn_resident_receptionist_wardrobe_link_battle",
    false,
    [1.40, 0.96],
    [
        0x986044, 0x231c2d, 0x3265a4, 0x2a355d, 0xd9f7f9, 0x63c8c3, 0x242b3b,
    ],
    (Hair::Crop, Hat::None, Cut::Blazer, Mark::Badge),
);
pub const TIME: Design = field_design(
    "mn_resident_receptionist_wardrobe_link_time",
    true,
    [1.34, 0.95],
    [
        0xdca17a, 0x462136, 0xaa7830, 0x543849, 0xffe6a4, 0x9977d2, 0x302238,
    ],
    (Hair::Bob, Hat::None, Cut::Blazer, Mark::Spectacles),
);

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
