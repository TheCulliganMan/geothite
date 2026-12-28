//! Canadian Shield rock faces on the actual Boundary Waters preserve.
//! The dry WALL faces retain every water/mantle/outline pixel; only existing
//! interior stone ink gains local weathering. No water edge, cut tree,
//! priority layer, encounters, snow or map collision may enter.
use super::super::tileset_collision_tokens;
use super::{
    BattleTransitionTile, Ground, ResolvedRenderSource,
    landscape::Light,
    northern_floor::{contour, hash},
    world_art_south::chart_origin,
};
const SOURCE: [(u8, &[u8; 64]); 9] = [
    (
        0x2b,
        b"1212121221212132121233322123031112300310233001021300003133100123",
    ),
    (
        0x2c,
        b"2223332233200023100000100101010120101212111121211111121212111111",
    ),
    (
        0x2d,
        b"1212121233212121033312122323312122313212232313312331313233131323",
    ),
    (
        0x3b,
        b"3311233333223221033322303030331103000310310001013100023031102223",
    ),
    (
        0x3c,
        b"1110101112010112101011111101111121111212111121211111121212111111",
    ),
    (
        0x3d,
        b"3131323323132323233132332333133222323232232323322332323333232323",
    ),
    (
        0x4b,
        b"3222010333211020331102212301121223122120123212121123322211122333",
    ),
    (
        0x4c,
        b"2321112001333200012232001223231121223211123233122323333233311223",
    ),
    (
        0x4d,
        b"3131313303032323103132332123133202123232212133222223322233322220",
    ),
];
fn source(g: u8) -> Option<&'static [u8; 64]> {
    SOURCE.iter().find(|(id, _)| *id == g).map(|(_, s)| *s)
}
fn exact(g: u8, t: &BattleTransitionTile) -> bool {
    source(g).is_some_and(|s| t.indices.iter().zip(s.iter()).all(|(&a, &b)| a == b - b'0'))
}
fn wall_face(role: &str, g: u8) -> bool {
    role == "WALL" && source(g).is_some()
}
fn weather(g: u8, gx: i32, gy: i32) -> Option<[u8; 64]> {
    let s = source(g)?;
    Some(std::array::from_fn(|i| {
        let original = s[i] - b'0';
        // Do not alter the exposed pale or dark outline, nor stone at the
        // wet contact boundary. Thin veins continue across adjoining tiles.
        if !matches!(original, 1 | 2) {
            return original;
        }
        let u = i % 8;
        let v = i / 8;
        if (u == 0 || v == 0 || u == 7 || v == 7) && hash(gx + i as i32, gy) % 3 != 0 {
            return original;
        }
        if u > 0
            && u < 7
            && v > 0
            && v < 7
            && [i - 1, i + 1, i - 8, i + 8]
                .into_iter()
                .any(|j| s[j] == b'0' || s[j] == b'3')
        {
            return original;
        }
        let x = gx * 8 + u as i32;
        let y = gy * 8 + v as i32;
        let weather = contour(x, y, 24, 19, 813);
        let joint =
            (x + y.div_euclid(2) + (contour(x, y, 61, 37, 1094) as i32 - 128) / 25).rem_euclid(31);
        let n = hash(x, y);
        if (joint <= 2 && n % 7 > 1) || (weather < 69 && n % 5 < 3) {
            2
        } else if (joint == 4 && n % 5 > 1) || (weather > 173 && n % 5 < 3) {
            1
        } else if n % 37 == 0 {
            if n % 2 == 0 { 1 } else { 2 }
        } else {
            original
        }
    }))
}
// Quiet warm granite and ferric-weathered seams. The original bright
// rim and dark fissure palette entries stay exact; only occupied body-stone
// pigments vary with a continuous exposure field across map boundaries.
fn body_pigment(g: u8, x: i32, y: i32, light: Light) -> [[u8; 3]; 2] {
    let d = (contour(x * 8, y * 8, 65, 43, 391) as i16 - 128) / 14;
    let tint = |c: [u8; 3], a: i16| {
        std::array::from_fn(|i| {
            (i16::from(c[i]) + if i == 1 { a } else { a / 2 }).clamp(0, 255) as u8
        })
    };
    match light {
        Light::Night => [tint([106, 82, 126], d / 2), tint([71, 47, 65], d / 2)],
        _ => {
            let a = tint([207, 166, 109], d);
            let b = tint(
                if g == 0x3c {
                    [187, 139, 89]
                } else {
                    [157, 114, 85]
                },
                d,
            );
            let lit = light.illuminate([[0; 3], a, b, [0; 3]]);
            [lit[1], lit[2]]
        }
    }
}
pub(super) struct Art<'a> {
    blocks: &'a [u16],
    layout: &'a [u8],
    walls: Vec<[bool; 4]>,
    w: i32,
    h: i32,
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
            || !map.starts_with("MnBoundarySafariC")
            || source.tileset.tileset_id != "mn_boundary_safari"
            || source.map.attributes.environment.as_deref() != Some("ROUTE")
            || !SOURCE
                .iter()
                .all(|(g, _)| native.get(usize::from(*g)).is_some_and(|t| exact(*g, t)))
        {
            return None;
        }
        let walls = layout
            .chunks_exact(16)
            .enumerate()
            .map(|(b, g)| {
                let roles = tileset_collision_tokens(source.tileset, b as u16);
                std::array::from_fn(|q| {
                    let a = q / 2 * 8 + q % 2 * 2;
                    roles.and_then(|r| r.get(q)).is_some_and(|role| {
                        [a, a + 1, a + 4, a + 5]
                            .into_iter()
                            .any(|i| wall_face(role, g[i]))
                    })
                })
            })
            .collect::<Vec<_>>();
        if walls.iter().all(|v| !v.contains(&true)) {
            return None;
        }
        Some(Self {
            blocks: &source.map.blocks,
            layout,
            walls,
            w: i32::from(source.map.attributes.width),
            h: i32::from(source.map.attributes.height),
            chart: chart_origin(map),
            light: Light::for_time(&source.art_key.time_of_day)?,
        })
    }
    pub(super) fn draw(
        &self,
        [x, y]: [i32; 2],
        b: u16,
        g: u8,
        t: &mut BattleTransitionTile,
    ) -> bool {
        let (a, z) = (x.div_euclid(4), y.div_euclid(4));
        let i = (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize;
        let q = (y.rem_euclid(4) / 2 * 2 + x.rem_euclid(4) / 2) as usize;
        if a < 0
            || z < 0
            || a >= self.w
            || z >= self.h
            || self.blocks.get((z * self.w + a) as usize) != Some(&b)
            || self.layout.get(usize::from(b) * 16 + i) != Some(&g)
            || !self.walls.get(usize::from(b)).is_some_and(|v| v[q])
            || t.priority_from_row.is_some()
            || !exact(g, t)
        {
            return false;
        }
        let Some(out) = weather(g, x + self.chart[0], y + self.chart[1]) else {
            return false;
        };
        t.indices = out;
        t.palette[1..3].copy_from_slice(&body_pigment(
            g,
            x + self.chart[0],
            y + self.chart[1],
            self.light,
        ));
        true
    }
}
#[cfg(test)]
pub(super) fn proof(
    map: &str,
    g: u8,
    x: i32,
    y: i32,
    time: &str,
) -> Option<([u8; 64], [u8; 64], [[u8; 3]; 2])> {
    let c = chart_origin(map);
    let s = source(g)?;
    Some((
        s.map(|v| v - b'0'),
        weather(g, x + c[0], y + c[1])?,
        body_pigment(g, x + c[0], y + c[1], Light::for_time(time)?),
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shield_veins_only_across_existing_stone_interior() {
        assert!(wall_face("WALL", 0x4c));
        assert!(!wall_face("WATER", 0x4c));
        assert!(!wall_face("FLOOR", 0x4c));
        assert!(!wall_face("WALL", 0x14));
        let mut changed = 0;
        for (g, s) in SOURCE {
            for y in 0..16 {
                for x in 0..16 {
                    let out = weather(g, x, y).unwrap();
                    for (&a, &b) in out.iter().zip(s.iter()) {
                        let before = b - b'0';
                        assert_eq!(a == 0, before == 0);
                        assert_eq!(a == 3, before == 3);
                        changed += usize::from(a != before);
                    }
                }
            }
        }
        assert!(changed > 300);
    }
}
