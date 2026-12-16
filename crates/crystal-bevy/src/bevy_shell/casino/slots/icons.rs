//! Enamel emblems. The pay strip and cylinders use the same cutouts at 1x and 2x.

use crystal_core::state::SlotSymbol;
use crystal_core::systems::special_routines;

use crate::bevy_shell::northstar_lcd::{Ink, Screen};

pub(super) const SYMBOLS: [SlotSymbol; 6] = [
    SlotSymbol::Seven,
    SlotSymbol::Pokeball,
    SlotSymbol::Staryu,
    SlotSymbol::Squirtle,
    SlotSymbol::Pikachu,
    SlotSymbol::Cherry,
];

pub(super) fn symbol(name: &str) -> SlotSymbol {
    SYMBOLS
        .into_iter()
        .find(|&item| special_routines::slot_symbol_name(item) == name)
        .expect("slot window names come from the six core reel symbols")
}

pub(super) fn name(symbol: SlotSymbol) -> &'static str {
    match symbol {
        SlotSymbol::Seven => "SEVEN",
        SlotSymbol::Pokeball => "BALL",
        SlotSymbol::Staryu => "STAR",
        SlotSymbol::Squirtle => "BELL",
        SlotSymbol::Pikachu => "PLUM",
        SlotSymbol::Cherry => "CHERRY",
    }
}

type Stamp = [&'static [u8; 11]; 11];

const SEVEN: Stamp = [
    b"...........",
    b".#########.",
    b".#wwwwrrr#.",
    b".#rrrssrr#.",
    b".#r###rrs#.",
    b".###.rrs#..",
    b"....#rrs#..",
    b"...#wrr#...",
    b"...#rrs#...",
    b"...#sss#...",
    b"...#####...",
];

const BALL: Stamp = [
    b"...#####...",
    b"..#hrrrr#..",
    b".#wwhrrrs#.",
    b"#hwr###rss#",
    b"#rr#lwl#ss#",
    b"####www####",
    b"#ww#lwb#lb#",
    b"#www###wlb#",
    b".#wwwwwlb#.",
    b"..#llbbb#..",
    b"...#####...",
];

const STAR: Stamp = [
    b".....#.....",
    b"....#w#....",
    b"....#m#....",
    b".###wmv###.",
    b"#wwmmmvvvg#",
    b".#wmvvvvg#.",
    b"..#mvvvg#..",
    b"..#vvggg#..",
    b".#vvg#ggg#.",
    b".#g##.##g#.",
    b".##.....##.",
];

const BELL: Stamp = [
    b"....###....",
    b"....#y#....",
    b"...##o##...",
    b"..#wwyyo#..",
    b"..#wyyyo#..",
    b"..#yyooo#..",
    b".#wyyooot#.",
    b".#ooooott#.",
    b"#wyyyyyyyo#",
    b".####o####.",
    b"....###....",
];

const PLUM: Stamp = [
    b"......##...",
    b"....##vg#..",
    b".####gg##..",
    b".#mvg##....",
    b"..##papp#..",
    b".#wwpaapp#.",
    b".#wpppaau#.",
    b".#ppppaau#.",
    b"..#paaau#..",
    b"...#uuu#...",
    b"....###....",
];

const CHERRY: Stamp = [
    b".....####..",
    b"....#vmvg#.",
    b"...#g####..",
    b"..#g#.#g#..",
    b".###..#g#..",
    b"#wrr#..###.",
    b"#rrs#.#wrr#",
    b".#ss#.#rrs#",
    b"..##..#rss#",
    b".......###.",
    b"...........",
];

pub(super) fn stamp(lcd: &mut Screen, symbol: SlotSymbol, x: usize, y: usize, scale: usize) {
    let rows = match symbol {
        SlotSymbol::Seven => SEVEN,
        SlotSymbol::Pokeball => BALL,
        SlotSymbol::Staryu => STAR,
        SlotSymbol::Squirtle => BELL,
        SlotSymbol::Pikachu => PLUM,
        SlotSymbol::Cherry => CHERRY,
    };
    for (row, pixels) in rows.iter().enumerate() {
        for (col, pixel) in pixels.iter().enumerate() {
            let color: Ink = match pixel {
                b'.' => continue,
                b'#' => [51, 22, 58],
                b'w' => [255, 255, 237],
                b'r' => [255, 47, 66],
                b's' => [178, 14, 59],
                b'h' => [255, 137, 126],
                b'l' => [199, 229, 253],
                b'b' => [122, 151, 205],
                b'm' => [152, 255, 183],
                b'v' => [28, 201, 120],
                b'g' => [7, 117, 91],
                b'y' => [255, 218, 52],
                b'o' => [255, 149, 28],
                b't' => [176, 78, 21],
                b'p' => [221, 130, 255],
                b'a' => [154, 54, 209],
                b'u' => [88, 26, 133],
                _ => unreachable!("unknown enamel color"),
            };
            for dy in 0..scale {
                let line = y + row * scale + dy;
                if scale == 1 || (super::TOP..super::BOTTOM).contains(&line) {
                    lcd.rect(x + col * scale, line, scale, 1, color);
                }
            }
        }
    }
}
