//! One continuous cavern. The spillway faces the upper catwalk, the
//! switch gallery sits below it, and the east shore holds the workboats.
mod cavern;
mod dock;
mod plant;

use super::super::art::pixels::{FLOOR, WALL};
use super::{Block, LANDING, Level, RESERVOIR, floor};
use crate::minnesota_talk::street_homes::warp;

const RAMPS: [&str; 8] = [
    "RGB 30,30,25, 20,24,25, 11,16,19, 3,5,9", // limestone deck
    "RGB 26,29,31, 14,18,23, 7,10,16, 2,3,7",  // blue steel
    "RGB 31,31,23, 31,22,5, 20,10,3, 5,4,6",   // gantry
    "RGB 31,27,23, 31,9,7, 18,4,6, 5,2,5",     // stop
    "RGB 27,31,31, 8,27,29, 3,15,21, 1,6,12",  // reservoir
    "RGB 29,31,23, 10,30,18, 4,16,11, 1,5,9",  // engaged
    "RGB 31,27,18, 24,15,9, 14,8,6, 5,3,7",    // dock planks
    "RGB 30,30,31, 19,18,31, 10,9,19, 3,3,9",  // basalt and insulators
];

// The first nine entries are referenced by changeblock in scripts/pumps.
const SYMBOLS: &[u8] = b"#-ioPLZ~t%.:;ABCDEFGHJKMNSTUVWXY_abefgjklpruvwz,?[]=+<>!I0";
const ROWS: &[&str] = &[
    "############################################",
    "######a;;HKKKHKKKHKKKHKKKH~~~;~?~,;?~~~X;b##",
    "####ra,~~kfffkfffkfffkfffk~;;~~~vvu~;~__~b##",
    "##ra~~,;~kgggkgggkgggkgggk~~,T;,BVW~~~~_;~b#",
    "###ra;~~~kgggkgggkgggkgggk~___~~J~J~?~;_~b##",
    "##raa~;?,kgggkgggkgggkgggk~_+__<___+____?,b#",
    "#rrrra;~?kgggkgggkgggkgggk~?z!!!>!!~>!!~~?b#",
    "#[===]ab~kgggkgggkfffkgggk,;z?~;+_~;>~~~;~;b",
    "#[=HKKKH?kjjjkjjjkgggkjjjk??z?brra~~<+__~??b",
    "#[akfffk,~~?,~;;?kgggk?,~;~?z~[==]a~~!!~~,b#",
    "##akgggk;~~,~,;?~Djjjk,~,;?~_?~,,??~~~~~?~b#",
    "ra~kjjjk~;N.------ppppppppp_+__<___+____+_##",
    "a,HKAKEeeeE:,?~~~~;~?~,,?~~~~;~>!CCCCCCCC>b#",
    "a?k::;rrrrb:HKKKKKKH,~;?~~~;,~~>~~Jw~~~Jl>b#",
    "#akS.------.kEeeeE~k~;??~,~~,;~>~uuvvvuul>~b",
    "#ak?:kk~~~?,kKHHHKKkbarrarrb;~~>?BVVVVVWl>b#",
    "a~k,:~kEeeEkkI000I~kbr##rrarb?;>~~J~~J~;l>##",
    "a,k~%?kKHHKkHKKIZIKH[====]uu~J?>,~bra~?~l>b#",
    "#ak~:~kI00Ik?~~..~?;;[==~_+_______+~~~kkk>b#",
    "#aHK:KkI00Ik????:??;???[~>!!~!!>!~_?~~KKH>b#",
    "##a;:?HKKKKH,HKK%H~,~~?,~>~~~~,>~~_~;FYlH>b#",
    "#ak;.------%----.;?~~~,~~+_____<~~_<_+_~~>b#",
    "#ba?,k?,:,,,k~?,k;~~,~~~~J!!lCCCCCCCCC>~l>b#",
    "a,?~~HKH:~~bHKKKH~;~?;,,?~??l;~?w,+___+__+##",
    "#aHKKKKHMKKHKKKKKKKKH~;?~brrl~~,~?J!!~!!~~b#",
    "##kI00Ik:~~kEeeEk,;~k~??~brrl;~;uuuuv~~,;~b#",
    "##kI00Ik%;?kI00IkKKKHKKKHKKKlKKHBVVVW~;~~~~b",
    "##kKKKKk.?~HKKKKHfffkfffkfffkb,?J~~J~~~;?,b#",
    "#aHKHH..:;,k,a~;kgggkgggkgggk~?k~;,~~~?~~?b#",
    "#a~.----.;~k#ra,kgggkgggkgggk?;HKH?ba,~~?b##",
    "a??:???..??k#brakgggkgggkgggk???~kbrra??b###",
    "#ka:G?;~,~~k=]rakjjjkjjjkjjjkbrrrbrr##rra###",
    "#a,%?HKKKKKH[==br####rra,;?~~?~brr####rra###",
    "a~~:.?~br##rra;[========]?,;brr#rra~?b######",
    "a,?U.br#######rra;;~?~,,?~bra;;?~,b#########",
    "############################################",
];

pub(super) fn level() -> Level {
    Level {
        name: "MnBoundaryReservoir",
        id: RESERVOIR,
        rows: ROWS,
        symbols: SYMBOLS,
        draw,
        ramps: RAMPS,
        warps: vec![
            warp(7, 69, LANDING, 4),
            warp(7, 68, LANDING, 4),
            warp(79, 3, LANDING, 6),
            warp(79, 4, LANDING, 6),
        ],
        panels: &[
            (8, 63, "MnBasinReservoirPlan"),
            (9, 63, "MnBasinReservoirPlan"),
            (6, 29, "MnBasinSwitchNotice"),
            (7, 29, "MnBasinSwitchNotice"),
            (20, 23, "MnBasinDamNotice"),
            (21, 23, "MnBasinDamNotice"),
            (60, 7, "MnBasinDockNotice"),
            (61, 7, "MnBasinDockNotice"),
            (32, 35, "MnBasinCut"),
            (33, 35, "MnBasinCut"),
            (8, 25, "MnBasinStart"),
            (9, 25, "MnBasinStart"),
            (34, 21, "MnBasinDrain"),
            (35, 21, "MnBasinDrain"),
            (74, 41, "MnBasinWinch"),
            (75, 41, "MnBasinWinch"),
        ],
        actors: &[
            ("MN_BASIN_WATCH", "SPRITE_ROCKET", 17, 48),
            ("MN_BASIN_PILOT", "SPRITE_SAILOR", 57, 9),
        ],
        callbacks: &[
            ("MAPCALLBACK_TILES", "MnBasinCisternTiles"),
            ("MAPCALLBACK_OBJECTS", "MnBasinSubstationObjects"),
        ],
    }
}

fn draw(symbol: u8) -> Option<Block> {
    cavern::draw(symbol)
        .or_else(|| plant::draw(symbol))
        .or_else(|| dock::draw(symbol))
}

// The tileset bank is shared by all three zones. Compose the long spans
// from repeated 8px runs, letting the native sheet intern the exact glyphs.
fn patch(b: &mut Block, index: usize, ink: u8, rows: [&str; 8]) {
    b.ink[index] = ink;
    b.stamp(index % 4 * 8, index / 4 * 8, &rows);
}
