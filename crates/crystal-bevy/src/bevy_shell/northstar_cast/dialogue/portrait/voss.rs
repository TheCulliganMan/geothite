//! The captain leans past a raised collar. Keep the enforcer's complexion
//! and olive uniform, with tired lids, a sidelong glance and a crooked badge.
use super::{Panel, Reaction};

pub(super) fn paint(card: &mut Panel, reaction: Reaction) {
    let rows = [
        "...........#####..##........",
        "........###mllmm##am#.......",
        "......##mllmmmammmmaa#......",
        ".....#lmmaa###aaaamama#.....",
        "....#mmaa#sfss###aama#......",
        "....#aa#sffffffff#amm#......",
        ".....##ffffffffffsaam#......",
        ".....#sffssfffssfssaam#.....",
        ".....#aaafffffffffsaam#.....",
        ".....#ss###ffs####sam#......",
        ".....##w#wsffsa##wsaa##.....",
        ".....#saaasfffsaaas#sf#.....",
        ".....#fffsfffffsffssas#.....",
        "....#fffsfaffffffsssf#......",
        "....#sffasssffffass##..###..",
        ".....#sfffffffaafss#..#ob#..",
        ".....#ff#####fffsas###ob#...",
        ".....#sffsaaaffsasa#lob#....",
        "....##asffffffasas#llob#....",
        "...#lo#asfsfsasas#llob#.....",
        "...#boo##aaaaaa##llob##.....",
        "...#bbooo##sss#lloo#boo##...",
        "..#obboooo#as#looob#bbboo#..",
        ".#oob#bbobo##oobbb#boooooo#.",
        "#oobbboo#bb#bbbo##bogggoobo#",
        "#bbbboooo#b#bo#boooogwgobbo#",
        "#oobbooobo##o#boobbobgboobob",
        "bbobboo#boo#boooobboobooobbo",
    ];
    for (y, row) in rows.iter().enumerate() {
        for (x, pixel) in row.bytes().enumerate() {
            let ink = match pixel {
                b'#' => [19, 14, 43],
                b'a' => [118, 79, 61],
                b'm' => [78, 75, 97],
                b'l' => [157, 156, 168],
                b's' => [220, 138, 96],
                b'f' => [254, 211, 172],
                b'w' => [255, 250, 228],
                b'b' => [50, 66, 54],
                b'o' => [105, 114, 66],
                b'g' => super::GOLD,
                _ => continue,
            };
            card.rect(3 + x * 2, 3 + y * 2, 2, 2, ink);
        }
    }
    match reaction {
        Reaction::Question => {
            card.rect(31, 19, 8, 2, [19, 14, 43]);
            card.rect(33, 21, 6, 2, [254, 211, 172]);
        }
        Reaction::Emphasis | Reaction::Resolve => {
            card.rect(21, 37, 8, 2, [19, 14, 43]);
            card.rect(21, 35, 6, 2, [255, 250, 228]);
        }
        _ => {}
    }
}
