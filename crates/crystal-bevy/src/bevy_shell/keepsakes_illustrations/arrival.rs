//! Half-page travel prints. The lettering, mat and scene share a pixel grid.
use super::{Canvas, GOLD, ICE, INK, LIGHT, NIGHT, PLUM, SNOW};
use crate::bevy_shell::northstar_journal;

pub(in crate::bevy_shell) fn arrival(
    area: &str,
    route: Option<usize>,
    label: &str,
    passport: bool,
) -> Vec<u8> {
    let mut print = Canvas(vec![0; 160 * 96 * 4]);
    if let Some(number) = route {
        print.road(number);
    } else if !print.town(area) {
        print.branch(area);
    }
    let ribbon = if passport {
        Some("START > JOURNAL".to_owned())
    } else {
        route.map(|n| format!("ROUTE {n:02}"))
    };
    print.mount(label, ribbon.as_deref());
    print.0.truncate(160 * 72 * 4);
    print.0
}

impl Canvas {
    fn mount(&mut self, name: &str, ribbon: Option<&str>) {
        // Step the dark foreground up into the two lower corners of the print.
        for x in 0..160 {
            let inset = x.min(159 - x);
            let y = 49 - (25 - inset).max(0) / 6;
            self.rect(x, y, 1, 72 - y, NIGHT);
            self.dot(x, y, GOLD);
            if inset < 20 {
                self.dot(x, y - 3, NIGHT);
            }
        }
        if let Some(text) = ribbon {
            let half = 5 + text.len() as i32 * 3;
            for y in 42..=54 {
                let w = half + (y - 42).min(54 - y).min(4);
                self.rect(80 - w, y, 2 * w, 1, NIGHT);
                self.rect(82 - w, y, 2 * w - 4, 1, GOLD);
                if (43..=53).contains(&y) {
                    self.rect(83 - w, y, 2 * w - 6, 1, 0x773346);
                }
            }
            self.small_type(81 - half + 5, 45, text);
            for x in [73 - half, 86 + half] {
                self.shine(x, 49, 2, NIGHT);
                self.shine(x, 49, 1, GOLD);
                self.dot(x, 49, LIGHT);
            }
        } else {
            // North Star and two engraved wings.
            self.oval(79, 49, 7, 5, NIGHT);
            for x in [59, 86] {
                self.rect(x, 48, 14, 1, NIGHT);
                self.rect(x + 2, 49, 10, 1, LIGHT);
            }
            self.shine(79, 48, 4, NIGHT);
            self.shine(79, 48, 3, GOLD);
            self.shine(79, 48, 1, LIGHT);
            self.dot(79, 48, SNOW);
        }

        let top = if ribbon.is_some() { 56 } else { 55 };
        self.headline(name, top);
        for edge in 0..=2 {
            let ink = [NIGHT, GOLD, INK][edge as usize];
            self.rect(edge, edge, 160 - 2 * edge, 1, ink);
            self.rect(edge, 71 - edge, 160 - 2 * edge, 1, ink);
            for x in [edge, 159 - edge] {
                self.rect(x, edge, 1, 72 - 2 * edge, ink);
            }
        }
        for (x, dx) in [(2, 1), (157, -1)] {
            for (y, dy) in [(2, 1), (69, -1)] {
                for i in 0..5 {
                    let a = x + i * dx;
                    for j in 0..5 - i {
                        self.dot(a, y + j * dy, NIGHT);
                    }
                    self.dot(a, y + (4 - i) * dy, GOLD);
                }
                self.dot(x + dx, y + dy, LIGHT);
            }
        }
    }

    fn small_type(&mut self, left: i32, top: i32, text: &str) {
        for (i, c) in text.bytes().enumerate() {
            for (y, row) in northstar_journal::glyph(c).into_iter().enumerate() {
                for x in 0..5 {
                    if row & (16 >> x) != 0 {
                        self.dot(left + 6 * i as i32 + x, top + y as i32, LIGHT);
                    }
                }
            }
        }
    }

    fn headline(&mut self, name: &str, top: i32) {
        // Short names get wide capitals. Keep long trail names at the same
        // cap height by taking out the extra tracking, then the wide strokes.
        let letter_width = |c, wide| match c {
            ' ' => 3,
            '\'' => 2,
            'I' => 3,
            _ if wide => 9,
            _ => 6,
        };
        for (wide, gap) in [(true, 3), (true, 2), (false, 2), (false, 1)] {
            let width = name
                .chars()
                .map(|c| letter_width(c, wide) + gap)
                .sum::<i32>()
                - gap;
            if width > 148 {
                continue;
            }
            let mut left = (160 - width) / 2;
            let accent = if wide { GOLD } else { ICE };
            for x in [left - 7, left + width + 6] {
                if (10..150).contains(&x) {
                    self.shine(x, top + 5, 2, accent);
                    self.dot(x, top + 5, LIGHT);
                }
            }
            if left > 22 {
                self.rect(8, top + 5, left - 19, 1, accent);
                self.rect(171 - left, top + 5, left - 19, 1, accent);
            }
            for c in name.chars() {
                let w = letter_width(c, wide);
                let face = capital(c);
                for (y, &bits) in face.iter().enumerate() {
                    for x in 0..w {
                        let column = if w == 9 { (2 * x + 1) / 3 } else { x };
                        if bits & (32 >> column) != 0 {
                            let ink = match y {
                                0..=1 => SNOW,
                                2..=8 => LIGHT,
                                _ => {
                                    if wide {
                                        0xffd68c
                                    } else {
                                        0xa2e9d3
                                    }
                                }
                            };
                            self.dot(left + x, top + y as i32 + 1, PLUM);
                            self.dot(left + x, top + y as i32, ink);
                        }
                    }
                }
                left += w + gap;
            }
            return;
        }
        // Longer custom pack labels can use both lines of the inscription.
        let split = name
            .match_indices(' ')
            .map(|(i, _)| i)
            .min_by_key(|i| i.abs_diff(name.len() / 2))
            .unwrap_or(name.len());
        for (y, part) in [(53, &name[..split]), (61, name[split..].trim())] {
            self.small_type(80 - 3 * part.len() as i32, y, part);
        }
    }
}

// Six columns by eleven rows. The clipped shoulders, low crossbars and
// narrow waists keep the lettering distinct from the small journal font.
fn capital(c: char) -> [u8; 11] {
    match c {
        'A' => [12, 30, 51, 51, 51, 51, 63, 63, 51, 51, 51],
        'B' => [62, 63, 51, 51, 62, 62, 51, 51, 51, 63, 62],
        'C' => [30, 63, 51, 48, 48, 48, 48, 48, 51, 63, 30],
        'D' => [60, 62, 51, 51, 51, 51, 51, 51, 51, 62, 60],
        'E' => [63, 63, 48, 48, 62, 62, 48, 48, 48, 63, 63],
        'F' => [63, 63, 48, 48, 62, 62, 48, 48, 48, 48, 48],
        'G' => [30, 63, 51, 48, 48, 55, 55, 51, 51, 63, 30],
        'H' => [51, 51, 51, 51, 63, 63, 51, 51, 51, 51, 51],
        'I' => [56; 11],
        'J' => [15, 15, 3, 3, 3, 3, 3, 3, 51, 63, 30],
        'K' => [51, 51, 54, 54, 60, 60, 54, 54, 51, 51, 51],
        'L' => [48, 48, 48, 48, 48, 48, 48, 48, 48, 63, 63],
        'M' => [33, 51, 51, 63, 63, 45, 45, 33, 33, 33, 33],
        'N' => [51, 51, 51, 59, 59, 63, 55, 55, 51, 51, 51],
        'O' => [30, 63, 51, 51, 51, 51, 51, 51, 51, 63, 30],
        'P' => [62, 63, 51, 51, 51, 63, 62, 48, 48, 48, 48],
        'Q' => [30, 63, 51, 51, 51, 51, 51, 55, 54, 63, 29],
        'R' => [62, 63, 51, 51, 51, 62, 60, 54, 54, 51, 51],
        'S' => [31, 63, 48, 48, 62, 31, 3, 3, 3, 63, 62],
        'T' => [63, 63, 12, 12, 12, 12, 12, 12, 12, 12, 12],
        'U' => [51, 51, 51, 51, 51, 51, 51, 51, 51, 63, 30],
        'V' => [51, 51, 51, 51, 51, 51, 51, 18, 30, 12, 12],
        'W' => [33, 33, 33, 33, 45, 45, 45, 63, 30, 18, 18],
        'X' => [51, 51, 51, 18, 30, 12, 30, 18, 51, 51, 51],
        'Y' => [51, 51, 51, 51, 30, 30, 12, 12, 12, 12, 12],
        'Z' => [63, 63, 3, 6, 6, 12, 24, 24, 48, 63, 63],
        '\'' => [48, 48, 32, 0, 0, 0, 0, 0, 0, 0, 0],
        ' ' => [0; 11],
        _ => {
            let mut rows = [0; 11];
            rows[2..9].copy_from_slice(&northstar_journal::glyph(c as u8));
            rows
        }
    }
}
