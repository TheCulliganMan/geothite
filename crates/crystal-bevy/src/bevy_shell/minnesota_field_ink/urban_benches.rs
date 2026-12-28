//! Real 32x32 native bench families (Minneapolis and State Fair). Only the
//! already blocked upper 32x16 surface is repainted. The walking quarters,
//! native picnic tables and custom pavers retain their prior ownership. In
//! winter only the authenticated Fair lower floor/shadow is coated.
use super::super::tileset_collision_tokens;
use super::{BattleTransitionTile, Palette, ResolvedRenderSource, landscape::Light};
const CITY: [u8; 16] = [
    0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xad, 0xae, 0xae, 0xaf, 0xb0, 0, 0xb0, 0,
];
const FAIR: [u8; 16] = [
    0x6e, 0x6f, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x77, 0x78, 0x79, 0, 0x79, 0,
];
const HASHES: [u64; 16] = [
    0x5ebf17bd0fb97180,
    0x4ab5f15e184f392f,
    0xba1c5e50fd5a22d3,
    0x13184f0eb654caa7,
    0xaeeb49122adc73f0,
    0x4fc6cbf6487859b1,
    0xdeb42c50eda18654,
    0xc59db5d9ef96dd65,
    0x3517ad2a14439eb7,
    0xfe10c98ce93aea75,
    0xfe10c98ce93aea75,
    0x66b9ef0819b28c7f,
    0x4f3a02c2d2483aa8,
    0xb9b23f3a46fd0825,
    0x4f3a02c2d2483aa8,
    0xb9b23f3a46fd0825,
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    City,
    Fair,
}
// Distinct bench silhouettes: cast iron arms with a curved seat/back vs
// timber park bench, thick straight outdoor slats and exposed leg braces.
fn pixel(style: Style, x: usize, y: usize) -> u8 {
    match style {
        Style::City => match (x, y) {
            (3..=28, 1 | 7) => 3,
            (2 | 29, 2..=6) => 3,
            (3..=28, 2 | 5) => 1,
            (3..=28, 3 | 6) => 2,
            (1 | 30, 7..=12) | (2 | 29, 8..=11) => 3,
            (3..=28, 9) => 1,
            (3..=28, 10 | 11) => 2,
            (2..=29, 12) => 3,
            (4 | 27, 4 | 8) => 3,
            (3 | 28, 13..=14) | (2..=4 | 27..=29, 15) => 3,
            _ => 0,
        },
        Style::Fair => match (x, y) {
            (2..=29, 1 | 8) => 3,
            (2 | 29, 2..=7) => 3,
            (3..=28, 2 | 5) => 1,
            (3..=28, 3 | 6) => 2,
            (3 | 28, 4 | 7) => 3,
            (1..=30, 9) => 3,
            (2..=29, 10) => 1,
            (2..=29, 11 | 12) => 2,
            (1..=30, 13) => 3,
            (4..=6 | 25..=27, 14..=15) => 3,
            _ => 0,
        },
    }
}
fn palette(style: Style, snow: bool, light: Light) -> Palette {
    light.illuminate(match (style, snow) {
        (Style::City, false) => [[0; 3], [196, 166, 119], [126, 103, 77], [39, 51, 54]],
        (Style::City, true) => [[0; 3], [226, 235, 228], [130, 110, 88], [40, 52, 62]],
        (Style::Fair, false) => [[0; 3], [240, 181, 108], [168, 101, 62], [72, 49, 48]],
        (Style::Fair, true) => [[0; 3], [234, 239, 229], [163, 121, 85], [66, 53, 59]],
    })
}
fn fingerprint(inks: &[u8; 64]) -> u64 {
    inks.iter().fold(0xcbf29ce484222325u64, |a, &v| {
        (a ^ u64::from(v)).wrapping_mul(0x100000001b3)
    })
}
fn authenticated(ids: &[u8; 16], tiles: &[BattleTransitionTile], expected: &[u8; 16]) -> bool {
    ids == expected
        && ids.iter().zip(HASHES).all(|(&g, h)| {
            tiles
                .get(g as usize)
                .is_some_and(|t| t.priority_from_row.is_none() && fingerprint(&t.indices) == h)
        })
}
pub(super) struct Benches {
    style: Style,
    block: u16,
    light: Light,
    snow: bool,
}
impl Benches {
    pub(super) fn new(
        source: &ResolvedRenderSource<'_>,
        tiles: &[BattleTransitionTile],
        layout: &[u8],
        snow: bool,
    ) -> Option<Self> {
        let (style, block, expected) = match source.tileset.tileset_id.as_str() {
            "mn_minneapolis_city" => (Style::City, 0x8e, &CITY),
            "mn_state_fair_native" => (Style::Fair, 0x86, &FAIR),
            _ => return None,
        };
        let roles = tileset_collision_tokens(source.tileset, block)?;
        if !roles
            .iter()
            .map(String::as_str)
            .eq(["WALL", "WALL", "FLOOR", "FLOOR"])
        {
            return None;
        }
        let ids = layout.as_chunks::<16>().0.get(block as usize)?;
        if !authenticated(ids, tiles, expected) {
            return None;
        }
        Some(Self {
            style,
            block,
            light: Light::for_time(&source.art_key.time_of_day)?,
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
        let i = y * 4 + x;
        if block != self.block
            || y >= 2 && !(self.snow && self.style == Style::Fair)
            || frame.priority_from_row.is_some()
            || fingerprint(&frame.indices) != HASHES[i]
            || glyph
                != match self.style {
                    Style::City => CITY[i],
                    Style::Fair => FAIR[i],
                }
        {
            return false;
        }
        // The installed Fair $86 lower floor contains the cast seat shadow,
        // original braces and exposed plank ends. Its bright yellow source
        // ground was visible under all 22 snowy benches/picnic tables; coat
        // only ground and shadow inks, preserving every indexed pixel and
        // actual lower wood/iron shades. Other city pavers own their climate.
        let snow_back = self.light.illuminate([[236,247,252],[187,205,216],[0;3],[0;3]]);
        if y >= 2 {
            frame.palette[0] = snow_back[0];
            frame.palette[1] = snow_back[1];
            return true;
        }
        let floor = if self.snow && self.style == Style::Fair {
            snow_back[0]
        } else {
            // Minneapolis uses the same legacy summer reference as its
            // native fence and sign boards. The lower plaza owns its
            // independent masonry/shadow, so only this authenticated upper
            // bench backing changes (never any real wood or iron).
            super::urban_signs::backing(frame.palette[0],self.light,self.snow)
        };
        frame.palette = palette(self.style, self.snow, self.light);
        frame.palette[0] = floor;
        frame.indices = std::array::from_fn(|k| pixel(self.style, x * 8 + k % 8, y * 8 + k / 8));
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const RAW: [&str; 32] = [
        "33333333333333333333333333333333",
        "30000000000000000000000000111113",
        "33333333333333333333333333333333",
        "30000000000000000000000011111113",
        "33333333333333333333333333333333",
        "30000000000000000000111111111113",
        "33333333333333333333333333333333",
        "03223000003223000032230000032230",
        "33333333333333333333333333333333",
        "30000000000000000111111111111113",
        "33333333333333333333333333333333",
        "30000000000001111111111111111113",
        "33333333333333333333333333333333",
        "30000000011111111111111111111113",
        "33333333333333333333333333333333",
        "30000111111111111111111111111113",
        "33333333333333333333333333333333",
        "33333333333333333333333333333333",
        "03023222222222222222222222230230",
        "03023222222222222222222222230230",
        "03333200000000000000000000233330",
        "00000000000000000000000000000000",
        "00000000000000000000000000000000",
        "00000000000000000000000000000000",
        "00000100000000000000010000000000",
        "00001010000000000000101000000000",
        "00010001000000000001000100000000",
        "00101010000000000010101000000000",
        "01000100000000000100010000000000",
        "00101000000000000010100000000000",
        "00010000000000000001000000000000",
        "00000000000000000000000000000000",
    ];
    fn raw(i: usize) -> BattleTransitionTile {
        BattleTransitionTile {
            indices: std::array::from_fn(|k| {
                RAW[i / 4 * 8 + k / 8].as_bytes()[i % 4 * 8 + k % 8] - b'0'
            }),
            priority_from_row: None,
            palette: [
                [234, 218, 162],
                [192, 152, 101],
                [129, 98, 62],
                [48, 44, 41],
            ],
        }
    }
    #[test]
    fn fair_winter_benches_keep_original_floor_shadow_and_all_clear_city_indices() {
        for light in [Light::Day,Light::Night] {
            let winter=Benches{style:Style::Fair,block:0x86,light,snow:true};
            let dry=Benches{style:Style::Fair,block:0x86,light,snow:false};
            let city=Benches{style:Style::City,block:0x8e,light,snow:true};
            let snow_back=light.illuminate([[236,247,252],[187,205,216],[0;3],[0;3]]);
            for (i,&g) in FAIR.iter().enumerate() {
                let p=[(i%4)as i32,(i/4)as i32];let original=raw(i);let mut tile=original.clone();
                assert!(winter.draw(p,0x86,g,&mut tile));assert_eq!(tile.palette[0],snow_back[0]);
                if i>=8 {
                    assert_eq!(tile.indices,original.indices);assert_eq!(tile.palette[1],snow_back[1]);
                    assert_eq!(&tile.palette[2..],&original.palette[2..]);
                    let mut no=original.clone();assert!(!dry.draw(p,0x86,g,&mut no));assert_eq!(no.indices,original.indices);assert_eq!(no.palette,original.palette);
                    assert!(!city.draw(p,0x8e,CITY[i],&mut no));
                }
                let mut bad=original.clone();bad.indices[0]^=1;assert!(!winter.draw(p,0x86,g,&mut bad));
            }
        }
    }
    #[test]
    fn minneapolis_snow_bench_replaces_only_native_warm_upper_background() {
        for (light,legacy) in [(Light::Day,[222,255,222]),(Light::Night,[123,115,198])] {
            let winter=Benches{style:Style::City,block:0x8e,light,snow:true};
            let dry=Benches{style:Style::City,block:0x8e,light,snow:false};
            let mut count=0;
            for (i,&g) in CITY.iter().enumerate() {
                let p=[(i%4)as i32,(i/4)as i32];let mut original=raw(i);
                original.palette[0]=legacy;
                let mut snow=original.clone();let mut clear=original.clone();
                assert_eq!(winter.draw(p,0x8e,g,&mut snow),i<8);
                assert_eq!(dry.draw(p,0x8e,g,&mut clear),i<8);
                assert_eq!(snow.indices,clear.indices);
                if i<8 {
                    assert_eq!(clear.palette[0],legacy);
                    assert_eq!(snow.palette[0],light.illuminate([[213,228,239];4])[0]);
                    count+=snow.indices.iter().filter(|&&x|x==0).count();
                } else {
                    assert_eq!(snow.palette,original.palette);assert_eq!(snow.indices,original.indices);
                }
            }
            assert_eq!(count,206);
        }
    }
    #[test]
    fn whole_native_bench_guards_passable_quarters_and_keeps_local_ground() {
        for (style, ids) in [(Style::City, CITY), (Style::Fair, FAIR)] {
            let mut tiles = vec![raw(0); 256];
            for (i, &g) in ids.iter().enumerate() {
                tiles[g as usize] = raw(i);
            }
            assert!(authenticated(&ids, &tiles, &ids));
            let paint = Benches {
                style,
                block: 0x86,
                light: Light::Day,
                snow: false,
            };
            for (i, &g) in ids.iter().enumerate() {
                let mut tile = raw(i);
                let old = tile.clone();
                let p = [(i % 4) as i32, (i / 4) as i32];
                assert_eq!(paint.draw(p, 0x86, g, &mut tile), i < 8);
                assert_eq!(tile.palette[0], old.palette[0]);
                if i >= 8 {
                    assert_eq!(tile.indices, old.indices);
                } else {
                    assert_ne!(tile.indices, old.indices);
                }
                let mut priority = old.clone();
                priority.priority_from_row = Some(2);
                assert!(!paint.draw(p, 0x86, g, &mut priority));
            }
            tiles[ids[1] as usize].indices[0] ^= 1;
            assert!(!authenticated(&ids, &tiles, &ids));
        }
        assert_ne!(pixel(Style::City, 2, 15), pixel(Style::Fair, 2, 15));
    }
}
