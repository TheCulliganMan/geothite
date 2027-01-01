//! The Ely lodge rooms continue onto the arena wall. Keep the strongest
//! silhouettes low enough to read under the opposing trainer's nameplate.
use super::{Court, Scene, post};

const BRASS: u32 = 0xefac4c;
const IVORY: u32 = 0xffefac;
const BEAM: u32 = 0x39253f;

pub(super) fn room(s: &mut Scene, map: &str) -> Option<Court> {
    let [surface, seam, light, paint, rim] = match map {
        "MnLeagueRoom1" => meadow(s),
        "MnLeagueRoom2" => timber(s),
        "MnLeagueRoom3" => search(s),
        "MnLeagueRoom4" => portage(s),
        "MnLeagueChampion" => crown(s),
        _ => return None,
    };
    Some(Court {
        surface,
        seam,
        light,
        paint,
        rim,
    })
}

fn meadow(s: &mut Scene) -> [u32; 5] {
    s.band(0, 44, 0x488779);
    for x in s.columns() {
        let horizon = 18 + (x.rem_euclid(74) - 36).abs() / 5;
        post(s, x, horizon, 1, 44 - horizon, 0xdba448);
        post(s, x, horizon, 1, 3, 0xffeb8b);
        let y = 30 + (x.rem_euclid(38) - 19).abs() / 3 + s.drift(x / 9) / 2;
        post(s, x, y, 1, 44 - y, 0x518456);
        if x % 4 == 0 {
            post(s, x, y - 3, 1, 6, 0xf9c35d);
            s.span(x + 1, y - 1, 1, IVORY);
        }
    }
    for x in s.repeats(32) {
        post(s, x, 0, 4, 44, 0x1b4851);
        post(s, x, 0, 1, 44, 0x86b46a);
        // Four stepped Mothosaic panes in the prairie room's leaded glass.
        let halves = [
            "   ##", "   #g#", "  #ggg#", "  #gwgg#", " w#wwwww#",
            "##g#rrgr#", "ww##rwwr#", "w#w##grw#", "#ww# #gg#", " ##   ##",
        ];
        for (y, half) in halves.iter().enumerate() {
            for (dx, mark) in half.bytes().enumerate() {
                let color = match mark {
                    b'#' => BEAM,
                    b'w' => IVORY,
                    b'g' => 0xf9c35d,
                    b'r' => 0xff8a65,
                    _ => continue,
                };
                for side in [-1, 1] {
                    s.span(x + 17 + side * dx as i32, 29 + y as i32, 1, color);
                }
            }
        }
        let q = (s.1 + x / 2) % 46;
        if q < 11 {
            s.glint(x + 14, 32 + q / 4, q.min(10 - q) / 2, IVORY);
        }
    }
    s.band(41, 3, 0x204a40);
    s.band(42, 1, 0xa1cc76);
    [0x75aa73, 0x4a7b65, 0xa8cb80, 0xffb457, 0xffefb8]
}

fn timber(s: &mut Scene) -> [u32; 5] {
    s.band(0, 44, 0xefa965);
    for x in s.repeats(6) {
        s.pine(x, 37, 16 + x.rem_euclid(17), 0x88504d);
        let p = (s.1 + x).rem_euclid(44);
        if p < 20 {
            s.petal(x + s.drift(x), 30 - p, p % 4 < 2, 0xcf6738, IVORY);
        }
    }
    s.band(34, 10, 0x522a3b);
    for x in s.repeats(40) {
        for j in 0..16 {
            post(s, x + 4 + j, 8 + j, 2, 4, BEAM);
            post(s, x + 35 - j, 8 + j, 2, 4, BEAM);
        }
        post(s, x + 16, 0, 8, 43, BEAM);
        post(s, x + 17, 0, 2, 43, 0xcd6d41);
        post(s, x + 20, 0, 2, 43, 0x9e4840);
        for y in [19, 32, 39] {
            post(s, x + 14, y, 12, 4, 0x272d42);
            s.span(x + 15, y, 10, 0x82939b);
            for u in [16, 23] {
                s.span(x + u, y + 2, 2, BRASS);
            }
        }
        for (u, y) in [(3, 38), (11, 38), (7, 31)] {
            for (r, c) in [
                (5, BEAM),
                (4, 0xd3844c),
                (3, IVORY),
                (2, 0xaa5a35),
                (1, BRASS),
            ] {
                s.oval(x + u, y, r, r, c);
            }
        }
    }
    s.band(43, 1, IVORY);
    [0xbb7551, 0x874b45, 0xe6a460, 0x66364a, 0xffcf78]
}

fn search(s: &mut Scene) -> [u32; 5] {
    s.band(0, 44, 0x1d3158);
    for x in s.columns() {
        let y = 7 + (x.rem_euclid(45) - 22).abs() / 3 + s.drift(x / 7);
        for (dy, c) in [0x325886, 0x377d98, 0x48beb7, 0x97ffe6]
            .into_iter()
            .enumerate()
        {
            post(s, x, y + dy as i32 * 3, 1, 3, c);
        }
        let peak = 26 + (x.rem_euclid(53) - 26).abs() / 2;
        post(s, x, peak, 1, 44 - peak, 0x495986);
        post(s, x, peak, 1, 2, 0xc5f6ff);
    }
    for x in s.repeats(7) {
        s.pine(x, 43, 7 + x.rem_euclid(9), 0x293954);
    }
    // The search party's two lanterns cast intersecting fans over the snow.
    for dx in 0..35 {
        let y = 36 - dx / 4 + dx * s.drift(0) / 19;
        for x in [42 + dx, 101 - dx] {
            post(s, x, y, 1, 2 + dx / 9, 0xaadfea);
            s.span(x, y, 1, 0xeaffff);
        }
    }
    for x in [9, 39, 104, 149] {
        post(s, x - 1, 18, 3, 26, 0x1a264a);
        post(s, x - 4, 31, 9, 11, 0x142b4d);
        post(s, x - 2, 33, 5, 7, BRASS);
        post(s, x - 1, 34, 3, 4, IVORY);
        s.span(x - 5, 31, 11, 0xecffff);
    }
    [0x769fc1, 0x527399, 0xa8dfe3, 0x4a638d, 0xffecb5]
}

fn portage(s: &mut Scene) -> [u32; 5] {
    s.band(0, 44, 0x8d608a);
    s.oval(72, 25, 13, 13, 0xffba83);
    for x in s.repeats(5) {
        s.pine(x, 32, 6 + (x * 7).rem_euclid(17), 0x433859);
    }
    s.band(32, 12, 0x465886);
    for x in s.repeats(11) {
        s.span(x + s.drift(x), 34 + x.rem_euclid(9), 8, 0x9584ad);
    }
    for x in [2, 56, 110] {
        for i in 0..51 {
            let r = (i - 25_i32).abs();
            let y = 35 - r * r / 124 + s.drift(x / 11) / 2;
            post(s, x + i, y, 1, 4, 0x492636);
            post(s, x + i, y, 1, 2, 0xef613e);
            s.span(x + i, y - 1, 1, IVORY);
            if r % 7 == 0 {
                post(s, x + i, y - 3, 1, 2, 0xa94638);
            }
        }
        for i in 0..17 {
            let y = 40 - i + s.drift(x / 11) / 2;
            s.span(x + 16 + i, y, 2, BRASS);
            if i < 6 {
                s.span(x + 15 + i, y, 4, 0xfed696);
            }
        }
    }
    [0x98769a, 0x614b72, 0xe2a3ae, 0x85385b, 0xffda9b]
}

fn crown(s: &mut Scene) -> [u32; 5] {
    s.band(0, 44, 0x191939);
    for x in s.columns() {
        let radius = (x - 80).abs();
        let edge = radius * radius / 200;
        for i in 0..4 {
            let y = edge + i * 6;
            post(
                s,
                x,
                y,
                1,
                4,
                [0x393566, 0x53488c, 0x6f5688, 0x8e5074][i as usize],
            );
            s.span(x, y + 3, 1, BRASS);
        }
    }
    for x in [7, 26, 48, 112, 134, 153] {
        post(s, x - 3, 0, 7, 42, BEAM);
        post(s, x - 2, 0, 3, 40, 0xf4a547);
        post(s, x - 2, 0, 1, 40, IVORY);
        for y in [18, 34, 39] {
            post(s, x - 5, y, 11, 3, BRASS);
            s.span(x - 4, y, 9, IVORY);
        }
        for y in 0..10 {
            let w = 5 - (y - 5_i32).abs();
            s.span(x - w, 22 + y, 2 * w + 1, IVORY);
            s.span(x - w / 2, 22 + y, w + 1, 0xf26156);
        }
    }
    // Casey's eight-point star above the brass stair.
    for d in -16_i32..=16 {
        let w = if d.abs() < 5 { 7 - d.abs() } else { 1 };
        s.span(80 - w, 25 + d, 2 * w + 1, BRASS);
        s.span(80 + d, 25, 1, IVORY);
        if d.abs() < 10 {
            s.span(79 - d, 25 + d, 3, IVORY);
            s.span(79 + d, 25 + d, 3, IVORY);
        }
    }
    s.oval(80, 25, 5, 5, 0xfff3ac);
    s.oval(80, 25, 3, 3, 0x53e1cf);
    for i in 0..8 {
        let (dx, dy) = Scene::orbit(i * 4 + s.1 / 3, 21);
        s.glint(
            80 + dx,
            25 + dy * 3 / 4,
            1 + i32::from((i + s.1) % 16 < 3),
            IVORY,
        );
    }
    for i in 0..3 {
        let w = 16 + i * 8;
        post(s, 80 - w, 35 + 3 * i, 2 * w, 3, 0x924446);
        s.span(80 - w, 35 + 3 * i, 2 * w, IVORY);
        s.span(76, 36 + 3 * i, 8, 0xd55e46);
    }
    [0x39375e, 0x1f2443, 0x6a5480, 0xd98347, 0xffeb99]
}
