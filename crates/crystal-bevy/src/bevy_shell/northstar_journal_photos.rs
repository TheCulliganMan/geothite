//! Josie's close-ups sit over the same landscapes as her trail assignments.

use super::{BLUE, CORAL, Canvas, MINT, NAVY, OCHRE, PAPER, RUST};

// Two-pixel ink squares in the foreground, single pixels in the distance.
fn print(lcd: &mut Canvas, x: i32, y: i32, subject: &str) {
    for (row, line) in subject.trim().lines().enumerate() {
        for (col, dot) in line.trim().bytes().enumerate() {
            let ink = match dot {
                b'.' => continue,
                b'#' => NAVY,
                b'b' => BLUE,
                b'w' => PAPER,
                b'y' => OCHRE,
                b'r' => RUST,
                b'o' => CORAL,
                b'm' => MINT,
                _ => unreachable!("unknown photo ink"),
            };
            lcd.rect(x + 2 * col as i32, y + 2 * row as i32, 2, 2, ink);
        }
    }
}

pub(super) fn draw(lcd: &mut Canvas, index: usize) {
    match index {
        1 => print(
            lcd,
            47,
            17,
            "
            .....#bbwwwwwb#
            .....#bbmmmmmb#
            .....#bbwwwwwb#
            ....############
            ...#roooooooooor#
            ....#rrrrrrr#####
            ....#rooyooooww#
            ....#roorrroooow#
            ....#rooryroooww#
            ....#roorrrooooow##
            ...#rrooryroooowwwy###
            ...#rrooorroooooowoyyy###
            .r.#rrrroorroooooooooooor#
            ...#ywrrryrrrrrrrrroooorr#
            ..rywywrwwwrr#############
            .rrrywr#ryw#bb#bbbbbbbbbb#
            ...rrr######..###########
            ...r...........#..#..#.#
            .y..rrr...r
            .rr...r.r...r",
        ),
        2 => {
            // The fort on the far bank is almost lost behind the bill.
            lcd.rect(34, 25, 1, 9, NAVY);
            lcd.rect(35, 25, 5, 2, CORAL);
            lcd.rect(32, 32, 13, 6, RUST);
            lcd.rect(31, 30, 15, 2, NAVY);
            lcd.rect(36, 33, 3, 3, OCHRE);
            for x in [33, 42] {
                lcd.rect(x, 38, 2, 4, NAVY);
            }
            print(
                lcd,
                76,
                17,
                "
                ...............................###########
                ............................###yyyyyyyyyyy
                ..........................##yyyyyyywwwwwww
                .........................#yyyyyywwwwwwwwww
                ........................#yyyyywwwwww###www
                .......................#yyyywwwwwww#####ww
                ......................#yyyywwwwwww##ww##ww
                .....................#yyyywwwwwwww######ww
                ..................#####yyywwwwwwww#####www
                .............#####yyyyy##ywwwwwwwww###wwww
                ......#######yyyyyyyyyyyo##wwwwwwwwwwwwwww
                ..####yyyyyyyyyyyrrryyyyyoo##wwwwwwwwwwwww
                .#yyyyyyyyyyyyyyyyyyyyyyyoooo###wwwwwwwwyy
                #ooooooooooooooooooooooooooooooo##wwwwwyyy
                #rrr##############################wwwyyyyy
                .#rrooooooooooooooooooooooorrr##wwwwyyyyyy
                ..##rrrrrrrrrrrrrrrrrrrrrrr###wwwwyyyyyyyy
                ....#######################wwwwwyyyyyyyyyy
                ........................#yyywwyyyyyyyyyyyy
                .........................#yyyyyyyyyyyyyyyy",
            );
        }
        3 => bridge(lcd),
        4 => print(
            lcd,
            35,
            19,
            "
            ...#####
            ..#yrrry#..............y
            ..#rr#rr#........y...r......y
            ..#yr#rr#...........r.....r....r
            ..#yr#rr#...........##..###..
            ..#rr#rr#........#####w#www#..r
            ..#yr#rr#.....y.#wwy#ww#wyw#..y
            ..#yr#rr#.....r.#yww#yw#wwy##r
            ..#rr#rr#..y.##rrryrryyrryyrr##
            ..#yr#rr#.....#yryyrrryyryrry#
            ..#yr#rr#..r...#rrryyryrrryr#....y
            ..#rr#rr#.......###rryrrr###...r
            ..#yr#rr#.###......######.......###
            ..#yr#rr##yww####...........####wwy#
            ..#rr#rr#oyy#ooor###########rooo#yyo#
            .########oo#rroooooooyoooooooorr#ooo###
            ##mm##ww###.#rrrrooooyoooorrrr#..###wmm##
            mmm#ww##.....####rrrroyrrr####......##wmmm#
            mm#ww#...........#########............#wmmm#",
        ),
        5 => {
            print(
                lcd,
                11,
                17,
                "
                ...................##..##..##
                ..................#bb##bb##bb#
                ..................#bb#bbb#bb#
                ..................#bbbbbbbb#
                .................#bbbwwwwbbb#
                ................#bbwwwwwwwwbb#
                ................#bww#wwww#wwb#
                ................#bww#wwww#wwb#
                ..........###...#wwyyyyyyyyww#....###
                .......###bbb#####woooooooow#####bbb###
                ..#####bbbbbwwbbbb#wwwwwwww#bbbbbwwbbbb####
                .#bbbbwwwwwwbbbbbbbbbbbbbbbbbbbbbbbwwwwbbbb#
                ..####bbbbbb###bbbbbbbbbbbbbb####bbbbbb####",
            );
            for x in [10, 40, 70] {
                print(
                    lcd,
                    x,
                    41,
                    "
                    .##############
                    #yyyyyyyyyyyyyy#
                    .#rrrrrrrrrrrr#
                    .#yyryyryyryyr#
                    ..#ryyryyryyr#
                    ..#yyryyryryr#
                    ...#rrrrrrrr#
                    ....########",
                );
            }
        }
        6 => {
            print(
                lcd,
                45,
                17,
                "
                .....#######...........##...##
                ....#mmmmmmmb##.....###ww###wy#
                ...#mmwwwmmmmmb#...#wwwwwwwwwy##
                ..#mmmwmwmmmmmb#..#wywwwwwwwwwww#
                ..#mmmmmmmmmmmmb##ywwwywwwyywwwy#
                ..#bbbbbbbbbbbbb##ywwywwyywwywwwy#
                .#bbbbbbbbbbbbbbb#ywywwywwwywwywy#
                ..###bbbbbbbbbbbb##yywyywwywwywy#
                ...#b##yyyyyy###b##ywwyyyyywwyyy#
                ...#b#yyyyyyyyy#b##yyyyyyyyyyyyy#
                ..#yyyy##yyy##yyy##yyy##yyy##yyyy#
                ..#yyy#yy#y#yy#yy##yy#yy#y#yy#yyy#
                ...#yooyyyyyyyooy##yooyyyyyyyooy#
                ....#yy######yyy#..#yyy######yy#
                .....#y#wwww#yy#....#yy#wwww#y#
                .....#yy#oo#yy#......#yy#oo#yy#
                ....#m##yyyy##b#....#r##yyyy##o#
                ..##bmmm####mmmb####roo####oooow##
                .#mmmbbmmwwmmmbb#b#wwroowwooorrwww#
                #mmmbbbmmmmmmmbbb#wwwroowwooorrwwww",
            );
            // The camera strap slipped across their faces during the timer.
            for x in 0i32..160 {
                let y = 36 - (x - 76).abs() / 5;
                lcd.rect(x, y, 1, 5, NAVY);
                lcd.rect(x, y + 1, 1, 1, BLUE);
                if x % 5 < 3 {
                    lcd.rect(x, y + 3, 1, 1, OCHRE);
                }
            }
        }
        _ => {}
    }
}

fn bridge(lcd: &mut Canvas) {
    for row in 0..9 {
        lcd.rect(0, 48 + row, 85 + 4 * row - row % 2 * 3, 1, BLUE);
    }
    for x in 0..86 {
        let y = 16 + x / 4;
        lcd.rect(x, y, 1, 9, NAVY);
        lcd.rect(x, y + 1, 1, 4, if x % 9 == 0 { RUST } else { CORAL });
        lcd.rect(x, y + 6, 1, 1, OCHRE);
    }
    for x in [13, 48] {
        let top = 24 + x / 4;
        for offset in -10i32..=10 {
            let y = top + 9 - offset.abs() + offset / 4;
            lcd.rect(x + offset, y, 2, 3, NAVY);
        }
        lcd.rect(x - 4, top, 10, 51 - top, NAVY);
        lcd.rect(x - 3, top, 6, 50 - top, RUST);
        lcd.rect(x - 3, top, 2, 50 - top, CORAL);
        for y in [38, 43] {
            lcd.rect(x - 3, y, 7, 2, PAPER);
        }
        lcd.rect(x - 6, 50, 13, 1, MINT);
    }
    for x in (2..98).step_by(9) {
        lcd.rect(x, 52 + x % 4, 5, 1, MINT);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    use crystal_assets::northstar_friend::{STOPS, VOUCHER};

    use super::super::super::friend;

    #[test]
    fn friend_photos_only_illustrate_developed_frames() {
        let flags: BTreeSet<_> = STOPS.iter().map(|stop| stop.done.to_owned()).collect();
        let mut photos = BTreeSet::new();
        for index in 1..=6 {
            let mut entry = friend::page(&flags, index, VOUCHER);
            let print = entry.render();
            entry.marks[index - 1] = false;
            let blank = entry.render();
            let panel = 16 * 640..57 * 640;
            assert_ne!(print[panel.clone()], blank[panel.clone()], "print {index}");
            assert_eq!(print[..panel.start], blank[..panel.start]);
            assert_eq!(print[panel.end..128 * 640], blank[panel.end..128 * 640]);
            assert!(
                photos.insert(print[panel].to_vec()),
                "duplicate print {index}"
            );
        }
    }

    #[test]
    #[ignore = "writes the six journal pages to CRYSTAL_FRIEND_CAPTURE"]
    fn capture_friend_photos() {
        let path = PathBuf::from(std::env::var_os("CRYSTAL_FRIEND_CAPTURE").expect("capture path"));
        std::fs::create_dir_all(&path).expect("create photo directory");
        let flags = STOPS.iter().map(|stop| stop.done.to_owned()).collect();
        for index in 1..=6 {
            let page = friend::page(&flags, index, VOUCHER).render();
            image::RgbaImage::from_raw(160, 144, page)
                .expect("journal page dimensions")
                .save(path.join(format!("josie-{index}.png")))
                .expect("write photo page");
        }
    }
}
