//! Masonry, timber bays and storefronts. Leave a full walking square for the
//! actual warp, including both sides of the League entrance.

mod doors;

use super::{BEAM, BRASS, GOLD, ICE, Kind, LIGHT, LINE, LIT, PINE, SNOW, STONE, Sprite};

impl Sprite {
    pub(super) fn front(&mut self, top: i32) {
        self.fixtures.eave = Some(top + 3);
        self.depth = super::WALL;
        let w = self.w;
        let h = self.h;
        let wall = self.wall;
        let logs = self.kind == Kind::Lodge;
        let brick = wall == super::BRICK || h >= 96 && !logs;
        let compact = h <= 32;
        self.rect(2, top, w - 4, h - top - 1, LINE);
        self.rect(3, top, w - 6, h - top - 4, wall[3]);
        for y in (top..h - 5).step_by(4) {
            self.rect(3, y, w - 6, 1, wall[2]);
            if logs {
                self.courses(3, y, w - 6, &[wall[1], wall[2], wall[3], wall[2]]);
                for x in (7..w - 6).step_by(13) {
                    let start = x + (y + x) % 5;
                    self.rect(start, y + 2, 4, 1, wall[4]);
                    self.dot(start + 1, y + 3, wall[0]);
                }
            } else if brick {
                let shift = (y / 4 % 2) * 5;
                for x in (4 + shift..w - 5).step_by(10) {
                    self.rect(x, y, 1, 4, wall[2]);
                    if (x / 5 + y / 4) % 4 == 0 {
                        self.rect(x + 1, y + 1, 3.min(w - 5 - x), 1, wall[4]);
                    }
                }
            } else {
                self.rect(4, y + 1, (w / 5).min(20), 1, wall[4]);
            }
        }
        self.courses(3, h - 5, w - 6, &[STONE[0], STONE[3], STONE[2], STONE[1]]);
        for x in (7..w - 4).step_by(9) {
            self.rect(x, h - 4, 1, 2, STONE[1]);
        }
        for x in [3, w - 7] {
            self.pier(x, top, h - top - 2);
        }
        // A shadow under the overhang, deeper on the down-sun return.
        self.rect(7, top, w - 14, 5, wall[1]);
        self.rect(w - 9, top, 2, h - top - 5, wall[1]);
        if logs {
            for x in [2, w - 8] {
                for y in (top + 3..h - 6).step_by(5) {
                    self.rect(x, y, 6, 5, LINE);
                    self.courses(x + 1, y + 1, 4, &[wall[4], wall[3], wall[2]]);
                    self.dot(x + 3, y + 2, wall[1]);
                }
            }
        }
        // A separate cornice at every floor breaks up the big downtown blocks.
        let ground = if compact { top } else { (h - 29).max(top) };
        let levels = ((ground - top + 8) / 23).max(0);
        for i in 0..levels {
            let y = top + (ground - top) * i / levels;
            let bottom = top + (ground - top) * (i + 1) / levels;
            let height = (bottom - y - 9).min(18);
            self.bays(8, w - 8, (y + bottom - height) / 2, height, false);
            self.courses(
                3,
                bottom - 2,
                w - 6,
                &[BEAM, STONE[4], STONE[2], STONE[1], wall[1]],
            );
        }
        if levels > 0 {
            self.upper_floors(top, ground);
        }
        let offset = if self.double { 20 } else { 11 };
        let y = if compact { h - 14 } else { ground + 7 };
        let height = (h - y - 8).clamp(7, 15);
        if self.door < 0 {
            self.bays(7, w - 7, y, height, true);
        } else {
            self.bays(7, self.door - offset, y, height, true);
            self.bays(self.door + offset, w - 7, y, height, true);
        }
        if !compact {
            self.rect(6, top + 1, w - 12, 2, wall[1]);
            for x in (7..w - 7).step_by(8) {
                self.rect(x, top, 2, 5, BEAM);
                self.rect(x, top, 1, 4, wall[2]);
            }
        }
        self.depth = super::EAVE;
    }

    fn upper_floors(&mut self, top: i32, ground: i32) {
        let w = self.w;
        let p = self.roof;
        let veranda = matches!(
            self.kind,
            Kind::Inn | Kind::Harbor | Kind::Lodge | Kind::Mothlight
        );
        if veranda {
            let y = ground - 7;
            self.courses(3, y + 3, w - 6, &[BEAM, p[2], BRASS, LINE, BEAM]);
            for x in (5..w - 4).step_by(4) {
                self.rect(x, y - 4, 2, 7, BEAM);
                self.rect(x, y - 4, 1, 7, super::CEDAR[3]);
            }
            self.courses(3, y - 5, w - 6, &[LINE, LIGHT, BEAM]);
        }
        if matches!(
            self.kind,
            Kind::Civic | Kind::Mothlight | Kind::Arena | Kind::Station
        ) {
            let x = if self.kind == Kind::Civic {
                w / 2
            } else {
                self.door
            };
            let beam = if self.kind == Kind::Mothlight {
                super::CEDAR
            } else {
                STONE
            };
            self.rect(x - 17, top, 35, ground - top, beam[0]);
            self.rect(x - 16, top, 33, ground - top, beam[2]);
            for dx in [-16, 10] {
                for (i, shade) in [1, 4, 3, 3, 2, 1, 0].into_iter().enumerate() {
                    self.rect(x + dx + i as i32, top, 1, ground - top, beam[shade]);
                }
                self.courses(
                    x + dx - 1,
                    top + 3,
                    9,
                    &[beam[0], beam[4], beam[2], beam[1]],
                );
            }
            let slots = ((ground - top) / 24).max(1);
            for i in 0..slots {
                let y = top + (ground - top) * i / slots;
                let height = (ground - top) / slots;
                self.window(x - 7, y + 8, 15, height - 11, false);
                self.courses(x - 10, y + height - 2, 21, &[beam[4], beam[1], beam[0]]);
            }
            self.courses(
                x - 19,
                ground - 3,
                39,
                &[LINE, beam[4], beam[3], beam[1], LINE],
            );
        }
    }

    fn arcade(&mut self) {
        let p = self.roof;
        let y = self.h - 27;
        let canvas = matches!(self.kind, Kind::Fair) || self.seed.is_multiple_of(2);
        self.rect(2, y, self.w - 4, 8, LINE);
        for x in 3..self.w - 3 {
            let d = (x - self.door).abs();
            if !canvas && d <= 12 {
                let top = y - 2 + d / 4;
                self.rect(x, top, 1, y + 8 - top, LINE);
                self.courses(x, top + 1, 1, &[LIGHT, BRASS, p[2], p[1]]);
                self.dot(x, y + 6, if d % 3 == 0 { GOLD | LIT } else { p[3] });
                continue;
            }
            let trim = if (x - 3) / 5 % 2 == 0 {
                p
            } else {
                super::IVORY
            };
            self.rect(x, y + 1, 1, 4, trim[3]);
            self.dot(x, y + 1, trim[4]);
            self.dot(x, y + 4, trim[2]);
            let edge = [0, 1, 2, 1, 0][((x - 3) % 5) as usize];
            self.rect(x, y + 5, 1, 1 + edge, trim[2]);
            self.dot(x, y + 6 + edge, LINE);
        }
        if self.snow {
            self.courses(4, y, self.w - 8, &[SNOW, ICE]);
        }
    }

    fn pier(&mut self, x: i32, y: i32, h: i32) {
        let stone = self.wall == STONE || self.h >= 96;
        let p = if stone { STONE } else { super::CEDAR };
        for (dx, color) in [p[0], p[3], p[2], p[1]].into_iter().enumerate() {
            self.rect(x + dx as i32, y, 1, h, color);
        }
        if h > 20 {
            self.courses(x, y + h - 6, 4, &[p[0], p[4], p[2], p[1], p[1], p[0]]);
        }
    }

    fn bays(&mut self, left: i32, right: i32, y: i32, height: i32, ground: bool) {
        let span = right - left;
        if span < 6 || height < 5 {
            return;
        }
        let grand = matches!(
            self.kind,
            Kind::Civic | Kind::Station | Kind::Mothlight | Kind::Books
        );
        let step = if grand {
            26
        } else if ground {
            20
        } else {
            22
        };
        let n = ((span + step / 3) / step).max(1);
        for i in 0..n {
            let x0 = left + span * i / n;
            let x1 = left + span * (i + 1) / n;
            let width =
                (x1 - x0 - if ground { 3 } else { 8 }).clamp(5, if ground { 17 } else { 12 });
            let x = (x0 + x1 - width) / 2;
            let flower = matches!(
                self.kind,
                Kind::House | Kind::Inn | Kind::Mothlight | Kind::Clinic
            ) && ground
                && self.h > 32
                && !self.snow
                && (i == 0 || i % 3 == 1);
            self.window(x, y, width, height, flower);
            if ground && height >= 7 {
                self.display(x, y + height - 1, width);
            }
            if !ground && width >= 9 {
                if grand {
                    for dx in [x - 2, x + width] {
                        self.rect(dx, y - 1, 2, 3, self.wall[3]);
                        self.dot(dx + 1, y + 1, BEAM);
                    }
                    self.rect(x + 1, y - 2, width - 2, 1, self.wall[4]);
                    self.rect(x + 3, y - 3, width - 6, 1, self.wall[4]);
                } else {
                    self.courses(x - 2, y - 2, width + 4, &[self.wall[4], self.wall[1]]);
                }
                if i > 0 && grand {
                    self.pier(x0 - 2, y - 3, height + 7);
                }
            }
            if ground && height > 9 && self.kind == Kind::Barn {
                self.rect(x, y, width, height, LINE);
                self.rect(x + 1, y + 1, width - 2, height - 2, super::BERRY[1]);
                for dx in 1..width - 1 {
                    let dy = dx * (height - 1) / width;
                    self.dot(x + dx, y + dy, LIGHT);
                    self.dot(x + dx, y + height - 1 - dy, LIGHT);
                }
                self.rect(x, y, width, 1, super::IVORY[4]);
                self.rect(x, y + height - 1, width, 1, super::IVORY[4]);
            }
        }
    }

    pub(super) fn window(&mut self, x: i32, y: i32, w: i32, h: i32, flowers: bool) {
        let depth = self.depth;
        self.depth = depth.max(super::TRIM);
        let phase = self.seed.wrapping_add((x / 7 + y / 4) as usize);
        let home = matches!(self.kind, Kind::House | Kind::Inn | Kind::Lodge);
        let first_home_light = home && self.fixtures.low_windows(self.h).next().is_none();
        let warm = self.night && (phase % 4 != 1 || first_home_light)
            || matches!(self.kind, Kind::Mothlight | Kind::Inn) && phase % 3 != 2;
        if self.night && warm && w >= 7 && h >= 7 {
            self.fixtures.pane(x + 1, y + 1, w - 2, h - 2);
        }
        let [shade, mid, glow, flash] = if warm && home && self.night {
            // Late supper, a reading light and a low hearth. Adjacent rooms
            // need not share a single light source or curtain color.
            match (phase / 2).wrapping_add((x / 10) as usize) % 3 {
                0 => [0xbd4631, 0xf18445, 0xffcc70, 0xfff5ae],
                1 => [0xbd7641, 0xe6b35a, 0xffdf90, 0xfffbd4],
                _ => [0xaa3940, 0xe56138, 0xffad48, 0xffe996],
            }
            .map(|ink| ink | LIT)
        } else if warm {
            [0xcc6036 | LIT, BRASS | LIT, GOLD | LIT, LIGHT | LIT]
        } else if matches!(
            self.kind,
            Kind::Books | Kind::Lodge | Kind::Civic | Kind::Mothlight
        ) {
            [0x392942, 0x584065, 0x98637a, 0xffbd76]
        } else if matches!(self.kind, Kind::Arena | Kind::Market | Kind::Shop) {
            [0x18364c, 0x236571, 0x47b8aa, 0x98f1d9]
        } else {
            [0x284266, 0x3476a1, 0x65bfce, 0xc6f2e1]
        };
        self.rect(x - 1, y - 1, w + 2, h + 3, self.wall[1]);
        self.rect(x, y, w, h, LINE);
        self.depth -= 3 << 26;
        self.rect(x + 1, y + 1, w - 2, h - 2, shade);
        // A cool ribbon of sky crosses the top panes. At night, light
        // gathers low in the room and the blue reflection disappears.
        for dx in 1..w - 1 {
            let edge = dx.min(w - 1 - dx);
            let sweep = (w - dx + (phase % 7) as i32).rem_euclid(13);
            for dy in 2..h - 1 {
                let color = if warm {
                    let d = (dx - w / 2).abs() + (dy - h * 2 / 3).abs();
                    if d < w.min(h) / 4 {
                        flash
                    } else if d <= w / 2 && dy >= h / 3 {
                        glow
                    } else if edge == 1 || dy < 3 {
                        shade
                    } else {
                        mid
                    }
                } else if dy == sweep + 1 && dy < h * 2 / 3 {
                    flash
                } else if dy == sweep + 2 || dy <= h / 3 {
                    glow
                } else if edge == 1 || dy == h - 2 || (dy > h * 2 / 3 && (dx + dy / 3) % 5 < 2) {
                    shade
                } else {
                    mid
                };
                self.dot(x + dx, y + dy, color);
            }
        }
        if warm && home && self.night && w >= 10 && h >= 9 {
            // Tiny objects stay behind the curtains and bars. Their dark
            // pixels are excluded from the moving glass highlight mask.
            let left = if phase % 2 == 0 { x + 2 } else { x + w - 6 };
            let base = y + h - 2;
            match phase % 3 {
                0 => {
                    self.rect(left, base, 4, 1, BEAM);
                    self.rect(left + 1, base - 3, 1, 3, LINE);
                    self.rect(left, base - 5, 3, 2, mid);
                    self.rect(left - 1, base - 3, 5, 1, flash);
                }
                1 => {
                    self.rect(left, base - 1, 3, 2, BEAM);
                    self.rect(left + 1, base - 4, 1, 3, LINE);
                    self.rect(left - 1, base - 4, 2, 1, BEAM);
                    self.rect(left + 2, base - 5, 2, 2, BEAM);
                }
                _ => {
                    for (i, rise) in [2, 4, 3, 2].into_iter().enumerate() {
                        self.rect(left + i as i32, base - rise + 1, 1, rise, BEAM);
                    }
                }
            }
        }
        // Gathered curtains leave the center clear even on a ten-pixel bay.
        if h >= 10
            && w >= 10
            && matches!(
                self.kind,
                Kind::House | Kind::Inn | Kind::Lodge | Kind::Mothlight
            )
        {
            let drape = if warm { super::BERRY } else { self.roof };
            for j in 1..h - 1 {
                let depth = 1 + ((h * 2 / 3 - j).abs() / 3).min(w / 4 - 1);
                for edge in [x + 1, x + w - 1 - depth] {
                    self.rect(
                        edge,
                        y + j,
                        depth,
                        1,
                        drape[if j == h * 2 / 3 { 4 } else { 1 }],
                    );
                    self.dot(edge, y + j, drape[3]);
                }
            }
        } else if h >= 10 && phase.is_multiple_of(4) {
            self.courses(
                x + 1,
                y + 1,
                w - 2,
                &[
                    self.wall[2],
                    self.wall[4],
                    self.wall[2],
                    self.wall[3],
                    shade,
                ],
            );
        }
        self.depth = depth.max(super::TRIM);
        if w >= 9 {
            self.rect(x + w / 2, y + 1, 1, h - 2, LINE);
            if w > 13 {
                self.rect(x + w / 2 - 1, y + 1, 1, h - 2, BEAM);
            }
        }
        if h >= 10 {
            self.rect(x + 1, y + h / 3, w - 2, 1, LINE);
            if h >= 14
                && matches!(
                    self.kind,
                    Kind::Inn | Kind::Books | Kind::Lodge | Kind::Civic
                )
            {
                self.rect(x + 1, y + 2 * h / 3, w - 2, 1, BEAM);
            }
        }
        self.rect(
            x - 1,
            y - 1,
            w + 2,
            1,
            if self.snow { SNOW } else { self.wall[4] },
        );
        self.courses(
            x - 1,
            y + h,
            w + 2,
            &[if self.snow { ICE } else { LIGHT }, BEAM],
        );
        // Segmental lintels for taller masonry bays.
        if w >= 9
            && h >= 12
            && matches!(
                self.kind,
                Kind::Books | Kind::Hall | Kind::Inn | Kind::Station | Kind::Civic
            )
        {
            for dx in -1..=w {
                let r = dx.min(w - 1 - dx);
                let top = y + match r {
                    -1 => 3,
                    0 => 2,
                    1 => 1,
                    2..=3 => 0,
                    _ => -1,
                };
                self.rect(x + dx, y - 1, 1, top - y + 2, self.wall[2]);
                self.courses(x + dx, top - 1, 1, &[self.wall[4], self.wall[1], LINE]);
            }
            self.courses(
                x + w / 2 - 1,
                y - 3,
                3,
                &[BEAM, super::IVORY[4], super::IVORY[3], BEAM],
            );
        }
        if flowers {
            let bottom = y + h;
            self.courses(x, bottom, w, &[LINE, 0xb95938, 0x753943, LINE]);
            for i in 0..w {
                let t = (i * 7 + x) % 5;
                self.rect(x + i, bottom - 1 - t / 3, 1, 2 + t / 3, PINE[1]);
                self.dot(x + i, bottom - 1 - t / 3, PINE[3]);
                if t == 1 || t == 4 {
                    self.dot(x + i, bottom - 3, if t == 4 { 0xff5863 } else { GOLD });
                    self.dot(x + i, bottom - 2, if t == 4 { 0xcd344b } else { 0xf38032 });
                }
            }
        }
        self.depth = depth;
    }

    pub(super) fn entry(&mut self, double: bool) {
        if self.door < 0 {
            return;
        }
        self.depth = super::TRIM;
        let timber = matches!(
            self.kind,
            Kind::House
                | Kind::Barn
                | Kind::Lodge
                | Kind::Inn
                | Kind::Harbor
                | Kind::Books
                | Kind::Bakery
                | Kind::Mothlight
                | Kind::Beacon
        ) || self.kind == Kind::Shop && self.workshop();
        if timber && !double {
            self.oak_door();
        } else {
            self.glazed_portal(double);
        }
        self.depth = super::EAVE;
    }

    pub(super) fn stoop(&mut self, half: i32) {
        let x = self.door - half;
        let p = self.roof;
        let step = if self.snow { SNOW } else { STONE[4] };
        let old = self.depth;
        self.depth = super::PORCH;
        let top = self.h - 4;
        // Two bevelled steps edge the runner. The narrow brass strips
        // frame the actual walkable door, even for an off-centre entrance.
        self.courses(x - 2, top, half * 2 + 4, &[LINE, step, STONE[1]]);
        self.courses(x - 4, top + 2, half * 2 + 8, &[step, STONE[1]]);
        let runner = match self.kind {
            Kind::Books | Kind::Station | Kind::Lodge | Kind::Inn | Kind::Civic => super::BERRY,
            Kind::Harbor | Kind::House | Kind::Barn => super::CEDAR,
            _ => p,
        };
        self.courses(
            x + 1,
            top,
            half * 2 - 2,
            &[LINE, runner[2], runner[3], runner[1]],
        );
        for dx in [x + 2, x + 2 * half - 3] {
            self.courses(dx, top + 1, 1, &[BRASS, LIGHT, BRASS]);
        }
        match self.kind {
            Kind::Market | Kind::Clinic | Kind::Arena => {
                for dx in [x - 2, x + 2 * half - 1] {
                    self.courses(dx, top + 1, 3, &[runner[1], runner[4], runner[2]]);
                }
            }
            Kind::House | Kind::Barn | Kind::Lodge | Kind::Harbor => {
                for dx in [x + 4, x + 2 * half - 5] {
                    self.rect(dx, top + 1, 1, 3, runner[1]);
                }
            }
            _ => {
                self.courses(
                    x + 3,
                    top + 1,
                    2 * half - 6,
                    &[runner[1], runner[2], runner[1]],
                );
                self.rect(self.door - 1, top + 1, 2, 1, GOLD);
            }
        }
        self.rect(
            self.door - 2,
            top + 2,
            4,
            1,
            if self.night { GOLD | LIT } else { runner[4] },
        );
        self.depth = old;
    }
}
