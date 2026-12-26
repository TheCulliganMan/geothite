//! Iron Range wall furniture drawn at the native pixel pitch. Each motif
//! fits on one solid rock block, including the brackets and cast shadows.
//! Nothing crosses onto a walkable square, a live control or a mine shaft.

type Sprite = &'static [&'static [u8; 24]];

// Coordinates are 32px metatiles, counted from the room's north-west corner.
// Where a 3D fitting straddles a seam, its pixel version uses one whole block.
fn sprite(map: &str, gx: i32, gy: i32) -> Option<Sprite> {
    match (map, gx, gy) {
        ("MnR10CaveB1F", 4, 0)
        | ("MnR10CaveB1F", 10, 4)
        | ("MnR09Cave1F", 5, 0)
        | ("MnR09Cave1F", 8, 1)
        | ("MnIronDrillApproach", 9, 0)
        | ("MnIronHaulage", 4 | 9 | 20, 0) => Some(TIMBER),
        ("MnR09Cave1F", 12, 2)
        | ("MnR09Cave1F", 2, 5)
        | ("MnIronDrillApproach", 3, 6)
        | ("MnIronDrillApproach", 9, 7)
        | ("MnIronDrillApproach", 6, 9)
        | ("MnIronVentilation", 7, 0 | 6)
        | ("MnIronVentilation", 10, 10)
        | ("MnR10CaveB1F", 7, 9)
        | ("MnR10CaveB1F", 14, 4)
        | ("MnIronDrillCore", 3, 3)
        | ("MnIronDrillCore", 12, 4) => Some(BRACE),
        ("MnIronHaulage", 7 | 17, 0) | ("MnR10CaveB1F", 8, 0) | ("MnR10CaveB1F", 17, 0) => {
            Some(WINCH)
        }
        ("MnIronVentilation", 4, 0) | ("MnIronVentilation", 11, 3) => Some(FAN),
        ("MnIronSump", 5, 0) | ("MnIronPumpGallery", 10, 3) | ("MnIronPumpGallery", 17, 0) => {
            Some(RECEIVER)
        }
        ("MnIronSump", 7, 5) | ("MnR13CaveB1F", 11, 4) => Some(INTAKE),
        ("MnIronSump", 12, 1) | ("MnIronPumpGallery", 4, 0) | ("MnIronPumpGallery", 6, 3) => {
            Some(GAUGE)
        }
        ("MnIronHaulage", 12, 4)
        | ("MnIronVentilation", 9, 8)
        | ("MnIronSump", 12, 5)
        | ("MnIronPumpGallery", 14, 2)
        | ("MnIronPumpGallery", 15, 5)
        | ("MnIronPumpGallery", 10, 7) => Some(MAINS),
        ("MnIronDrillCore", 9, 0) | ("MnIronDrillCore", 6, 1) => Some(RADIATOR),
        _ => None,
    }
}

pub(super) fn site(map: &str, gx: i32, gy: i32) -> bool {
    sprite(map, gx, gy).is_some()
}

pub(super) fn accent(map: &str, gx: i32, gy: i32, x: i32, y: i32) -> Option<[u8; 3]> {
    let art = sprite(map, gx, gy)?;
    let row = y - (31 - art.len() as i32) / 2;
    let at = |dx: i32, dy: i32| {
        art.get((row - dy) as usize)
            .and_then(|line| line.get((x - 4 - dx) as usize))
            .copied()
            .unwrap_or(b'.')
    };
    // Relief against the rock from a single light at the upper left.
    match at(0, 0) {
        b'.' if at(1, 2) != b'.' => Some([31, 22, 40]),
        ink => pigment(map, ink),
    }
}

fn pigment(map: &str, ink: u8) -> Option<[u8; 3]> {
    // The same rolled steel picks up cool air, sump green or furnace glow.
    match (map, ink) {
        ("MnIronVentilation", b's') => return Some([46, 78, 110]),
        ("MnIronVentilation", b'S') => return Some([121, 174, 212]),
        ("MnIronDrillCore", b's') => return Some([94, 60, 72]),
        ("MnIronDrillCore", b'S') => return Some([182, 109, 95]),
        ("MnIronSump" | "MnR13CaveB1F", b'S') => return Some([108, 169, 153]),
        ("MnIronDrillApproach", b'+') => return Some([255, 147, 66]),
        _ => {}
    }
    Some(match ink {
        b'#' => [15, 15, 32],
        b':' => [44, 39, 59],
        b's' => [76, 79, 101],
        b'S' => [129, 148, 165],
        b'W' => [205, 226, 219],
        b'r' => [98, 46, 44],
        b'c' => [169, 80, 46],
        b'o' => [232, 139, 58],
        b'+' => [255, 206, 83],
        b'*' => [255, 250, 179],
        b't' => [31, 78, 87],
        b'T' => [44, 152, 145],
        b'A' => [114, 240, 204],
        b'!' => [248, 71, 42],
        _ => return None,
    })
}

const TIMBER: Sprite = &[
    b"..#####..........#####..",
    b"..#ocr#..........#ocr#..",
    b".######################.",
    b"#ocoo+ooocoocooocooooco#",
    b"#cSccrrcccccoccrrrcccSc#",
    b"#crrrrrrrrrrrrrrrrrrrrc#",
    b".######################.",
    b"..#ocr#oc##r#.#oc#ocr#..",
    b"..#ocr#coc####coc#ocr#..",
    b"..#ccr##cc#o+o#cc#ocr#..",
    b"..#ocr#.#c#++++#c#ccr#..",
    b"..#ocr#.#o+**+o#.#ocr#..",
    b"..#ccr#.#o+**+o#.#ocr#..",
    b"..#ocr#.#c#++++#c#ocr#..",
    b"..#ocr##oc#oooo#c#ccr#..",
    b"..#ocr#ocr######c#ocr#..",
    b"..#ccr#cr#....#oc#ocr#..",
    b".######r#......#r######.",
    b".#WSSs##........##WSSs#.",
    b".#s#s:#..........#s#s:#.",
    b".#SSss#..........#SSss#.",
    b".######..........######.",
];

const BRACE: Sprite = &[
    b"..####............####..",
    b".#SSs#............#Sss#.",
    b"########################",
    b"#WSWSSSSSSSSSSSSSSSSSSs#",
    b"#s:#++##++##++##++##:s:#",
    b"#s:oo##oo##oo##oo##o:s:#",
    b"########################",
    b".#Ss#Ss:#......#:sS#Ss#.",
    b".#Ss##Ss:#....#:sS##Ss#.",
    b".#Ss#.#Ss:#..#:sS#.#Ss#.",
    b".#ss#..#Ss:##:sS#..#Ss#.",
    b".#Ss#...########...#Ss#.",
    b".#Ss#...#Sssss:#...#Ss#.",
    b".#Ss#...#sWssW:#...#ss#.",
    b".#Ss#...#::::::#...#Ss#.",
    b".#Ss#..#Ss####sS#..#Ss#.",
    b".#ss#.#Ss:#..#:sS#.#Ss#.",
    b".#Ss##Ss:#....#:sS##Ss#.",
    b".#Ss#Ss:#......#:sS#Ss#.",
    b".######..........######.",
    b".#ooc:#..........#ooc:#.",
    b".#WSss#..........#WSss#.",
    b".######..........######.",
];

const WINCH: Sprite = &[
    b"........########........",
    b"......##oooccccc##......",
    b"....##oo+ooooocccc##....",
    b"...#o+ocr######rrccr#...",
    b"..#o+cr##:sSSs:##cccr#..",
    b"..#oc##::ssSSss::##cr#..",
    b".#o+#:sS##:SS:##Ss:#cr#.",
    b".#oc#sSSs#:SS:#sSSs#cr#.",
    b".#oc#:#sSS####SSs#:#cr#.",
    b"#oo#::##S#o++c#S##::#cr#",
    b"#oo#SSSS#o####c#SSSS#cr#",
    b"#oc#SSSS#o#WW#c#SSSS#cr#",
    b"#cc#ssss#c#Ss#r#ssss#rr#",
    b"#cc#::::#cc##cr#::::#rr#",
    b".#cc#::sS#crrr#Ss::#rr#.",
    b".#cc#:sSSs####sSSs:#rr#.",
    b".#rc#sSs##:ss:##sSs#rr#.",
    b"..#rc##::s:ss:s::##rr#..",
    b"..#rccr##s:ss:s##rrrr#..",
    b"...#rrccr######rrrrr#...",
    b"..##s#rrrccccrrr##ss##..",
    b"..##SSs##########sSS##..",
    b"..####################..",
];

const FAN: Sprite = &[
    b"..####################..",
    b".#WSSSSSSSSSSSSSSSSSSs#.",
    b"#WSsSsss########sssssSs#",
    b"#S:sSs##SSSsss::##ssS:s#",
    b"#SSs##ttt######ttt##ss:#",
    b"#Ss#tt###::::::###tt#s:#",
    b"#Ss#t#::##SWWs#:::##ts:#",
    b"#S#t#:s::#SWSs#::s:#t#:#",
    b"#S#t#SWs::#Ss#::sW:#t#:#",
    b"#S#t#sWWSs#s#::sWWS#t#:#",
    b"#s#t#sSSSs####sSSss#t#:#",
    b"#s#t#::###o++c####:#t#:#",
    b"#s#t#:####cooc###::#t#:#",
    b"#s#t#sssSs####sSSSs#t#:#",
    b"#s#t#SWWs::#s#sSWWs#t#:#",
    b"#s#t#:Ws::#sS#::sWS#t#:#",
    b"#s#t#:s::#sSWs#::s:#t#:#",
    b"#ss#t##::#sWWs#:::##ts:#",
    b"#ss#tt###::::::###tt#s:#",
    b"#sss##tTT######TTt##ss:#",
    b"#s:sss##ttTTTTtt##sss::#",
    b"#sssss::########::ssss:#",
    b".#:::::::::::::::AAAT:#.",
    b"..####################..",
];

const RECEIVER: Sprite = &[
    b".........######.........",
    b"........#SSSSss#........",
    b".....##############.....",
    b"...##AATTTTTTTTtttt##...",
    b"..#WATTTttttttttttttt#..",
    b"..####################..",
    b"..#o+cooocooocoocccrr#..",
    b"..#crrcccccrcccrrrrrr#..",
    b"..####################..",
    b"..#ATTTTt######ttttt:#..",
    b"###ATTTTt#Ssss#ttttt:###",
    b"#o#ATTTTt#s:::#ttttt:#o#",
    b"#r#TTTTTt#s:A:#ttttt:#r#",
    b"###TTTTTt#sA:T#ttttt:###",
    b"..#TTATTt#sAAT#ttttt:#..",
    b"..#TTTTTt#sTAT#ttttt:#..",
    b"..#TTtttt#Ssss#tttt::#..",
    b"..####################..",
    b"..#oo+ooooocooooccccc#..",
    b"..#crcccrcccrccrcrrrr#..",
    b"..####################..",
    b"...##tttttttttt::::##...",
    b".....##############.....",
];

const GAUGE: Sprite = &[
    b"........########........",
    b"......##oooooccc##......",
    b".....#o+ccrrrrrrrc#.....",
    b"....#ooc##******##c#....",
    b"...#ooc#**:**:**:*#c#...",
    b"...#oc#**********#cr#...",
    b"..#oc#*:**+++***!*:#r#..",
    b"..#oc#***+++++*!***#r#..",
    b"..#oc#:*+++++#!***:#r#..",
    b"..#oc#**++++#++++**#r#..",
    b"..#cc#**+++##++++**#r#..",
    b"...#rc#*+++##++++*#rr#..",
    b"...#rcc#*+++++++*#rr#...",
    b"....#rcc##++++##rrr#....",
    b".....##rrr####rrr##.....",
    b".......##########.......",
    b".........#Sss:#.........",
    b"..####...#Sss:#...####..",
    b".##WSs####Sss:####WSs##.",
    b"#o#SSs#oooooooooo#SSs#o#",
    b"#c#ss:#cccccccccc#ss:#c#",
    b"#r#ss:#rrrrrrrrrr#ss:#r#",
    b"###:::############:::###",
    b"..####............####..",
];

const MAINS: Sprite = &[
    b"....####........####....",
    b"...#SSs:#......#SSs:#...",
    b"...#sSs:#......#sSs:#...",
    b"..######........######..",
    b".#SWWSs##########SWWSs#.",
    b"#o#SSs:#++++oooo#SSs:#o#",
    b"#o#SSs:#oooooooo#SSs:#o#",
    b"#c#ss::#cccccccc#ss::#c#",
    b"#r#ss::#rrrrrrrr#ss::#r#",
    b".######################.",
    b"...#ss::#......#ss::#...",
    b"...#SSs:#......#SSs:#...",
    b".######################.",
    b"#S#Sss:#AAAAATTT#Sss:#S#",
    b"#s#SSs:#TTTTTTTt#SSs:#s#",
    b"#:#ss::#tttttttt#ss::#:#",
    b".######################.",
    b"...#WSs:#......#WSs:#...",
    b"...#::s:#......#::s:#...",
    b"....####........####....",
];

const INTAKE: Sprite = &[
    b"....################....",
    b"..##WWSSSSSSSSSSSSss##..",
    b".#Ssssss::::::::ssssss#.",
    b"#S:##################::#",
    b"#S#AATTTTTTTTTTTTTTTt#:#",
    b"#S#t################t#:#",
    b"#S#t#SS##SS##SS##SS#t#:#",
    b"#S#t#Ss##Ss##Ss##Ss#t#:#",
    b"#S#t#Ss##Ss##Ss##Ss#t#:#",
    b"#s#t#Ss##Ss##Ss##Ss#t#:#",
    b"#s#T#Ss##Ss##Ss##Ss#T#:#",
    b"#s#T#ss##ss##ss##ss#T#:#",
    b"#s#t#ss##ss##ss##ss#t#:#",
    b"#s#t#ss##ss##ss##ss#t#:#",
    b"#s#t#s:##s:##s:##s:#t#:#",
    b"#s#t################t#:#",
    b"#s#tTttttttttttTTTTtt#:#",
    b"#s:########TT########::#",
    b".#s::AT:::tt:::TAA:::s#.",
    b"..###TT###t#####tt####..",
    b".....T...tt.....T.......",
    b".........A......T.......",
    b"................A.......",
];

const RADIATOR: Sprite = &[
    b"...##################...",
    b"..#SSSSsssssssssssss:#..",
    b".######################.",
    b"#WS#++##++##++##++##sW:#",
    b"#Ss++##++##++##++##+sS:#",
    b"#s:##################::#",
    b"#::#rrrrrrrrrrrrrrrr#::#",
    b"#s:#ro!!ro!!ro!!ro!!#s:#",
    b"#s:#r+!or+!or+!or+!o#s:#",
    b"#S:#r*+or*+or*+or*+o#S:#",
    b"#S:#r*+or*+or*+or*+o#S:#",
    b"#s:#r+!or+!or+!or+!o#s:#",
    b"#s:#r+!or+!or+!or+!o#s:#",
    b"#s:#ro!cro!cro!cro!c#s:#",
    b"#s:#r!crr!crr!crr!cr#s:#",
    b"#s:#rrrrrrrrrrrrrrrr#s:#",
    b"#s:##################::#",
    b"#SSsSsssssssssssssssss:#",
    b"#s:##rrr##rrr##rrr##::s#",
    b".######################.",
    b"..#::#............#::#..",
    b"...##..............##...",
];

#[cfg(test)]
mod tests {
    use super::{accent, site};

    #[test]
    fn mine_accents_stay_inside_their_wall_block() {
        for (map, count) in [
            ("MnR09Cave1F", 4),
            ("MnIronDrillApproach", 4),
            ("MnIronHaulage", 6),
            ("MnIronVentilation", 6),
            ("MnIronSump", 4),
            ("MnIronPumpGallery", 7),
            ("MnIronDrillCore", 4),
            ("MnR01Cave1F", 0),
            ("UnionCave1F", 0),
        ] {
            let mut found = 0;
            for gy in 0..17 {
                for gx in 0..24 {
                    if !site(map, gx, gy) {
                        assert_eq!(accent(map, gx, gy, 16, 16), None);
                        continue;
                    }
                    found += 1;
                    let mut pixels = 0;
                    for y in 0..32 {
                        for x in 0..32 {
                            if accent(map, gx, gy, x, y).is_some() {
                                assert!((3..29).contains(&x) && (3..29).contains(&y));
                                pixels += 1;
                            }
                        }
                    }
                    assert!(pixels > 200, "{map}: {gx}, {gy}");
                }
            }
            assert_eq!(found, count, "{map}");
        }
    }
}
