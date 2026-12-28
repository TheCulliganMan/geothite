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

// Twenty-four canopy rows only. The original 16-pixel birch half of the
// 32x32 Rose Walk motif retains its eight ground and bark-root rows exactly;
// its neighboring white pine retains every pixel. These snow-bearing bare
// branches meet the original bole, including after the whole crown swap.
const WINTER_BIRCH_CROWN: [&[u8; 16]; 24] = [
    b"2222222223222222",
    b"2222212223222122",
    b"2222232213222322",
    b"2222231233222322",
    b"1222223233222321",
    b"3222223113222313",
    b"3122222313221332",
    b"2322222312223322",
    b"2312222332223221",
    b"1131222312213223",
    b"3333122312231113",
    b"2222322312133332",
    b"1222322131332222",
    b"3122312133222222",
    b"2311132132222211",
    b"2233332132222133",
    b"2222233122221322",
    b"2222223322213221",
    b"2222223121133113",
    b"2222223113322332",
    b"2222223132222222",
    b"2222223322222222",
    b"2222223122222222",
    b"2222223322222222",
];

fn motif_index(motif: &Motif, birch: bool, snow: bool, x: usize, y: usize) -> u8 {
    if birch && snow && x < 16 && y < WINTER_BIRCH_CROWN.len() {
        WINTER_BIRCH_CROWN[y][x] - b'0'
    } else {
        motif.pixels[y].as_bytes()[x] - b'0'
    }
}
fn motif_column(u: i32, grain: usize) -> usize {
    // Swap whole 16-pixel crowns, never individual 8-pixel quadrants.
    let mut x = u.rem_euclid(4) as usize;
    if grain % 2 == 0 { x ^= 2; }
    x
}

pub(super) fn draw(tile: &mut BattleTransitionTile, [u, v]: [i32; 2], light: Light, snow: bool) {
    let atlas = ATLAS.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../../planning/minnesota/revisions/scenery-v01/landscapes.json"
        ))
        .expect("authored Northstar landscape motifs")
    });
    let (bx, by) = (u.div_euclid(4), v.div_euclid(4));
    let grain = crystal_core::northstar::tree_seasons::metro_south::motif_grain(bx, by);
    debug_assert_eq!(grain,landscape::variation(bx,by));
    let birch = grain % 7 == 0;
    let motif = &atlas.motifs[if birch {
        "birch"
    } else {
        "white-pines"
    }];
    let x = motif_column(u, grain);
    let y = v.rem_euclid(4) as usize;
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
        std::array::from_fn(|i| motif_index(motif, birch, snow, x * 8 + i % 8, y * 8 + i / 8));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn winter_birch_changes_only_its_connected_crown_and_retains_other_native_ink() {
        let atlas: Atlas = serde_json::from_str(include_str!(
            "../../../../../planning/minnesota/revisions/scenery-v01/landscapes.json"
        )).unwrap();
        let mut changed = 0;
        for (name, birch) in [("birch", true), ("white-pines", false)] {
            let motif = &atlas.motifs[name];
            for y in 0..32 {
                for x in 0..32 {
                    let old = motif.pixels[y].as_bytes()[x] - b'0';
                    assert_eq!(motif_index(motif, birch, false, x, y), old);
                    let winter = motif_index(motif, birch, true, x, y);
                    if !birch || x >= 16 || y >= 24 { assert_eq!(winter, old); }
                    else if old != winter { changed += 1; }
                }
            }
        }
        assert!(changed > 120);
        // Every new branch/snow pixel connects to the preserved trunk.
        let mut found = std::collections::BTreeSet::from([(7i32,23i32)]);
        let mut queue=vec![(7i32,23i32)];
        while let Some((x,y))=queue.pop() {
            for dy in -1..=1 {for dx in -1..=1 {
                let (a,b)=(x+dx,y+dy);
                if (0..16).contains(&a) && (0..24).contains(&b)
                    && WINTER_BIRCH_CROWN[b as usize][a as usize] != b'2'
                    && found.insert((a,b)) {queue.push((a,b));}
            }}
        }
        assert_eq!(found.len(), WINTER_BIRCH_CROWN.iter().flat_map(|row|row.iter()).filter(|&&v|v!=b'2').count());
        // The two 16px crown halves are swapped atomically, including
        // negative local coordinates at the camera edge.
        for base in [-8,-4,0,4,8] {
            for grain in [0,1,14,21] {
                let columns=(0..4).map(|x|motif_column(base+x,grain)).collect::<Vec<_>>();
                assert_eq!(columns,if grain%2==0 {vec![2,3,0,1]} else {vec![0,1,2,3]});
            }
        }
    }
    #[test]
    fn native_glyph_phases_keep_complete_birch_and_pine_in_both_swap_directions() {
        let atlas:Atlas=serde_json::from_str(include_str!(
            "../../../../../planning/minnesota/revisions/scenery-v01/landscapes.json"
        )).unwrap();
        let mut phases=[false;2];
        for by in 0..64 {
            for bx in 0..64 {
                let grain=landscape::variation(bx,by);
                if grain%7!=0 || phases[grain%2] {continue;}
                phases[grain%2]=true;
                for v in 0..4 {for u in 0..4 {
                    let mut tile=BattleTransitionTile{ indices:[0;64],palette:[[0;3];4],priority_from_row:None };
                    let mut winter=tile.clone();
                    draw(&mut tile,[bx*4+u,by*4+v],Light::Day,false);
                    draw(&mut winter,[bx*4+u,by*4+v],Light::Day,true);
                    let column=motif_column(u,grain);
                    for i in 0..64 {
                        let (x,y)=(column*8+i%8,v as usize*8+i/8);
                        assert_eq!(tile.indices[i],motif_index(&atlas.motifs["birch"],true,false,x,y));
                        assert_eq!(winter.indices[i],motif_index(&atlas.motifs["birch"],true,true,x,y));
                    }
                    assert_eq!(winter.priority_from_row,None);
                }}
            }
        }
        assert_eq!(phases,[true,true]);
    }

}
