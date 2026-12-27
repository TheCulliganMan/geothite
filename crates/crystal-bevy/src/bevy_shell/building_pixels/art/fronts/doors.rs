//! Door leaves use the same dimensions as the walkable square beneath.
//! The glazing is separate from the frame so a canopy can shade it.
use super::super::{
    BEAM, BRASS, BRICK, CEDAR, COPPER, GOLD, ICE, IVORY, Kind, LAKE, LIGHT, LINE, LIT, PORCH, SNOW,
    STONE, Sprite, TRIM, WALL,
};

impl Sprite {
    pub(in crate::bevy_shell::building_pixels::art) fn glazed_portal(&mut self, double: bool) {
        let c = self.door;
        let compact = self.h <= 32;
        let y = self.h - if compact { 16 } else { 21 };
        let half = if double {
            15
        } else if compact {
            7
        } else {
            8
        };
        let left = c - half;
        let p = self.roof;
        self.rect(left - 2, y - 1, 2 * half + 4, self.h - y - 1, LINE);
        self.rect(left - 1, y, 2 * half + 2, self.h - y - 3, BEAM);
        self.rect(left, y, 2 * half, self.h - y - 4, LINE);
        let bronze = matches!(self.kind, Kind::Civic | Kind::Station)
            || self.kind == Kind::Hall && self.wall == STONE;
        let french = matches!(self.kind, Kind::Market | Kind::Shop) && self.wall == BRICK;
        let jamb = if bronze {
            IVORY
        } else if self.kind == Kind::Clinic {
            STONE
        } else {
            p
        };
        if !compact {
            for x in [left - 3, c + half] {
                self.rect(x, y + 1, 3, 17, LINE);
                self.rect(x + 1, y + 1, 1, 16, jamb[3]);
                self.courses(x, y + 14, 3, &[jamb[4], jamb[2], jamb[1]]);
                if self.kind == Kind::Clinic || self.kind == Kind::Arena {
                    self.rect(x, y + 2, 3, 11, p[0]);
                    self.rect(
                        x + 1,
                        y + 3,
                        1,
                        9,
                        if self.kind == Kind::Clinic {
                            SNOW | LIT
                        } else {
                            GOLD | LIT
                        },
                    );
                } else {
                    self.lantern(x + 1, y + 2);
                }
            }
        }
        // The shop canopy covers the top three rows. Set the transom
        // below the valance instead of painting through it.
        let top = if !compact && matches!(self.kind, Kind::Market | Kind::Shop | Kind::Fair) {
            y + 3
        } else {
            y + 1
        };
        let bottom = self.h - 5;
        let glass = if self.night {
            [BRASS | LIT, GOLD | LIT, LIGHT | LIT, SNOW | LIT]
        } else if self.kind == Kind::Clinic {
            [COPPER[2], COPPER[3], COPPER[4], SNOW]
        } else if bronze {
            [COPPER[1], COPPER[2], COPPER[3], ICE]
        } else {
            [LAKE[2], LAKE[3], LAKE[4], SNOW]
        };
        let rim = if bronze || double || french { IVORY } else { p };
        for x in [left + 1, c + 1] {
            let w = half - 2;
            self.rect(x, top, w, bottom - top + 1, rim[1]);
            self.rect(x, top, w, 1, rim[3]);
            self.depth = WALL;
            for i in 0..w {
                for j in 1..bottom - top - 1 {
                    let edge = i.min(w - i - 1);
                    let tone = if edge == 0 || j == 1 || j == bottom - top - 2 {
                        0
                    } else if (j + i) % 10 < 2 {
                        3
                    } else if j < 6 || (i > 1 && i < w - 2 && self.night) {
                        2
                    } else {
                        1
                    };
                    self.dot(x + i, top + j, glass[tone]);
                }
            }
            self.depth = TRIM;
            self.courses(x, bottom - 2, w, &[LINE, rim[3], rim[1]]);
            if self.kind == Kind::Clinic {
                // Frosted strip and red safety band across both sliding doors.
                if self.wall == CEDAR || self.wall == BRICK {
                    self.courses(x, top + 3, w, &[p[0], p[3]]);
                    self.rect(x + w / 2, top + 1, 1, 2, p[1]);
                    self.courses(x, bottom - 4, w, &[LINE, p[3], p[2], p[1]]);
                } else {
                    self.courses(x, bottom - 7, w, &[SNOW, p[2], ICE]);
                }
                self.rect(x, bottom - 1, w, 1, STONE[4]);
            } else if self.kind == Kind::Arena {
                for i in 0..w {
                    let dy = if x < c { i } else { w - 1 - i };
                    self.courses(x + i, top + 2 + dy * 4 / w, 1, &[p[0], GOLD, p[1]]);
                    if double && i % 4 == 2 {
                        self.rect(x + i, top + 1, 1, bottom - top - 3, p[1]);
                    }
                }
            } else if bronze && !compact {
                self.courses(x, top + 3, w, &[LINE, BRASS]);
                self.rect(x + 2, top + 1, 1, 3, BEAM);
                self.rect(x, bottom - 5, w, 5, BEAM);
                self.courses(x + 1, bottom - 4, w - 2, &[BRASS, CEDAR[1], CEDAR[2]]);
            } else if french && !compact {
                self.rect(x + 2, top + 1, 1, 8, BEAM);
                self.courses(x, top + 4, w, &[BEAM, BRASS]);
                self.courses(x, bottom - 3, w, &[LINE, BRASS, BEAM]);
            } else if !compact {
                let mullion = if self.kind == Kind::Market { 3 } else { 4 };
                self.rect(x, top + mullion, w, 1, p[0]);
                if self.seed.is_multiple_of(2) {
                    self.rect(x + w / 2, top + 1, 1, mullion, p[0]);
                }
                if self.seed % 3 == 1 {
                    self.courses(x, bottom - 4, w, &[LINE, rim[3], rim[2], rim[1]]);
                }
            }
        }
        let pull = if compact { 2 } else { 4 };
        for x in [c - 3, c + 2] {
            self.rect(x - i32::from(x > c), bottom - pull - 3, 2, pull + 2, LINE);
            self.rect(x, bottom - pull - 2, 1, pull, GOLD);
            self.dot(x, bottom - pull - 2, LIGHT | LIT);
        }
        self.stoop(half);
        self.depth = PORCH;
        if !compact && matches!(self.kind, Kind::Shop | Kind::Fair) {
            self.arcade();
        } else if self.kind != Kind::Market || compact {
            self.door_canopy(y, half + 4);
        }
    }

    fn door_canopy(&mut self, y: i32, half: i32) {
        let c = self.door;
        let p = self.roof;
        if self.h <= 32 {
            self.courses(c - half + 2, y - 1, 2 * half - 4, &[LINE, p[4], p[2], LINE]);
            return;
        }
        match self.kind {
            Kind::Clinic if self.wall == CEDAR || self.wall == BRICK => {
                for dx in -half..half {
                    let y0 = y - 6 + dx.abs() / 3;
                    self.rect(c + dx, y0, 1, y + 1 - y0, p[1]);
                    self.courses(
                        c + dx,
                        y0,
                        1,
                        &[LINE, if self.snow { SNOW } else { p[4] }, p[3], p[2], LINE],
                    );
                }
                self.courses(c - half, y, half * 2, &[LIGHT, BEAM]);
            }
            Kind::Clinic => {
                for dx in -half..half {
                    let bend = (dx.abs() - half + 4).max(0);
                    let x = c + dx;
                    let top = y - 6 + bend;
                    self.rect(x, top, 1, y + 2 - top, LINE);
                    self.rect(x, top + 1, 1, y - top - 2, p[2]);
                    self.dot(x, top + 1, if self.snow { SNOW } else { p[4] });
                    self.dot(x, y, p[1]);
                }
                self.courses(c - half + 2, y - 2, half * 2 - 4, &[SNOW, ICE, p[1], LINE]);
                self.rect(c - 3, y - 5, 6, 5, p[1]);
                self.rect(c - 2, y - 3, 4, 1, LIGHT | LIT);
                self.rect(c - 1, y - 4, 2, 3, LIGHT | LIT);
            }
            Kind::Station => {
                for dx in -half..half {
                    let rise = 6 - dx * dx / 27;
                    self.rect(c + dx, y - rise, 1, rise + 2, LINE);
                    self.rect(
                        c + dx,
                        y - rise + 1,
                        1,
                        rise,
                        if dx % 5 == 0 { COPPER[1] } else { COPPER[3] },
                    );
                    self.dot(c + dx, y - rise + 1, COPPER[4]);
                }
                self.courses(c - half, y - 1, half * 2, &[LINE, GOLD, BEAM]);
            }
            Kind::Civic | Kind::Hall if self.wall == STONE => {
                for dx in -half..half {
                    let top = y - 6 + dx.abs() / 3;
                    self.rect(c + dx, top, 1, y + 2 - top, p[1]);
                    self.courses(c + dx, top, 1, &[LINE, STONE[4], BRASS, p[0]]);
                }
                self.courses(c - half, y - 1, half * 2, &[LIGHT, STONE[2], LINE]);
                self.courses(c - 2, y - 5, 4, &[GOLD, BRASS, BEAM]);
            }
            _ => {
                self.courses(
                    c - half,
                    y - 5,
                    half * 2,
                    &[LINE, p[4], p[2], p[2], p[1], p[0], LINE],
                );
                for x in (c - half + 2..c + half - 2).step_by(4) {
                    self.rect(
                        x,
                        y - 3,
                        2,
                        2,
                        if self.kind == Kind::Arena { GOLD } else { p[3] },
                    );
                }
            }
        }
        if self.snow && self.kind != Kind::Clinic {
            self.courses(c - half + 1, y - 1, half * 2 - 2, &[SNOW, ICE]);
        }
    }
}
