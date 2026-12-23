//! Flush deck fittings use lighter edges than the raised machines.

use super::{
    AMBER, BLUE, CORAL, Color, DARK, ICE, INK, IRON, LIGHT, MINT, Plan, RED, SLATE, STEEL, WHITE,
};

impl Plan<'_> {
    // A cable tray under the floor, with bolted covers at regular intervals.
    pub(super) fn conduit(&mut self, x: i32, y: i32, length: i32, vertical: bool, wire: Color) {
        let mut line = |a: i32, b: i32, n: i32, c| {
            if vertical {
                self.rect(x + b, y + a, 1, n, c);
            } else {
                self.rect(x + a, y + b, n, 1, c);
            }
        };
        for (i, c) in [SLATE, BLUE, IRON, wire, SLATE, BLUE, LIGHT]
            .into_iter()
            .enumerate()
        {
            line(0, i as i32, length, c);
        }
        for a in (5..length - 5).step_by(16) {
            for b in 1..6 {
                line(a, b, 5, SLATE);
                line(a + 1, b, 3, STEEL);
            }
        }
    }

    pub(super) fn drain(&mut self, x: i32, y: i32, w: i32) {
        self.rect(x, y, w, 11, LIGHT);
        self.rect(x, y, w, 10, SLATE);
        self.rect(x + 1, y + 1, w - 2, 8, STEEL);
        for u in (x + 3..x + w - 3).step_by(4) {
            self.rect(u, y + 2, 2, 6, SLATE);
            self.rect(u, y + 2, 2, 2, IRON);
        }
    }

    // Painted corner brackets, open along the walking approach.
    pub(super) fn bay(&mut self, x: i32, y: i32, w: i32, h: i32, paint: Color) {
        for (u, dx) in [(x, 1), (x + w - 2, -1)] {
            for (v, dy) in [(y, 1), (y + h - 2, -1)] {
                for k in 0..10 {
                    self.rect(u + k * dx, v, 2, 2, paint);
                    self.rect(u, v + k * dy, 2, 2, paint);
                }
            }
        }
    }

    pub(super) fn gauge(&mut self, x: i32, y: i32, high: bool) {
        self.disc(x, y, 10, INK);
        self.disc(x, y - 1, 9, STEEL);
        self.disc(x, y, 8, IRON);
        self.disc(x, y, 7, LIGHT);
        self.rect(x - 5, y - 3, 2, 3, ICE);
        self.rect(x + 3, y - 4, 2, 4, CORAL);
        for dx in [-2, 1] {
            self.rect(x + dx, y - 6, 1, 2, DARK);
        }
        let direction = if high { 1 } else { -1 };
        for k in 0..5 {
            self.rect(
                x + k * direction,
                y - k,
                2,
                1,
                if high { RED } else { DARK },
            );
        }
        self.disc(x, y, 2, INK);
        self.rect(x - 3, y + 4, 7, 1, SLATE);
        self.dot(x, y, WHITE);
    }

    pub(super) fn meter(&mut self, x: i32, y: i32, high: bool) {
        self.bevel(x, y, 32, 32, [LIGHT, SLATE, DARK]);
        self.gauge(x + 15, y + 13, high);
        self.rect(x + 4, y + 24, 24, 6, INK);
        for i in 0..5 {
            let color = match i {
                0 | 1 => MINT,
                _ if !high => IRON,
                2 | 3 => AMBER,
                _ => CORAL,
            };
            self.rect(x + 6 + i * 4, y + 26, 3, 2, color);
        }
    }
}
