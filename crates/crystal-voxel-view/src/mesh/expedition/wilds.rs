//! Wilds restamps mapped fixtures without moving the interaction squares.
//! Ely uses some of those block numbers independently. Its four sequential
//! glyphs occupy a separate range, so qualify the two shared sheets by art.

use super::Site;

pub(super) fn original(mut site: Site) -> Site {
    site.id = match (site.atlas, site.id) {
        ("mn_echo_ranger", 0x4b) => 0x40,
        ("mn_echo_ranger", 0x4c | 0x4d) => 0x41,
        ("mn_echo_ranger", 0x4e..=0x4f) => site.id - 12,
        ("mn_echo_ranger", 0x56..=0x57) => site.id - 14,
        ("mn_echo_shelter", 0x17) => 0x0c,
        ("mn_echo_shelter", 0x18 | 0x19) => 0x0d,
        ("mn_echo_shelter", 0x1a..=0x1b) => site.id - 12,
        ("mn_echo_shelter", 0x1f) => 0x08,
        ("mn_echo_shelter", 0x28..=0x29) => site.id - 20,
        ("mn_echo_fossil", 0x48) | ("mn_echo_marais", 0x47) => 0x42,
        ("mn_echo_fossil", 0x49 | 0x4a) | ("mn_echo_marais", 0x48 | 0x49) => 4,
        ("mn_echo_fossil", 0x4e | 0x4f) => site.id - 11,
        ("mn_echo_marais", 0x4d | 0x4e) => site.id - 10,
        ("mn_echo_depot", 0x50 | 0x51) => site.id - 14,
        ("mn_echo_depot", 0x53) => 0x47,
        ("mn_echo_farm", 0x51..=0x56) => site.id - 16,
        ("mn_echo_farm", 0x5a | 0x5b) => site.id - 12,
        ("mn_echo_league", 0x4a..=0x4c) if matches!(site.glyph, 24 | 237 | 241 | 245) => {
            site.id - 10
        }
        ("mn_echo_league", 0x4e..=0x50 | 0x53..=0x55)
            if matches!(site.glyph, 8 | 24 | 248 | 250 | 254) =>
        {
            if site.id < 0x53 {
                site.id - 11
            } else {
                site.id - 13
            }
        }
        ("mn_echo_champion", 0x4a | 0x4b) if site.glyph >= 178 => {
            if site.id == 0x4a {
                0x41
            } else {
                0x44
            }
        }
        _ => site.id,
    };
    site
}
