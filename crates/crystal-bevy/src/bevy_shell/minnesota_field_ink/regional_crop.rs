//! Standing golden crop rows remain visibly separate from lawn, bare stubble,
//! and compact trail. The private crop source is authenticated in both packed
//! glyphs; its original priority and transparent blade shape remain intact.
use super::super::tileset_collision_tokens;
use super::{
    BattleTransitionTile, Ground, Palette, ResolvedRenderSource,
    landscape::Light,
    northern_floor::{contour, hash},
    world_art_south::chart_origin,
};
const GAP: &[u8; 64] = b"1010100001210101101020100001010010101010010101210000101000010100";
const BLADE: &[u8; 64] = b"0000000002000200202020202112112002121200022122001122211001121100";
fn source(g: u8) -> Option<&'static [u8; 64]> {
    match g {
        0x35 => Some(GAP),
        0x5b => Some(BLADE),
        _ => None,
    }
}
fn exact(g: u8, t: &BattleTransitionTile) -> bool {
    source(g).is_some_and(|s| t.indices.iter().zip(s).all(|(&a, &b)| a == b - b'0'))
}
fn mask(g: u8, t: &BattleTransitionTile) -> bool {
    source(g).is_some_and(|s| {
        t.indices
            .iter()
            .zip(s)
            .all(|(&a, &b)| (a == 0) == (b == b'0'))
    })
}
fn crop_recipe(b: u16, g: &[u8], roles: &[String]) -> bool {
    matches!(b, 0x84 | 0xe6..=0xe8)
        && g.len() == 16
        && g.iter().all(|&v| source(v).is_some())
        && roles.iter().map(String::as_str).eq(["TALL_GRASS"; 4])
}
fn art(g: u8, x: i32, y: i32, edge: bool, light: Light) -> ([u8; 64], Palette) {
    // Subtle rolling south-facing grain bands, on world rather than tile
    // coordinates; the dry headland has short, weathered seed tips.
    let band = contour(x * 8 + y * 2, y * 8, 62, 29, 901);
    let row = contour(x * 8, y * 8, 22, 7, 607);
    let d = (band as i16 - 128) / 12;
    let vary = |c: [u8; 3], a: i16| {
        std::array::from_fn(|k| {
            (i16::from(c[k])
                + if k == 0 {
                    a
                } else if k == 1 {
                    a * 2
                } else {
                    a / 2
                })
            .clamp(0, 255) as u8
        })
    };
    let p = light.illuminate([
        vary([253, 227, 130], d + if edge { 3 } else { 0 }),
        vary([234, 177, 62], d / 2),
        vary([153, 95, 36], d / 2),
        vary([251, 215, 113], d + if edge { 5 } else { 0 }),
    ]);
    let phase = hash(x + 851, y - 167);
    let s = source(g).expect("standing crop only");
    let indices = std::array::from_fn(|i| {
        let ink = s[i] - b'0';
        if ink == 0 {
            return 0;
        }
        let u = i % 8;
        let v = i / 8;
        if g == 0x5b {
            if v < 5 && ink == 2 && (u + ((phase >> 7) % 5) as usize) % 4 == 0 && row > 96 {
                return 3;
            }
            if v >= 4 && ink == 1 && (u + ((phase >> 13) % 3) as usize) % 4 == 0 && band < 144 {
                return 2;
            }
            if v < 3 && ink == 2 && phase % 5 == 0 {
                return 1;
            }
        } else if ink == 1 && (phase as usize + u * 3 + v * 7) % 11 < 2 {
            return 3;
        }
        ink
    });
    (indices, p)
}
pub(super) struct Art<'a> {
    blocks: &'a [u16],
    layout: &'a [u8],
    w: i32,
    h: i32,
    eligible: Vec<bool>,
    chart: [i32; 2],
    light: Light,
}
impl<'a> Art<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &'a [u8],
        native: &[BattleTransitionTile],
        ground: Ground,
    ) -> Option<Self> {
        let map = &source.map.map_name;
        if ground != Ground::Green
            || source.tileset.tileset_id != "mn_prairie_headwaters"
            || !(map.starts_with("MnR16C") || map == "MnFieldMargin")
            || source.map.attributes.environment.as_deref() != Some("ROUTE")
            || ![0x35, 0x5b]
                .into_iter()
                .all(|g| native.get(usize::from(g)).is_some_and(|t| exact(g, t)))
        {
            return None;
        }
        let eligible = layout
            .chunks_exact(16)
            .enumerate()
            .map(|(b, g)| {
                tileset_collision_tokens(source.tileset, b as u16)
                    .is_some_and(|r| crop_recipe(b as u16, g, r))
            })
            .collect::<Vec<_>>();
        if !eligible.contains(&true) {
            return None;
        }
        Some(Self {
            blocks: &source.map.blocks,
            layout,
            w: i32::from(source.map.attributes.width),
            h: i32::from(source.map.attributes.height),
            eligible,
            chart: chart_origin(map),
            light: Light::for_time(&source.art_key.time_of_day)?,
        })
    }
    fn block(&self, x: i32, y: i32) -> Option<u16> {
        let (a, b) = (x.div_euclid(4), y.div_euclid(4));
        if a < 0 || b < 0 || a >= self.w || b >= self.h {
            return None;
        }
        self.blocks.get((b * self.w + a) as usize).copied()
    }
    fn standing(&self, x: i32, y: i32) -> bool {
        self.block(x, y)
            .is_some_and(|b| self.eligible.get(usize::from(b)) == Some(&true))
    }
    pub(super) fn draw(
        &self,
        [x, y]: [i32; 2],
        b: u16,
        g: u8,
        t: &mut BattleTransitionTile,
    ) -> bool {
        let sub = (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize;
        if self.block(x, y) != Some(b)
            || !self.standing(x, y)
            || self.layout.get(usize::from(b) * 16 + sub) != Some(&g)
            || !mask(g, t)
        {
            return false;
        }
        let edge = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
            .into_iter()
            .any(|(a, b)| !self.standing(a, b));
        let (indices, palette) = art(g, x + self.chart[0], y + self.chart[1], edge, self.light);
        // Same output applies to clipped and full frames: no new opaque
        // pixels; original sprite occlusion and collision remain authoritative.
        t.indices = indices;
        t.palette = palette;
        true
    }
}
#[cfg(test)]
pub(super) fn proof(map: &str, g: u8, x: i32, y: i32, time: &str) -> Option<([u8; 64], Palette)> {
    source(g)?;
    let c = chart_origin(map);
    Some(art(g, x + c[0], y + c[1], false, Light::for_time(time)?))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn standing_crop_keeps_every_source_hole_and_varies_with_contour() {
        assert!(crop_recipe(
            0x84,
            &[0x5b; 16],
            &[
                "TALL_GRASS".into(),
                "TALL_GRASS".into(),
                "TALL_GRASS".into(),
                "TALL_GRASS".into()
            ]
        ));
        assert!(!crop_recipe(
            0x83,
            &[0x35; 16],
            &[
                "FLOOR".into(),
                "FLOOR".into(),
                "FLOOR".into(),
                "FLOOR".into()
            ]
        ));
        let mut variants = std::collections::BTreeSet::new();
        for g in [0x35, 0x5b] {
            for y in 0..18 {
                for x in 0..18 {
                    let (i, p) = art(g, x, y, x == 0, Light::Day);
                    assert!(
                        i.iter()
                            .zip(source(g).unwrap())
                            .all(|(&a, &b)| (a == 0) == (b == b'0'))
                    );
                    assert!(p[0][0] > p[0][1] && p[1][0] > p[1][1] && p[2][0] > p[2][1]);
                    variants.insert((i, p));
                }
            }
        }
        assert!(variants.len() > 100);
    }
}
