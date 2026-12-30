//! Classic trail landmarks. A stone, coil or sapling borrows the surrounding
//! lawn or footpath as its paper so there is no rectangular patch at its foot.
use crystal_core::northstar::trail_clues::{Clue, Site};

use super::super::tileset_collision_tokens;
use super::landscape::Light;
use super::{BattleTransitionTile, Palette, ResolvedRenderSource};

pub(super) struct Clues(Vec<Drawing>);

struct Drawing {
    corner: [i32; 2],
    block: u16,
    art: [u8; 16],
    kind: Clue,
    palette: Palette,
    snow: bool,
}

impl Clues {
    pub(super) fn new(
        source: &ResolvedRenderSource<'_>,
        layout: &[u8],
        tiles: &[BattleTransitionTile],
        snow: bool,
    ) -> Option<Self> {
        let map = source.map;
        let id = map.map_name.as_str();
        if !id.starts_with("MnR") {
            return None;
        }
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let sheet = source.tileset.tileset_id.as_str();
        let width = i32::from(map.attributes.width);
        let mut drawings = Vec::new();
        for event in &map.events.bg_events {
            let (x, y) = (i32::from(event.x) / 2, i32::from(event.y) / 2);
            let corner = [x * 4, y * 4];
            let Some(&block) = map.blocks.get((y * width + x) as usize) else { continue };
            let offset = usize::from(block) * 16;
            let Some(glyphs) = layout.get(offset..offset + 16) else { continue };
            let Some(site) = Site::at(id, sheet, corner, block, u16::from(glyphs[0])) else {
                continue;
            };
            if tileset_collision_tokens(source.tileset, block)? != site.roles
                || !glyphs.iter().enumerate().all(|(i, &glyph)| {
                    let p = [corner[0] + i as i32 % 4, corner[1] + i as i32 / 4];
                    Site::at(id, sheet, p, block, u16::from(glyph)) == Some(site)
                })
            {
                continue;
            }
            let paper = match site.kind {
                Clue::Balance | Clue::Fir | Clue::Cairn => 0xe0,
                Clue::Ring => 6,
                _ => 5,
            };
            let mut palette = light.illuminate(inks(site.kind, snow));
            palette[0] = tiles.get(paper)?.palette[0];
            drawings.push(Drawing {
                corner,
                block,
                art: glyphs.try_into().ok()?,
                kind: site.kind,
                palette,
                snow,
            });
        }
        (!drawings.is_empty()).then_some(Self(drawings))
    }

    pub(super) fn draw(
        &self,
        [x, y]: [i32; 2],
        block: u16,
        glyph: u8,
        tile: &mut BattleTransitionTile,
    ) -> bool {
        for drawing in &self.0 {
            let dx = x - drawing.corner[0];
            let dy = y - drawing.corner[1];
            if drawing.block != block || !(0..4).contains(&dx) || !(0..4).contains(&dy)
                || drawing.art[(dy * 4 + dx) as usize] != glyph
            {
                continue;
            }
            let (u, v) = (dx as usize * 8, dy as usize * 8);
            let mut ink = [0; 64];
            for (n, sample) in ink.iter_mut().enumerate() {
                *sample = pixel(drawing.kind, u + n % 8, v + n / 8, drawing.snow);
            }
            if ink.iter().all(|&p| p == 0) && drawing.kind != Clue::Ring
                && !matches!((drawing.kind, glyph), (Clue::Bandage, 0xc8))
            {
                continue;
            }
            tile.indices = ink;
            tile.palette = drawing.palette;
            return true;
        }
        false
    }
}

fn inks(kind: Clue, snow: bool) -> Palette {
    let [mut glint, body, line] = match kind {
        Clue::Ring => [[255, 222, 130], [183, 115, 67], [77, 54, 62]],
        Clue::Fir | Clue::Sapling => [[185, 228, 115], [58, 154, 92], [27, 78, 70]],
        Clue::Seam => [[255, 239, 188], [149, 92, 84], [73, 49, 63]],
        Clue::Cairn | Clue::Balance => [[233, 211, 169], [145, 135, 128], [60, 61, 79]],
        Clue::Bandage => [[255, 246, 202], [199, 83, 55], [96, 59, 64]],
        Clue::Cones => [[255, 205, 103], [182, 106, 49], [93, 59, 49]],
    };
    if snow {
        glint = [246, 252, 255];
    }
    [[0; 3], glint, body, line]
}

fn pixel(kind: Clue, x: usize, y: usize, snow: bool) -> u8 {
    let stamp = match kind {
        Clue::Balance if x < 16 && y < 16 => BALANCE,
        Clue::Sapling if x < 16 && y >= 16 => SAPLING,
        Clue::Cones if x >= 16 && y < 16 => CONES,
        Clue::Bandage if x < 16 && y >= 16 => BANDAGE,
        Clue::Fir if x >= 16 && y < 16 => FIR,
        Clue::Ring if y >= 16 && x >= 16 => RING,
        Clue::Ring if y >= 16 => STEP,
        Clue::Seam => return seam(x as i32, y as i32, snow),
        Clue::Cairn => return cairn(x as i32, y as i32, snow),
        _ => return 0,
    };
    let (u, v) = (x % 16, y % 16);
    let shade = stamp[v][u] - b'0';
    if snow && shade == 2 && (v == 0 || stamp[v - 1][u] == b'0') {
        return 1;
    }
    shade
}

fn cairn(x: i32, y: i32, snow: bool) -> u8 {
    for (cx, cy, w, h) in [
        (16, 3, 4, 3), (15, 9, 7, 4), (17, 15, 10, 4), (14, 21, 12, 5),
        (16, 26, 14, 5), (4, 27, 4, 3), (28, 26, 3, 4),
    ] {
        let (dx, dy) = (x - cx, y - cy);
        let rim = (dx.abs() * 6 / w).max(dy.abs() * 6 / h);
        if rim > 6 || dx.abs() * h + dy.abs() * w > w * h * 3 / 2 {
            continue;
        }
        return if rim == 6 || dx > w - 3 || dy >= h - 1 {
            3
        } else if dy <= -h + 2 && (snow || dx < 1) || dy <= -1 && dx < 1 - w / 2 {
            1
        } else {
            2
        };
    }
    0
}

fn seam(x: i32, y: i32, snow: bool) -> u8 {
    let u = x % 16;
    let top = (u - 8).abs() / 2 + if x < 16 { 0 } else { 3 };
    let bottom = 31 - (u - 6).abs() / 3;
    if y < top || y > bottom {
        return 0;
    }
    if y == top || y == bottom || u == 0 || u == 15 {
        return 3;
    }
    if snow && y <= top + 3 {
        return 1;
    }
    // A pale split with a short eastward branch, visible from either approach.
    let vein = 26 - y / 4 + (y / 3) % 3;
    if (x == vein || x == vein - 1 && y % 4 != 0)
        || (17..=23).contains(&y) && x == 44 - y
    {
        return 1;
    }
    if u >= 13 || y >= bottom - 3 || x == vein + 1
        || (y + u / 5) % 9 == 0 && u != 3 || (3 * x + y * 7) % 29 == 5
    {
        3
    } else {
        2
    }
}

const BALANCE: [&[u8; 16]; 16] = [
    b"0000033333000000",
    b"0000311112300000",
    b"0003111222230000",
    b"0003122222230000",
    b"0000322223300000",
    b"0000033330000000",
    b"0000333333300000",
    b"0033111111233000",
    b"0311111222222300",
    b"3111222222222230",
    b"3122222222222330",
    b"3222222222233300",
    b"0333222223330000",
    b"0003333330000330",
    b"0000000000003123",
    b"0000000000000330",
];

const SAPLING: [&[u8; 16]; 16] = [
    b"0000000333000000",
    b"0000333112300000",
    b"0003112112333000",
    b"0031122212112300",
    b"0031222322212300",
    b"0003323322223000",
    b"0000330033330000",
    b"0000033003000000",
    b"0000033030000000",
    b"0000003300000000",
    b"0000000330000000",
    b"0000000323000100",
    b"0000003323301010",
    b"0000331232233100",
    b"0013123303312300",
    b"0003100000030000",
];

const FIR: [&[u8; 16]; 16] = [
    b"0000000300000000",
    b"0000003130000000",
    b"0000031123000000",
    b"0000311222300000",
    b"0003221232300000",
    b"0000032233000000",
    b"0000311222300000",
    b"0003112221230000",
    b"0032122322233000",
    b"0300323133003000",
    b"0003112122300000",
    b"0031222222230000",
    b"0322232322223000",
    b"3303303330333300",
    b"0000003230000000",
    b"0000003330000000",
];

const CONES: [&[u8; 16]; 16] = [
    b"0000000000000000",
    b"0000033000000000",
    b"0003312300000000",
    b"0032122300000200",
    b"0031212300002000",
    b"0321233000020000",
    b"0322330000000000",
    b"0033000003300000",
    b"0000000031330000",
    b"0002000032123000",
    b"0020200031212300",
    b"0000000003212300",
    b"0000002000323300",
    b"0000020000033000",
    b"0000000000000000",
    b"0000000000000000",
];

const BANDAGE: [&[u8; 16]; 16] = [
    b"0000000000000000",
    b"0000000000020000",
    b"0000000003303000",
    b"0000000031233000",
    b"0000002311230000",
    b"0000032111133300",
    b"0000323112111300",
    b"0003211122213000",
    b"0032231112130000",
    b"0032313111302000",
    b"0033323313000000",
    b"0020330330000000",
    b"0003300000000000",
    b"0030000000020000",
    b"0000000000000000",
    b"0000000000000000",
];

const RING: [&[u8; 16]; 16] = [
    b"0000033333300000",
    b"0033322222233300",
    b"0322311111122230",
    b"0323122333212230",
    b"0323132222321230",
    b"3323133333321330",
    b"1223123333321230",
    b"3313212333212330",
    b"0323321111123320",
    b"0311233333322130",
    b"0322111111112230",
    b"0333222222223330",
    b"0033333333333300",
    b"0003222222223000",
    b"0000333333330000",
    b"0000000000000000",
];

const STEP: [&[u8; 16]; 16] = [
    b"2222111111112222",
    b"1121111111111121",
    b"1111112111111111",
    b"2222222222222222",
    b"1111122333332211",
    b"1111133111113323",
    b"1111311333331131",
    b"2223133222223313",
    b"1113311111111133",
    b"1112311111111121",
    b"1111111111211111",
    b"2222222222222222",
    b"1111211111111111",
    b"1111111111211111",
    b"2111111111111121",
    b"2222222222222222",
];
