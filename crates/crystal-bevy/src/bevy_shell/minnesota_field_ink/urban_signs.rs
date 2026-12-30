//! Original crafted sign boards on the exact repeated Minnesota native
//! 16x16 sign drawings. No event, tile ID, collision, or foreground mask
//! changes. Raw 2bpp signatures reject reused glyph slots on other art.
use super::super::tileset_collision_tokens;
use super::landscape::Light;
use super::world_art_south::Art;
use super::{BattleTransitionTile, Color, Palette, ResolvedRenderSource};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    Timber,
    Bluff(Color),
    Enamel,
    Civic,
    Fair,
}

const JOHTO_GLYPHS: [u8; 4] = [0x4e, 0x4f, 0x5e, 0x5f];
const JOHTO_HASHES: [u64; 4] = [
    0xa756d221e8aeaf73,
    0xa1ae86dc5d1bab47,
    0x97b607e9359b9e2d,
    0x48e7441b45ccf55,
];
const KANTO_GLYPHS: [u8; 4] = [0x46, 0x47, 0x56, 0x57];
const KANTO_HASHES: [u64; 4] = [
    0x61c683eee9efedcd,
    0x8de2f8fe05d2d299,
    0xbe7ec07d412f1cd9,
    0x9e4b32749dd870d3,
];
const TIMBER: [&[u8; 16]; 16] = [
    b"0000000000000000",
    b"0003333333333000",
    b"0031111111111300",
    b"0322222222222230",
    b"0321111111111230",
    b"0321313131331230",
    b"0321111111111230",
    b"0321331213131230",
    b"0321111111111230",
    b"0322222222222230",
    b"0033333333333300",
    b"0003223003223000",
    b"0003213003213000",
    b"0023333003333200",
    b"0002220000222000",
    b"0000000000000000",
];
// A pale pine and two lines of lettering on the dark trail board.
const BLUFF: [&[u8; 16]; 16] = [
    b"0000000000000000",
    b"0033333333333300",
    b"0311111111111130",
    b"0322222222222230",
    b"0322212222222230",
    b"0322111221111230",
    b"0322111222222230",
    b"0321111121121230",
    b"0322212222222230",
    b"0322222222222230",
    b"0033333333333300",
    b"0003230000323000",
    b"0003130000313000",
    b"0003230000323000",
    b"0023332002333200",
    b"0000000000000000",
];
const ENAMEL: [&[u8; 16]; 16] = [
    b"0000000000000000",
    b"0003333333333000",
    b"0031111111111300",
    b"0322222222222230",
    b"0321111111111230",
    b"0321331313131230",
    b"0321111111111230",
    b"0321313131331230",
    b"0321111111111230",
    b"0322222222222230",
    b"0033333333333300",
    b"0000323003230000",
    b"0000313003130000",
    b"0022333223332200",
    b"0002220002220000",
    b"0000000000000000",
];
// A civic information board has a slim enamel enclosure on a single
// pedestal; a fair sign instead uses a broad awning and two wooden legs.
const CIVIC: [&[u8; 16]; 16] = [
    b"0000000000000000",
    b"0033333333333300",
    b"0322222222222230",
    b"0311111111111130",
    b"0313331111311130",
    b"0313131111111130",
    b"0313331133331130",
    b"0311111111111130",
    b"0311313133131130",
    b"0322222222222230",
    b"0033333333333300",
    b"0000003213000000",
    b"0000003213000000",
    b"0000033333300000",
    b"0000022222200000",
    b"0000000000000000",
];
const FAIR: [&[u8; 16]; 16] = [
    b"0000000000000000",
    b"0003333333333000",
    b"0031121121121300",
    b"0311221221221130",
    b"0333333333333330",
    b"0031111111111300",
    b"0031333131331300",
    b"0031111111111300",
    b"0031311331311300",
    b"0031111111111300",
    b"0033333333333300",
    b"0003200000230000",
    b"0003200000230000",
    b"0003320002330000",
    b"0002220002220000",
    b"0000000000000000",
];
fn contextual(style: Style, bank: &str) -> Style {
    if style != Style::Timber {
        return style;
    }
    match bank {
        "mn_minneapolis_city" | "mn_duluth_expanded" => Style::Civic,
        "mn_state_fair_native" => Style::Fair,
        _ => Style::Timber,
    }
}
fn fingerprint(inks: &[u8; 64]) -> u64 {
    inks.iter().fold(0xcbf29ce484222325u64, |v, &n| {
        (v ^ u64::from(n)).wrapping_mul(0x100000001b3)
    })
}
fn authentic(glyphs: &[u8; 16], tiles: &[BattleTransitionTile], quad: usize) -> Option<Style> {
    let i = [0, 2, 8, 10][quad];
    let found = [glyphs[i], glyphs[i + 1], glyphs[i + 4], glyphs[i + 5]];
    for (style, ids, hashes) in [
        (Style::Timber, JOHTO_GLYPHS, JOHTO_HASHES),
        (Style::Enamel, KANTO_GLYPHS, KANTO_HASHES),
    ] {
        if found == ids
            && found.iter().zip(hashes).all(|(&g, hash)| {
                tiles.get(usize::from(g)).is_some_and(|tile| {
                    fingerprint(&tile.indices) == hash && tile.priority_from_row.is_none()
                })
            })
        {
            return Some(style);
        }
    }
    None
}
fn palette(style: Style, light: Light, snow: bool, ground: Color) -> Palette {
    let colors = match (style, snow) {
        (Style::Bluff(cap), false) => [cap, [255, 237, 185], [146, 81, 47], [66, 43, 49]],
        (Style::Bluff(cap), true) => [cap, [245, 250, 251], [124, 83, 65], [48, 42, 55]],
        (Style::Timber, false) => [[0; 3], [229, 198, 132], [114, 78, 45], [42, 38, 36]],
        (Style::Timber, true) => [[0; 3], [220, 232, 228], [121, 93, 70], [40, 48, 55]],
        (Style::Civic, false) => [[0; 3], [239, 232, 200], [62, 125, 135], [36, 53, 69]],
        (Style::Civic, true) => [[0; 3], [230, 241, 238], [82, 131, 144], [33, 52, 70]],
        (Style::Fair, false) => [[0; 3], [252, 218, 144], [182, 80, 65], [66, 50, 53]],
        (Style::Fair, true) => [[0; 3], [234, 239, 229], [175, 87, 77], [61, 56, 67]],
        (Style::Enamel, false) => [[0; 3], [229, 219, 170], [67, 116, 120], [31, 53, 69]],
        (Style::Enamel, true) => [[0; 3], [224, 238, 237], [83, 127, 142], [30, 51, 75]],
    };
    let mut lit = light.illuminate(colors);
    if !matches!(style, Style::Bluff(_)) {
        lit[0] = backing(ground, light, snow);
    }
    lit
}

// The complete native sign painter preserves its underlay in warm weather,
// but the green day/morn and violet night references describe the bare
// summer tile, not snow. These three exact reference pigments are the
// observed legacy background; already weathered or specialty underlays
// (stone, paving, monument grounds) retain their own original inks.
pub(super) fn backing(ground:Color,light:Light,snow:bool)->Color {
    if snow && matches!(ground,[222,255,222]|[231,255,132]|[123,115,198]) {
        light.illuminate([[213,228,239];4])[0]
    } else {ground}
}

fn sign_ink(rows:&[&[u8;16];16], x:usize,y:usize,snow:bool)->u8 {
    // A slight fresh powder crown fits within the empty first row of the
    // existing full 16px board. Preserve the dark original roof rim below
    // it, all lettering, side edges and both legs/pedestal.
    if snow && y==0 && x>0 && x<15 && rows[1][x]==b'3'
        && rows[1][x-1]==b'3' && rows[1][x+1]==b'3' {
        return 1;
    }
    rows[y][x]-b'0'
}

pub(super) struct Signs {
    blocks: Vec<[Option<Style>; 4]>,
    light: Light,
    snow: bool,
}
impl Signs {
    pub(super) fn new(
        source: &ResolvedRenderSource<'_>,
        tiles: &[BattleTransitionTile],
        layout: &[u8],
        snow: bool,
        south: Option<&Art<'_>>,
    ) -> Option<Self> {
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let bank = source.tileset.tileset_id.as_str();
        // The exact 2603 city/route source is verified again by glyph
        // fingerprint and blocked square; unknown banks remain unpainted.
        if !matches!(
            bank,
            "mn_winter_bemidji"
                | "mn_boundary_safari"
                | "mn_outdoor_johto_stairs"
                | "mn_detroit_lakes_glacier_rail"
                | "mn_duluth_expanded"
                | "mn_marais_shore"
                | "mn_winter_grand_rapids"
                | "mn_international_falls"
                | "mn_headwaters"
                | "johto"
                | "mn_minneapolis_city"
                | "johto_modern"
                | "mn_outdoor_modern_stairs_glacier_rail"
                | "mn_state_fair_native"
                | "johto_glacier_rail"
                | "kanto_glacier_rail"
        ) {
            return None;
        }
        let blocks = layout
            .as_chunks::<16>()
            .0
            .iter()
            .enumerate()
            .map(|(b, glyphs)| {
                let roles = tileset_collision_tokens(source.tileset, b as u16);
                std::array::from_fn(|q| {
                    if !roles
                        .as_ref()
                        .and_then(|r| r.get(q))
                        .is_some_and(|r| r == "WALL")
                    {
                        return None;
                    }
                    let style = authentic(glyphs, tiles, q)?;
                    if style == Style::Timber
                        && let Some(cap) = south.and_then(|art| art.bluff_sign_ground(b as u16))
                    {
                        return Some(Style::Bluff(cap));
                    }
                    Some(contextual(style, bank))
                })
            })
            .collect::<Vec<_>>();
        blocks
            .iter()
            .any(|b| b.iter().any(Option::is_some))
            .then_some(Self {
                blocks,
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
        let sx = p[0].rem_euclid(4) as usize;
        let sy = p[1].rem_euclid(4) as usize;
        let q = sy / 2 * 2 + sx / 2;
        let Some(style) = self.blocks.get(block as usize).and_then(|s| s[q]) else {
            return false;
        };
        let dx = sx % 2;
        let dy = sy % 2;
        let i = dy * 2 + dx;
        let (ids, hashes, rows) = match style {
            Style::Timber => (JOHTO_GLYPHS, JOHTO_HASHES, &TIMBER),
            Style::Bluff(_) => (JOHTO_GLYPHS, JOHTO_HASHES, &BLUFF),
            Style::Enamel => (KANTO_GLYPHS, KANTO_HASHES, &ENAMEL),
            Style::Civic => (JOHTO_GLYPHS, JOHTO_HASHES, &CIVIC),
            Style::Fair => (JOHTO_GLYPHS, JOHTO_HASHES, &FAIR),
        };
        if glyph != ids[i]
            || fingerprint(&frame.indices) != hashes[i]
            || frame.priority_from_row.is_some()
        {
            return false;
        }
        frame.palette = palette(style, self.light, self.snow, frame.palette[0]);
        frame.indices = std::array::from_fn(|n| sign_ink(rows,dx * 8 + n % 8,dy * 8 + n / 8,self.snow));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_city_sign_family_has_contextual_silhouettes() {
        assert_eq!(
            contextual(Style::Timber, "mn_minneapolis_city"),
            Style::Civic
        );
        assert_eq!(
            contextual(Style::Timber, "mn_state_fair_native"),
            Style::Fair
        );
        assert_eq!(contextual(Style::Timber, "mn_headwaters"), Style::Timber);
        assert_eq!(
            contextual(Style::Enamel, "mn_minneapolis_city"),
            Style::Enamel
        );
        assert_ne!(CIVIC, TIMBER);
        assert_ne!(FAIR, CIVIC);
        assert_ne!(FAIR, TIMBER);
    }
    #[test]
    fn native_winter_boards_keep_lettering_and_coat_only_exact_legacy_ground() {
        for (style, rows) in [
            (Style::Timber, &TIMBER),
            (Style::Bluff([230, 240, 246]), &BLUFF),
            (Style::Enamel, &ENAMEL),
            (Style::Civic, &CIVIC),
            (Style::Fair, &FAIR),
        ] {
            let mut cap=0;
            for y in 0..16 {for x in 0..16 {
                let old=sign_ink(rows,x,y,false);
                assert_eq!(old,rows[y][x]-b'0');
                let winter=sign_ink(rows,x,y,true);
                if winter!=old {assert_eq!((y,old,winter),(0,0,1));cap+=1;}
            }}
            assert!(cap>=8 && cap<=12,"{style:?} powder length {cap}");
        }
        for ground in [[222,255,222],[231,255,132],[123,115,198]] {
            assert_eq!(backing(ground,Light::Day,false),ground);
            assert_eq!(backing(ground,Light::Day,true),[213,228,239]);
        }
        for ground in [[213,228,239],[192,199,197],[90,140,132]] {
            assert_eq!(backing(ground,Light::Day,true),ground);
        }
        assert_eq!(backing([123,115,198],Light::Night,true),Light::Night.illuminate([[213,228,239];4])[0]);
    }
    const RAW_JOHTO: [&str; 16] = [
        "0000000000000000",
        "0233333333333320",
        "2000000000000002",
        "3033333333333303",
        "3031111111111303",
        "3030220200020303",
        "3030020202020303",
        "3030000000000303",
        "3032222222222303",
        "3032222222222303",
        "3130000000000313",
        "3133333333333313",
        "3130000000000313",
        "3132222222222313",
        "2322222222222232",
        "0000000000000000",
    ];
    const RAW_KANTO: [&str; 16] = [
        "0000000000000000",
        "0033330000333300",
        "0333333333333330",
        "3222222222222223",
        "3000000000000003",
        "3002002022022003",
        "3002202022020003",
        "3000000000000003",
        "3002202000202003",
        "3002202020202003",
        "3000000000000003",
        "0333333333333330",
        "0031130000311300",
        "2230032222300322",
        "2223322222233222",
        "0000000000000000",
    ];
    fn raw(rows: &[&str; 16], i: usize) -> BattleTransitionTile {
        let (x, y) = (i % 2 * 8, i / 2 * 8);
        BattleTransitionTile {
            priority_from_row: None,
            indices: std::array::from_fn(|k| rows[y + k / 8].as_bytes()[x + k % 8] - b'0'),
            palette: [[237, 227, 192], [172, 163, 143], [97, 97, 80], [30, 29, 28]],
        }
    }
    #[test]
    fn native_signs_authenticate_complete_drawings_preserve_ground_and_reject_priority() {
        for (style, ids, rows, at) in [
            (Style::Timber, JOHTO_GLYPHS, &RAW_JOHTO, 0),
            (Style::Enamel, KANTO_GLYPHS, &RAW_KANTO, 3),
        ] {
            let mut layout = [0u8; 16];
            let j = [0, 2, 8, 10][at];
            for (k, slot) in [j, j + 1, j + 4, j + 5].into_iter().enumerate() {
                layout[slot] = ids[k];
            }
            let mut tiles = vec![raw(rows, 0); 256];
            for (i, &glyph) in ids.iter().enumerate() {
                tiles[glyph as usize] = raw(rows, i);
            }
            assert_eq!(authentic(&layout, &tiles, at), Some(style));
            tiles[ids[2] as usize].indices[15] ^= 1;
            assert!(authentic(&layout, &tiles, at).is_none());
            let mut blocks = vec![[None; 4]; 2];
            blocks[1][at] = Some(style);
            let signs = Signs {
                blocks,
                light: Light::Day,
                snow: false,
            };
            for (i, &g) in ids.iter().enumerate() {
                let p = [(at % 2 * 2 + i % 2) as i32, (at / 2 * 2 + i / 2) as i32];
                let mut tile = raw(rows, i);
                let old = tile.clone();
                assert!(signs.draw(p, 1, g, &mut tile));
                assert_eq!(tile.palette[0], old.palette[0]);
                assert_ne!(tile.indices, old.indices);
                assert_eq!(tile.priority_from_row, None);
                for q in tile.indices {
                    assert!(q <= 3);
                }
                let mut clipped = old.clone();
                clipped.priority_from_row = Some(2);
                assert!(!signs.draw(p, 1, g, &mut clipped));
                assert!(!signs.draw(p, 1, g ^ 1, &mut old.clone()));
            }
        }
    }
    #[test]
    fn winona_relocated_board_keeps_seasonal_ink_only_on_verge_quadrant() {
        let layout = [0x4e,0x4f,5,5,0x5e,0x5f,5,5,5,5,5,5,5,5,5,5];
        let mut tiles = vec![raw(&RAW_JOHTO, 0); 256];
        for (i, &glyph) in JOHTO_GLYPHS.iter().enumerate() {
            tiles[glyph as usize] = raw(&RAW_JOHTO, i);
        }
        let roles = std::array::from_fn(|q| authentic(&layout, &tiles, q));
        assert_eq!(roles, [Some(Style::Timber), None, None, None]);
        for snow in [false, true] {
            let mut blocks = vec![[None; 4]; 0xc1];
            blocks[0xc0] = roles;
            blocks[0xa4] = roles;
            let signs = Signs { blocks, light: Light::Day, snow };
            for y in 0..4 {
                for x in 0..4 {
                    let inside = x < 2 && y < 2;
                    let mut tile = raw(&RAW_JOHTO, y % 2 * 2 + x % 2);
                    tile.palette[0] = [222,255,222];
                    let old = tile.clone();
                    assert_eq!(signs.draw([x as i32, y as i32], 0xc0, layout[y * 4 + x], &mut tile), inside);
                    let mut detroit = old.clone();
                    assert_eq!(signs.draw([x as i32, y as i32], 0xa4, layout[y * 4 + x], &mut detroit), inside);
                    assert_eq!(detroit.indices, tile.indices);
                    assert_eq!(detroit.palette, tile.palette);
                    if inside {
                        assert_eq!(tile.palette[0], if snow { [213,228,239] } else { old.palette[0] });
                    } else {
                        assert_eq!(tile.indices, old.indices);
                        assert_eq!(tile.palette, old.palette);
                    }
                }
            }
        }
    }
}
