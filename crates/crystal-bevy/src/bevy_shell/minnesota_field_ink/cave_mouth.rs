//! A projecting rock brow with a single recessed, walkable opening.
//! Coordinates are relative to the source warp, including across map seams.
use std::cell::OnceCell;

use super::super::{cave_pixels, tileset_collision_tokens};
use super::landscape::Light;
use super::{BattleTransitionTile, Color, Palette, ResolvedRenderSource, seasonal_palette};

// The crown projects onto the blocked square above the entrance.
// Feather the shoulders into the native cliff and keep the landing clear.
const BLUFF: [&[u8; 48]; 24] = [
    b"                 ##############                 ",
    b"            #####GggGGgggGgoooo####             ",
    b"          ##gG*++++oo++**+oooxxooog##           ",
    b"        ##Gg++oooxx**++ooox#xxooxooog##         ",
    b"     ###gg++oxxxx##+++oooxx#xxxx##xooog###      ",
    b"  ###gG*+ooox#**+oxxxxx#######xoo##xooxxog###   ",
    b"##gGG++oooxx#x++ox####dddddd##xxoxo#xxxxoooGg###",
    b"gg*++ooxxx##xxoo###dddddddddd###x##xoooxxxoo++gg",
    b"++ooooxx##xx####x#ddd::::::ddd#xxx###xoo++ooooxx",
    b"g++oooxx#o++ooo##dd:::....:::dd##x##xoooxoogG###",
    b"ooooxxx#**++oox#dd::........::dd#x#xxoxx#xoo++go",
    b"xx#xxxx#+++ooxx#d::..........::d#x#xooxxx#xxoooo",
    b"##x##xx#ooooxxx#d:............:ddx#xxxxxx##xxxxx",
    b"**+ox###xxxxx###d:............:ddx###xx##+oo#xx#",
    b"++ooox##xo+++ox#d:............:ddx#x++ooxxx#GgGg",
    b"oooxxx#**++ooox#d:.....::.....:ddx#oooooxxx#gggo",
    b"xxxx###+oooooxx#d:...::::::...:ddx#oooxxx##xooox",
    b"###xgG#ooxxxxxx#d:..::====::..:ddx#######*+ooxxx",
    b"GggGGgo###xxxx##d::..........::ddx#**++oox#oxxx#",
    b"gggoo+oo##x####xd::==========::ddx#++ooooxx##x##",
    b"ooooxxoox##*++oxd:____________:ddx#ooxxxxx#GGggg",
    b"xxxxxxx##++ooox#+****++******+++#xx#####gggGGgoo",
    b"#########ooxxxx#oooooooooooooooo#xooox#ooooggoo#",
    b"################xxxxxxxxxxxxxxxx################",
];

const TIMBERS: [&[u8; 32]; 24] = [
    b"################################",
    b"#BBBBBBBBBBBBBBBBBBBBBBBBBBBBBB#",
    b"#wwwwwwwwwwwwwwwwwwwwwwwwwwwwww#",
    b"#w##wwwmmmwwwwwwmmmwwwwwwww##ww#",
    b"#mb#mmmmmmmmmmmmmmmmmmmmmwmb#mm#",
    b"#rrrrrrrrrrrrrrrrrrrrrrrrrrrrrr#",
    b"################################",
    b" #Bwmr#Bwrd:::::::::::drwB#Bwmr#",
    b" #Bwmr#rwBrd.........drBwr#Bwmr#",
    b" #Bwmr##rwBrd.......drBwr##Bwmr#",
    b" #Bwrr#x#rwBr.......rBwr#x#Bwmr#",
    b" #Bwrr#xx#rr.........rr#xx#Bwmr#",
    b" #Bwmr#xx#::.........::#xx#Bwmr#",
    b" #Bwmr#xx#:...........:#xx#Bwmr#",
    b" #wwmr#xx#:...........:#xx#wmmr#",
    b" #wwmr#xx#:....:::....:#xx#wmmr#",
    b" #Bwmr#xx#:..:::::::..:#xx#Bwmr#",
    b" #Bwmr#xd:..::=====::..:dx#Bwmr#",
    b" #Bwmr#xd::...........::dx#Bwmr#",
    b" #wwmr#xd::===========::dx#wmmr#",
    b" #BBww#xd:_____________:dx#BBww#",
    b" #mwrr##+*****+++******+##rmrrr#",
    b" #rrmr##ooooooooooooooooo##rmrr#",
    b" ######xxxxxxxxxxxxxxxxxxx######",
];

const LANTERN: [&[u8; 6]; 9] = [
    b"  ##  ", b" #### ", b"######", b"#aaaa#", b"#ayYa#", b"#aYYa#", b"#ayYa#", b"######",
    b" #### ",
];

pub(super) struct Mouth {
    left: i32,
    top: i32,
    rock: Palette,
    cap: Palette,
    wood: Palette,
    mine: bool,
    ice: bool,
    glyphs: [OnceCell<[Color; 64]>; 18],
}

pub(super) fn entrances(source: &ResolvedRenderSource<'_>) -> Vec<Mouth> {
    let Some(light) = Light::for_time(&source.art_key.time_of_day) else {
        return Vec::new();
    };
    let width = i32::from(source.map.attributes.width);
    let terrain = |x: i32, y: i32| {
        if x < 0 || y < 0 || x >= width * 2 {
            return None;
        }
        let block = *source.map.blocks.get((y / 2 * width + x / 2) as usize)?;
        let cells = tileset_collision_tokens(source.tileset, block)?;
        Some(cells.get((y % 2 * 2 + x % 2) as usize)?.as_str())
    };
    let bank = source.tileset.tileset_id.as_str();
    let mut mouths = Vec::new();
    for warp in &source.map.events.warps {
        let (x, y) = (i32::from(warp.x), i32::from(warp.y));
        if terrain(x, y) != Some("CAVE")
            || terrain(x - 1, y) != Some("WALL")
            || terrain(x + 1, y) != Some("WALL")
            || !(-1..=1).all(|dx| terrain(x + dx, y - 1) == Some("FLOOR"))
        {
            continue;
        }
        let ice = seasonal_palette::snow_at(&source.map.map_name, bank, x, y)
            || warp.target_map_constant == "MN_VOYAGEURS_ICE_1F";
        let (rock, cap) = if ice {
            (
                [
                    [44, 39, 73],
                    [83, 85, 133],
                    [126, 153, 187],
                    [192, 223, 242],
                ],
                [
                    [178, 228, 252],
                    [247, 254, 255],
                    [103, 178, 217],
                    [221, 254, 255],
                ],
            )
        } else {
            (
                [[82, 57, 57], [152, 91, 60], [200, 137, 73], [244, 190, 104]],
                [
                    [67, 118, 78],
                    [154, 189, 87],
                    [120, 87, 86],
                    [255, 224, 158],
                ],
            )
        };
        mouths.push(Mouth {
            left: (x - 1) * 2,
            top: y * 2 - 1,
            rock: light.illuminate(rock),
            cap: light.illuminate(cap),
            wood: light.illuminate([[84, 41, 52], [145, 67, 47], [211, 116, 59], [255, 202, 108]]),
            mine: matches!(bank, "mn_winter_iron_range" | "mn_iron_descent_thaw"),
            ice,
            glyphs: Default::default(),
        });
    }
    mouths
}

impl Mouth {
    // Resolve the seasonal ground beneath the cutout first. Only the flash
    // buffer has a four-ink limit. The LCD keeps the full colour drawing.
    pub(super) fn draw(
        &self,
        [x, y]: [i32; 2],
        frame: &mut BattleTransitionTile,
    ) -> Option<&[Color; 64]> {
        let (col, row) = (x - self.left, y - self.top);
        if !(0..6).contains(&col) || !(0..3).contains(&row) {
            return None;
        }
        let pixels = self.glyphs[(row * 6 + col) as usize].get_or_init(|| {
            std::array::from_fn(|i| {
                self.pixel(col as usize * 8 + i % 8, row as usize * 8 + i / 8)
                    .unwrap_or_else(|| frame.palette[usize::from(frame.indices[i])])
            })
        });
        cave_pixels::reduce(pixels, frame);
        Some(pixels)
    }

    fn pixel(&self, x: usize, y: usize) -> Option<Color> {
        let mut ink = BLUFF[y][x];
        if self.mine && (8..40).contains(&x) && TIMBERS[y][x - 8] != b' ' {
            ink = TIMBERS[y][x - 8];
        }
        if self.ice && !self.mine {
            match (x, y) {
                (18 | 28 | 29, 7..=9) | (19, 7..=11) | (24, 7..=8) => ink = b'i',
                (19, 12) | (20, 7..=9) | (29, 10) => ink = b'G',
                _ => {}
            }
        }
        // A brass lamp marks the near jamb. Only its flame stays warm at night.
        if (9..15).contains(&x) && (9..18).contains(&y) {
            let lamp = LANTERN[y - 9][x - 9];
            if lamp != b' ' {
                ink = lamp;
            }
        }
        Some(match ink {
            b'#' => self.rock[0],
            b'x' => self.rock[1],
            b'o' => self.rock[2],
            b'+' => self.rock[3],
            b'g' => self.cap[0],
            b'G' => self.cap[1],
            b'i' | b'=' => self.cap[2],
            b'*' | b'b' => self.cap[3],
            b'r' => self.wood[0],
            b'm' => self.wood[1],
            b'w' => self.wood[2],
            b'B' => self.wood[3],
            b'a' => [225, 103, 31],
            b'y' => [255, 199, 55],
            b'Y' => [255, 252, 178],
            b'd' => [61, 48, 77],
            b'_' => [74, 62, 91],
            b':' => [36, 30, 56],
            b'.' => [13, 10, 28],
            _ => return None,
        })
    }
}
