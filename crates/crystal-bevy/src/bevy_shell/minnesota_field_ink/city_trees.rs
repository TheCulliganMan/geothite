//! The same existing native pine and birch artwork as Rose Walk. City rings
//! use complete 8px glyphs from its authored motifs, never new shrub stamps.
use std::sync::OnceLock;

use super::landscape::{self, Light};
use super::{BattleTransitionTile, Palette, Pattern, field_palette};

#[derive(serde::Deserialize)]
struct Motif {
    colors: Vec<String>,
    pixels: Vec<String>,
}

#[derive(serde::Deserialize)]
struct Atlas {
    motifs: std::collections::BTreeMap<String, Motif>,
    inks: std::collections::BTreeMap<char, [[u8; 3]; 3]>,
}

static ATLAS: OnceLock<Atlas> = OnceLock::new();

pub(super) fn draw(tile: &mut BattleTransitionTile, [u, v]: [i32; 2], light: Light) {
    let atlas = ATLAS.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../../planning/minnesota/revisions/scenery-v01/landscapes.json"
        ))
        .expect("authored Northstar landscape motifs")
    });
    let (bx, by) = (u.div_euclid(4), v.div_euclid(4));
    let grain = landscape::variation(bx, by);
    let motif = &atlas.motifs[if grain % 7 == 0 {
        "birch"
    } else {
        "white-pines"
    }];
    let mut x = u.rem_euclid(4) as usize;
    let y = v.rem_euclid(4) as usize;
    // Exchange entire native crowns, just as the original forest recipe does.
    if grain % 2 == 0 {
        x ^= 2;
    }
    let ink = motif.colors[y].as_bytes()[x] as char;
    let [a, b, c] = atlas.inks[&ink];
    let palette: Palette = [tile.palette[0], a, b, c];
    let time = match light {
        Light::Morning => "morn",
        Light::Day => "day",
        Light::Night => "nite",
    };
    tile.palette = field_palette(Pattern::Forest, palette, time).unwrap_or(palette);
    tile.indices =
        std::array::from_fn(|i| motif.pixels[y * 8 + i / 8].as_bytes()[x * 8 + i % 8] - b'0');
}
