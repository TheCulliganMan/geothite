//! The skyline sits behind the HUD. The venue's identifying detail crosses
//! rows 32–44 where it remains visible between the two teams.

mod league;

use super::{HEIGHT, Ink, Scene, WIDTH};

struct Court {
    surface: Ink,
    seam: Ink,
    light: Ink,
    paint: Ink,
    rim: Ink,
}

pub(super) fn paint(s: &mut Scene, map: &str, doubles: bool) -> bool {
    let court = match map {
        "MnRochesterGym" => clinic(s),
        "MnMankatoGym" => quarry(s),
        "MnMinneapolisGym" => mill(s),
        "MnStPaulGym" => capitol(s),
        "MnStCloudGym" => wind_tunnel(s),
        "MnBrainerdGym" => boathouse(s),
        "MnBemidjiGym" => conservatory(s),
        "MnDuluthGym" => rink(s),
        _ => {
            let Some(court) = league::room(s, map) else { return false };
            court
        }
    };
    court.draw(s, doubles);
    true
}

impl Court {
    fn draw(&self, s: &mut Scene, doubles: bool) {
        s.band(44, HEIGHT - 44, self.surface);
        for y in 44..HEIGHT {
            let perspective = 12 + (y - 44) / 2;
            for col in -6..=6 {
                s.span(80 + col * perspective, y, 1, self.seam);
            }
            let reflection = 13 + (y - 44) / 4;
            s.span(80 - reflection, y, reflection * 2, self.light);
            s.span(81 - reflection, y, reflection * 2 - 2, self.surface);
        }
        for y in [44, 49, 56, 65, 77, 93, 114, 141] {
            s.band(y, 1, self.seam);
            s.band(y + 1, 1, self.light);
        }
        let far = if doubles { (119, 48, 44) } else { (124, 54, 36) };
        for (x, y, r) in [far, (40, 94, 54)] {
            s.oval(x, y + 2, r, r / 4, self.seam);
            s.oval(x, y, r, r / 4, self.rim);
            s.oval(x, y, r - 3, r / 4 - 1, self.paint);
            s.oval(x, y, r - 8, r / 4 - 3, self.light);
            s.oval(x, y, r - 10, r / 4 - 4, self.surface);
            s.oval(x, y, r / 2, r / 8, self.seam);
        }
        s.band(102, 2, self.rim);
        s.band(104, 4, self.paint);
    }
}

fn post(s: &mut Scene, x: i32, y: i32, w: i32, h: i32, ink: Ink) {
    s.post(x, y, w, h, ink);
}

fn clinic(s: &mut Scene) -> Court {
    s.band(0, 44, 0x243d59);
    for x in (0..WIDTH).step_by(32) {
        post(s, x + 1, 1, 30, 28, 0x95dcd9);
        post(s, x + 3, 3, 26, 24, 0x5293ac);
        for y in 3..27 {
            s.span(x + 21 - y / 2, y, 3, 0x69bdbf);
        }
        post(s, x + 15, 3, 2, 24, 0xe2fff1);
        s.span(x + 2, 14, 28, 0xe2fff1);
    }
    s.band(29, 2, 0xf58a83);
    s.band(42, 2, 0x82d5ca);
    for x in (0..WIDTH).step_by(40) {
        s.span(x, 37, 11, 0x8ffadc);
        s.span(x + 17, 37, 9, 0x8ffadc);
        for (i, dy) in [0, -1, -3, -4, -2, 0, 2, 3, 1, 0].into_iter().enumerate() {
            post(s, x + 9 + i as i32, 37 + dy, 1, 2, 0x8ffadc);
        }
        for (i, width) in [3, 9, 9, 9, 7, 5, 3, 1].into_iter().enumerate() {
            s.span(x + 32 - width / 2, 33 + i as i32, width, 0xff898b);
        }
        s.span(x + 32, 33, 1, 0x243d59);
        s.span(x + 30, 34, 2, 0xffedca);
    }
    Court { surface: 0xa9ddd6, seam: 0x72abae, light: 0xe1fbeb, paint: 0xe86073, rim: 0xffead2 }
}

fn quarry(s: &mut Scene) -> Court {
    s.band(0, 44, 0x503443);
    for (level, rock, bevel) in [(0, 0x83504b, 0xb36b50), (15, 0xb5684d, 0xe1945b),
                                  (32, 0x7e4446, 0xf5b465)] {
        for x in 0..WIDTH {
            let top = level + (x / 13 + level / 5) % 3 * 2;
            post(s, x, top, 1, 44 - top, rock);
            post(s, x, top, 1, 2, bevel);
            if (x + level) % 19 < 2 {
                post(s, x, top + 2, 1, 6, 0x60384a);
            }
        }
    }
    for (x, h) in [(10, 9), (45, 13), (52, 7), (72, 17), (79, 10), (147, 14)] {
        for row in 0..h {
            let w = (row / 2).min(4);
            s.span(x - w, 42 - h + row, 2 * w + 1, 0xc77560);
            s.span(x - w, 42 - h + row, w + 1, 0xffd989);
            s.span(x - w, 42 - h + row, 1, 0xffefba);
        }
    }
    s.band(42, 2, 0x542d3a);
    Court { surface: 0xdf9a69, seam: 0xb16953, light: 0xffc582, paint: 0x7f4850, rim: 0xffedac }
}

fn mill(s: &mut Scene) -> Court {
    s.band(0, 44, 0x453b51);
    for y in (0..37).step_by(5) {
        for x in (0..=WIDTH).step_by(14) {
            post(s, x - y % 2 * 7, y, 13, 4, 0x975254);
        }
    }
    for x in [4, 45, 92, 131] {
        post(s, x, 0, 6, 40, 0x27384c);
        post(s, x + 2, 0, 2, 40, 0xb78d60);
        for y in [7, 17, 27, 37] {
            s.span(x - 1, y, 8, 0xffd881);
        }
    }
    s.band(36, 8, 0x367082);
    for x in [26, 71, 114, 153] {
        s.oval(x, 28, 15, 15, 0x4b3542);
        s.oval(x, 28, 13, 13, 0xd68644);
        s.oval(x, 28, 10, 10, 0x44394a);
        post(s, x - 1, 14, 3, 28, 0xffc058);
        post(s, x - 14, 27, 28, 3, 0xffc058);
        for dy in -9..=9 {
            s.span(x + dy, 28 + dy, 2, 0xe49250);
            s.span(x - dy, 28 + dy, 2, 0xe49250);
        }
        s.oval(x, 28, 4, 4, 0x77404c);
        s.oval(x, 27, 2, 2, 0xffef9d);
        for (dx, y, w) in [(-16, 38, 9), (-8, 41, 13), (6, 40, 11), (10, 37, 5)] {
            s.span(x + dx, y, w, 0x91e4d7);
        }
    }
    Court { surface: 0xbb8e68, seam: 0x876159, light: 0xf8ca84, paint: 0x316979, rim: 0xffdd69 }
}

fn capitol(s: &mut Scene) -> Court {
    s.band(0, 44, 0x322f56);
    for x in (0..WIDTH).step_by(22) {
        post(s, x + 3, 4, 16, 22, 0x885572);
        for i in 0..7 {
            s.span(x + 3 + i, 26 + i, 16 - 2 * i, 0x885572);
        }
        s.oval(x + 11, 16, 5, 5, 0xe8ab60);
        s.oval(x + 11, 16, 3, 3, 0xffebac);
        post(s, x - 3, 5, 7, 32, 0xd4a881);
        post(s, x - 2, 5, 2, 32, 0xffefc0);
        post(s, x + 2, 5, 1, 32, 0x9e7573);
        for y in [4, 35] {
            post(s, x - 5, y, 11, 3, 0xffde92);
            s.span(x - 5, y + 2, 11, 0xb77962);
        }
    }
    for (y, shade) in [(38, 0xf6cc9e), (40, 0xe3b493), (42, 0xd2a38d)] {
        s.band(y, 1, shade);
    }
    Court { surface: 0xceb4ae, seam: 0xb3949c, light: 0xffe3c0, paint: 0x904969, rim: 0xffdd77 }
}

fn wind_tunnel(s: &mut Scene) -> Court {
    s.band(0, 44, 0x213958);
    for x in (0..=WIDTH).step_by(40) {
        s.oval(x, 21, 19, 19, 0x779ac0);
        s.oval(x, 21, 17, 17, 0x1d334a);
        for i in 1..16 {
            let w = (i / 2 + 1).min(16 - i);
            for sign in [-1, 1] {
                s.span(x + sign * (i / 5) - w, 21 + sign * i, 2 * w, 0x94ccc9);
                post(s, x + sign * i, 21 - sign * (i / 5) - w, 1, 2 * w, 0x5f9dae);
            }
        }
        s.oval(x, 21, 4, 4, 0x354b6a);
        s.oval(x, 20, 2, 2, 0xffbf71);
    }
    s.band(33, 1, 0x9ccbe1);
    s.band(40, 2, 0x0f2945);
    for x in (0..WIDTH).step_by(10) {
        post(s, x, 34, 1, 6, 0x97bfdb);
        for row in 0..4 {
            s.span(x - row, 43 - row, 4, 0xffbc56);
        }
    }
    Court { surface: 0x85b5c4, seam: 0x6691aa, light: 0xc5eee2, paint: 0x395985, rim: 0xffc579 }
}

fn boathouse(s: &mut Scene) -> Court {
    s.band(0, 30, 0xf3b77f);
    s.oval(74, 19, 10, 10, 0xffefb0);
    for x in (0..WIDTH).step_by(5) {
        s.pine(x, 30, 5 + x % 11, 0x487777);
    }
    s.band(28, 16, 0x32758c);
    for i in 0..42 {
        s.span(i * 37 % WIDTH + s.drift(i), 29 + i % 14, 3 + i % 7, 0x81cfc5);
    }
    for x in [2, 38, 88, 124, 158] {
        post(s, x, 0, 4, 43, 0x553b45);
        post(s, x, 0, 1, 42, 0xb96954);
        post(s, x - 1, 31, 6, 4, 0xffcd82);
    }
    for x in [16, 66, 144] {
        for row in 0..6 {
            let w = 17 - row * 2;
            s.span(x - w, 33 + row, 2 * w, if row == 0 { 0xffdd89 } else { 0xc45546 });
        }
        s.span(x - 8, 40, 22, 0x26647e);
        s.span(x - 4, 41, 10, 0xf49763);
    }
    Court { surface: 0xdca572, seam: 0xae765d, light: 0xfbe0a1, paint: 0x286f86, rim: 0x9aedda }
}

fn conservatory(s: &mut Scene) -> Court {
    s.band(0, 44, 0x81cbb6);
    for x in (0..WIDTH).step_by(16) {
        post(s, x, 0, 2, 30, 0x38716c);
        for y in 0..30 {
            s.span(x + 13 - y / 3, y, 2, 0xb4e2be);
        }
    }
    s.band(14, 2, 0x38716c);
    for x in (0..=WIDTH).step_by(7) {
        let h = 15 + x % 13;
        s.pine(x, 39, h, 0x337662);
        s.pine(x + 3, 41, h - 6, 0x245860);
    }
    for x in (1..WIDTH).step_by(12) {
        s.oval(x, 39, 6, 3, 0x79b960);
        s.oval(x + 3, 35, 3, 2, 0x9cd567);
        for (dx, dy) in [(-2, 0), (2, 0), (0, -2), (0, 2)] {
            s.oval(x + dx, 34 + dy, 1, 1, 0xffb79c);
        }
        s.oval(x, 34, 1, 1, 0xffe674);
    }
    s.band(41, 3, 0x495449);
    s.band(41, 1, 0xd9b678);
    Court { surface: 0xc3ce8e, seam: 0x94ae79, light: 0xebe8ad, paint: 0x367b68, rim: 0xffc799 }
}

fn rink(s: &mut Scene) -> Court {
    s.band(0, 44, 0x25355f);
    for x in 0..WIDTH {
        let y = 6 + (x % 64 - 32).abs() / 3;
        post(s, x, y, 1, 12, 0x386e94);
        post(s, x, y + 7, 1, 6, 0x4babc0);
        post(s, x, y + 10, 1, 3, 0x8de7d5);
    }
    for x in (0..WIDTH).step_by(19) {
        s.span(x, x % 8 + 2, 1, 0xfff6e7);
        post(s, x, 24, 2, 16, 0x64799f);
        s.span(x, 25, 19, 0x89b4d2);
        for y in 26..36 {
            s.span(x + 14 - (y - 26) / 2, y, 2, 0x78a6cc);
        }
    }
    s.band(36, 2, 0xb64d6b);
    s.band(38, 5, 0xdeeff4);
    for x in (4..WIDTH).step_by(23) {
        s.span(x, 40, 10, 0x72aec6);
        post(s, x + 4, 38, 2, 5, 0x72aec6);
    }
    s.band(43, 1, 0xffb657);
    Court { surface: 0xbadce9, seam: 0x94bbdc, light: 0xeaffff, paint: 0x5379ae, rim: 0xf18a94 }
}
