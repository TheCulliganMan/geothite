//! Environment-specific accents underneath the existing star and iris.
use super::art::{Canvas, Style};

pub(super) fn draw(c: &mut Canvas, style: Style, t: f32) {
    if !(0.3..0.94).contains(&t) {
        return;
    }
    let f = ((t - 0.3) * 64.0) as i32;
    let (x, y) = (c.width / 2, c.height / 2);
    match style {
        Style::Beacon => {
            let sea = y + 35;
            for (start, sx) in [(0, x - 50), (23, x + 19)] {
                let a = f - start;
                if (0..16).contains(&a) {
                    for side in [-1, 1] {
                        c.span(sx + side * a - 4, sea + a / 4, 9, 0x87defe);
                        c.disc(sx + side * a, sea - a * (15 - a) / 5, 1, 0xfff3cd);
                    }
                }
            }
            if f <= 23 {
                let bx = x - 50 + f * 3;
                let by = sea - f * (23 - f) / 4;
                for j in -7i32..=7 {
                    let h = (49 - j * j).isqrt() / 2;
                    let row = by + j * (f - 12) / 16;
                    c.line(bx + j, row - h, bx + j, row + h, 0x140f34);
                    c.dot(bx + j, row + h, 0xffae69);
                }
                for j in 0..5 {
                    let row = by - (7 + j) * (f - 12) / 16;
                    c.line(bx - 7 - j, row - j, bx - 7 - j, row + j, 0x140f34);
                }
                c.dot(bx + 4, by + (f - 12) / 4 - 1, 0xfff4cf);
            }
        }
        Style::Geode => {
            for k in 0..3 {
                let a = (f - 9 - k * 4).max(0);
                let bx = x - 47 + k * 11 + a * 4;
                let by = y + 27 + k * 8 - a * a / 8;
                if a > 0 {
                    let flap = (a % 8 - 4).abs() * 3 - 6;
                    for side in [-1, 1] {
                        for j in 1..10 {
                            let tip = by + j * flap / 9 - j * (9 - j) / 6;
                            c.dot(bx + side * j, tip - 1, 0xbe89e4);
                            c.line(
                                bx + side * j,
                                tip,
                                bx + side * j,
                                tip + 4 - j % 3 - j / 4,
                                0x100922,
                            );
                        }
                    }
                }
                c.disc(bx, by, 3, 0x100922);
                if f != 4 + k * 2 {
                    for dx in [-2, 1] {
                        c.span(bx + dx, by - 1, 2, 0xffd975);
                    }
                }
            }
        }
        _ => {}
    }
}
