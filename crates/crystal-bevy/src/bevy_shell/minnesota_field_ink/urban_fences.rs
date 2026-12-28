//! Hand-pixeled street railing, farm timber and fair painted picket panels
//! on three complete native fence quadrants. The original floor glyph in
//! vertical panels is never changed, and existing foregrounds own priority.
use super::super::tileset_collision_tokens;
use super::{BattleTransitionTile, Palette, ResolvedRenderSource, landscape::Light};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Horizontal,
    Left,
    Right,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    Timber,
    Iron,
    Fair,
}
const TOP: u64 = 0xa97cf2c45c0fd478;
const BASE: u64 = 0x928b0fc572e32298;
const SIDE: u64 = 0xf2cd78cb896d27fe;
const FLOOR: u64 = 0x7ee998600aeea4b5;
// Eight-pixel repeat is native; old upper and lower horizontal rail
// boundary rows are retained so connected runs and authored corner pieces join.
const TIMBER: [&str; 16] = [
    "00033000", "00311300", "00322300", "00322300", "33322333", "11111111", "22222222", "33333333",
    "00312300", "00312300", "00312300", "00322300", "03222300", "03333300", "22222222", "00002222",
];
const IRON: [&str; 16] = [
    "00030000", "00333000", "00030000", "00030000", "33333333", "11111111", "22222222", "33333333",
    "00303000", "00303000", "00030000", "00030000", "00333000", "00222000", "22222222", "00002222",
];
const FAIR: [&str; 16] = [
    "00033000", "00311300", "00311300", "00312300", "33312333", "11111111", "22222222", "33333333",
    "00311300", "00311300", "00312300", "00312300", "00322300", "02333200", "22222222", "00002222",
];
const TIMBER_SIDE: [&str; 8] = [
    "03000320", "03111320", "03222320", "03122320", "03012320", "03022322", "03232322", "03333322",
];
const IRON_SIDE: [&str; 8] = [
    "03000320", "03101320", "03222320", "03030320", "03030320", "03030322", "03131322", "03333322",
];
const FAIR_SIDE: [&str; 8] = [
    "03000320", "03111320", "03111320", "03122320", "03112320", "03122322", "03232322", "03333322",
];
fn fingerprint(inks: &[u8; 64]) -> u64 {
    inks.iter().fold(0xcbf29ce484222325u64, |a, &v| {
        (a ^ u64::from(v)).wrapping_mul(0x100000001b3)
    })
}
fn spec(shape: Shape) -> ([u8; 4], [u64; 4]) {
    match shape {
        Shape::Horizontal => ([0x5a, 0x5a, 0x59, 0x59], [TOP, TOP, BASE, BASE]),
        Shape::Left => ([0x4a, 6, 0x4a, 6], [SIDE, FLOOR, SIDE, FLOOR]),
        Shape::Right => ([6, 0x4a, 6, 0x4a], [FLOOR, SIDE, FLOOR, SIDE]),
    }
}
fn authentic(glyphs: &[u8; 16], tiles: &[BattleTransitionTile], q: usize) -> Option<Shape> {
    let i = [0, 2, 8, 10][q];
    let found = [glyphs[i], glyphs[i + 1], glyphs[i + 4], glyphs[i + 5]];
    [Shape::Horizontal, Shape::Left, Shape::Right]
        .into_iter()
        .find(|&shape| {
            let (ids, hashes) = spec(shape);
            found == ids
                && ids.into_iter().zip(hashes).all(|(g, h)| {
                    tiles.get(g as usize).is_some_and(|t| {
                        t.priority_from_row.is_none() && fingerprint(&t.indices) == h
                    })
                })
        })
}
fn style(bank: &str) -> Option<Style> {
    Some(match bank {
        "mn_minneapolis_city" | "mn_duluth_expanded" => Style::Iron,
        "mn_state_fair_native" => Style::Fair,
        "mn_boundary_safari"
        | "mn_outdoor_johto_stairs"
        | "mn_detroit_lakes_glacier_rail"
        | "johto_modern"
        | "mn_outdoor_modern_stairs_glacier_rail" => Style::Timber,
        _ => return None,
    })
}
fn palette(s: Style, snow: bool, light: Light) -> Palette {
    light.illuminate(match (s, snow) {
        (Style::Timber, false) => [[0; 3], [218, 173, 113], [142, 93, 58], [69, 53, 46]],
        (Style::Timber, true) => [[0; 3], [227, 234, 231], [147, 113, 81], [57, 56, 64]],
        (Style::Iron, false) => [[0; 3], [161, 187, 184], [87, 119, 123], [37, 54, 62]],
        (Style::Iron, true) => [[0; 3], [225, 238, 239], [102, 129, 138], [38, 55, 69]],
        (Style::Fair, false) => [[0; 3], [247, 222, 173], [160, 109, 76], [85, 57, 55]],
        (Style::Fair, true) => [[0; 3], [235, 240, 233], [161, 124, 101], [66, 57, 62]],
    })
}
pub(super) struct Fences {
    blocks: Vec<[Option<Shape>; 4]>,
    style: Style,
    light: Light,
    snow: bool,
}
impl Fences {
    pub(super) fn new(
        source: &ResolvedRenderSource<'_>,
        tiles: &[BattleTransitionTile],
        layout: &[u8],
        snow: bool,
    ) -> Option<Self> {
        let style = style(&source.tileset.tileset_id)?;
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let blocks = layout
            .as_chunks::<16>()
            .0
            .iter()
            .enumerate()
            .map(|(b, g)| {
                let roles = tileset_collision_tokens(source.tileset, b as u16);
                std::array::from_fn(|q| {
                    if roles
                        .as_ref()
                        .and_then(|r| r.get(q))
                        .is_some_and(|r| r == "WALL")
                    {
                        authentic(g, tiles, q)
                    } else {
                        None
                    }
                })
            })
            .collect::<Vec<_>>();
        blocks
            .iter()
            .any(|b| b.iter().any(Option::is_some))
            .then_some(Self {
                blocks,
                style,
                light,
                snow,
            })
    }
    pub(super) fn draw(
        &self,
        p: [i32; 2],
        block: u16,
        glyph: u8,
        frame: &mut BattleTransitionTile,
    ) -> bool {
        let x = p[0].rem_euclid(4) as usize;
        let y = p[1].rem_euclid(4) as usize;
        let q = y / 2 * 2 + x / 2;
        let i = y % 2 * 2 + x % 2;
        let Some(shape) = self.blocks.get(block as usize).and_then(|s| s[q]) else {
            return false;
        };
        let (ids, hashes) = spec(shape);
        if glyph == 6
            || glyph != ids[i]
            || frame.priority_from_row.is_some()
            || fingerprint(&frame.indices) != hashes[i]
        {
            return false;
        }
        let ground = frame.palette[0];
        frame.palette = palette(self.style, self.snow, self.light);
        // This is the exact same inherited summer reference that was
        // visible between native sign-board legs. Only the exposed
        // authentic fence frame gets the snowy backing; glyph 6 above
        // remains owned entirely by the existing adjoining floor.
        frame.palette[0] = super::urban_signs::backing(ground,self.light,self.snow);
        if shape == Shape::Horizontal {
            let r = match self.style {
                Style::Timber => &TIMBER,
                Style::Iron => &IRON,
                Style::Fair => &FAIR,
            };
            frame.indices =
                std::array::from_fn(|k| r[(i / 2) * 8 + k / 8].as_bytes()[k % 8] - b'0');
        } else {
            let r = match self.style {
                Style::Timber => &TIMBER_SIDE,
                Style::Iron => &IRON_SIDE,
                Style::Fair => &FAIR_SIDE,
            };
            frame.indices = std::array::from_fn(|k| r[k / 8].as_bytes()[k % 8] - b'0');
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn raw(rows: &[&str; 8]) -> BattleTransitionTile {
        BattleTransitionTile {
            indices: std::array::from_fn(|k| rows[k / 8].as_bytes()[k % 8] - b'0'),
            priority_from_row: None,
            palette: [[174, 211, 124], [134, 91, 57], [87, 66, 52], [37, 40, 31]],
        }
    }
    #[test]
    fn native_snow_fence_backing_matches_neighboring_packed_snow_only() {
        for style in [Style::Iron,Style::Timber,Style::Fair] {
            let f=Fences{blocks:vec![[Some(Shape::Horizontal),None,None,None]],style,light:Light::Day,snow:true};
            let mut raw_top=raw(&["00333000","03000300","03000300","03222300","33222333","00011100","22222222","33333333"]);
            raw_top.palette[0]=[222,255,222];
            let clear=Fences{blocks:f.blocks.clone(),style,light:Light::Day,snow:false};
            let mut clear_tile=raw_top.clone();
            let mut snow_tile=raw_top.clone();
            assert!(clear.draw([0,0],0,0x5a,&mut clear_tile));
            assert!(f.draw([0,0],0,0x5a,&mut snow_tile));
            assert_eq!(clear_tile.indices,snow_tile.indices);
            assert_eq!(clear_tile.palette[0],[222,255,222]);
            assert_eq!(snow_tile.palette[0],[213,228,239]);
            raw_top.palette[0]=[192,199,197];
            assert!(f.draw([0,0],0,0x5a,&mut raw_top));
            assert_eq!(raw_top.palette[0],[192,199,197]);
        }
    }

    #[test]
    fn complete_native_fence_panels_authenticate_then_keep_floor_and_priority() {
        let mut tiles = vec![raw(&["00000000"; 8]); 256];
        tiles[0x5a] = raw(&[
            "00333000", "03000300", "03000300", "03222300", "33222333", "00011100", "22222222",
            "33333333",
        ]);
        tiles[0x59] = raw(&[
            "03112300", "03112300", "03112300", "03112300", "02313200", "00222220", "22222222",
            "00002222",
        ]);
        tiles[0x4a] = raw(&[
            "03000320", "03000302", "03222320", "03122302", "03022320", "03032322", "03232322",
            "03233322",
        ]);
        tiles[6] = raw(&[
            "00000000", "01000001", "00001000", "00000000", "10000000", "00000001", "00000000",
            "01000000",
        ]);
        for shape in [Shape::Horizontal, Shape::Left, Shape::Right] {
            let (ids, _) = spec(shape);
            let mut glyphs = [0; 16];
            for (i, j) in [0, 1, 4, 5].into_iter().enumerate() {
                glyphs[j] = ids[i];
            }
            assert_eq!(authentic(&glyphs, &tiles, 0), Some(shape));
            let mut f = Fences {
                blocks: vec![[Some(shape), None, None, None]],
                style: Style::Iron,
                light: Light::Day,
                snow: false,
            };
            for (i, g) in ids.into_iter().enumerate() {
                let mut tile = tiles[g as usize].clone();
                let old = tile.clone();
                let p = [(i % 2) as i32, (i / 2) as i32];
                assert_eq!(f.draw(p, 0, g, &mut tile), g != 6);
                assert_eq!(tile.palette[0], old.palette[0]);
                if g == 6 {
                    assert_eq!(tile.indices, old.indices);
                } else {
                    assert_ne!(tile.indices, old.indices);
                }
                let mut clipped = old.clone();
                clipped.priority_from_row = Some(2);
                assert!(!f.draw(p, 0, g, &mut clipped));
            }
            f.style = Style::Fair;
            assert_ne!(
                palette(f.style, false, Light::Day),
                palette(Style::Iron, false, Light::Day)
            );
        }
        let mut bad = [0; 16];
        bad[0] = 0x5a;
        bad[1] = 0x5a;
        bad[4] = 0x59;
        bad[5] = 0x59;
        tiles[0x59].indices[5] ^= 1;
        assert!(authentic(&bad, &tiles, 0).is_none());
        assert_ne!(TIMBER, IRON);
        assert_ne!(FAIR, IRON);
    }
}
