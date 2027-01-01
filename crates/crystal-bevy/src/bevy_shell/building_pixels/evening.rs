//! Light is attached to the same authenticated storefronts as the brickwork.
//! Lanterns stand inside the plot, with their spill on the lane below.
use super::plots::{Kind, Plot};
use super::{
    CLASSIC_SCROLL_HALO_TILES, CLASSIC_SCROLL_TILES_X, CLASSIC_SCROLL_TILES_Y, Cache,
    ResolvedRenderSource,
};

const WIDTH: i32 = CLASSIC_SCROLL_TILES_X as i32 * 8;
const HEIGHT: i32 = CLASSIC_SCROLL_TILES_Y as i32 * 8;
type Color = [u8; 3];
const GOLD: Color = [255, 191, 83];
const WARM: Color = [255, 217, 142];
const MINT: Color = [94, 255, 218];
const ROSE: Color = [255, 112, 99];

struct Street<'a>(&'a mut [u8]);

impl Street<'_> {
    fn light(&mut self, x: i32, y: i32, color: Color, weight: i32) {
        if !(0..WIDTH).contains(&x) || !(0..HEIGHT).contains(&y) {
            return;
        }
        let at = ((y * WIDTH + x) * 4) as usize;
        for (c, lamp) in self.0[at..at + 3].iter_mut().zip(color) {
            let lit = i32::from(*c) + (i32::from(lamp) - i32::from(*c)) * weight / 256;
            *c = lit as u8;
        }
    }

    // Stepped ellipses with a dithered penumbra keep paving and snow visible.
    fn pool(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color, strength: i32) {
        let radius = w * w * h * h;
        for dy in -h..=h {
            for dx in -w..=w {
                let d = (dx * h).pow(2) + (dy * w).pow(2);
                if d < radius {
                    let edge = 16 * ((dx ^ dy) & 1);
                    let amount = ((radius - d) * strength / radius + edge) / 16 * 16;
                    self.light(x + dx, y + dy, color, amount);
                }
            }
        }
    }

    fn lantern(&mut self, x: i32, foot: i32, accent: Color) {
        const LAMP: [&str; 18] = [
            "...o...", "..o+o..", ".ooooo.", "oo+++oo", ".o###o.", ".o###o.", ".o+#+o.", "..ooo..",
            ".oo+oo.", "..ooo..", "..o|o..", "..o|o..", "..o|o..", "..o|o..", "..o|o..", ".oo|oo.",
            ".o|||o.", "ooooooo",
        ];
        self.pool(x, foot + 3, 17, 8, accent, 90);
        self.pool(x, foot - 12, 12, 12, accent, 110);
        for (row, line) in LAMP.iter().enumerate() {
            for (col, mark) in line.bytes().enumerate() {
                let ink = match mark {
                    b'o' => [20, 26, 52],
                    b'|' => [131, 115, 92],
                    b'+' => accent,
                    b'#' => [255, 251, 208],
                    _ => continue,
                };
                self.light(x + col as i32 - 3, foot + row as i32 - 17, ink, 256);
            }
        }
    }

    fn plot(&mut self, plot: Plot, left: i32, top: i32) -> Option<[i32; 2]> {
        let w = plot.width * 8;
        let bottom = top + plot.height * 8;
        if plot.kind == Kind::Beacon {
            // The two halves of Split Rock share one optical centre.
            let lens = [left + w / 2, top - plot.crop + 35];
            if plot.crop == 0
                && (-124..WIDTH + 124).contains(&lens[0])
                && (-50..HEIGHT + 50).contains(&lens[1])
            {
                self.pool(lens[0], lens[1], 24, 16, WARM, 74);
                return Some(lens);
            }
            return None;
        }
        if bottom < -15 || top > HEIGHT + 16 || left + w < -24 || left > WIDTH + 24 {
            return None;
        }
        match plot.kind {
            Kind::Hospital => {
                let entrance = left + plot.door;
                self.pool(entrance, bottom + 1, 16, 7, WARM, 92);
                self.pool(entrance, bottom - 25, 22, 9, ROSE, 60);
                self.pool(entrance, top + 25, 19, 17, ROSE, 55);
            }
            Kind::OreCarrier => {
                self.pool(left + plot.door, bottom, 19, 10, WARM, 92);
                for x in [26, 89, 394, 433] {
                    self.pool(left + x, bottom - 6, 11, 5, GOLD, 46);
                }
            }
            Kind::Manor => {
                self.pool(left + plot.door, bottom - 12, 21, 16, MINT, 66);
                self.pool(left + plot.door, bottom + 1, 14, 7, MINT, 48);
            }
            Kind::LiftBridge => {
                for (x, ink) in [(left + 10, ROSE), (left + w - 11, MINT)] {
                    self.pool(x, top + 7, 13, 10, ink, 112);
                    self.pool(x, bottom - 2, 9, 6, ink, 64);
                }
            }
            Kind::GiantWheel => {
                self.pool(left + w / 2, bottom - 8, 27, 17, ROSE, 56);
                self.pool(left + w / 2, top + 21, 21, 15, GOLD, 48);
            }
            Kind::Headframe => self.pool(left + w / 2, top + 7, 11, 9, ROSE, 80),
            Kind::Stall | Kind::Pavilion => {
                for (i, x) in (left + 8..left + w).step_by(16).enumerate() {
                    let ink = [GOLD, ROSE, MINT][i % 3];
                    self.pool(x, bottom - 6, 9, 5, ink, 96);
                    self.pool(x, bottom + 1, 12, 6, ink, 55);
                }
            }
            _ if plot.door >= 0 && plot.height * 8 + plot.crop == plot.full_height => {
                let entrance = left + plot.door;
                let accent = match plot.kind {
                    Kind::Shop | Kind::Market | Kind::Harbor => MINT,
                    Kind::Clinic | Kind::Bakery => ROSE,
                    _ => GOLD,
                };
                self.pool(
                    entrance,
                    bottom + 2,
                    if plot.double { 19 } else { 12 },
                    7,
                    WARM,
                    84,
                );
                if matches!(
                    plot.kind,
                    Kind::House | Kind::Lodge | Kind::Barn | Kind::Glasshouse
                ) {
                    self.pool(entrance, bottom - 11, 11, 10, WARM, 55);
                } else {
                    let post = if plot.door >= w / 2 {
                        left + 5
                    } else {
                        left + w - 6
                    };
                    self.lantern(post, bottom - 2, accent);
                    self.pool(entrance, bottom - 18, 17, 8, accent, 68);
                    if plot.double && w >= 64 {
                        self.lantern(2 * left + w - 1 - post, bottom - 2, accent);
                    }
                }
            }
            _ => {}
        }
        None
    }
}

impl Cache {
    pub(in crate::bevy_shell) fn evening(
        &self,
        sources: &[ResolvedRenderSource<'_>],
        data: &mut [u8],
    ) -> Option<[i32; 2]> {
        let (x, y) = self.origin?;
        let west = i32::from(x) - i32::from(CLASSIC_SCROLL_HALO_TILES);
        let north = i32::from(y) - i32::from(CLASSIC_SCROLL_HALO_TILES);
        self.pavement(sources, west, north, data);
        let mut street = Street(data);
        let mut beam = None;
        for (id, p) in self.buildings.iter().map(|b| (b.source, b.plot)) {
            let source = &sources[id];
            if matches!(source.art_key.time_of_day.as_str(), "nite" | "night") {
                let x = (source.origin_x + p.x - west) * 8;
                let y = (source.origin_y + p.y - north) * 8;
                beam = street.plot(p, x, y).or(beam);
            }
        }
        beam
    }
}
