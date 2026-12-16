//! Build one monochrome pose per swimmer and reuse it for lighting and tackle.
//! The capture portrait has space for features the 16-pixel walker cannot show.
use image::RgbaImage;

use super::Visit;

// The largest visitor (Kettlurk) occupies 62 pixels. Keep room for the rim.
pub(super) struct Pose {
    rows: [u64; 64],
}

impl Pose {
    pub(super) fn opaque(&self, i: i32, j: i32) -> bool {
        (0..64).contains(&i) && (0..64).contains(&j) && self.rows[j as usize] & (1 << i) != 0
    }

    pub(super) fn new(
        v: &Visit,
        name: &str,
        t: i32,
        right: bool,
        size: i32,
        height: i32,
    ) -> Option<Self> {
        let tick = if v.reduced { 0 } else { t / 17 };
        let mut pose = Self { rows: [0; 64] };
        if let Some(frame) = v.art.portrait(name, false, tick) {
            // Both poses use the same registration. A moving tail must not
            // cause the rest of the body to grow or shift with each stroke.
            let mut left = frame.width();
            let mut top = frame.height();
            let mut end = 0;
            let mut bottom = 0;
            for step in [0, 1] {
                let Some(art) = v.art.portrait(name, false, step) else {
                    continue;
                };
                for (x, y, pixel) in art.enumerate_pixels() {
                    if pixel[3] != 0 {
                        left = left.min(x);
                        top = top.min(y);
                        end = end.max(x + 1);
                        bottom = bottom.max(y + 1);
                    }
                }
            }
            if end > left && bottom > top {
                let w = (end - left) as i32;
                let h = (bottom - top) as i32;
                let width = size.min((height * w + h / 2) / h).max(1);
                let high = height.min((size * h + w / 2) / w).max(1);
                pose.sample(frame, (left, top, w, h), (width, high), size);
                pose.details(name, tick, size, width, high);
                pose.face(size, right);
                return Some(pose);
            }
        }

        // A custom pack may only have walking frames. Use its own side pose.
        let sheet = v.art.get(name, false)?;
        if sheet.width() < 16 || sheet.height() < 16 {
            return None;
        }
        let row = [2, 5, 2, 8][tick.rem_euclid(4) as usize] % (sheet.height() / 16);
        pose.sample(sheet, (0, row * 16, 16, 16), (height, height), size);
        pose.face(size, right);
        Some(pose)
    }

    fn sample(
        &mut self,
        frame: &RgbaImage,
        (left, top, w, h): (u32, u32, i32, i32),
        (width, high): (i32, i32),
        size: i32,
    ) {
        // Subpixel coverage keeps narrow barbels and antennae connected
        // without filling the transparent gaps between wings and pincers.
        for y in 0..high {
            let row = &mut self.rows[((size - high) / 2 + y) as usize];
            for x in 0..width {
                let mut coverage = 0;
                for dy in [1, 3, 5] {
                    let v = top + ((6 * y + dy) * h / (6 * high)) as u32;
                    for dx in [1, 3, 5] {
                        let u = left + ((6 * x + dx) * w / (6 * width)) as u32;
                        coverage += i32::from(frame.get_pixel(u, v)[3] != 0);
                    }
                }
                if coverage >= 5 {
                    let i = (size - width) / 2 + x;
                    *row |= 1 << i;
                }
            }
        }
    }

    fn face(&mut self, size: i32, right: bool) {
        if right {
            for row in &mut self.rows[..size as usize] {
                *row = row.reverse_bits() >> (64 - size);
            }
        }
    }

    // Sprite outlines on adjoining limbs touch at fishing scale. Open the
    // clefts along the artwork's existing joints in portrait coordinates.
    fn details(&mut self, name: &str, tick: i32, size: i32, width: i32, high: i32) {
        let left = (size - width) / 2;
        let top = (size - high) / 2;
        let open = tick.rem_euclid(4) != 1;
        if matches!(name, "TRAPNACK" | "CLINKLAW") {
            // Two jaws, splayed against the current. The lower jaw shuts
            // on the second frame. Both are joined to the carapace.
            let claw = [
                0b000111111111,
                0b001111111111,
                0b011111111111,
                0b111110011111,
                0b111001111111,
                0b110011111111,
                0b100111111111,
                0b000111000111,
                if open { 0b001100000111 } else { 0b001111111111 },
                if open { 0b000000001111 } else { 0b000011111110 },
                0b000001111110,
                0b000011111000,
            ];
            let span = (width + 1) / 2;
            let depth = high * 3 / 4;
            for j in 0..depth {
                let row = &mut self.rows[(top + high - depth + j) as usize];
                let pattern = claw[(12 * j / depth) as usize];
                for i in 0..span {
                    let bit = 1 << (left + i);
                    if pattern & (1 << (11 - i * 12 / span)) == 0 {
                        *row &= !bit;
                    } else {
                        *row |= bit;
                    }
                }
            }
            return;
        }
        if matches!(name, "SCUTLET" | "BARBELISK") {
            for x in [width / 10, width / 4] {
                let bit = 1 << (left + x);
                if let Some(j) = (0..high)
                    .rev()
                    .find(|j| self.rows[(top + j) as usize] & bit != 0)
                {
                    for k in j + 1..=(j + 3).min(size - top - 1) {
                        self.rows[(top + k) as usize] |= bit;
                    }
                }
            }
            return;
        }
        if name != "RIMEFOIL" {
            return;
        }
        for y in 0..high {
            let row = &mut self.rows[(top + y) as usize];
            let v = (2 * y + 1) * 8 / high;
            for x in 0..width {
                let u = (2 * x + 1) * 12 / width;
                let bit = 1 << (left + x);
                if (u > 14 && v == 8) || (u < 9 && v < 8 && (u * 2 - v - 6).abs() <= 1) {
                    *row &= !bit;
                }
            }
        }
    }
}
