//! Duluth's lifting truss, signal crew and travelling cargo hoist.
//! Positions follow the same sailing clock as the boat and its moorings.

const LINE: u32 = 0x19243c;
const STEEL: u32 = 0x536884;
const SILVER: u32 = 0xb9d7df;
const RED: u32 = 0xd94c2c;
const GOLD: u32 = 0xffac35;
const LIGHT: u32 = 0xffe388;
const GLASS: u32 = 0x4287a4;

struct Yard<F> {
    x: i32,
    y: i32,
    pen: F,
}

impl<F: FnMut(i32, i32, u32, u8)> Yard<F> {
    fn block(&mut self, x: i32, y: i32, width: i32, height: i32, color: u32) {
        for v in y..y + height {
            for u in x..x + width {
                (self.pen)(self.x + u, self.y + v, color, 255);
            }
        }
    }

    fn worker(&mut self, x: i32, y: i32, signal: bool, time: usize, foreman: bool) {
        let blink = time % 39 == 3;
        let brim = if foreman { 0xfff9eb } else { 0xffc035 };
        let skin = if foreman { 0xb76945 } else { 0xffbd7e };
        for (row, pixels) in [
            "...#####....",
            "..#hwwhh#...",
            ".#hwhhhha#..",
            ".#aaaaaaa##.",
            ".##hhhhhhhh#",
            ".#bbssees##.",
            ".#bs#skssk#.",
            "..#ssssrsm#.",
            "...##ssss#..",
            "..#bbvvvb#..",
            ".#ggyllvyb#.",
            ".#ggyvvyvb#.",
            ".#mmlllllm#.",
            "..##ddbdd#..",
            "...#gd#dg#..",
            "..####.####.",
        ]
        .iter()
        .enumerate()
        {
            for (col, p) in pixels.bytes().enumerate() {
                let color = match p {
                    b'h' => brim,
                    b'w' => 0xffffe4,
                    b'a' => {
                        if foreman {
                            SILVER
                        } else {
                            0xdf7726
                        }
                    }
                    b'b' => 0x473039,
                    b's' => skin,
                    b'm' => 0x944331,
                    b'g' => STEEL,
                    b'd' => 0x29446a,
                    b'r' => 0xde5f41,
                    b'v' => 0xf66724,
                    b'y' => 0xfed33c,
                    b'l' => LIGHT,
                    b'e' => {
                        if blink {
                            skin
                        } else {
                            0xffffd1
                        }
                    }
                    b'k' if blink => skin,
                    b'k' | b'#' => LINE,
                    _ => continue,
                };
                let u = if foreman { 11 - col as i32 } else { col as i32 };
                self.block(x + u - 6, y + row as i32 - 15, 1, 1, color);
            }
        }
        if signal {
            let side = if foreman { -1 } else { 1 };
            let lift = [2, 4, 5, 4, 2, 1, 0, 1][time / 2 % 8];
            for outline in [true, false] {
                for i in 0..5 {
                    let u = x + side * (4 + i);
                    let v = y - 5 - i * lift / 4;
                    if outline {
                        self.block(u - 1, v - 1, 3, 3, LINE);
                    } else {
                        self.block(u, v, 1, 1, if i < 3 { GOLD } else { skin });
                    }
                }
            }
            self.block(x + side * 9, y - 6 - lift, 1, 4, SILVER);
            self.block(x + side * 9 - 1, y - 8 - lift, 3, 3, RED);
            self.block(x + side * 9 - 1, y - 7 - lift, 3, 1, LIGHT);
        }
    }

    fn crate_at(&mut self, x: i32, y: i32) {
        self.block(x - 6, y - 8, 13, 10, LINE);
        self.block(x - 5, y - 7, 11, 8, 0xa25834);
        self.block(x - 5, y - 7, 11, 2, 0xffcf76);
        for i in -4..=4 {
            self.block(x + i, y - 3 + i * 2 / 3, 1, 1, 0xe39545);
            self.block(x + i, y - 3 - i * 2 / 3, 1, 1, 0xe39545);
        }
        for dx in [-4, 4] {
            self.block(x + dx, y - 7, 1, 8, 0xffdf8d);
        }
    }
}

pub(super) fn pier(t: Option<usize>, tick: usize, floating: bool, put: impl FnMut(i32, i32, u32, u8)) {
    let inset = if floating { 16 } else { 0 };
    let mut p = Yard {
        x: 46 * 16 + inset,
        y: 64 * 16 - inset,
        pen: put,
    };
    let time = t.unwrap_or(0);
    let unloading = (144..224).contains(&time);
    // Keep the pad inside the western tip of either pier footprint.
    p.block(0, 19, 16, 6, LINE);
    p.block(1, 20, 14, 3, STEEL);
    for dx in [1, 10] {
        p.block(dx, -14, 5, 34, LINE);
        p.block(dx + 1, -13, 3, 31, RED);
        p.block(dx + 1, -13, 1, 30, GOLD);
    }
    for i in 0..29 {
        p.block(4 + (i % 10 - 5_i32).abs(), i - 12, 2, 2, RED);
    }
    p.block(-2, -14, 19, 13, LINE);
    p.block(-1, -12, 17, 9, GOLD);
    p.block(1, -11, 13, 6, LINE);
    p.block(2, -10, 6, 4, GLASS);
    p.block(9, -10, 4, 4, GLASS);
    p.block(3, -10, 2, 3, SILVER);
    p.block(11, -10, 1, 2, SILVER);
    p.block(-1, -18, 48, 6, LINE);
    p.block(0, -17, 46, 3, RED);
    p.block(0, -17, 46, 1, GOLD);
    for i in (2..44).step_by(5) {
        p.block(i, -15, 2, 1, LIGHT);
    }
    p.block(5, -27, 4, 10, LINE);
    p.block(6, -26, 2, 9, GOLD);
    for dx in 0..36 {
        p.block(8 + dx, -26 + dx / 4, 1, 1, LINE);
    }
    p.block(6, -28, 2, 2, if tick % 16 < 4 { LIGHT } else { RED });

    let crew = (95..259).contains(&time);
    p.worker(if floating { 7 } else { 21 }, 22, crew && !unloading, tick, false);
    // The foreman steps outside the path of the sling before it moves.
    let walk = if (122..246).contains(&time) {
        (time - 122).min(246 - time).min(20) as i32 / 2
    } else {
        0
    };
    let step = i32::from((1..10).contains(&walk) && tick % 4 < 2);
    let foreman = if floating { 24 + walk / 4 } else { 47 + walk };
    p.worker(foreman, 26 - step, unloading, tick + 11, true);

    // Sling picks a crate, raises it to clear the rail, travels across
    // the hatch, lowers the load and returns empty on the same cable.
    let s = time.clamp(144, 224) as i32 - 144;
    let x = 33 - inset + (s - 12).clamp(0, 10) - (s - 60).clamp(0, 10);
    let y = 24 - 19 * s.min(12) / 12 + (39 + inset) * (s - 22).clamp(0, 16) / 16
        - (39 + inset) * (s - 44).clamp(0, 16) / 16
        + 19 * (s - 70).clamp(0, 10) / 10;
    for dx in [-2, 2] {
        p.block(x + dx, -13, 1, y + 3, LINE);
    }
    p.block(x - 4, -16, 9, 6, LINE);
    p.block(x - 3, -15, 7, 4, GOLD);
    p.block(x - 2, -14, 2, 2, STEEL);
    p.block(x - 3, y - 11, 7, 4, LINE);
    p.block(x - 2, y - 10, 5, 2, GOLD);
    if s <= 42 {
        p.crate_at(x, y);
    }
    if (43..80).contains(&s) {
        p.crate_at(43 - inset, 44 + inset);
    }
    if s >= 62 {
        p.crate_at(33 - inset, 24);
    }
}

// The water exposed by the rising truss belongs behind the vessel. Roll
// away the near beam under the fixed pedestrian gallery without recoloring it.
pub(super) fn channel(h: i32, tick: usize, mut put: impl FnMut(i32, i32, u32, u8)) {
    for u in 18..110 {
        for v in 0..h.min(16) {
            let phase = (u + v / 2 + (tick % 21) as i32) % 21;
            let ink = match (v, phase) {
                (2 | 7 | 12, 0..=6) => 0x5ca5bb,
                (0..=4, _) => 0x173657,
                _ => 0x256089,
            };
            put(64 * 16 + u, 51 * 16 - v - 1, ink, 255);
            put(64 * 16 + u, 54 * 16 - v - 1, ink, 255);
        }
    }
}

pub(super) fn bridge(h: i32, tick: usize, put: impl FnMut(i32, i32, u32, u8)) {
    let mut p = Yard {
        x: 64 * 16,
        y: 50 * 16,
        pen: put,
    };
    // Raise the channel-side truss and operator's house as a unit. The
    // two walkable courses and their pedestrian rail remain unobscured.
    if h < 16 {
        p.block(18, 0, 92, 16 - h, 0x285573);
    }
    for x in [8, 118] {
        p.block(x - 4, -29, 10, 31, LINE);
        p.block(x - 3, -28, 8, 29, STEEL);
        p.block(x - 3, -28, 2, 29, SILVER);
        for y in [-23, -16, -9] {
            p.block(x - 3, y, 8, 1, LINE);
        }
        p.block(x - 5, -30, 12, 3, LINE);
        p.block(x - 4, -29, 10, 1, SILVER);
        let dir = if x == 8 { 1 } else { -1 };
        for side in [0, 3] {
            p.block(x + dir * (8 + side), -27, 1, 29 - h, LINE);
        }
        p.block(x - 5, -26 + h, 12, 6, LINE);
        p.block(x - 4, -25 + h, 10, 4, RED);
        p.block(x - 4, -24 + h, 10, 1, GOLD);
        p.block(x, -32, 2, 2, if tick % 8 < 4 { LIGHT } else { RED });
        // Counterweight rope and sheave move in opposite directions.
        p.block(x, -28, 1, 2 + h, LINE);
        for dy in -3_i32..=3 {
            for dx in -3_i32..=3 {
                let r = dx * dx + dy * dy;
                if r <= 10 {
                    let spoke = match h / 2 % 4 {
                        0 => dx == 0,
                        1 => dy == dx,
                        2 => dy == 0,
                        _ => dy == -dx,
                    };
                    let ink = if r >= 7 { LINE } else if spoke { GOLD } else { STEEL };
                    p.block(x + dx, -27 + dy, 1, 1, ink);
                }
            }
        }
    }
    for x in (16..112).step_by(16) {
        for dx in 0..16 {
            let y = 3 + (dx - 8_i32).abs() - h;
            p.block(x + dx, y, 1, 3, LINE);
            p.block(x + dx, y, 1, 1, SILVER);
        }
        p.block(x, 1 - h, 2, 12, STEEL);
        p.block(x + 8, 4 - h, 1, 1, LIGHT);
    }
    for y in [-h, 12 - h] {
        p.block(14, y, 100, 4, LINE);
        p.block(15, y + 1, 98, 1, SILVER);
        p.block(15, y + 2, 98, 1, STEEL);
    }
    p.block(53, -h, 22, 16, LINE);
    p.block(54, 1 - h, 20, 14, RED);
    p.block(54, 2 - h, 20, 1, LIGHT);
    for x in [55, 61, 67] {
        p.block(x, 4 - h, 5, 7, LINE);
        p.block(x + 1, 5 - h, 3, 5, if x == 61 { LIGHT } else { GLASS });
        p.block(x + 1, 5 - h, 1, 2, SILVER);
    }
    p.block(55, 13 - h, 18, 1, GOLD);
}
