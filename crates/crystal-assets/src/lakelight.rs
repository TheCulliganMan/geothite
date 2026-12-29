//! Identities shared by the signature installer and compatible checkpoint reader.

pub(crate) const SOURCE: &str =
    include_str!("../../../planning/minnesota/pokemon/lakelight-moves.json");

/// Signature move IDs in their stable presentation-table order.
pub const LAKELIGHT_MOVES: [&str; 12] = [
    "HIVE_RIVET",
    "SAP_FLARE",
    "BANK_SHOT",
    "POLE_STAR",
    "LOON_ECHO",
    "GREY_TAG",
    "HERD_ROLL",
    "BOG_CHORD",
    "TILE_VEIL",
    "RUNE_STOMP",
    "PATINA_FANG",
    "PAW_TRAIL",
];

/// Manifest appended after the selected edition's existing campaign.
pub const MANIFEST: &str = "northstar-lakelight-v1";

/// Harbor Wilds archive and content hashes, standard followed by hosted.
pub const HARBOR: [(&str, &str); 2] = [
    (
        "b8d4a43da9258e3bf2ca9c5f6bccb3cd7f0ab31377649098e7aec0f8ed74eb02",
        "81dd3efc77ad94f267785d40d8d5afcb697a54575380d24e87c92e129838182b",
    ),
    (
        "0f138f27055393a6ed8b557d1d19f31ae0e22df47e7e966a6f324b19297dff6e",
        "16113dc9b2a608c402005aeab95efa01b6baab873d69dfedc125b98c4e538f69",
    ),
];

/// Puzzle Gyms archive and content hashes, standard followed by hosted.
pub const PUZZLE_GYMS: [(&str, &str); 2] = [
    (
        "1aeb7c10a7a283eee0af4fc2202bcd4560b3cdaac6c16cc6df6f03bb94ec612d",
        "b44cebfb7c906d1549956ae28c6a2779f9cae0cd76efb8bf0d5dfbcc321d4fa6",
    ),
    (
        "208a7b82af4d704f429238666eec61e1cba9e36075b11277ccdba20c9a10c17b",
        "220d79cf3065148c18cecab295a8bdad69b359434c4b924b3427b36289ea041c",
    ),
];
