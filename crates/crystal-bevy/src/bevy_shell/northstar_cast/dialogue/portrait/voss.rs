//! Captain Voss: angular eyes, slick dark hair with a single silver streak,
//! charcoal winter uniform and the fractured-ice diamond. Drawn as native
//! 28x28 pixels, doubled exactly in the Northstar dialogue frame.
use super::{Panel, Reaction};

pub(super) fn paint(card: &mut Panel, reaction: Reaction) {
    let rows = [
        "................#...........",
        ".........#######h#####......",
        "........#hhlllllllhhhh#.....",
        ".......#hllmmmmmmmllllh#....",
        "......#hhmmmhhhhhhhmhhlh#...",
        "......hmmmhhhhshhhmhhhlh#...",
        ".....#hhhsssssfssshmhhlh#...",
        ".....#hssffffffffshmhhlh#...",
        ".....#hffffffffkkkshhmmh#...",
        ".....hkkkffffffff###lhh##...",
        ".....h###kkfaff##wwshhh#....",
        ".....hsw####af###ffsh#s#....",
        "....##ssffwfffffkkkkkkks#...",
        "....#sffsssafffkffsskka##...",
        ".....#sfffaaafffffskkks#....",
        ".....##ffkkkkkkfffakk####...",
        "......#fk#####fkkkskk##c#...",
        "......##fffsss##fkskk#ccc...",
        ".......#ffffffsffskkkcocb#..",
        ".......##kffffffskkk#occ##..",
        ".....#####kkkkkskkk#coco#...",
        "....##bbg###sskkka#cocco#...",
        "..#bbbooog#gaaaaa##occobbb##",
        "..#oooooogg#aaaaa#ccooioooob",
        "..#ooooooogg#gacc#cooitiooob",
        ".#boooooooogg####oooit#cioob",
        ".#boooooooogggbooooooiiiooob",
        ".#boooooooobgbooooooooioooob",
    ];
    for (y, row) in rows.iter().enumerate() {
        for (x, pixel) in row.bytes().enumerate() {
            let ink = match pixel {
                b'#' => [19, 14, 43],
                b'h' => [34, 41, 56],
                b'm' => [65, 72, 92],
                b'l' => [138, 150, 172],
                b'a' => [145, 94, 80],
                b's' => [209, 146, 122],
                b'f' => [242, 195, 166],
                b'k' => [188, 127, 101],
                b'w' => [238, 240, 229],
                b'b' => [36, 51, 70],
                b'o' => [63, 83, 108],
                b'c' => [102, 123, 146],
                b'i' => [142, 208, 226],
                b't' => [195, 240, 245],
                b'g' => [84, 101, 125],
                _ => continue,
            };
            card.rect(3 + x * 2, 3 + y * 2, 2, 2, ink);
        }
    }
    // Restrained expression changes stay inside the drawn mouth and brow;
    // Voss never has the broad smile used for ordinary friendly trainers.
    match reaction {
        Reaction::Question => {
            card.rect(29, 19, 2, 2, [145, 94, 80]);
        }
        Reaction::Emphasis | Reaction::Resolve => {
            card.rect(25, 37, 4, 2, [145, 94, 80]);
            card.rect(27, 35, 4, 2, [19, 14, 43]);
        }
        _ => {}
    }
}
