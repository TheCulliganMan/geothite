//! Pocket gardens between the flats. The largest crown fits inside a single
//! solid 32-pixel square. Mirror the whole drawing so branches never separate.

use super::{BattleTransitionTile, Ground, Light};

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

pub(super) fn garden(
    tile: &mut BattleTransitionTile,
    [u, v]: [i32; 2],
    light: Light,
    snow: bool,
    edge: [bool; 4],
) -> Ground {
    let at = (u.div_euclid(4), v.div_euclid(4));
    let seed = super::landscape::variation(at.0, at.1);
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
    let soil = if snow { [211, 231, 242] } else { [134, 183, 104] };
    tile.palette = light.illuminate([soil, dark, mid, high]);
    tile.indices = std::array::from_fn(|i| {
        let x = a * 8 + i as i32 % 8;
        let y = b * 8 + i as i32 / 8;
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
            b'+' => 3,
            _ => 0,
        }
    });
    Ground::bed([u, v], edge, tall, light, snow)
}
