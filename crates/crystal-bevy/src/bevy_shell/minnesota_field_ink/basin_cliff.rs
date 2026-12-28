//! Existing Boundary pump walls, not their machines, water, or deck.
//! These two private banks share six original basalt donors. Their exact
//! native block recipes and original clock pigments authenticate each cell.
use super::super::tileset_collision_tokens;
use super::{
    BattleTransitionTile, ResolvedRenderSource,
    northern_floor::{contour, hash},
};
const RAW: [&[u8; 64]; 6] = [
    b"3333333332222233211111232111112321112223211122232111222321112223",
    b"3333333333333333333333333333333332222233211111232111112321112223",
    b"2111222322222223223222232232222322322223322233333222333333333333",
    b"2111222321112223213122232131222322322223322233333222333333333333",
    b"2112223321111113222222232222222321122233211222332112223321122233",
    b"2112333322223333222233332222333322223333333333333333333333333333",
];
const SIDE: [u8; 16] = [0, 1, 0, 1, 2, 3, 2, 3, 1, 0, 1, 0, 3, 2, 3, 2];
const FACE: [u8; 16] = [0, 1, 0, 1, 2, 3, 2, 3, 4, 4, 4, 4, 5, 5, 5, 5];
#[derive(Clone, Copy)]
struct Wall {
    start: u8,
    side: u16,
    face: u16,
    original: [[u8; 3]; 3],
    seed: i32,
}
fn wall(map: &str, bank: &str) -> Option<Wall> {
    Some(match (map, bank) {
        ("MnBoundaryCrossing", "mn_boundary_crossing") => Wall {
            start: 0xe1,
            side: 0x31,
            face: 0x32,
            original: [[115, 140, 173], [66, 82, 132], [24, 33, 74]],
            seed: 863,
        },
        ("MnBoundaryLanding", "mn_boundary_landing") => Wall {
            start: 0xac,
            side: 0x28,
            face: 0x29,
            original: [[115, 107, 148], [74, 66, 99], [33, 33, 66]],
            seed: 333,
        },
        _ => return None,
    })
}
fn exact(v: usize, t: &BattleTransitionTile, w: Wall) -> bool {
    t.priority_from_row.is_none()
        && t.palette[1..] == w.original
        && t.indices
            .iter()
            .zip(RAW[v].iter())
            .all(|(&a, &b)| a == b - b'0')
}
fn recipe(w: Wall, b: u16, layout: &[u8]) -> bool {
    let expected = if b == w.side {
        SIDE
    } else if b == w.face {
        FACE
    } else {
        return false;
    };
    layout
        .get(usize::from(b) * 16..(usize::from(b) + 1) * 16)
        .is_some_and(|g| g.iter().copied().eq(expected.map(|v| v + w.start)))
}
fn material(w: Wall, v: usize, x: i32, y: i32) -> ([u8; 64], [[u8; 3]; 2]) {
    let raw = RAW[v].map(|b| b - b'0');
    let local = contour(x * 8 + 4, y * 8 + 4, 43, 33, w.seed) as i16 - 128;
    // The recessed face and the head waters use related, distinct slate
    // hues. Large continuous strata replace the tiny repeated stock bands.
    let minerals: [[u8; 3]; 2] = if w.start == 0xe1 {
        [[118, 142, 153], [65, 85, 110]]
    } else {
        [[132, 125, 139], [80, 77, 99]]
    };
    let palette = std::array::from_fn(|i| {
        std::array::from_fn(|k| {
            let gain = if i == 0 { local / 5 } else { local / 7 };
            (i16::from(minerals[i][k]) + gain).clamp(0, 255) as u8
        })
    });
    let art = std::array::from_fn(|i| {
        let old = raw[i];
        if !matches!(old, 1 | 2) {
            return old;
        }
        let u = i % 8;
        let v = i / 8;
        // The original dark gaps and pale outlines remain exact so the
        // visibly blocked wall connects to every untouched shore fixture.
        let px = x * 8 + u as i32;
        let py = y * 8 + v as i32;
        let fold =
            (py * 2 + px.div_euclid(3) + (contour(px, py, 29, 37, w.seed + 7) as i32 - 128) / 9)
                .rem_euclid(23);
        let n = hash(px + w.seed, py - w.seed);
        if (fold <= 3 && n % 7 > 1) || (old == 1 && fold >= 18 && n % 5 < 3) {
            2
        } else if fold == 5 || fold == 6 || (old == 2 && n % 17 == 0) {
            1
        } else {
            old
        }
    });
    (art, palette)
}
pub(super) struct Art<'a> {
    wall: Wall,
    blocks: &'a [u16],
    layout: &'a [u8],
    width: i32,
    height: i32,
}
impl<'a> Art<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &'a [u8],
        tiles: &[BattleTransitionTile],
    ) -> Option<Self> {
        let w = wall(&source.map.map_name, &source.tileset.tileset_id)?;
        if source.art_key.time_of_day == "dark"
            || !(0..6).all(|i| {
                tiles
                    .get(usize::from(w.start) + i)
                    .is_some_and(|t| exact(i, t, w))
            })
            || ![w.side, w.face].into_iter().all(|b| {
                recipe(w, b, layout)
                    && tileset_collision_tokens(source.tileset, b)
                        .is_some_and(|r| r.iter().map(String::as_str).eq(["WALL"; 4]))
            })
        {
            return None;
        }
        Some(Self {
            wall: w,
            blocks: &source.map.blocks,
            layout,
            width: i32::from(source.map.attributes.width),
            height: i32::from(source.map.attributes.height),
        })
    }
    pub(super) fn draw(
        &self,
        [x, y]: [i32; 2],
        block: u16,
        g: u8,
        t: &mut BattleTransitionTile,
    ) -> bool {
        let (bx, by) = (x.div_euclid(4), y.div_euclid(4));
        let w = self.wall;
        if bx < 0
            || by < 0
            || bx >= self.width
            || by >= self.height
            || self.blocks.get((by * self.width + bx) as usize) != Some(&block)
            || !matches!(block,b if b==w.side||b==w.face)
            || self
                .layout
                .get(usize::from(block) * 16 + (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize)
                != Some(&g)
            || !(w.start..w.start + 6).contains(&g)
        {
            return false;
        }
        let v = usize::from(g - w.start);
        if !exact(v, t, w) {
            return false;
        }
        let (indices, palette) = material(w, v, x, y);
        t.indices = indices;
        t.palette[1..3].copy_from_slice(&palette);
        true
    }
}
#[cfg(test)]
pub(super) fn proof(map: &str, g: u8, x: i32, y: i32) -> Option<([u8; 64], [[u8; 3]; 2])> {
    let bank = if map == "MnBoundaryCrossing" {
        "mn_boundary_crossing"
    } else {
        "mn_boundary_landing"
    };
    let w = wall(map, bank)?;
    (w.start..w.start + 6)
        .contains(&g)
        .then(|| material(w, usize::from(g - w.start), x, y))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slate_strata_preserve_outline_and_vary_native_donors() {
        let w = wall("MnBoundaryCrossing", "mn_boundary_crossing").unwrap();
        assert!(wall("MnBoundaryCrossing", "mn_boundary_landing").is_none());
        let mut distinct = std::collections::BTreeSet::new();
        let mut changed = 0;
        for v in 0..6 {
            for y in 0..12 {
                for x in 0..12 {
                    let (a, p) = material(w, v, x, y);
                    for (i, b) in a.into_iter().enumerate() {
                        let old = RAW[v][i] - b'0';
                        assert_eq!(b == 3, old == 3);
                        assert_eq!(b == 0, old == 0);
                        changed += usize::from(b != old);
                    }
                    distinct.insert(p);
                }
            }
        }
        assert!(changed > 1000 && distinct.len() > 15);
    }
}
