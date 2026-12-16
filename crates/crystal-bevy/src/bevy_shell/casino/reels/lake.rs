//! A brass cabinet with a sunset over the lake behind its drums.

use super::{
    CREAM, GOLD, Ink, LOOBIT, Lake, MINT, NIGHT, Phase, SYMBOLS, Screen, center, glint, label, stop,
};

const PINE: Ink = [11, 43, 52];
const SPRUCE: Ink = [18, 94, 92];
const BRASS: Ink = [186, 105, 42];
const WOOD: Ink = [95, 42, 39];
const LEMON: Ink = [255, 237, 141];
const RED: Ink = [182, 42, 36];
const WHITE: Ink = [255; 3];

pub(super) fn paint(lcd: &mut Screen, lake: &Lake, phase: Phase, frame: usize, end: usize) {
    let selecting = phase == Phase::Hold && frame == end;
    let won = matches!(phase, Phase::Settled(1..)) && frame + super::GLOW >= end;
    let jackpot = won && lake.multiplier() == 18;
    if jackpot {
        fireworks(lcd, frame);
    } else {
        sunset(lcd);
    }
    lcd.rect(0, 39, 160, 74, PINE);
    lcd.rect(0, 39, 160, 1, GOLD);
    for (i, x) in [33, 80, 127].into_iter().enumerate() {
        let cursor = selecting && i == lake.cursor;
        let winning = won && (lake.multiplier() != 2 || lake.line[i] == LOOBIT);
        let locked = lake.held[i] && (selecting || frame < end);
        let remaining = if phase == Phase::Betting || lake.held[i] {
            0
        } else {
            stop(i).saturating_sub(frame)
        };
        let distance = 7 + (7 + lake.line[i] - lake.before[i]) % 7;
        let offset = usize::from(distance) * 30 * remaining * remaining / stop(i).pow(2);
        let rim = if cursor || winning {
            [BRASS, GOLD, LEMON, WHITE]
        } else if locked {
            [SPRUCE, [42, 193, 159], MINT, WHITE]
        } else {
            [WOOD, BRASS, GOLD, CREAM]
        };
        bezel(lcd, x, rim);
        drum(lcd, x, lake.line[i], offset, winning);
        let (fill, ink) = if cursor || winning {
            (GOLD, NIGHT)
        } else if locked {
            (MINT, NIGHT)
        } else {
            (SPRUCE, CREAM)
        };
        lcd.rect(x - 19, 79, 38, 10, fill);
        lcd.rect(x - 19, 79, 38, 1, if ink == NIGHT { WHITE } else { [41, 154, 131] });
        let name = if locked {
            "HELD"
        } else if remaining != 0 {
            "..."
        } else {
            SYMBOLS[lake.line[i] as usize]
        };
        label(lcd, x - name.len() * 3, 81, name, ink);
        if locked {
            lock(lcd, x + 13);
        }
        if cursor {
            for j in 0..7 {
                lcd.rect(x - 6 + j, 32 + j, 13 - 2 * j, 1, NIGHT);
            }
            lcd.rect(x - 4, 33, 9, 1, WHITE);
            for j in 1..5 {
                lcd.rect(x - 4 + j, 33 + j, 9 - 2 * j, 1, GOLD);
                lcd.rect(x - 4 + j, 33 + j, 5 - j, 1, LEMON);
            }
        }
        if winning {
            let d = (i * 3 + frame / 3) % 5;
            for (sx, sy) in [(x - 14, 46 + d), (x + 14, 71 - d)] {
                glint(lcd, sx, sy, [243, 128, 38]);
                lcd.rect(sx - 1, sy, 3, 1, WHITE);
                lcd.rect(sx, sy - 1, 1, 3, WHITE);
            }
            glint(lcd, x - 18 + (frame + 10 * i) % 36, 38, LEMON);
        }
    }
    for x in [0, 150] {
        lcd.rect(x + 1, 40, 8, 51, WOOD);
        lcd.rect(x + 2, 40, 6, 51, NIGHT);
        for j in 0..6 {
            let light = jackpot || (j + frame / 4) % 3 == 0;
            let y = 43 + j * 9;
            lcd.rect(x + 2, y - 1, 6, 4, BRASS);
            lcd.rect(x + 3, y - 2, 4, 6, GOLD);
            lcd.rect(x + 3, y - 1, 4, 4, if light { LEMON } else { RED });
            lcd.rect(x + 4, y - 1, 2, 1, if light { WHITE } else { [255, 147, 84] });
        }
        for j in 0..6 {
            let len = 5 + j;
            let dx = if x == 0 { 0 } else { 10 - len };
            lcd.rect(x + dx, 54 + j, len, 1, LEMON);
            lcd.rect(x + dx, 65 - j, len, 1, BRASS);
            if j >= 2 {
                let dx = if x == 0 { 0 } else { 13 - len };
                lcd.rect(x + dx, 54 + j, len - 3, 1, GOLD);
                lcd.rect(x + dx, 65 - j, len - 3, 1, RED);
            }
        }
    }
    lcd.rect(0, 93, 160, 1, SPRUCE);
    label(lcd, 6, 95, "3 LOOBIT", CREAM);
    label(lcd, 60, 95, "18×", GOLD);
    label(lcd, 88, 95, "2 LOOBIT", CREAM);
    label(lcd, 142, 95, "2×", GOLD);
    lcd.rect(81, 95, 1, 7, SPRUCE);
    center(lcd, 105, "OTHER TRIPLES 6×", MINT);
    for x in [18, 142] {
        lcd.rect(x - 10, 108, 21, 1, SPRUCE);
        glint(lcd, x, 108, GOLD);
    }
}

fn bezel(lcd: &mut Screen, x: usize, [shade, base, edge, light]: [Ink; 4]) {
    lcd.rect(x - 23, 40, 46, 50, WOOD);
    lcd.rect(x - 21, 37, 42, 56, WOOD);
    lcd.rect(x - 22, 39, 44, 52, base);
    lcd.rect(x - 21, 38, 42, 54, base);
    lcd.rect(x - 20, 37, 40, 1, edge);
    lcd.rect(x - 18, 38, 36, 1, light);
    lcd.rect(x - 21, 39, 42, 1, shade);
    lcd.rect(x - 21, 90, 42, 1, edge);
    lcd.rect(x - 17, 91, 34, 1, shade);
    lcd.rect(x - 20, 40, 40, 50, NIGHT);
    for rail in [x - 22, x + 20] {
        for (y, h, a, b) in [
            (40, 3, light, edge),
            (43, 6, edge, base),
            (49, 4, base, shade),
            (53, 2, edge, base),
            (55, 1, light, light),
            (56, 7, light, edge),
            (63, 7, edge, base),
            (70, 6, base, shade),
            (76, 2, light, edge),
            (78, 11, edge, base),
        ] {
            lcd.rect(rail, y, 1, h, a);
            lcd.rect(rail + 1, y, 1, h, b);
        }
        for y in [42, 86] {
            lcd.rect(rail, y, 2, 2, shade);
            lcd.rect(rail, y, 1, 1, light);
        }
    }
}

fn lock(lcd: &mut Screen, x: usize) {
    lcd.rect(x - 2, 42, 5, 6, NIGHT);
    lcd.rect(x - 3, 43, 7, 5, NIGHT);
    lcd.rect(x - 2, 43, 5, 5, CREAM);
    lcd.rect(x - 1, 44, 3, 4, WOOD);
    lcd.rect(x - 4, 46, 9, 7, NIGHT);
    lcd.rect(x - 3, 47, 7, 5, GOLD);
    lcd.rect(x - 3, 47, 7, 1, LEMON);
    lcd.rect(x - 3, 51, 7, 1, BRASS);
    lcd.rect(x - 1, 48, 3, 2, WOOD);
    lcd.rect(x, 50, 1, 1, WOOD);
}

fn sunset(lcd: &mut Screen) {
    for (y, ink) in [
        [110, 55, 118], [143, 61, 128], [186, 65, 130], [208, 74, 130],
        [225, 76, 126], [241, 87, 114], [248, 98, 104], [255, 110, 99],
        [255, 135, 88], [255, 154, 92], [255, 168, 84], [255, 185, 99],
        [255, 199, 105], [255, 214, 124], [255, 228, 151], [255, 214, 124],
        [226, 105, 106], [253, 141, 96], [183, 84, 124], [139, 72, 125],
        [109, 71, 130], [71, 67, 116], [47, 60, 98], [32, 44, 77], PINE,
    ].into_iter().enumerate() {
        lcd.rect(0, 14 + y, 160, 1, ink);
    }
    for y in 0usize..13 {
        let r = (81 - y.abs_diff(9).pow(2)).isqrt();
        lcd.rect(80 - r, 17 + y, 2 * r + 1, 1, if y < 9 { CREAM } else { LEMON });
    }
    for (x, y, w) in [
        (16, 19, 16), (24, 18, 15), (39, 19, 7), (48, 23, 26), (56, 22, 9),
        (85, 20, 16), (94, 19, 7), (101, 24, 25), (110, 23, 11), (123, 17, 14),
    ] {
        lcd.rect(x, y, w, 1, [255, 160, 129]);
        lcd.rect(x + 3, y + 1, w / 2, 1, [255, 197, 130]);
    }
    for side in [false, true] {
        for i in 0usize..70 {
            let x = if side { 159 - i } else { i };
            let ridge = 2 + (69 - i) / 13 + (i / 2 + 6 * usize::from(side)) % 9 / 4;
            lcd.rect(x, 31 - ridge, 1, ridge, [148, 68, 107]);
            if i < 61 {
                let h = 1 + (60 - i) / 10 + ((i * 37 / 5) % 5) / 2;
                lcd.rect(x, 32 - h, 1, h, [67, 49, 88]);
            }
        }
        let trees = if side {
            [(5, 15), (13, 10), (21, 19), (27, 10), (34, 14), (43, 7)]
        } else {
            [(4, 10), (13, 18), (20, 12), (29, 15), (39, 9), (46, 6)]
        };
        for (x, h) in trees {
            let x = if side { 159 - x } else { x };
            for y in 0..h {
                let r = (y + 2 * (y % 4)) / 5;
                lcd.rect(x - r, 34 - h + y, r * 2 + 1, 1, PINE);
                if r > 0 && y % 4 == 3 {
                    lcd.rect(if side { x - r } else { x + r }, 34 - h + y, 1, 1, BRASS);
                }
            }
        }
        lcd.rect(if side { 107 } else { 0 }, 33, 53, 2, PINE);
        for (x, y, w) in [(9, 35, 9), (27, 36, 14), (47, 35, 9), (59, 33, 6), (67, 35, 4)] {
            lcd.rect(if side { 160 - x - w } else { x }, y, w, 1, [237, 110, 127]);
        }
    }
    for (x, y, w) in [
        (68, 30, 24), (72, 31, 16), (64, 32, 9), (76, 32, 19), (69, 33, 15),
        (86, 33, 6), (72, 34, 18), (76, 35, 8), (70, 36, 9), (81, 36, 5),
    ] {
        lcd.rect(x, y, w, 1, GOLD);
        lcd.rect(x + 2, y, w / 2, 1, LEMON);
    }
    for (x, y) in [(43, 16), (65, 19), (95, 16), (119, 21)] {
        lcd.rect(x, y, 1, 1, CREAM);
    }
    for (x, y) in [(54, 18), (103, 23)] {
        glint(lcd, x, y, LEMON);
    }
}

// At three Loobit the marquee flips over. Keep all three winning reels visible.
fn fireworks(lcd: &mut Screen, frame: usize) {
    let sky = [[22, 20, 59], [39, 27, 83], [64, 36, 95], [99, 47, 102], [170, 57, 101]];
    for (i, ink) in sky.into_iter().enumerate() {
        lcd.rect(0, 14 + 5 * i, 160, 5, ink);
    }
    for i in 0..46 {
        let x = (i * 47 + 3) % 160;
        lcd.rect(x, 15 + (x * 7 + i) % 22, 1, 1, [MINT, GOLD, WHITE][i % 3]);
    }
    for (x, y, color) in [(12, 24, MINT), (28, 29, [255, 116, 172]), (132, 24, GOLD), (148, 29, MINT)] {
        let r = 6 + (frame / 3 + x) % 4;
        for k in [r - 3, r - 2, r] {
            let ink = if k == r { CREAM } else { color };
            for (dx, dy) in [(k, 0), (0, k), (k * 3 / 4, k * 3 / 4)] {
                for px in [x - dx, x + dx] {
                    for py in [y - dy, y + dy] {
                        lcd.rect(px, py, 1, 1, ink);
                    }
                }
            }
        }
        glint(lcd, x, y, WHITE);
    }
    for (i, shade) in [WOOD, GOLD, LEMON, [155, 37, 66], [95, 19, 65]].into_iter().enumerate() {
        lcd.rect(33 + i, 20 + i, 94 - i * 2, 14 - 2 * i, shade);
        lcd.rect(37 + i, 16 + i / 2, 86 - 2 * i, 22 - i, shade);
    }
    for (y, ink) in [(21, WOOD), (20, [235, 76, 52]), (19, LEMON)] {
        lcd.scaled_text(39, y, "JACKPOT", ink, 2).expect("jackpot fits the marquee");
    }
    for x in [35, 124] {
        glint(lcd, x, 26, WHITE);
    }
}

fn drum(lcd: &mut Screen, x: usize, symbol: u8, offset: usize, winning: bool) {
    // The curved paper darkens where it turns behind the brass lip.
    for y in 41usize..78 {
        let color = match y.min(118 - y) {
            41 => [95, 62, 65],
            42 => [145, 98, 83],
            43 => [182, 135, 104],
            44 => [213, 163, 119],
            45 => [233, 188, 138],
            46..=47 => [249, 212, 158],
            48..=50 => [255, 227, 182],
            55..=57 => [255, 251, 232],
            _ => CREAM,
        };
        lcd.rect(x - 19, y, 38, 1, color);
        for edge in [x - 19, x + 18] {
            lcd.rect(edge, y, 1, 1, color.map(|c| c - c / 6));
        }
    }
    if winning {
        for j in 0usize..15 {
            let r = 16 - j / 2;
            for y in [59 - j, 59 + j] {
                lcd.rect(x - r, y, r * 2, 1, if j < 10 { LEMON } else { GOLD });
                if j < 12 {
                    lcd.rect(x - r + 2, y, r * 2 - 4, 1, CREAM);
                }
            }
        }
    }
    for step in -2..=1 {
        let top = 47 + (offset % 30) as i32 + step * 30;
        if top >= 78 || top + 24 <= 41 {
            continue;
        }
        let index = (i32::from(symbol) - (offset / 30) as i32 - step).rem_euclid(7);
        let (colors, rows) = motif(index);
        let scale = 24 / rows.len();
        for (dy, row) in rows.iter().enumerate() {
            for (dx, c) in row.bytes().enumerate() {
                let ink = match c {
                    b'#' => [20, 22, 51],
                    b'o' => colors[0],
                    b'-' => colors[1],
                    b'*' => colors[2],
                    b'+' => WHITE,
                    b'h' => [216, 252, 255],
                    b'b' => [58, 160, 219],
                    b'd' => [31, 51, 98],
                    b'p' => [249, 135, 135],
                    b'y' => LEMON,
                    b'r' => [177, 61, 35],
                    _ => continue,
                };
                for d in 0..scale {
                    let y = top + (dy * scale + d) as i32;
                    if (41..78).contains(&y) {
                        lcd.rect(x - 12 + dx * scale, y as usize, scale, 1, ink);
                    }
                }
            }
        }
    }
    for j in 0..5 {
        for dx in [x - 19 + j, x + 18 - j] {
            lcd.rect(dx, 55 + j, 1, 9 - 2 * j, WOOD);
            if j < 4 {
                lcd.rect(dx, 56 + j, 1, 7 - 2 * j, RED);
                lcd.rect(dx, 56 + j, 1, 1, [255, 105, 64]);
            }
        }
    }
}

fn motif(index: i32) -> ([Ink; 3], &'static [&'static str]) {
    match index {
        // MN_040 Loobit. Slate crown, pale cheek mask and echoing throat.
        0 => ([[153, 223, 249], [43, 81, 135], [60, 177, 204]], &[
            "...........##...........",
            ".........##bb##.........",
            ".......##b-----##.......",
            "......#b-hhb----d#......",
            ".....#b-b------ddd#.....",
            ".....#--dd---ddddd#.....",
            "....##hhhooddooooh##....",
            "....#h++++hooh+++ho#....",
            "....#h++#+hhhh+#oo*#....",
            ".....#ho##hhhh##o*#.....",
            "...##o#poo----oop#o##...",
            "..#b-oo###bdd-###oo-d#..",
            ".#bdoohhho#dd#ohooo*d-#.",
            "#b-#oh+++oo##oooooo*#d-#",
            "#h#ohh++hoooooooooo**#o#",
            "#o#ohhhoooooooooooo**#*#",
            ".#d#oooooooooooooo**#d#.",
            "..##ooooooooooooo***##..",
            "....#*ooooooooo****#....",
            ".....#**********bb#.....",
            "......##bbbbbbbb##......",
            ".....#b-d######d-b#.....",
            "....#b-dd#....#d--d#....",
            "....#####......#####....",
        ]),
        // MN_043 Jiglet. Gold eyelet, enamel fins and curled blue tail.
        1 => ([[255, 181, 43], [47, 102, 183], [235, 104, 31]], &[
            "..............#####.....",
            "......###....#hbbb-##...",
            ".....#yyo#..#b+bb---d#..",
            "....#+o#oo#.#b-###--bd#.",
            "....#yo#o*#..##...#-bb#.",
            ".....#oo*#.........#-b-#",
            "......#o#..........#-b-#",
            "....##yoo##........#-bd#",
            "...#y++yooo##.....#-bbd#",
            "..#y++yoooooo#...#-bbd#.",
            ".#y+yoooooooo*#.#-bbd#..",
            ".#yyooooooooo**#-bbd#...",
            "#yooo##ooooo**r-bdd#....",
            "#yooo#+oooo**r-bd##.....",
            "#oooo##ooo**r-bd#.......",
            "#oooo##oo**r-bd####.....",
            ".#ooopoo**rb-##yyy*##...",
            ".#ooooo**rb-#y++yooo*#..",
            "..#*****rb--#booooo**#..",
            "...#rrrbb--d#-b****r-#..",
            "....#bb---dd##--bb--d#..",
            ".....##ddd##..##ddd##...",
            ".......###......###.....",
            "........................",
        ]),
        2 => ([[251, 77, 33], RED, [255, 152, 53]], &[
            ".....#......", "....#*#.....", "..#.#*#.#...", "..#o#oo*#...",
            "#.#oo-o-#.#.", "#*oo-o-o-o#.", ".#oo-oo--#..", "..#oo---#...",
            ".#---#---#..", "..###-###...", ".....#......", ".....#......",
        ]),
        3 => ([[35, 164, 103], PINE, BRASS], &[
            ".....#......", "....#+#.....", "...#+oo#....", "..#oo-o-#...",
            "....#-#.....", "...#+oo#....", "..#+oo--#...", ".#-+---+-#..",
            "..#oooo-#...", ".#oo-----#..", "#----*----#.", "....#*#.....",
        ]),
        4 => ([[92, 123, 228], [72, 46, 145], [57, 177, 86]], &[
            "...##..###..", "..#**##**#..", "...#**#*#...", "....####....",
            ".####..####.", "#o+oo##+ooo#", "#+oo-#oo-o-#", "#oo--#ooo--#",
            ".#-##+++###.", "..#++oo-#...", "..#oo---#...", "...#####....",
        ]),
        5 => ([[249, 81, 45], RED, GOLD], &[
            "........###.", "........#*#.", ".......#*#..", "......#*#...",
            "#....#*#...#", "#*###*####*#", "#o*******oo#", ".#oo#*#oo-#.",
            "..#-#*#--#..", "...#**###...", "..#**#......", "..###.......",
        ]),
        _ => ([LEMON, [242, 126, 32], GOLD], &[
            "....####....", "..##oo#.....", ".#*oo#....*.", ".#oo#....***",
            "#*oo#.....*.", "#ooo#.......", "#ooo*#....#.", ".#*oo*####o#",
            ".#*oooooo*#.", "..#-****-#..", "...######...", "............",
        ]),
    }
}
