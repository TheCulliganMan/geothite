//! Repainted Headbutt groves alternate with open grass and cuttable shrubs.
//! Decode all four movement squares before lending a native tree model.
//! This keeps two short trees on the edge of a trail from filling its path.

use super::Sheet;

struct Grove {
    leaves: [u8; 4],
    lawn: u8,
    shrub: Option<[u8; 4]>,
}

fn palette(bank: &str, id: usize) -> Option<Grove> {
    match (bank, id) {
        ("mn_winter_headwaters" | "mn_winter_headwaters_stairs" | "mn_winter_tamarack"
            | "mn_winter_itasca_trail", _)
        | ("mn_headwaters_thaw", 0x93..=0x96)
        | ("mn_tamarack_thaw", 0x9b..=0x9d)
        | ("mn_itasca_thaw", 0x97..=0x9a | 0xa3..=0xa9) => Some(Grove {
            leaves: [0xe6, 0xe7, 0xea, 0xeb],
            lawn: 0xe4,
            shrub: Some([0xec, 0xed, 0xee, 0xef]),
        }),
        ("mn_winter_iron_range", 0x3f | 0x63) => Some(Grove {
            leaves: [0xe4, 0xe5, 0xe8, 0xe9],
            lawn: 0xea,
            shrub: Some([0xec, 0xed, 0xee, 0xef]),
        }),
        ("mn_tamarack_thaw", 0xc4..=0xc6) => Some(Grove {
            leaves: [0x6c, 0x6d, 0x70, 0x71],
            lawn: 0x6a,
            shrub: None,
        }),
        ("mn_headwaters_thaw", 0xaa..=0xad) => Some(Grove {
            leaves: [0x65, 0x66, 0x69, 0x6a],
            lawn: 0x63,
            shrub: None,
        }),
        ("mn_itasca_thaw", 0xc0..=0xc3 | 0xcc..=0xd2) => Some(Grove {
            leaves: [0x79, 0x7a, 0x7d, 0x7e],
            lawn: 0x77,
            shrub: Some([0x7f, 0xc0, 0xc1, 0xc2]),
        }),
        _ => None,
    }
}

pub(super) fn donor(
    bank: &str,
    id: usize,
    art: &[u8; 16],
    roles: &[String],
    sheet: &Sheet<'_>,
) -> Option<u16> {
    if roles.len() != 4 || !roles.iter().any(|role| role == "HEADBUTT_TREE") {
        return None;
    }
    // Two roadside pairs have a mottled verge instead of a solid lawn.
    match (bank, id, *art) {
        ("mn_winter_north_shore", 0x8e, [
            0xfa, 0xfb, 0xfa, 0xfb, 0xfc, 0xfd, 0xfc, 0xfd,
            0xe0, 0xe1, 0xe1, 0xe1, 0xe2, 0xe1, 0xe1, 0xe0,
        ]) => return Some(0x5d),
        ("mn_winter_headwaters_stairs", 0x8a, [
            0xe0, 0xe1, 0xe0, 0xe0, 0xe1, 0xe0, 0xe1, 0xe1,
            0xe6, 0xe7, 0xe6, 0xe7, 0xea, 0xeb, 0xea, 0xeb,
        ]) => return Some(0x65),
        _ => {}
    }
    let paint = palette(bank, id)?;
    let mut drawing = [0; 16];
    for (role, base) in roles.iter().zip([0, 2, 8, 10]) {
        let slots = [base, base + 1, base + 4, base + 5];
        let cell = slots.map(|i| art[i]);
        let native = match role.as_str() {
            "HEADBUTT_TREE" if cell == paint.leaves => [0x1e, 0x1f, 0x3e, 0x3f],
            "CUT_TREE" if Some(cell) == paint.shrub => [0x13, 0x15, 0x45, 0x1d],
            "FLOOR" if cell == [paint.lawn; 4] => [0x05; 4],
            _ => return None,
        };
        for (slot, glyph) in slots.into_iter().zip(native) {
            drawing[slot] = glyph;
        }
    }
    (0x3c_u16..=0x67).find(|&block| sheet.layout.get(usize::from(block)) == Some(&drawing))
}
