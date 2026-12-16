//! Shared native LCD and text-only rendering primitives for the Minnesota menus.
use anyhow::{Result, ensure};

use super::{keepsakes_illustrations, northstar_journal::glyph};

pub(super) type Ink = [u8; 3];
pub(super) const NIGHT: Ink = [23, 34, 59];
pub(super) const LAKE: Ink = [30, 67, 81];
pub(super) const CREAM: Ink = [255, 244, 211];
pub(super) const MINT: Ink = [130, 231, 203];
pub(super) const GOLD: Ink = [255, 195, 90];
pub(super) const CINNAMON: Ink = [136, 46, 40];

/// Paint the 26×18 shooting star shared by the flight map and arcade sign.
pub(super) fn comet(pose: usize, mut pixel: impl FnMut(usize, usize, Ink)) {
    const BALL: [&str; 18] = [
        "......######......",
        "....##yhhhrr##....",
        "...#yyhhhhrrrs#...",
        "..#ywwwrrrrrrrs#..",
        ".#ywwwrrrrrrrsss#.",
        ".#hwwrrrrrrrssss#.",
        "#yhhrrrrrrr#####s#",
        "#hrrrrrrss##aww###",
        "#rrrrsss###awwwwa#",
        "#ssss######awwwba#",
        "########bw##abb###",
        "####bbwwwwb#####a#",
        ".#wwwwwwwwwwbbaa#.",
        ".#bwwwwwwwwbbbaa#.",
        "..#bwwwwwwbbbaa#..",
        "...#bbbbbbbbaa#...",
        "....##aaaaaa##....",
        "......######......",
    ];
    let (cx, cy) = [(6, 3), (3, 9), (6, 14)][pose];
    for (y, left, ink) in [
        (5, 4, [67, 164, 239]), (6, 7, MINT), (8, 2, MINT), (9, 0, CREAM),
        (10, 4, [67, 164, 239]), (12, 5, MINT), (13, 8, [67, 164, 239]),
    ] {
        for x in left..12 {
            pixel(x, y, ink);
        }
    }
    for i in 0..5 {
        pixel(cx + i - 2, cy, GOLD);
        pixel(cx, cy + i - 2, GOLD);
    }
    pixel(cx, cy, [255; 3]);
    pixel(2, 4, CREAM);
    pixel(1, 13, MINT);
    for (y, row) in BALL.iter().enumerate() {
        for (x, spot) in row.bytes().enumerate() {
            let ink = match spot {
                b'#' => [23, 17, 49],
                b'y' => [255, 192, 116],
                b'h' => [255, 108, 90],
                b'r' => [247, 45, 67],
                b's' => [175, 22, 62],
                b'w' => [255, 255, 241],
                b'b' => [159, 224, 251],
                b'a' => [82, 115, 179],
                _ => continue,
            };
            pixel(8 + x, y, ink);
        }
    }
}

/// The same five-pixel glyphs appear on battle panels and field guide pages.
pub(super) fn letter(c: char) -> [u8; 7] {
    match c {
        '%' => [17, 25, 2, 4, 8, 19, 17],
        'é' | 'É' => [2, 4, 31, 16, 30, 16, 31],
        '♂' => [7, 3, 5, 28, 20, 20, 28],
        '♀' => [14, 17, 17, 14, 4, 14, 4],
        '×' => [0, 17, 10, 4, 10, 17, 0],
        '¥' => [17, 17, 10, 31, 4, 31, 4],
        '…' => [0, 0, 0, 0, 0, 0, 21],
        '(' => [2, 4, 8, 8, 8, 4, 2],
        ')' => [8, 4, 2, 2, 2, 4, 8],
        '&' => [12, 18, 20, 8, 21, 18, 13],
        '→' => [0, 4, 2, 31, 2, 4, 0],
        '’' => glyph(b'\''),
        c if c.is_ascii() => glyph(c as u8),
        _ => glyph(b'?'),
    }
}

pub(super) struct Screen {
    pub(super) pixels: Vec<u8>,
    pub(super) labels: Vec<String>,
}

impl Screen {
    pub(super) fn new(paint: bool) -> Self {
        Self {
            pixels: if paint {
                vec![0; 160 * 144 * 4]
            } else {
                Vec::new()
            },
            labels: Vec::new(),
        }
    }

    pub(super) fn pixels(self) -> Vec<u8> {
        self.pixels
    }

    pub(super) fn rect(&mut self, x: usize, y: usize, w: usize, h: usize, ink: Ink) {
        if self.pixels.is_empty() {
            return;
        }
        for row in y..y + h {
            for col in x..x + w {
                let start = (160 * row + col) * 4;
                self.pixels[start..start + 4].copy_from_slice(&[ink[0], ink[1], ink[2], 255]);
            }
        }
    }

    pub(super) fn photo(&mut self, scene: usize, top: usize, height: usize) {
        if self.pixels.is_empty() {
            return;
        }
        let src = keepsakes_illustrations::render(scene);
        let offset = (96 - height) / 2;
        self.pixels[640 * top..640 * (top + height)]
            .copy_from_slice(&src[640 * offset..640 * (offset + height)]);
    }

    pub(super) fn text(&mut self, x: usize, y: usize, s: &str, color: Ink) -> Result<()> {
        self.scaled_text(x, y, s, color, 1)
    }

    pub(super) fn scaled_text(
        &mut self,
        x: usize,
        y: usize,
        s: &str,
        color: Ink,
        scale: usize,
    ) -> Result<()> {
        ensure!(
            x + scale * 6 * s.chars().count() <= 160 && y + 7 * scale <= 144,
            "text outside LCD: {s}"
        );
        if self.pixels.is_empty() {
            self.labels.push(s.to_owned());
            return Ok(());
        }
        for (i, c) in s.chars().enumerate() {
            for (row, bits) in letter(c).into_iter().enumerate() {
                for col in 0..5 {
                    if bits & (16 >> col) != 0 {
                        self.rect(
                            x + (i * 6 + col) * scale,
                            y + row * scale,
                            scale,
                            scale,
                            color,
                        );
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn prose(&mut self, y: usize, max: usize, s: &str) -> Result<()> {
        let mut buf = String::new();
        let mut row = 0;
        for word in s.split_ascii_whitespace() {
            if !buf.is_empty() && buf.len() + word.len() + 1 > 24 {
                self.text(7, y + row * 10, &buf, NIGHT)?;
                buf.clear();
                row += 1;
            }
            if !buf.is_empty() {
                buf.push(' ')
            }
            buf.push_str(word);
        }
        ensure!(row < max, "text too tall: {s}");
        self.text(7, y + row * 10, &buf, NIGHT)
    }

    pub(super) fn header(&mut self, title: &str, status: &str, signal: bool) -> Result<()> {
        self.rect(0, 0, 160, 14, NIGHT);
        self.rect(0, 14, 160, 1, GOLD);
        for k in 0..4 {
            self.rect(
                5 + k * 3,
                10 - k * 2,
                2,
                k * 2 + 1,
                if signal { MINT } else { CINNAMON },
            );
        }
        self.text(22, 4, title, CREAM)?;
        self.text(155 - status.len() * 6, 4, status, GOLD)
    }

    /// Paint the shared card selector. Text views describe their own actions.
    pub(super) fn tabs(&mut self, names: &[&str], current: usize) -> Result<()> {
        let width: usize = names.iter().map(|name| name.len() * 6 + 8).sum();
        ensure!(width <= 140 && current < names.len(), "invalid LCD tabs");
        self.rect(0, 0, 160, 14, NIGHT);
        self.rect(0, 14, 160, 1, GOLD);
        if current > 0 {
            self.text(3, 4, "<", MINT)?;
        }
        if current + 1 < names.len() {
            self.text(151, 4, ">", MINT)?;
        }
        let mut x = (160 - width) / 2;
        for (i, name) in names.iter().enumerate() {
            let w = name.len() * 6 + 8;
            if i == current {
                self.rect(x, 1, w, 13, GOLD);
                self.text(x + 4, 4, name, NIGHT)?;
            } else {
                self.text(x + 4, 4, name, CREAM)?;
            }
            x += w;
        }
        Ok(())
    }

    pub(super) fn footer(&mut self, leading: &str, back: &str) -> Result<()> {
        self.rect(0, 129, 160, 15, NIGHT);
        self.text(5, 133, leading, MINT)?;
        self.text(155 - back.len() * 6, 133, back, GOLD)
    }
}
