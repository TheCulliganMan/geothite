//! Household textile patterns, woven in native map coordinates. Each home
//! has a specific palette, emblem and clear area in the room.
mod addresses;
mod embroidery;

#[derive(Clone, Copy)]
enum Motif {
    Beacon,
    Bird,
    Boat,
    Book,
    Bridge,
    Clock,
    Cup,
    Fish,
    Flame,
    Flower,
    Hammer,
    Heart,
    Key,
    Leaf,
    Letter,
    Medal,
    Moon,
    Music,
    Paw,
    Pine,
    Quilt,
    Star,
    Train,
    Wheel,
}

#[derive(Clone, Copy)]
enum Dye {
    Paprika,
    Indigo,
    Fern,
    Wine,
    Hyacinth,
    Peacock,
    Ochre,
    Plum,
    Lake,
    Spruce,
}

/// Matched by address and dimensions in movement squares.
#[derive(Clone, Copy)]
pub struct Room {
    /// West, north, width, depth in movement squares.
    pub area: [usize; 4],
    design: Motif,
    dye: Dye,
}

/// Locate the room's decorative fittings without inferring a house from
/// its shared tileset. Custom Rochester rooms have their own complete plans.
pub fn find(name: &str, size: [usize; 2]) -> Option<Room> {
    addresses::lookup(name, size)
}

impl Room {
    /// Dye colours from dark edging to the lining, with an accent thread.
    pub fn palette(self) -> [u32; 5] {
        match self.dye {
            Dye::Paprika => [0x52243c, 0xa7393d, 0xe15c49, 0xffe3a1, 0xffb54d],
            Dye::Indigo => [0x232640, 0x314f8c, 0x517db0, 0xfdf0c5, 0xffac45],
            Dye::Fern => [0x203a3b, 0x356854, 0x629662, 0xffebac, 0xe89949],
            Dye::Wine => [0x46213d, 0x8e2951, 0xc64b65, 0xffdda2, 0x68b6ab],
            Dye::Hyacinth => [0x3d305c, 0x6d5092, 0x9e7ab8, 0xffe5ce, 0xf6a482],
            Dye::Peacock => [0x1d354b, 0x17636c, 0x28988a, 0xffeac0, 0xff985b],
            Dye::Ochre => [0x5a3030, 0xb36130, 0xd58d43, 0xffe7ad, 0x76cec0],
            Dye::Plum => [0x36203c, 0x622d5b, 0xa05478, 0xffd493, 0xeb7771],
            Dye::Lake => [0x173052, 0x2d6592, 0x589ab8, 0xfff2d1, 0x90ebce],
            Dye::Spruce => [0x1e3138, 0x175453, 0x2d8074, 0xfbe3aa, 0xc6d865],
        }
    }

    /// Linear pigments used for woven surfaces and adjacent joinery.
    pub fn linear_palette(self) -> [[f32; 3]; 5] {
        self.palette().map(|c| {
            let [_, r, g, b] = c.to_be_bytes();
            [r, g, b].map(|v| (f32::from(v) / 255.).powf(2.2))
        })
    }

    /// Map-pixel location of the textile, including its outer fringe.
    pub fn bounds(self) -> [usize; 4] {
        let [x, y, w, h] = self.area;
        [x * 16, y * 16, w * 16, h * 16]
    }

    /// Emit contiguous runs in room pixels. Both views use the same thread
    /// colours. Adjacent stitches on a row need only one surface in 3D.
    pub fn weave(self, mut run: impl FnMut(usize, usize, usize, u32)) {
        let [left, top, w, h] = self.bounds();
        let colors = self.palette();
        let stamp = embroidery::stamp(self.design);
        let size = if h.min(w) >= 48 { 2 } else { 1 };
        let edge = if w >= 64 && h >= 48 { 3 } else { 2 };
        let pattern = self.design as usize % 4;
        let stitch = |x: usize, y: usize| -> Option<usize> {
            let a = x.min(w - 1 - x);
            let b = y.min(h - 1 - y);
            let d = a.saturating_sub(edge).min(b);
            let u = x.abs_diff(w / 2);
            let v = y.abs_diff(h / 2);
            let trim = match pattern {
                0 => (u + v) % 10 == 0,
                1 => (u / 3 + v / 3) % 4 == 0 && (u + v) % 2 == 0,
                2 => (u % 12).abs_diff(6) + (v % 12).abs_diff(6) == 4,
                _ => (u + v) % 12 == 0 || (u + v) % 12 == 1,
            };
            if a < edge {
                return Some(match y % 3 {
                    0 => 3,
                    1 => 1,
                    _ => 4,
                });
            }
            if d == 0 {
                return Some(0);
            }
            if d == 1 {
                return Some(3);
            }
            if d == 2 {
                return Some(1);
            }
            if d == 3 {
                return Some(if (x + y) % 4 == 0 { 3 } else { 2 });
            }
            if d == 4 {
                return Some(0);
            }
            if (a - edge).abs_diff(6) + b.abs_diff(6) <= 2 {
                return Some(4);
            }
            let mx = (x + size * 11 / 2).checked_sub(w / 2);
            let my = (y + size * 11 / 2).checked_sub(h / 2);
            if let (Some(i), Some(j)) = (mx, my)
                && let Some(pixel) = stamp.get(j / size).and_then(|line| line.get(i / size))
                && *pixel != b'.'
            {
                return Some(match pixel {
                    b'#' => 3,
                    b'o' => 4,
                    b'+' => 2,
                    _ => 0,
                });
            }
            let radius = 8 * size;
            let dist = match pattern {
                0 => u.max(v),
                1 => u + v,
                2 => (u * u + v * v).isqrt(),
                _ => u.max(v).max((u + v) * 2 / 3),
            };
            let limit = if pattern == 1 { 10 * size } else { radius };
            if dist <= limit {
                return Some(if dist == limit { 4 } else { 0 });
            }
            Some(if trim { 2 } else { 1 })
        };
        for y in 0..h {
            let mut start = 0;
            let mut color = stitch(0, y);
            for x in 1..=w {
                let next = if x == w { None } else { stitch(x, y) };
                if next != color {
                    if let Some(i) = color {
                        run(left + start, top + y, x - start, colors[i]);
                    }
                    start = x;
                    color = next;
                }
            }
        }
    }
}
