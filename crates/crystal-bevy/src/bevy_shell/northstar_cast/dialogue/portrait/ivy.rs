//! Ivy's clinic sprite has a high chestnut bun, gold pin and red shoulders.
//! Keep the dialogue drawing at the same 28-pixel pitch as the trainer crops.
use super::{Panel, Reaction};

pub(super) fn paint(card: &mut Panel, reaction: Reaction) {
    let rows = [
        ".............#####..........",
        "............#abbba#..#......",
        "...........#abccbaa##g#.....",
        "...........#abbbaa#g#g#.....",
        ".........#####aaa#g##.......",
        ".......##bbbba###g#a#.......",
        "......#bccccbbbaaaaab#......",
        ".....#bcbbbbbbaabbbaab#.....",
        "....#abbbcccbbbbaabbba#.....",
        "....#abbccbbbbaassabbaa#....",
        "...#aabbbbbbaaassssabaa#....",
        "...#aabbbbaasssfffffaba#....",
        "...#aaabaassfffffffssaa#....",
        "...#aaasaaaaffffaaaffsa#....",
        "....#aasf##fffff##fffsa#....",
        "....#aasf#wfffff#wffsf#.....",
        "....#aasf##fffff##ffss#.....",
        ".....#assffffsfffffs#g#.....",
        ".....#gasffffffffffs##......",
        "......#aasfffaaaffs#a#......",
        ".......##asffffffs#aa#......",
        ".........##ssssss#ww##......",
        "........#ww#asssf#wwrr##....",
        "......##rwww#fff#wwrrrdr#...",
        ".....#drrrww#ss#wwrrrrrdd#..",
        "....#drrdrwwv##vwwrdwwrdd#..",
        "....#drddrwwvggvwwrwwwwrd#..",
        "...#drdddrwwvggvwwrdwwrddd#.",
    ];
    let mouth = match reaction {
        Reaction::Warm => [b"a...a", b".aaa."],
        Reaction::Concern => [b".aaa.", b"a...a"],
        Reaction::Emphasis => [b"awwwa", b".ara."],
        Reaction::Question => [b".aaa.", b".ara."],
        _ => [b".aaa.", b"....."],
    };
    for (y, row) in rows.iter().enumerate() {
        for (x, mut pixel) in row.bytes().enumerate() {
            if (12..17).contains(&x) && (19..21).contains(&y) {
                pixel = mouth[y - 19][x - 12];
                if pixel == b'.' {
                    pixel = b'f';
                }
            }
            let ink = match pixel {
                b'#' => [19, 14, 43],
                b'a' => [91, 42, 52],
                b'b' => [151, 75, 54],
                b'c' => [217, 134, 85],
                b's' => [230, 136, 93],
                b'f' => [255, 197, 145],
                b'w' => [255, 250, 228],
                b'g' => [255, 204, 75],
                b'r' => [219, 68, 67],
                b'd' => [143, 43, 63],
                b'v' => [53, 65, 91],
                _ => continue,
            };
            card.rect(3 + x * 2, 3 + y * 2, 2, 2, ink);
        }
    }
}
