//! Collect positions while the actual facades are painted. The animation
//! layer borrows their final silhouettes through a retained, immutable mask.

use std::sync::Arc;

use super::super::{ResolvedRenderSource, tileset_collision_tokens};
use super::super::field_life::street::{Counter, Street};
use super::plots::Kind;
use super::{CLASSIC_SCROLL_HALO_TILES, CLASSIC_SCROLL_TILES_X, CLASSIC_SCROLL_TILES_Y, Cache};

#[derive(Default)]
pub(super) struct Fixtures {
    pub(super) pavement: Vec<super::shadows::Patch>,
    pub(super) carrier_water: Vec<u64>,
    pub(super) silhouette: Vec<bool>,
    pub(super) eave: Option<i32>,
    pub(super) chimneys: Vec<[i32; 2]>,
    pub(super) signs: Vec<[i32; 2]>,
    pub(super) rotor: Vec<Vec<(u16, [u8; 3])>>,
    windows: Vec<Pane>,
}

struct Pane {
    x: i32,
    y: i32,
    width: i32,
    rows: Vec<u32>,
}

impl Fixtures {
    // Only a ground-floor bay throws a visible patch of light on the walk.
    pub(super) fn low_windows(&self, height: i32) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.windows.iter().filter_map(move |p| {
            let sill = p.y + p.rows.len() as i32;
            (height - sill <= 21).then_some((p.x + p.width / 2, p.width))
        })
    }

    pub(super) fn pane(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.windows.push(Pane {
            x,
            y,
            width: w.min(32),
            rows: vec![0; h as usize],
        });
    }

    // Clip to glass left visible after the shutters, curtains, flower boxes,
    // and projecting signs have all been drawn. Keep the window bars in front.
    pub(super) fn mask_glass(&mut self, width: i32, pixels: &[u32], lit: u32) {
        self.windows.retain_mut(|pane| {
            let mut count = 0;
            for (row, bits) in pane.rows.iter_mut().enumerate() {
                let y = pane.y + row as i32;
                for col in 0..pane.width {
                    let x = pane.x + col;
                    if (0..width).contains(&x)
                        && pixels
                            .get((y * width + x) as usize)
                            .is_some_and(|v| v & lit != 0)
                    {
                        *bits |= 1 << col;
                        count += 1;
                    }
                }
            }
            count >= 12
        });
    }
}

struct Site {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    door: i32,
    double: bool,
    counter: Option<Counter>,
    phase: usize,
    color: u32,
    fixtures: Arc<Fixtures>,
}

#[derive(Default)]
pub(in crate::bevy_shell) struct Nightlife {
    sites: Vec<Site>,
    gutters: Vec<[i32; 2]>,
    grain: Vec<[i32; 2]>,
    night: bool,
}

// Only actual tall-grass cells carry grain. Rebuild on a map change, so a
// replacement field or a path through the crop always has the correct edge.
pub(super) fn prairie_fields(source: &ResolvedRenderSource<'_>) -> Vec<[i32; 2]> {
    if !matches!(
        (
            source.map.map_name.as_str(),
            source.tileset.tileset_id.as_str()
        ),
        ("MnR02C00R00", "mn_prairie_kanto")
            | (
                "MnR16C00R00" | "MnR16C01R00" | "MnFieldMargin",
                "mn_prairie_headwaters"
            )
    ) {
        return Vec::new();
    }
    let stride = usize::from(source.map.attributes.width);
    let mut anchors = Vec::new();
    if stride == 0 {
        return anchors;
    }
    for (i, &block) in source.map.blocks.iter().enumerate() {
        let Some(cells) = tileset_collision_tokens(source.tileset, block) else {
            continue;
        };
        for (q, cell) in cells.iter().enumerate() {
            if cell == "TALL_GRASS" {
                anchors.push([
                    ((i % stride) * 32 + q % 2 * 16) as i32,
                    ((i / stride) * 32 + q / 2 * 16) as i32,
                ]);
            }
        }
    }
    anchors
}

impl Cache {
    pub(in crate::bevy_shell) fn nightlife(&self, night: bool) -> Nightlife {
        let mut scene = Nightlife::default();
        let Some((x, y)) = self.origin else {
            return scene;
        };
        let left = (i32::from(x) - i32::from(CLASSIC_SCROLL_HALO_TILES)) * 8;
        let top = (i32::from(y) - i32::from(CLASSIC_SCROLL_HALO_TILES)) * 8;
        scene.night = night;
        scene
            .grain
            .extend(self.fields.iter().copied().filter(|&[x, y]| {
                x + 16 >= left
                    && y + 16 >= top
                    && x < left + i32::from(CLASSIC_SCROLL_TILES_X) * 8
                    && y < top + i32::from(CLASSIC_SCROLL_TILES_Y) * 8
            }));
        for building in &self.buildings {
            let Some(f) = &building.fixtures else {
                continue;
            };
            let p = building.plot;
            let (x, y) = (p.x * 8, p.y * 8 - p.crop);
            let w = p.width * 8;
            if building.source != 0
                || p.crop != 0
                || x + w + 24 < left
                || y + p.full_height < top
                || x > left + i32::from(CLASSIC_SCROLL_TILES_X) * 8
                || y - 36 > top + i32::from(CLASSIC_SCROLL_TILES_Y) * 8
            {
                continue;
            }
            if let Some(eave) = f.eave {
                scene
                    .gutters
                    .extend([[x + 2, y + eave], [x + w - 3, y + eave]]);
            }
            let counter = match p.kind {
                Kind::Market => Some(Counter::Market),
                Kind::Shop => Some(Counter::Supply),
                Kind::Bakery | Kind::Inn => Some(Counter::Kitchen),
                Kind::Glasshouse => Some(Counter::Garden),
                Kind::Arena | Kind::Civic | Kind::Hall => Some(Counter::Stage),
                Kind::Books => Some(Counter::Library),
                Kind::Harbor => Some(Counter::Landing),
                Kind::Station => Some(Counter::Station),
                Kind::Clinic => Some(Counter::Clinic),
                _ => None,
            };
            if counter.is_none() && f.rotor.is_empty()
                && f.chimneys.is_empty()
                && (!night || f.windows.is_empty() && f.signs.is_empty())
            {
                continue;
            }
            let color = match p.kind {
                Kind::Clinic | Kind::Bakery => 0xff8272,
                Kind::Shop | Kind::Market | Kind::Harbor => 0x7fffea,
                _ => 0xffcf61,
            };
            scene.sites.push(Site {
                left: x,
                top: y,
                width: w,
                height: p.full_height,
                door: p.door,
                double: p.double,
                counter,
                phase: p.seed % 191 + (x + y) as usize,
                color,
                fixtures: Arc::clone(f),
            });
        }
        scene
    }
}

impl Nightlife {
    pub(in crate::bevy_shell) fn active(&self) -> bool {
        !self.sites.is_empty() || !self.grain.is_empty()
    }

    pub(in crate::bevy_shell) fn gutters(&self) -> impl Iterator<Item = [i32; 2]> + '_ {
        self.gutters.iter().copied()
    }

    pub(in crate::bevy_shell) fn paint(
        &self,
        street: Option<Street>,
        tick: usize,
        mut put: impl FnMut(i32, i32, u32, u8),
    ) {
        let [stem, gold, tip] = if self.night {
            [0x655079, 0xc18561, 0xe9c794]
        } else {
            [0xb27437, 0xeeb945, 0xffefaa]
        };
        for &[x, y] in &self.grain {
            // Stalks bend in successive rows. The stems stay rooted inside
            // the grass mask while the heads tilt toward the field edge.
            for (dx, base) in [(4, 10), (10, 14)] {
                let wave = (tick % 24) as i32 - (x + dx) / 7 + (y + base) / 12;
                let lean = [0, 1, 2, 3, 3, 2, 1, 0, 0, -1, -1, 0][wave.rem_euclid(24) as usize / 2];
                let foot = y + base;
                for h in 0..8 {
                    let u = x + dx + lean * h * h / 49;
                    put(u, foot - h, if h < 4 { stem } else { gold }, 211);
                    if h > 3 {
                        put(u + 2 * (h % 2) - 1, foot - h, tip, 225);
                    }
                }
            }
        }
        for site in &self.sites {
            let f = &site.fixtures;
            let time = tick + site.phase;
            let mut pixel = |x, y, ink, alpha| put(site.left + x, site.top + y, ink, alpha);
            if !f.rotor.is_empty() {
                let phase = (tick + tick / 3) % (f.rotor.len() + 1);
                if phase != 0 {
                    for &(i, [r, g, b]) in &f.rotor[phase - 1] {
                        let i = i32::from(i);
                        pixel(
                            i % site.width,
                            i / site.width,
                            u32::from_be_bytes([0, r, g, b]),
                            255,
                        );
                    }
                }
            }
            for (i, &[x, y]) in f.chimneys.iter().enumerate() {
                smoke(x, y, time + i * 13, self.night, &mut pixel);
            }
            for &[x, y] in &f.signs {
                // A warm rim and traveling glint leave the service symbol readable.
                let phase = (time % 48) as i32;
                let light = (24 - phase).abs();
                for dy in -11i32..=11 {
                    for dx in -11i32..=11 {
                        let d = dx * dx + dy * dy;
                        if d < 144 {
                            pixel(
                                x + dx,
                                y + dy,
                                site.color,
                                ((144 - d) * (12 + light) / 100) as u8,
                            );
                        }
                    }
                }
                if phase < 8 {
                    let radius = 1 + phase.min(7 - phase);
                    for j in -radius..=radius {
                        let alpha = (212 - j.abs() * 42) as u8;
                        pixel(x + 6 + j, y - 5, 0xfffbe1, alpha);
                        pixel(x + 6, y - 5 + j, 0xfffbe1, alpha);
                    }
                }
            }
            if self.night && !f.windows.is_empty() {
                for (i, pane) in f.windows.iter().enumerate() {
                    pane.lamplight(time + i * 19, &mut pixel);
                }
                let pane = &f.windows[(time / 69) % f.windows.len()];
                if pane.width >= 7 && pane.rows.len() >= 7 {
                    pane.visitor(time, &mut pixel);
                }
            }
            if let (Some(counter), Some(shift)) = (site.counter, street) {
                counter.draw(shift, [site.width, site.height, site.door], site.double, time, &mut pixel);
            }
        }
    }
}

// A narrow warm column rolls into a silver curl, unravels and blows away.
// The youngest puff stays attached to the flue as the preceding one lifts.
fn smoke(
    x: i32,
    y: i32,
    time: usize,
    night: bool,
    put: &mut impl FnMut(i32, i32, u32, u8),
) {
    const WISPS: [&[&str]; 5] = [
        &[".++.", "+##+", ".##+", ".o#.", ".+o.", ".o+."],
        &["..++.", ".+##+", "+###o", "+#oo.", ".o#+.", "..o+.", "..o.."],
        &["..++...", ".+###+.", "+###o#+", "+#oo.o+", ".oo+oo.", "..o##+.", "...oo.."],
        &[
            "....+++..", "..++###+.", ".+##oo##+", "+##o..o#+", "+#o..o#o.",
            ".o#ooo...", "..o##++..", "....oo...",
        ],
        &[
            "....+++....", "...+##+++..", "..+#oo.##+.", ".+#o...o#+.", ".+o..o.oo..",
            ".oo...o....", "..o##++..+.", "....oo+....", "..........o",
        ],
    ];
    for delay in [24, 18, 12, 6, 0] {
        let age = (time + delay) % 30;
        let puff = WISPS[age / 6];
        let t = age as i32;
        let wind = [0, 1, 1, 2, 1, 0, -1, -1, 0, 1][age / 3];
        let left = x + t * t / 49 + wind - puff[0].len() as i32 / 2;
        let top = y - t - 3 - puff.len() as i32 / 2;
        let fade = (30 - t).min(22);
        for (j, row) in puff.iter().enumerate() {
            for (i, mark) in row.bytes().enumerate() {
                let (ink, alpha) = match mark {
                    b'+' => (0xeff7ff, 6),
                    b'#' => (0xcbd6eb, 7),
                    b'o' if night && age < 8 => (0xffc789, 5),
                    b'o' => (0xa090be, 4),
                    _ => continue,
                };
                put(left + i as i32, top + j as i32, ink, (fade * alpha) as u8);
            }
        }
    }
}

impl Pane {
    fn lamplight(&self, time: usize, put: &mut impl FnMut(i32, i32, u32, u8)) {
        // Diffuse changes in the lower corners keep reflected light on the
        // sill separate from the cooler, steady top pane.
        let beat = (time % 58) as i32;
        let glow = (beat - 29).abs() * 2;
        let center = self.width / 3 + (self.x & 1) * self.width / 3;
        for (j, &bits) in self.rows.iter().enumerate() {
            let dy = (j as i32 - self.rows.len() as i32 * 2 / 3).abs();
            for x in 0..self.width {
                let distance = (x - center).abs() + dy;
                if bits & (1 << x) != 0 && distance < 8 {
                    let alpha = (8 - distance) * (glow + 14) / 8;
                    put(self.x + x, self.y + j as i32, 0xffefae, alpha as u8);
                }
            }
        }
    }

    fn visitor(&self, time: usize, put: &mut impl FnMut(i32, i32, u32, u8)) {
        let age = (time % 69) as i32;
        if age > 29 {
            return;
        }
        // A head, shoulders and torso pass behind one bay, pausing to look out.
        let walk = age.min(11) + (age - 18).max(0);
        let center = (self.width + 8) * walk / 22 - 4;
        let center = if time / 69 % 2 == 0 {
            center
        } else {
            self.width - center
        };
        let height = self.rows.len() as i32;
        let top = (height - 10).max(0) + (walk / 3) % 2;
        for (j, &bits) in self.rows.iter().enumerate() {
            let r = match j as i32 - top {
                ..=-1 => continue,
                0 | 3 => 1,
                1 | 2 => 2,
                4 => 0,
                5 => 2,
                _ => 3,
            };
            for x in (center - r).max(0)..=(center + r).min(self.width - 1) {
                if bits & (1 << x) != 0 {
                    put(self.x + x, self.y + j as i32, 0x3b2542, 188);
                }
            }
        }
    }
}
