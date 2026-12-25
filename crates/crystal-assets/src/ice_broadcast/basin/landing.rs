//! The freight house looks over the west sluice, then opens onto the
//! crown of the dam. The two high east platforms join the same floor.
use super::{Block, CROSSING, INTAKE, LANDING, Level, RESERVOIR, SHELTER, floor, scenery};
use crate::ice_broadcast::mail::links;

const RAMPS: [&str; 8] = [
    "RGB 31,28,20, 24,19,14, 16,12,12, 7,6,10",
    "RGB 27,29,30, 13,17,21, 7,10,15, 3,4,8",
    "RGB 31,31,24, 31,22,7, 19,10,3, 6,5,7",
    "RGB 31,27,24, 31,10,8, 18,3,4, 6,2,5",
    "RGB 25,31,31, 9,24,23, 3,12,16, 1,6,11",
    "RGB 30,31,21, 12,30,16, 3,15,10, 2,6,8",
    "RGB 31,26,18, 25,14,8, 14,8,7, 6,4,7",
    "RGB 25,25,31, 14,13,18, 9,8,12, 4,4,8",
];

pub(super) fn level() -> Level {
    Level {
        name: "MnBoundaryLanding",
        id: LANDING,
        rows: &[
            "############################################",
            "###X#################X#############I###X####",
            "###..#############~......~##ttttt#...~...###",
            "###..#############~......~###rrr##...~...###",
            "###..~~V~~~######~#.......###rrr##...~...###",
            "###..~...~~~###tt~~~~..~~.###rrr##...##..###",
            "###==~...~~~###rr~~...~~~.~~ttttt~#P###..###",
            "###.~~~....~###rr~~....~~....####~...cc..###",
            "###..~~~tt.~~~~rr~~.cc~~~~~~.####.....~..###",
            "###....~rr...##rr~~.c~~~#~...####.~~~.~..###",
            "###~~~.~rr...~#rr#......#~.~~~##~.~~~....###",
            "###~~~.~ff...~#rr#......#~.~~........~~~~###",
            "###~...~gg~~.~#rr#......~~.~~.~~~.=====#####",
            "###~.~~~jj~~.~#rr#.==.........c~~.aaaaaa##~#",
            "###~.~~~mm~~=~~rr~....==~~~....~#.aaaaaa##~#",
            "#~~~.==........rr~......~~~~~#~~~.aaaaaa.~~#",
            "#~#..........~.tt~##~z~~####~~~...======~~~#",
            "###.~~~~...~~c.~~~##~z~~####~~#.........~~~#",
            "##~.~##~.......~~~##~z~~####~~~.~~~~~###~~~#",
            "##~.~##~~~~~~z~~~~##~z~~####~~~.~~~~~~######",
            "##~.~#~~~~~~..~~~~~~~X~~~~l~~~~..=..c~######",
            "#~~=~~~~~~~~..~~~~~~~.~~~~...~~~~~~...######",
            "#~~.~~~~~~~~~.~#~~~~...~~~...~~~~~~...######",
            "#~~.....~~~~..~~#~~~...~n~~.c~~~~~~.~~######",
            "#~~~.~~.~~~~....~~c......~~..zzzz...~~######",
            "####..~....=....X.........=..~~~~.~~~~######",
            "####~.~~..~~..=.~..=......=..~~...~~~~######",
            "####~..~=.~~cc.c~..====....~~###############",
            "####~c.~..~c~~~~~~........cc..##############",
            "####~..~.....~~~~~~~#P#~~.....##############",
            "####~..~~....~~####~...~~~~~~~~~~###########",
            "#########~~###~#####...#####################",
            "###################.....####################",
            "###################.....####################",
            "###################..U..####################",
            "############################################",
        ],
        // Changes 1-7 are the deck, three destinations, valve, water and span.
        symbols: b"#.RCDv~pUIXVP=clnafgjmzrt123456789!$%&*+hk^;[]",
        draw,
        ramps: RAMPS,
        warps: links(&[
            (43, 69, 68, SHELTER, 5),
            (7, 3, 4, RESERVOIR, 2),
            (79, 3, 4, RESERVOIR, 4),
            (43, 3, 4, CROSSING, 2),
            (71, 3, 4, INTAKE, 2),
        ]),
        panels: &[
            (6, 3, "MnBasinEastGate"),
            (7, 3, "MnBasinEastGate"),
            (42, 3, "MnBasinInterlock"),
            (43, 3, "MnBasinInterlock"),
            (78, 3, "MnBasinInterlock"),
            (79, 3, "MnBasinInterlock"),
            (42, 41, "MnBasinInterlock"),
            (43, 41, "MnBasinInterlock"),
            (14, 9, "MnBasinValve"),
            (15, 9, "MnBasinValve"),
            (48, 47, "MnBasinFreightPlan"),
            (49, 47, "MnBasinFreightPlan"),
            (52, 41, "MnBasinCrates"),
            (53, 41, "MnBasinCrates"),
            (32, 51, "MnBasinWestGate"),
            (33, 51, "MnBasinWestGate"),
        ],
        actors: &[
            ("MN_BASIN_GUARD", "SPRITE_ROCKET", 43, 58),
            ("MN_BASIN_WORKER", "SPRITE_SAILOR", 39, 49),
            ("MN_BASIN_FISH", "SPRITE_BARBELISK", 19, 29),
            ("MN_BASIN_FOREMAN", "SPRITE_ROCKET", 71, 12),
        ],
        callbacks: &[
            ("MAPCALLBACK_TILES", "MnBasinReturnLanding"),
            ("MAPCALLBACK_TILES", "MnBasinLiftTiles"),
            ("MAPCALLBACK_TILES", "MnBasinSluiceTiles"),
            ("MAPCALLBACK_OBJECTS", "MnBasinTurbineObjects"),
            ("MAPCALLBACK_OBJECTS", "MnBasinLiftObjects"),
            ("MAPCALLBACK_OBJECTS", "MnBasinSluiceObjects"),
        ],
    }
}

pub(super) fn draw(ch: u8) -> Option<Block> {
    Some(match ch {
        b'R' => floor::stairs("DAM"),
        b'C' => floor::stairs("FORK"),
        b'D' => floor::stairs("DOCK"),
        b'V' | b'v' => scenery::wheel(ch == b'v'),
        b'c' | b'l' => scenery::bait(),
        b'n' => scenery::notice(),
        b'm' => scenery::mesh(),
        b'a' => scenery::exchanger(),
        _ => return scenery::draw(ch),
    })
}
