//! Pocket gardens between the flats. The largest crown fits inside a single
//! solid 32-pixel square. Mirror the whole drawing so branches never separate.

use super::{BattleTransitionTile, Light, Palette};

const ELM: [&[u8; 32]; 32] = [
    b".............oooooo.............",
    b"..........ooo######ooo..........",
    b"........oo##++++#####+oo........",
    b".......o##++++++++++####o.......",
    b"......o##+++.++++++##++##o......",
    b".....o#+++++++##++++++####oo....",
    b"....o#++++#++##o##+++++#+###o...",
    b"....o##++#######o##++####++##o..",
    b"...o###o###++###oooo##o######o..",
    b"...o#++#oo++++##+##oo##++#+##o..",
    b"..o#++++##+++#++++##o###++###oo.",
    b"..o#++#++####o+++#######oo#####o",
    b".o#+++++##oooo##o###oo#o#+++###o",
    b".o###o###oo###+#oooo#++##+##o##o",
    b".o##oo#oo##++##o#####+++##ooooo.",
    b"..o#o##o###+++#######o####o##oo.",
    b"..o##ooooo###o##o#o###oo#o##ooo.",
    b"..o#oo##ooo##ooo#ooooo##ooo#oo..",
    b"...ooo###o#ooooo##oooo##oooooo..",
    b".....oo##oo###oo#o#oo#o##oooo...",
    b".......oooo###ooooooooooo#oo....",
    b"........oo#oooo+#o+++oooooo.....",
    b"..........ooooo++o+#ooo.........",
    b"...........oo.o+++#o............",
    b"..............o+++#o............",
    b".............o#+++#oo...........",
    b"...........oo##+++##ooo.........",
    b".......ooooo##++++####ooo.......",
    b".......oo##++++##++####oo.......",
    b".........ooo+++##++#ooo.........",
    b".............ooooooo............",
    b"................................",
];

const LILAC: [&[u8; 32]; 32] = [
    b"................................",
    b"................................",
    b"................................",
    b".............oooo.....ooo.......",
    b"............o##+oo...o+##o......",
    b".........ooo#+++##o.o+++#o......",
    b"........o#++#######o##++##o.....",
    b"......oo###+++#o##o####oo#o.....",
    b".....o++##++#++o#o##++####oo....",
    b".....o+##oo####ooo++##o##++#o...",
    b"......o#ooo##oo#o#++o#o###o#o...",
    b"...oo.oo#++o#++o#o##o##++##o....",
    b"..o+##o++#++o++o+o+##++##o#oo...",
    b"..o+#oo##+#o#o+o#o##+++o#o++#o..",
    b"...o###o#o##o##oo###oo###o###o..",
    b"..o+oo##+##oooo+##o+#o++##oo#o..",
    b"..o#oo#+++oo++oo#o+++o#o+o#o#o..",
    b"..o#o#++##oo#o#o#o+#o+++o#o#o...",
    b"...o####ooo##o###ooo#oo#oo###o..",
    b"...o##o###oo###oo#o###oo#oo##o..",
    b"....oo##oo##o###oo####oo#oooo...",
    b"......o#o#o#ooo#oo##ooo#o###o...",
    b"....oo#oo##oooo#o##oo#oo##oo....",
    b"...o++o#ooo###o##ooooo#o###o....",
    b"..o###oo#o####ooo###o###ooo.....",
    b"..o#ooo##ooo#o###oo##o##ooo.....",
    b"...oo##ooo##oo##ooooooo#oo......",
    b"....o##ooo##o##oooo#oooo........",
    b".....ooo#oooooooooooooo.........",
    b"........ooooooooooooo...........",
    b"................................",
    b"................................",
];

const BED: Palette = [[215, 201, 165], [175, 138, 102], [111, 78, 74], [62, 54, 66]];

pub(super) fn garden(
    tile: &mut BattleTransitionTile,
    [u, v]: [i32; 2],
    light: Light,
    snow: bool,
    ground: &BattleTransitionTile,
    edge: [bool; 4],
) {
    let at = (u.div_euclid(4), v.div_euclid(4));
    let seed = super::landscape::variation(at.0, at.1);
    let [north, east, south, west] = edge;
    let (a, b) = (u.rem_euclid(4), v.rem_euclid(4));
    let tall = match at {
        // Keep the art studio approach and the little shared patios low.
        (23 | 26, 20) | (28, 27) | (29, 24) | (12 | 14, 23) => true,
        (25 | 31, 7) | (6 | 7, 28) | (22, 27) => false,
        _ => seed % 5 < 2,
    };
    let narrow = !tall && seed % 3 == 2;
    let crown = if tall { &ELM } else { &LILAC };
    let foliage = match (snow, tall, seed % 3) {
        (true, _, _) => [[59, 88, 101], [133, 168, 179], [244, 252, 255]],
        (_, true, 0) => [[35, 78, 65], [52, 142, 83], [124, 195, 68]],
        (_, true, _) => [[32, 76, 79], [53, 141, 110], [143, 207, 96]],
        (_, false, 0) => [[41, 91, 88], [99, 163, 96], [246, 176, 115]],
        (_, false, 1) => [[42, 86, 82], [83, 153, 119], [214, 163, 222]],
        _ => [[44, 85, 58], [86, 152, 78], [254, 219, 127]],
    };
    let bark = [[62, 64, 75], [115, 79, 62], [166, 122, 79]];
    let [dark, mid, high] = if b == 3 && tall { bark } else { foliage };
    let mut palette = light.illuminate([[0; 3], dark, mid, high]);
    // The turf already carries the map's daylight and winter treatment.
    palette[0] = ground.palette[0];
    let stone = light.illuminate(BED);
    if south && b == 3 {
        palette[3] = if snow { ground.palette[0] } else { stone[0] };
    }
    tile.palette = palette;
    tile.indices = std::array::from_fn(|i| {
        let x = a * 8 + i as i32 % 8;
        let y = b * 8 + i as i32 / 8;
        if south && y >= 29 {
            return if y == 30 && x % 11 != 2 { 3 } else { 1 };
        }
        if (west && x == 0) || (east && x == 31) || (north && y == 0) {
            return 1;
        }
        let col = if seed % 2 == 0 { x } else { 31 - x };
        // Short mounds leave gaps between the tall shrubs. They sit on
        // the same soil line as the full plants on either side of them.
        let row = if narrow { (y - 10) * 3 / 2 + 2 } else { y };
        let col = if narrow { 16 + (col - 16) * 5 / 4 } else { col };
        if !(0..32).contains(&row) || !(0..32).contains(&col) {
            return 0;
        }
        match crown[row as usize][col as usize] {
            b'o' => 1,
            b'#' => 2,
            b'+' if b == 3 && tall && south => 2,
            b'+' => 3,
            _ => 0,
        }
    });
}
