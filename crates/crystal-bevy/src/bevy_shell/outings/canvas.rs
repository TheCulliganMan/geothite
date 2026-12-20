//! Signed pixel coordinates for the handheld viewport. All moving art is
//! clipped at the glass. Text and screen-reader labels share one layout.
use std::collections::BTreeMap;

use crystal_assets::AssetRoot;
use crystal_core::models::pokemon::Pokemon;
use image::RgbaImage;

use super::super::{
    northstar_lcd::{Ink, Screen, letter},
    pokemon_overworld_art, visible_pokemon_is_shiny,
};

pub(super) const NIGHT: Ink = [16, 18, 41];
pub(super) const NAVY: Ink = [30, 40, 71];
pub(super) const SEA: Ink = [40, 87, 119];
pub(super) const SKY: Ink = [137, 197, 225];
pub(super) const MINT: Ink = [117, 238, 197];
pub(super) const RED: Ink = [255, 119, 111];
pub(super) const GOLD: Ink = [255, 204, 98];
pub(super) const PAPER: Ink = [255, 246, 212];
pub(super) const WHITE: Ink = [255, 255, 248];

pub(super) fn mix(a: Ink, b: Ink, step: i32, length: i32) -> Ink {
    let t = step.clamp(0, length);
    std::array::from_fn(|i| ((i32::from(a[i]) * (length - t) + i32::from(b[i]) * t) / length) as u8)
}

/// A triangular wave, from zero to height and back, in half-period ticks.
pub(super) fn wave(time: i32, half: i32, height: i32) -> i32 {
    (half - (time.rem_euclid(half * 2) - half).abs()) * height / half
}

#[derive(Default)]
pub(super) struct Art {
    banks: BTreeMap<(String, bool), RgbaImage>,
    portraits: BTreeMap<(String, bool), Vec<RgbaImage>>,
}

/// Use the battle decoder for the larger portraits, retaining white markings
/// and each partner's own palette. Some banks carry only a single pose.
pub(super) fn portraits(
    root: &AssetRoot,
    species: &str,
    shiny: bool,
    side: super::super::PokemonSpriteSide,
) -> anyhow::Result<Vec<RgbaImage>> {
    use super::super::{
        copy_pokemon_frame_rgba, load_pokemon_palette, normalize_pokemon_asset_id,
        pokemon_asset_path,
    };
    let id = normalize_pokemon_asset_id(species);
    let source = crate::open_runtime_image(&pokemon_asset_path(root, &id, side, "png"))?.to_rgba8();
    let w = source.width();
    let h = w.min(source.height());
    anyhow::ensure!(h > 0 && w <= 96, "Invalid portrait for {id}");
    let normal = load_pokemon_palette(root, &id, side, false)?;
    let colors = if shiny {
        load_pokemon_palette(root, &id, side, true)?
    } else {
        normal
    };
    Ok((0..(source.height() / h).min(2))
        .map(|i| {
            let mut frame = RgbaImage::new(w, h);
            copy_pokemon_frame_rgba(
                &source,
                &id,
                side,
                (i * h) as usize,
                &normal,
                &colors,
                frame.as_mut(),
            );
            frame
        })
        .collect())
}

impl Art {
    pub(super) fn load(&mut self, root: &AssetRoot, species: &str, shiny: bool) {
        let key = (species.to_owned(), shiny);
        if !self.banks.contains_key(&key)
            && let Some(sheet) = pokemon_overworld_art::walker(root, species, shiny)
        {
            if let Ok(frames) =
                portraits(root, species, shiny, super::super::PokemonSpriteSide::Front)
            {
                self.portraits.insert(key.clone(), frames);
            }
            self.banks.insert(key, sheet);
        }
    }

    pub(super) fn load_mon(&mut self, root: &AssetRoot, mon: &Pokemon) {
        if !mon.is_egg {
            self.load(root, &mon.species.id, visible_pokemon_is_shiny(mon));
        }
    }

    pub(super) fn get(&self, species: &str, shiny: bool) -> Option<&RgbaImage> {
        self.banks.get(&(species.to_owned(), shiny))
    }

    pub(super) fn partner(&self, mon: &Pokemon) -> Option<&RgbaImage> {
        self.get(&mon.species.id, visible_pokemon_is_shiny(mon))
    }

    pub(super) fn portrait(&self, species: &str, shiny: bool, step: i32) -> Option<&RgbaImage> {
        let frames = self.portraits.get(&(species.to_owned(), shiny))?;
        frames.get(usize::from(frames.len() > 1 && step.rem_euclid(4) == 1))
    }
}

pub(super) struct Canvas(pub(super) Screen);

impl Canvas {
    pub(super) fn new(paint: bool) -> Self {
        let mut canvas = Self(Screen::new(paint));
        canvas.rect(0, 0, 160, 144, NIGHT);
        canvas
    }

    pub(super) fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Ink) {
        let left = x.max(0);
        let top = y.max(0);
        let right = (x + w).min(160);
        let bottom = (y + h).min(144);
        if left < right && top < bottom {
            self.0.rect(
                left as usize,
                top as usize,
                (right - left) as usize,
                (bottom - top) as usize,
                ink,
            );
        }
    }

    pub(super) fn dot(&mut self, x: i32, y: i32, ink: Ink) {
        self.rect(x, y, 1, 1, ink);
    }

    pub(super) fn line(&mut self, x: i32, y: i32, u: i32, v: i32, ink: Ink) {
        let len = (u - x).abs().max((v - y).abs()).max(1);
        for i in 0..=len {
            self.dot(x + (u - x) * i / len, y + (v - y) * i / len, ink);
        }
    }

    pub(super) fn oval(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Ink) {
        for j in -h..=h {
            let mut r = w;
            while r > 0 && r * r * h * h + j * j * w * w > w * w * h * h {
                r -= 1;
            }
            self.rect(x - r, y + j, 2 * r + 1, 1, ink);
        }
    }

    pub(super) fn gradient(&mut self, y: i32, h: i32, top: Ink, bottom: Ink) {
        for i in 0..h {
            self.rect(0, y + i, 160, 1, mix(top, bottom, i, h));
        }
    }

    pub(super) fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, edge: Ink, fill: Ink) {
        self.rect(x + 2, y, w - 4, h, edge);
        self.rect(x, y + 2, w, h - 4, edge);
        self.rect(x + 2, y + 1, w - 4, h - 2, fill);
        self.rect(x + 1, y + 2, w - 2, h - 4, fill);
    }

    pub(super) fn text(&mut self, x: i32, y: i32, s: &str, ink: Ink) {
        let line = s.to_uppercase();
        if self.0.pixels.is_empty() {
            self.0.labels.push(line);
            return;
        }
        for (i, c) in line.chars().enumerate() {
            for (j, row) in letter(c).into_iter().enumerate() {
                for k in 0..5 {
                    if row & (16 >> k) != 0 {
                        self.dot(x + i as i32 * 6 + k, y + j as i32, ink);
                    }
                }
            }
        }
    }

    pub(super) fn middle(&mut self, x: i32, y: i32, s: &str, ink: Ink) {
        self.text(x - 3 * s.chars().count() as i32, y, s, ink);
    }

    pub(super) fn center(&mut self, y: i32, s: &str, ink: Ink) {
        if self.0.pixels.is_empty() || s.chars().count() <= 26 {
            self.middle(80, y, s, ink);
            return;
        }
        // Preserve the complete label for assistive clients. Fit variable
        // nicknames and totals inside the glass without slicing a glyph.
        let compact = s.split_whitespace().collect::<Vec<_>>().join(" ");
        self.middle(80, y, &fit(&compact, 26), ink);
    }

    pub(super) fn header(&mut self, title: &str, status: &str) {
        self.rect(0, 0, 160, 14, NIGHT);
        self.rect(0, 13, 160, 1, SEA);
        let n = status.chars().count();
        if self.0.pixels.is_empty() || title.chars().count() + n <= 25 {
            self.text(5, 3, title, GOLD);
            self.text(156 - 6 * n as i32, 3, status, MINT);
        } else {
            let width = n.min(24 - title.chars().count().min(10));
            self.text(5, 3, &fit(title, 24 - width), GOLD);
            self.text(156 - 6 * width as i32, 3, &fit(status, width), MINT);
        }
    }

    pub(super) fn footer(&mut self, text: &str) {
        self.rect(0, 131, 160, 13, NIGHT);
        self.rect(0, 130, 160, 1, SEA);
        self.center(134, text, PAPER);
    }

    pub(super) fn star(&mut self, x: i32, y: i32, r: i32, ink: Ink) {
        for i in -r..=r {
            let span = (r - i.abs()) * (r - i.abs()) / r.max(1);
            self.rect(x - span, y + i, span * 2 + 1, 1, ink);
        }
    }

    pub(super) fn meter(&mut self, x: i32, y: i32, w: i32, n: i32, max: i32, ink: Ink) {
        self.rect(x, y, w, 5, NIGHT);
        self.rect(x + 1, y + 1, w - 2, 3, SEA);
        self.rect(x + 1, y + 1, (w - 2) * n.clamp(0, max) / max.max(1), 3, ink);
    }

    /// Fit a full-resolution frame inside the viewfinder's square. Sampling
    /// from pixel centers keeps the eyes level even at fractional zoom.
    pub(super) fn portrait(&mut self, frame: &RgbaImage, x: i32, y: i32, size: i32) {
        if self.0.pixels.is_empty() {
            return;
        }
        let side = frame.width().max(frame.height()) as i32;
        for j in 0..size {
            for i in 0..size {
                let u = (2 * i + 1) * side / (2 * size) - (side - frame.width() as i32) / 2;
                let v = (2 * j + 1) * side / (2 * size) - (side - frame.height() as i32) / 2;
                if let Some(p) = frame.get_pixel_checked(u as u32, v as u32) {
                    let [r, g, b, a] = p.0;
                    if a > 0 {
                        self.dot(x + i - size / 2, y + j - size, [r, g, b]);
                    }
                }
            }
        }
    }

    /// An anchor is the center of the feet, so body sizes never affect aim.
    pub(super) fn walker(
        &mut self,
        sheet: Option<&RgbaImage>,
        x: i32,
        y: i32,
        scale: i32,
        facing: u8,
        step: i32,
    ) {
        let Some(sheet) = sheet else {
            self.oval(x, y - 6 * scale, 5 * scale, 6 * scale, NIGHT);
            self.oval(x, y - 6 * scale, 4 * scale, 5 * scale, PAPER);
            self.oval(x - scale, y - 4 * scale, scale, scale, MINT);
            self.oval(x + scale, y - 8 * scale, scale, scale, SEA);
            return;
        };
        if self.0.pixels.is_empty() {
            return;
        }
        let pose = crystal_assets::minnesota_small_sprite::FieldPose::cycle(step);
        let frame = pose.frame(usize::from(facing.min(2))) as u32;
        let row = if (frame + 1) * 16 <= sheet.height() { frame } else { 0 };
        for j in 0..16 {
            for i in 0..16 {
                let sx = if facing == 3 { 15 - i } else { i };
                let [r, g, b, a] = sheet.get_pixel(sx as u32, row * 16 + j as u32).0;
                if a > 0 {
                    self.rect(
                        x + (i - 8) * scale,
                        y + (j - 16) * scale,
                        scale,
                        scale,
                        [r, g, b],
                    );
                }
            }
        }
    }
}

fn fit(s: &str, width: usize) -> String {
    if s.chars().count() <= width {
        return s.to_owned();
    }
    s.chars()
        .take(width.saturating_sub(1))
        .chain(['…'])
        .collect()
}
