//! Actual Route 15 Shiner Narrows bridge: exact native source rows.
pub(super) fn drawing(block: u16) -> Option<[u8; 16]> {
    Some(match block {
        0x86 => [
            126, 97, 126, 99, 127, 96, 97, 126, 96, 126, 127, 98, 97, 127, 96, 126,
        ],
        0xab => [
            144, 145, 144, 146, 144, 144, 147, 144, 122, 123, 114, 115, 124, 125, 118, 119,
        ],
        0xac => [
            144, 145, 144, 146, 144, 144, 147, 144, 112, 113, 114, 115, 116, 117, 118, 119,
        ],
        0xad => [
            144, 145, 144, 146, 144, 144, 147, 144, 112, 113, 114, 115, 116, 117, 118, 119,
        ],
        0xae => [
            144, 145, 144, 146, 144, 144, 147, 144, 112, 113, 122, 123, 116, 117, 124, 125,
        ],
        0xaf => [
            122, 123, 130, 131, 124, 125, 134, 135, 136, 137, 138, 139, 144, 147, 144, 144,
        ],
        0xb0 => [
            128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 144, 147, 144, 144,
        ],
        0xb1 => [
            128, 129, 122, 123, 132, 133, 124, 125, 136, 137, 138, 139, 144, 147, 144, 144,
        ],
        _ => return None,
    })
}
pub(super) fn native_roles(block: u16, roles: &[String]) -> bool {
    match block {
        0x86 => roles == ["BRIDGE_NS_DECK"; 4],
        0xab..=0xae => roles == ["WATER", "WATER", "BRIDGE_NS_RAIL", "BRIDGE_NS_RAIL"],
        0xaf..=0xb1 => roles == ["BRIDGE_NS_RAIL", "BRIDGE_NS_RAIL", "WATER", "WATER"],
        _ => false,
    }
}
pub(super) fn water_row(block: u16, row: usize) -> bool {
    matches!((block, row), (0xab..=0xae, 0..=1) | (0xaf..=0xb1, 2..=3))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_native_shiner_deck_and_rails_keep_surrounding_water_rows() {
        let deck = ["BRIDGE_NS_DECK"; 4].map(String::from);
        let north = ["WATER", "WATER", "BRIDGE_NS_RAIL", "BRIDGE_NS_RAIL"].map(String::from);
        let south = ["BRIDGE_NS_RAIL", "BRIDGE_NS_RAIL", "WATER", "WATER"].map(String::from);
        assert!(native_roles(0x86, &deck));
        assert!(native_roles(0xab, &north));
        assert!(native_roles(0xb0, &south));
        assert!(!native_roles(0xab, &deck));
        assert!(!native_roles(0xaf, &north));
        for r in 0..4 {
            assert!(!water_row(0x86, r));
            assert_eq!(water_row(0xab, r), r < 2);
            assert_eq!(water_row(0xb1, r), r >= 2);
        }
        assert_eq!(drawing(0xb0).unwrap()[8], 136); // native submerged support ink
        assert!(drawing(0xb2).is_none());
    }
}
