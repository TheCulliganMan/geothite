//! Ice cream on the midway. The three-quarter poses follow the front sprites
//! in gfx/pokemon. Keep the native pixel clusters for the eyes, paws and markings.
use image::{Rgba, RgbaImage};
use std::f32::consts::TAU;
type Color = u32;
const INK: Color = 0x110e19;
const WHITE: Color = 0xfffbe5;
const VANILLA: Color = 0xffe2a6;
const GOLD: Color = 0xffbf47;
const PLUM: Color = 0x634364;
const DARK: Color = 0x45304f;
const MINT: Color = 0x7ae2c6;
const RED: Color = 0xe24c54;
struct Art<'a> {
    out: &'a mut RgbaImage,
}
impl Art<'_> {
    fn dot(&mut self, x: i32, y: i32, c: Color) {
        let rgb = Rgba([(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
        if let Some(px) = self.out.get_pixel_mut_checked(x as u32, y as u32) {
            *px = rgb;
        }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for j in y..y + h {
            for i in x..x + w {
                self.dot(i, j, c);
            }
        }
    }
    fn oval(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for j in -h..=h {
            let r =
                ((1.0 - (j as f32 / (h as f32 + 0.33)).powi(2)).sqrt() * (w as f32 + 0.42)) as i32;
            self.rect(x - r, y + j, 2 * r + 1, 1, c);
        }
    }
    fn bean(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        self.oval(x, y, w, h, INK);
        self.oval(x, y, w - 1, h - 1, c);
    }
    fn line(&mut self, (x, y): (i32, i32), (u, v): (i32, i32), c: Color) {
        let n = (u - x).abs().max((v - y).abs()).max(1);
        for i in 0..=n {
            self.dot(x + (u - x) * i / n, y + (v - y) * i / n, c);
        }
    }
    fn shape(&mut self, p: &[(i32, i32)], c: Color) {
        let top = p.iter().map(|v| v.1).min().unwrap_or(0);
        let bottom = p.iter().map(|v| v.1).max().unwrap_or(0);
        for row in top..=bottom {
            let mut xs = [0; 32];
            let mut count = 0;
            for (i, &(x, y)) in p.iter().enumerate() {
                let (u, v) = p[(i + 1) % p.len()];
                if (row < y) != (row < v) {
                    xs[count] = x + (row - y) * (u - x) / (v - y);
                    count += 1;
                }
            }
            xs[..count].sort_unstable();
            for a in xs[..count].as_chunks::<2>().0 {
                self.rect(a[0], row, a[1] - a[0] + 1, 1, c);
            }
        }
        for (i, &a) in p.iter().enumerate() {
            self.line(a, p[(i + 1) % p.len()], c);
        }
    }
    fn sparkle(&mut self, x: i32, y: i32, r: i32) {
        self.rect(x - r, y, 2 * r + 1, 1, WHITE);
        self.rect(x, y - r, 1, 2 * r + 1, WHITE);
    }
}

pub(super) fn draw(out: &mut RgbaImage, age: i32, modeled: bool) {
    let a = &mut Art { out };
    let mut top = 0;
    for (end, c) in [
        (6, 0x696bc0),
        (14, 0x9378c4),
        (21, 0xc78ac2),
        (30, 0xf098ac),
        (40, 0xffaa86),
        (55, 0xffc47e),
        (79, 0xffdc90),
        (105, 0xa55571),
        (120, 0xe78357),
        (144, 0x994763),
    ] {
        a.rect(0, top, 160, end - top, c);
        top = end;
    }
    a.oval(44, 37, 13, 13, 0xffdf91);
    a.oval(44, 37, 11, 11, 0xfff7bd);
    for i in 0..13 {
        let x = (i * 47 + age / 15) % 186 - 13;
        let y = 14 + (i * 17) % 33;
        a.rect(x, y, 13 + i % 8, 1, 0xffd4a6);
        a.rect(x + 4, y - 1, 6, 1, 0xffd4a6);
    }
    for i in 0..28 {
        let x = i * 6;
        let h = (i * 23) % 10;
        a.oval(x, 60 - h, 9, 7, 0xbe607a);
        a.oval(x + 2, 64 - h, 9, 8, PLUM);
    }
    wheel(a, age);
    for &(x, y, col) in &[(14, 35, RED), (47, 54, 0x328594), (145, 40, RED)] {
        let tip = (age / 6 + x) % 8;
        a.rect(x, y - 12, 2, 14, DARK);
        a.shape(
            &[(x + 1, y - 12), (x + 12, y - 10 + tip / 3), (x + 1, y - 6)],
            col,
        );
        a.rect(x, y - 13, 2, 2, GOLD);
        a.rect(x - 25, y + 19, 54, 36, DARK);
        for i in -4..4 {
            let shade = if i % 2 == 0 { col } else { WHITE };
            a.shape(
                &[
                    (x + i, y),
                    (x + i + 1, y),
                    (x + (i + 1) * 7, y + 19),
                    (x + i * 7, y + 19),
                ],
                shade,
            );
            a.oval(
                x + i * 7 + 3,
                y + 20,
                3,
                3,
                if i % 2 == 0 { PLUM } else { 0xe5a470 },
            );
            a.rect(
                x + i * 7 + 2,
                y + 25,
                2,
                2,
                if (age / 10 + i) % 2 == 0 { GOLD } else { WHITE },
            );
        }
        a.rect(x - 25, y + 28, 2, 22, RED);
        a.rect(x + 23, y + 28, 2, 22, RED);
    }
    for i in 0..80 {
        let y = 2 + i * (80 - i) / 123;
        a.rect(i, y, 1, 2, DARK);
        if i % 9 == 0 {
            let r = (age / 9 + i) % 4;
            a.shape(
                &[(i, y + 1), (i + 7, y + 2), (i + 3 + r - 2, y + 8)],
                [MINT, RED, GOLD, WHITE][(i % 4) as usize],
            );
        }
    }
    // The rear rail cuts out the clutter immediately behind the silhouettes.
    a.rect(0, 74, 160, 32, DARK);
    for x in (0..164).step_by(8) {
        let y = 81 + (x * 13 % 7);
        a.oval(x, y, 4, 5, PLUM);
        a.rect(x - 5, y + 4, 11, 12, PLUM);
    }
    a.rect(0, 90, 160, 3, 0xa44b58);
    a.rect(0, 93, 160, 9, 0x723452);
    a.rect(0, 101, 160, 43, 0x7b3647);
    for i in 0..4 {
        let y = 102 + i * 9;
        a.rect(0, y, 160, 8, 0xd77249);
        a.rect(0, y, 160, 1, 0xffac58);
        for k in 0..7 {
            a.rect((k * 51 + i * 39) % 160, y + k % 5 + 2, 4 + k, 1, 0xe98b53);
        }
    }
    a.rect(0, 138, 160, 2, 0xffac58);
    a.rect(0, 140, 160, 4, 0xaa4b39);
    let shade = if modeled { 0x782f43 } else { 0x873948 };
    for (x, y, w) in [(27, 124, 19), (77, 123, 22), (103, 128, 10), (132, 125, 21)] {
        a.oval(x, y, w, 3, shade);
    }
    a.oval(79, 124, 18, 2, shade);
    // Red picnic cooler. The handle and white clasp face the camera.
    a.rect(58, 103, 40, 21, INK);
    a.rect(59, 104, 38, 19, 0xa22b43);
    a.rect(60, 108, 35, 13, RED);
    a.rect(57, 102, 42, 9, INK);
    a.rect(58, 103, 40, 7, 0xe9a375);
    a.rect(59, 103, 38, 5, WHITE);
    a.rect(73, 110, 10, 5, INK);
    a.rect(74, 109, 8, 5, VANILLA);
    a.rect(74, 109, 8, 2, WHITE);
    a.rect(62, 114, 2, 5, 0xff9d66);
    pouchid(a, age);
    birchit(a, age);
    kindlit(a, age);
}

fn wheel(a: &mut Art<'_>, t: i32) {
    let (x, y) = (112, 34);
    for s in [-1, 1] {
        for d in -2..=2 {
            a.line(
                (x + d, y),
                (x + 17 * s + d, 80),
                if d == -1 { MINT } else { DARK },
            );
        }
    }
    for r in [24, 25, 28, 29] {
        for theta in 0..210 {
            let (u, v) = (TAU * theta as f32 / 210.0).sin_cos();
            a.dot(
                x + (r as f32 * u).round() as i32,
                y + (r as f32 * v).round() as i32,
                if r == 28 { VANILLA } else { PLUM },
            );
        }
    }
    for i in 0..12 {
        let angle = i as f32 * TAU / 12.0 + t as f32 * 0.0063;
        let (u, v) = (
            x + (28.0 * angle.cos()).round() as i32,
            y + (28.0 * angle.sin()).round() as i32,
        );
        for dx in [-3, 3] {
            a.line((x + dx, y), (u, v), PLUM);
        }
        let col = [RED, MINT, GOLD][(i % 3) as usize];
        a.rect(u - 4, v - 1, 9, 7, DARK);
        a.rect(u - 3, v - 2, 7, 2, col);
        a.rect(u - 3, v, 7, 3, VANILLA);
        a.rect(u, v, 1, 3, PLUM);
        a.rect(u - 3, v + 3, 7, 2, col);
        if (i + t / 7) % 4 == 0 {
            a.sparkle(u, v - 2, 1);
        }
    }
    a.bean(x, y, 6, 6, RED);
    a.oval(x, y, 4, 4, GOLD);
    a.sparkle(x, y, 3);
}

impl Art<'_> {
    fn cel(&mut self, x: i32, y: i32, inks: &[Color], rows: &[&str]) {
        for (dy, row) in rows.iter().enumerate() {
            for (dx, p) in row.bytes().enumerate() {
                let c = match p {
                    b'#' => INK,
                    b'w' => WHITE,
                    b'a'..=b'h' => inks[(p - b'a') as usize],
                    _ => continue,
                };
                self.dot(x + dx as i32, y + dy as i32, c);
            }
        }
    }
}

// All contact points are timed against the same five-tick subdivision as the score.
fn path(age: i32, keys: &[(i32, i32, i32)]) -> (i32, i32) {
    super::super::keepsakes_runners::track(age, keys)
}

// The waffle rim stays in the same place between the whole and bitten cels.
fn cone(a: &mut Art<'_>, x: i32, y: i32, berry: bool, bitten: bool) {
    let colors = if berry {
        [0xf76479, 0xffacb0]
    } else {
        [0xd99144, 0xffdf90]
    };
    a.cel(
        x - 5,
        y,
        &[0xf6b442, 0xad542a],
        &[
            "#aaaaaaaaa#",
            "#bbbbbbbbb#",
            ".#awaaawa#",
            ".#aabaaab#",
            ".#baaabaa#",
            "..#awaba#",
            "..#aabaa#",
            "...#baa#",
            "...#awa#",
            "....#a#",
            "....#a#",
            ".....#",
        ],
    );
    let scoop: &[&str] = if bitten {
        &[
            "........##",
            "......##ww#",
            "...###wwwba#",
            ".##wwwwbbba#",
            ".#bbbbbbaaa#",
            "#baaaaaaaaba#",
            "#aaa##aa#aaa#",
            ".###..##.###",
        ]
    } else {
        &[
            "....#####",
            "..##wwwww##",
            ".#wwwwwwwbb#",
            ".#wwwbbwwbb#",
            ".#wwbwwwbba#",
            ".#wwwwbbbaa#",
            ".#bbbbbaaaa#",
            "#baaaaaaaaba#",
            "#aaa##aa#aaa#",
            ".###..##.###",
        ]
    };
    a.cel(x - 6, y + 1 - scoop.len() as i32, &colors, scoop);
}

// The paddle rocks back when the cone goes up. Keep the white crown,
// two square incisors and both pieces of the native tail pattern in view.
fn birchit(a: &mut Art<'_>, t: i32) {
    let c = &[0xefbd63, 0x5a3921];
    let (sway, rise) = path(
        t,
        &[
            (0, 0, 0),
            (15, 0, 0),
            (22, -1, 0),
            (30, 2, 2),
            (40, 2, 2),
            (45, 0, -2),
            (51, 0, 0),
            (57, 0, -1),
            (63, 0, 0),
            (70, 0, -1),
            (78, 0, 0),
            (200, 1, -2),
            (208, 2, -2),
            (215, 1, -1),
            (226, 0, 0),
            (233, 0, 1),
            (241, 0, 0),
            (257, 0, 0),
            (268, 1, -2),
            (279, 1, -3),
            (295, 1, -3),
            (315, 2, -2),
        ],
    );
    let (x, y) = (5 + sway, 92 + rise);
    let (u, v) = path(
        t,
        &[
            (0, 43, 112),
            (10, 43, 112),
            (21, 40, 114),
            (28, 38, 116),
            (41, 38, 116),
            (46, 42, 112),
            (55, 43, 112),
            (63, 43, 112),
            (71, 43, 112),
            (80, 43, 112),
            (200, 43, 112),
            (210, 44, 113),
            (224, 43, 112),
            (236, 43, 112),
            (249, 42, 112),
            (261, 42, 112),
            (274, 44, 113),
            (315, 44, 113),
        ],
    );
    let (flick, slap) = path(
        t,
        &[
            (0, 0, 0),
            (16, -1, 2),
            (28, 1, -2),
            (40, 1, -2),
            (47, -2, 5),
            (56, 0, 0),
            (63, -2, 4),
            (77, 0, 0),
            (200, 2, -4),
            (210, 0, 0),
            (223, -2, 4),
            (236, 0, 0),
            (250, -1, 2),
            (268, 0, -2),
            (298, 0, -1),
        ],
    );
    a.cel(
        5 + flick,
        98 + slap,
        c,
        &[
            "....#####",
            "...########",
            "..#bbbbbbb##",
            ".#bbbbbbbbbb#",
            ".#bbawwwwabbb#",
            "##bbwwwwwwbbb#",
            "#bbwwwwwwwwbb#",
            "#bbwww###bwwb#",
            "#bbw######wwb#",
            "#bbw###wwwwwbb",
            "#bbwwwwwwwwwbb",
            "##bwwwww###ww#",
            ".#bwww#####w#",
            ".#bbww##wwww#",
            ".##bbwwwwwww#",
            ".##bbbwwwww##",
            "..#bbbawwww#",
            "...#bbbwwww#",
            "...##bbbbww#",
            "....##bbbbb#",
            "......##bbbbba",
            ".......##########",
            ".........######",
        ],
    );
    a.cel(
        5,
        105,
        c,
        &[
            "...................##########",
            ".................##aaaaaaaaaa##",
            "...............##aaaaaaaaaaaaaa#",
            "..............#aaaaaaaaaaaaaaaaa#",
            ".............#aaaaaaaaaaaaaaaaaa#",
            ".............#aaaaaaaaaaaaaaaaaa#",
            "............#aaaaaaaaaaaaaaaaaaa#",
            "............#aaaaaaaaaaaaaaaaaaa#",
            "...........##aaaaaaaaaaaaaaaaaaa#",
            "...........#aaaaaaaaaaaaaaaaaaa##",
            "...........#aaaaaaaaaaaaaaaaaaa#",
            "...........#aaaaaaaaaaaaaaaaaaa#",
            "...........#aaaaaaaaaaaaaaaaaab#",
            "...........##baaaaaaaaaaaaaabb#",
            ".......######baaa#aaaaaaaaa#b#####",
            ".........#bbbbbbb##aaaaaa##bbbbbb##",
            "........#bbb#bbbbb#########bbbb#bbb#",
            "........####bbbb####.....####bbb####",
            "..........#######...........######",
        ],
    );
    if t >= 264 {
        a.cel(
            x + 13,
            y,
            c,
            &[
                "..........####...###",
                "........##www####bbb#",
                "...#####wwwwwwa#bbbb#",
                "..#bbbb#wwwwwwwa#b#b#",
                ".#bbbbbaaaawwwwaab##",
                ".#bb#baaaaaaawwaaaa#",
                ".#bb#baaaaaaaawaaaww#",
                "..#bbaaaaww##aaaaw##a#",
                "..##aaaawww##aaaaw##a##",
                "..#aaaaawww##aaaba###a#",
                ".#aaaaaawwwbbaaaawbaaa##",
                ".#aaaaaaaaaaaa###aaaaa##",
                ".#aaaaaaaaaaaaaaaaaaa##",
                ".#aaaaaaaaaaaw#w#aaa##",
                "..##aaaaaaaaaw#w####",
                "....##aaaaaa#w#w#",
                "......###aaa#####",
                ".........##aaaa",
            ],
        );
    } else {
        a.cel(
            x + 13,
            y,
            c,
            &[
                "........###",
                "..##...##w###....##",
                ".####.###ww#w#.#####",
                "##bb###wwwwwww##bbbb#",
                "#bbbb#wwwwwwww#bbbbb#",
                "#bb#b#aaawwwwwa#b##b#",
                "#bb#baaaaaawwwwab#bb#",
                ".#bb#aaaaaaawwwaa#b#",
                "..#aaaaaaaaaawaaaaa#",
                "..#aaaaaaaaaaaaaaaab#",
                "..#aaaaaww##baaaa#wba#",
                "..#aaaaaww##waaaa##wa##",
                ".#aaaaaww###aaaa##waa##",
                ".#aaaaawwbb#aaaabbwaa##",
                ".#aaaaaaaaaaa###aaaaa##",
                "..##aaaaaaaaaaaaaaaa##",
                "...##aaaaaaaaw#waaaa##",
                ".....##aaaaaww#waaa##",
                ".......####a#w#w####",
                "...........a#####",
            ],
        );
        if matches!(t,26..=42 | 59..=63 | 225..=239) {
            a.cel(
                x + 20,
                y + 10,
                c,
                &[
                    "aaaaaaaaaaaaa",
                    "a###aaaaa##aa",
                    "#aaa#aaa#aa#a",
                    "aaaaaaaaaaaaa",
                ],
            );
        } else if t >= 256 {
            a.cel(
                x + 20,
                y + 9,
                c,
                &[
                    "aww##aaaaw##a",
                    "ww###aaaww##a",
                    "ww###aaaww##a",
                    "awwbaaaaawbaa",
                    "aaaaaaaaaaaaa",
                ],
            );
        }
    }
    if matches!(t,42..=53|57..=67) {
        a.cel(
            x + 12,
            y + 13,
            c,
            &[
                "..##aaaa", ".#aaaaaa", "#aaaaaaa", "#aaaaaaa", ".#aaaaaa", "..##aaaa", "....####",
            ],
        );
    }
    if (41..=78).contains(&t) {
        a.cel(x + 22, y + 16, &[0xfa6881], &["aa", "waa"]);
    }
    a.cel(
        u + 3,
        v - 1,
        c,
        &[".####", "#bbbb#", "bbbbbb#", "bbb#bb#", "bbb###", "###"],
    );
    cone(a, u, v, true, t >= 40);
    a.cel(
        u - 16,
        v - 3,
        c,
        &[
            "..#aaaa",
            "..#aaaaaa##",
            "...#aaaa##bb###",
            "...#aaa#bbbbbbb#",
            "....#aa#bbbbbbb#",
            ".....##bbbb#bb#",
            ".......#bbbbb#",
            "........#####",
        ],
    );
    if (40..54).contains(&t) {
        let h = t - 40;
        a.rect(44 + h / 2, 106 + h * (h - 11) / 6, 2, 2, 0xff97a3);
        a.dot(44 + h / 2, 106 + h * (h - 11) / 6, WHITE);
    }
}

// Pouchid tucks the cone into one of its leaves. The hood trails the
// hop by four frames while the two root feet fold out to either side.
fn pouchid(a: &mut Art<'_>, t: i32) {
    let c = &[0xffd663, 0x318439];
    let (x, y) = path(
        t,
        &[
            (0, 62, 69),
            (20, 62, 69),
            (33, 61, 69),
            (40, 62, 69),
            (47, 63, 68),
            (54, 61, 70),
            (66, 61, 70),
            (73, 62, 68),
            (79, 62, 69),
            (200, 62, 70),
            (204, 62, 70),
            (209, 62, 61),
            (214, 63, 58),
            (218, 63, 60),
            (224, 62, 70),
            (228, 62, 70),
            (233, 62, 69),
            (246, 62, 69),
            (261, 63, 68),
            (278, 63, 68),
            (310, 63, 69),
        ],
    );
    let (tilt, nod) = path(
        t,
        &[
            (0, 0, 0),
            (28, 0, 0),
            (38, -1, 1),
            (46, 0, 0),
            (55, -1, 1),
            (63, -1, 1),
            (71, 0, -1),
            (79, 0, 0),
            (200, 1, 1),
            (204, 1, 1),
            (209, 0, 1),
            (215, 1, 0),
            (221, 1, -2),
            (227, 1, 1),
            (234, 0, 0),
            (250, 0, 0),
            (262, 2, -2),
            (280, 3, -2),
            (315, 2, -1),
        ],
    );
    let air = (69 - y - 1).max(0);
    let feet = (y + 30).min(99);
    a.cel(
        x + 3 - air / 3,
        feet - air / 4,
        c,
        &[
            "...########",
            "..##aaaaa##",
            ".##aaaaa##",
            "#aaaaaa##",
            "#a#a#a##",
            ".#####",
        ],
    );
    a.cel(
        x + 20 + air / 3,
        feet - air / 4,
        c,
        &[
            ".########",
            "..###aa####",
            "..###aaaaa##",
            "...##aa##a#",
            "....##a####",
            ".....####",
        ],
    );
    a.cel(
        x,
        y + 5,
        c,
        &[
            "...................#######",
            ".................##bbbbb###",
            "...............##bbbbbbb###",
            ".............##bbbbbbbbb#b##",
            "...........##aabbbbbbbbbbbb#",
            "..........#aaaabbbbbbbbbbbb##",
            ".........##aaaaaabbbbbbbbbbb##",
            "........###b###aaabbbbbbbbbb##",
            "......###bb##aaaaaabbbbbbbbbb##",
            ".....##bbb###aaaaaaaabbbbbbbb##",
            "....##bbb##aaaaaaaaaaabbbbbbb##",
            "..##bwbb##aaaaaaaaaaaa#b#bbbbb##",
            ".##bwwbb##aaaaaaaaaaaaa##bbbbb##",
            ".##bwbb##aaa####aaaaaa##bbbbwb##",
            "##bwbbb##waa####aaaaa##bbbwwwbb#",
            "##bbbbb#awwa####wwaa##bbbwwwbbb#",
            "#bbbbbb#awwwa##aaaa#bbbbwwwbbbb#",
            "#bbbbbb#aaaaaaaaaa#bbbbbwwbbbbb#",
            "#bbbbbb#aaaaaaaaa##bbbbbbbbbbbb#",
            "#bb#bbb#aaaaaaaa##bbbbbbbbbbbb##",
            "##b#bbb#aaaaaaaa#bbbbbb#bbbbbb##",
            ".##b#bbb#aaaaaa##bbbb#bbbbbbb##",
            "..####bb##aaaaa##bbb#bbbbbbb###",
            "...#####b##aaaa#bbb#bbbbbbb###",
            ".....#######aaa#bb##bbbb#####",
            "......##aa######b##########",
            ".........##############",
        ],
    );
    a.cel(
        x + 4 + tilt,
        y + nod,
        c,
        &[
            ".........########",
            ".......###wwwwww##",
            ".....####wwwaawww##",
            "....##wwwwaaaaawww##",
            "...##wwaawwwwwaawww##",
            "..##wwaawwwwwwwaaww##",
            ".##wwaawwwwwwwwwaww##",
            ".#wwwawww##wwwwwaaw##",
            "##wwwww###b#wwwwwaw##",
            "##ww#####bbb#wwwwaw##",
            "######ww###b##wwwww##",
            ".##...#########wwww##",
            "....###b###aaa##wwww#",
            "..###bb##aaaaaa###ww#",
            ".##bbb###aaaaaaaa##w#",
            "..................###",
        ],
    );
    let look = i32::from(t >= 200);
    let eye = y + 15 - i32::from(t >= 259);
    a.cel(
        x + 9,
        y + 15,
        c,
        &[
            "..aaaaaaaaaaa",
            "..aaaaaaaaaaa",
            "..aaaaaaaaaaaa",
            "aaaaaaaaaaaaa",
            "waaaaaaaaaaa",
            "awwaaaaaaaa",
            "awwawwaaaa",
            "aaaaaaaaa",
        ],
    );
    if matches!(t,53..=71|224..=230) {
        a.cel(x + 11, eye, c, &[".##....##", "#..#..#..#"]);
    } else {
        for u in [12, 18] {
            a.rect(x + u + look, eye, 2, 3, INK);
        }
    }
    if matches!(t,8..=20|47..=65|200..=221|257..) {
        a.cel(x + 13 + look, eye + 4, c, &["####", "####", "####", ".##"]);
    } else {
        a.cel(x + 13 + look, eye + 4, c, &["#..#", ".##"]);
    }
    let (u, v) = path(
        t,
        &[
            (0, -4, 26),
            (35, -4, 26),
            (45, 1, 27),
            (55, 10, 27),
            (66, 10, 27),
            (72, 5, 28),
            (78, -4, 26),
            (200, -4, 26),
            (210, -4, 25),
            (221, -4, 25),
            (227, -4, 27),
            (234, -4, 26),
            (252, -4, 26),
            (269, -4, 27),
        ],
    );
    cone(a, x + u, y + v, false, t >= 65);
    let reach = if u < 3 {
        &[
            ".............###",
            ".........####bbb#",
            ".....####bbbbbb#",
            "..###bbbbbbbbb#",
            ".#bbbbbbbbbb##",
            "#bbbbbbbb###",
            ".#######",
        ][..]
    } else {
        &[
            ".........###",
            "......###bb#",
            "...###bbbb#",
            ".##bbbbbbb#",
            "#bbbbbbbb#",
            "#bbbbbb##",
            ".######",
        ][..]
    };
    a.cel(x + u + 2, y + v - 2, c, reach);
}
// Kindlit's wide paws stay planted. The chin, bib and shoulder slide
// forward in succession, keeping the belly low like the battle pose.
fn kindlit(a: &mut Art<'_>, t: i32) {
    let c = &[0xefad63, 0x423942];
    let (dx, dy) = path(
        t,
        &[
            (0, 0, 0),
            (11, 0, 0),
            (23, -2, 1),
            (32, -2, 1),
            (44, 0, -1),
            (50, 0, 0),
            (63, 0, 0),
            (72, 1, -1),
            (82, 1, -1),
            (88, 0, 0),
            (100, -8, 1),
            (106, -9, 2),
            (113, -9, 2),
            (120, -8, 0),
            (127, -4, -1),
            (132, -1, -3),
            (138, 0, -2),
            (147, 0, -2),
            (155, 0, 1),
            (159, 0, 2),
            (162, 1, -4),
            (166, 1, -3),
            (174, 0, -2),
            (178, 0, 0),
            (182, 1, -5),
            (187, 1, -3),
            (195, 0, -2),
            (203, 0, -1),
            (213, -1, 0),
            (225, 0, 0),
            (231, 0, -1),
            (240, 0, 0),
            (253, 0, 0),
            (265, -1, -2),
            (276, -1, -4),
            (290, -2, -4),
            (315, -2, -1),
        ],
    );
    let shiver = if (162..200).contains(&t) {
        [0, 1, 0, -1][(t / 2 % 4) as usize]
    } else {
        0
    };
    let (x, y) = (111 + dx + shiver, 88 + dy);
    let (swish, flick) = path(
        if (152..200).contains(&t) || t >= 260 {
            10
        } else {
            t % 46
        },
        &[
            (0, 0, 0),
            (11, -1, -3),
            (18, 0, -1),
            (31, 2, 4),
            (39, 1, 2),
            (46, 0, 0),
        ],
    );
    a.cel(
        141 + swish,
        100 + flick,
        c,
        &[
            "...####",
            ".#######",
            "##bbbbb##",
            "#bbbbbbb#",
            "#bbbbbbb#",
            "##bbbbbb#",
            "#a##bbbb#",
            "#aaa#baaa#",
            "#aaaa#aaa#",
            "#aaaaa###",
            "#aaaaa#",
            "######",
        ],
    );
    a.cel(
        111,
        103,
        c,
        &[
            ".............#################",
            "..........###waaaaaaaaaaaaaaaa##",
            ".........#wwwwaaaaaaaaaaaaaaaaaa##",
            "........#wwwwwaaaaaaaaaaaaaaaaaaaa#",
            ".......#wwwwwwaaaaaaaaaaaaaaaaaaaaa#",
            "......##wwwwwwaaaaaaaaaaaaaaaaaaaaa#",
            "......#wwwwwwwwaaaaaaaaaaaaaaaaaaaaa#",
            "......#wwwwwwwwaaaaaaaaaaaaaaaaaaaab#",
            "......#wwwwwwwwwaaaaaaaaaaaaabbaaaaa#",
            "......#wwwwwwwwwaaaaaaaaaaaaabbaaaaa##",
            "......#wwwwwwwwwwaaaaaabaaaa#bbbaaaaa##",
            "......##bbbwwwwwwaaaaabbbaaa#bbbaaaaaa##",
            "......##bb#awwwwwwaaabbbb#aaa#baaaaaaaa##",
            ".....##bbbb#awwwwwaabbbbb#aaa##aaaaaaaa##",
            "....##aaaabb#wwwww#aaaaaaa#a#####aaaabbb#",
            "....##aaaaabb#wwww#aaaaaaa###...####bbbb##",
            "..###bbbbaaa########bbbbaaa##...##bbbbbbb#",
            ".#bbbbbbbbbb#...#b#bbbbbbbb##...#bbbbbbbb#",
            "##bbbb#bbbb##...##bbbbbbbbb##...#b#bb#bbb#",
            "#b#bb#bbbbb#....##bbbb#bbbb##...#b#bb#bb##",
            "###bb#bbb###....##bbbb#bbb##.....########",
            ".##########......##########",
        ],
    );
    // Follow the top of the haunch with the white ruff.
    let shoulder = dx / 2;
    a.cel(
        117 + shoulder,
        104 + dy.min(0) / 2,
        c,
        &[
            ".....###########",
            "....#wwwaaaaaaaa",
            "...#wwwwaaaaaaaaaa",
            "..#wwwwwwaaaaaaaaaaa",
            ".#wwwwwwwwaaaaaaaaaaaa",
            ".#wwwwwwwwwaaaaaaaaaaaa",
            "#wwwwwwwwwwaaaaaaaaaaaa",
            "#wwwwwwwwwwwaaaaaaaaaa",
            ".#wwwwwwwwwwaaaaaaa",
            "..#wwwwwwwwaaaaaa",
            "...#wwwwwwwbaaaa",
            "....#wwwwww",
            ".....#wwww",
            "......##",
        ],
    );
    // The nose leads the turn towards the point of light above the wheel.
    if t >= 265 {
        a.cel(
            x,
            y + 8,
            c,
            &[
                ".....#######.....#######",
                "....##wwwbb##...########",
                "....##wwbbb######bb#w###",
                "...##awbb#aaaaa#bbb#w####",
                "...#ww##aaaaaa#bbb#www###",
                "...###aaaaaaaa#bbbbwww###",
                "...##aaawaawwwaaa#bwww#b#",
                "...##waawaw#####aaa#ww#b#",
                "..###waww##wwww#aaaab##b#",
                ".##awwwww##wwww#wwaaaa##",
                ".#aw##www#wwwwwwwwwaaaa#",
                "..#wwwwwwwwwwwwwwwwaaaab#",
                "..###ww##wwwwwwwwwwaaab#",
                "....##wwwwwwwwwwwwwaaa#",
                ".....########wwwwwwaa##",
                "..........##wwwwww###",
                "...........#wwwww",
                "...........#wwwww",
            ],
        );
    } else {
        a.cel(
            x,
            y + 8,
            c,
            &[
                ".....#######.....#######",
                "....#####bb##...########",
                "....##w#bbb######bb#w###",
                "....##wwb##aaaa#bbb#w####",
                "...##awb#aaaaa#bbb#www###",
                "...##w##aaaaaa#bbbbwww###",
                "...###aaaaaaaaaaa#bwww#b#",
                "...##aaaaaaaaaaaaaa#ww#b#",
                "...##aaawaawwwaaaaaab##b#",
                "...##waawaw#####aaaaaa##",
                "...###waww#w#ww#aaaaaa##",
                "...###wwww#w#ww#wwaaaaab#",
                "..#aawwwww#wwwwwwwwaaab#",
                "..#aw##wwwwwwwwwwwwaaa#",
                "...#wwwwwawwwwwwwwwaaa#",
                "...###w##wwwwwwwwwwa###",
                "....##wwwwwww#ww#####",
                ".....########",
            ],
        );
        // Close the neck below the cheek at full reach. The chest stays
        // behind the jaw, framed by the far foreleg.
        if dx <= -7 {
            a.cel(
                x + 12,
                y + 24,
                c,
                &[".#ww###", ".#wwwwwww", "..##wwwwww", "....##wwww"],
            );
        }
        let shut = matches!(t,44..=47|102..=140|151..=160|175..=180|211..=224);
        if shut {
            a.cel(
                x + 10,
                y + 17,
                c,
                &["wwwwwa", "wwwwwaw", "w###www", "#www#ww"],
            );
        } else if t >= 258 {
            a.cel(
                x + 9,
                y + 16,
                c,
                &["w#####a", "##wwww#", "w#wwww#", "wwwwwww", "wwwwwww"],
            );
        } else if matches!(t, 161..=206) {
            a.cel(
                x + 10,
                y + 16,
                c,
                &[".####a", "#wwww#", "#w##w#", "#w##w#", "#wwww#"],
            );
        } else if t < 102 {
            a.cel(x + 10, y + 17, c, &["w#####", "#wwww#", "#w#ww#", "ww#www"]);
        }
    }
    // Warm light catches the ear rims and the shoulder on each flare.
    if matches!(t,160..=173|181..=197) {
        a.cel(
            x + 5,
            y + 9,
            &[0xffbc4b, 0xff8e33],
            &["bbbaab.......baaab", ".b............b"],
        );
        a.cel(137, 104, &[0xffcf63], &["aaaa", "....aa"]);
    }
    // Cold makes the ear fires flare up. Offset both the regular flicker
    // and the two ignition beats so that the tips never mirror one another.
    for (u, bias) in [(7, 0), (20, 4)] {
        let age = t - bias;
        let hot = path(
            age,
            &[
                (0, 0, 0),
                (153, 0, 0),
                (157, 0, -2),
                (161, 0, 7),
                (166, 0, 9),
                (171, 0, 5),
                (174, 0, 0),
                (179, 0, 0),
                (182, 0, 10),
                (185, 0, 11),
                (190, 0, 7),
                (198, 0, 5),
                (207, 0, 3),
                (216, 0, 0),
            ],
        )
        .1;
        flame(a, x + u, y + 9, age, hot);
    }
    sundae(a, t, x, y);
}

fn flame(a: &mut Art<'_>, x: i32, y: i32, t: i32, hot: i32) {
    let colors = &[0xff692c, 0xffdf58, 0xd83b22];
    let p = t.rem_euclid(24) / 4;
    let rows: &[&str] = match p {
        0 | 5 => &[
            ".....cc",
            "....ca",
            "...caa#",
            "..caaaac",
            "..caabaac",
            ".caabbbac",
            ".cabbbbac",
            ".cab##bac",
            "..######",
        ],
        1 => &[
            ".......c",
            ".....cc",
            "....ca#",
            "...caaac",
            "..caaaac",
            ".caabaac",
            ".cabbbaac",
            ".cab##bac",
            "..######",
        ],
        2 | 4 => &[
            "",
            "......cc",
            "....ccac",
            "...caaac",
            "...caaaac",
            "..caabaac",
            ".cabbbaac",
            ".cab##bac",
            "..######",
        ],
        _ => &[
            "",
            "",
            ".......cc",
            "....cccac",
            "...caaaac",
            "..caaabac",
            ".cabbbaac",
            ".cab##bac",
            "..######",
        ],
    };
    let base = y - rows.len() as i32;
    a.cel(x - 4, base - hot.min(0), colors, rows);
    if hot > 0 {
        let bend = [1, 2, 2, 1, -1, 0][p as usize];
        for j in 0..=hot + 5 {
            let r = ((hot + 6 - j) * 6 / (hot + 5)).min(5);
            let tip = (j - hot / 2).max(0);
            let cx = x + (j * bend) / (hot + 5) + (tip * tip * 2 / (hot + 5) - tip).clamp(-1, 2);
            let cy = y - 4 - j;
            a.rect(cx - r, cy, 2 * r + 1, 1, colors[2]);
            if r > 0 {
                a.rect(cx - r + 1, cy, 2 * r - 1, 1, colors[0]);
            }
            if r > 1 {
                a.rect(cx - r + 2, cy, 2 * r - 3, 1, colors[1]);
            }
            if r > 3 {
                a.rect(cx - 1, cy, 2, 1, WHITE);
            }
            if (2..=5).contains(&j) && hot > 4 {
                let side = if bend >= 1 { -1 } else { 1 };
                let spur = cx + (r + 1) * side;
                a.dot(spur, cy, colors[2]);
                if j < 5 {
                    a.dot(spur - side, cy, colors[0]);
                }
            }
        }
        if hot >= 5 {
            let rise = t.rem_euclid(14);
            a.rect(x - 5 + rise / 4, y - 9 - rise, 2, 2, colors[0]);
            a.dot(x - 5 + rise / 4, y - 9 - rise, colors[1]);
        }
    }
}

fn sundae(a: &mut Art<'_>, t: i32, x: i32, y: i32) {
    let cream = &[0xffd88b, 0xed9863];
    let swirl: &[&str] = if t < 114 {
        &[
            ".........##",
            "........#w#",
            "......##ww#",
            ".....#wwwwa#",
            "....#wwwaaa#",
            "...#waaaaaww#",
            "..#wwwwwwwwa#",
            "..#wwwwwwaaa#",
            ".#wbaaaaawwwa#",
            "#wwwwwwwwwwwab#",
            "#wwwwwwaaaabbb#",
        ]
    } else {
        &[
            ".......###",
            ".....##www#",
            "...##wwwwwa#",
            "..#wwwaaaawa#",
            ".#wwwwwwwwwaa#",
            "#wwwwwwwaaaaab#",
        ]
    };
    a.cel(96, 119 - swirl.len() as i32, cream, swirl);
    a.cel(
        95,
        119,
        &[0xffa46e, 0xe04946, 0x973d4a],
        &[
            "#################",
            "#wwwwwwwwwwwwwww#",
            ".#bbbbbbbbbbbbc#",
            ".#bbwwbbbwwbbbc#",
            ".#bbwwbbbwwbbbc#",
            "..#bwwbbbwwbbc#",
            "..#bwwbbbwwbbc#",
            "..#bwwbbbwwbbc#",
            "...#aaaaaaaaa#",
            "....#########",
        ],
    );
    let pink = &[0xfa6d75, 0xffb297];
    if (96..128).contains(&t) {
        let pose: &[&str] = match t {
            96..=100 | 125.. => &["..###", "..#a#", "...#"],
            101..=104 | 121..=124 => &["..####", ".#bba#", ".#aa#", "..##"],
            105..=108 => &["...####", "..#bbaa#", ".#bbaa#", "#aaa##", ".###"],
            109..=113 => &["....####", "..##bbaa#", ".#bbaaa#", "#aaa###", ".###"],
            _ => &[".###", "#bba####", "#abaaab#", ".#aaaa#", "..####"],
        };
        a.cel(
            x + 8 - pose[0].len() as i32,
            y + if (114..121).contains(&t) { 21 } else { 23 },
            pink,
            pose,
        );
    }
    if (114..220).contains(&t) {
        a.cel(
            x + 2,
            y + 17,
            cream,
            &[".###", "#wwa#", "#wwwa#", "#aaw#", ".###"],
        );
        if (128..142).contains(&t) {
            let n = t - 128;
            a.sparkle(x - 1, y + 16, (7 - (n - 7).abs()) / 3);
        }
    }
    if (211..229).contains(&t) {
        let lift = path(t, &[(211, 0, 0), (218, 0, 4), (222, 0, 4), (229, 0, 0)]).1;
        a.cel(
            x + 2,
            y + 23 - lift,
            pink,
            &[".##", "#ba#", "#baa#", ".#aa##", "..###"],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(t: i32) -> RgbaImage {
        let mut out = RgbaImage::new(160, 144);
        draw(&mut out, t, true);
        out
    }

    #[test]
    fn licking_keeps_the_cup_and_both_forepaws_still() {
        let rest = frame(80);
        for t in 81..=119 {
            let bite = frame(t);
            for at in [(95, 119), (103, 128), (115, 124), (132, 124)] {
                let contact = rest[at];
                assert_eq!(contact, Rgba([17, 14, 25, 255]));
                assert_eq!(bite[at], contact, "contact at {at:?} on {t}");
            }
        }
    }

    #[test]
    fn all_three_starters_stay_in_the_wide_shot() {
        for t in 0..320 {
            let scene = frame(t);
            // Birchit's coat, Pouchid's leaves and Kindlit's coat, in screen order.
            for (left, right, color) in [
                (0, 53, [239, 189, 99, 255]),
                (53, 96, [49, 132, 57, 255]),
                (96, 160, [239, 173, 99, 255]),
            ] {
                assert!(
                    (58..125).any(|y| (left..right).any(|x| scene[(x, y)] == Rgba(color))),
                    "missing starter in columns {left}..{right} at tick {t}"
                );
            }
        }
    }

    #[test]
    fn ear_fires_grow_on_both_midway_accents() {
        let heat = |t| {
            frame(t)
                .pixels()
                .filter(|px| **px == Rgba([255, 223, 88, 255]))
                .count()
        };
        assert!(heat(165) > 2 * heat(155));
        assert!(heat(186) > 2 * heat(178));
    }
}
