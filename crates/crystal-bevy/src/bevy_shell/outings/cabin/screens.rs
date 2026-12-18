//! Waterfront deed cards, the maker's bench and room controls.
use crystal_core::northstar::weather::Sky;
use crystal_core::state::GameState;

use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY, WHITE, wave};
use super::super::scenery;
use super::workshop::{BOARDS, WALLS};
use super::{Cabin, DESK, GOODS, Mode, ROOMS, SITES, Visit, pieces};

fn property(c: &mut Canvas, site: usize, sky: Sky, t: i32) {
    scenery::shore(c, sky, t);
    let shadow = [81, 35, 51];
    let timber = [162, 76, 50];
    let trim = [239, 154, 75];
    let roof = [[34, 139, 127], [170, 59, 68], [59, 113, 173]][site];
    let snow = sky.depth > 0;
    c.oval(79, 91, 67, 11, if snow { PAPER } else { [68, 121, 88] });
    for (x, h) in [(16, 58), (136, 64), (29, 40), (147, 49)] {
        scenery::pine(c, x, 93, h, NAVY, [21, 92, 88], snow);
    }
    c.rect(34, 57, 91, 35, shadow);
    for j in 0..8 {
        c.rect(36, 59 + j * 4, 87, 3, timber);
        c.rect(36, 59 + j * 4, 87, 1, trim);
    }
    c.rect(99, 34, 11, 20, shadow);
    c.rect(100, 34, 8, 19, timber);
    c.rect(98, 33, 13, 3, if snow { PAPER } else { NAVY });
    for i in 0..3 {
        let drift = (t / 6 + i * 7) % 19;
        c.oval(
            103 + drift / 4,
            31 - drift,
            2 + drift / 8,
            1 + drift / 9,
            SKY,
        );
    }
    for i in 0..23 {
        c.rect(49 - i, 39 + i, 61 + 2 * i, 4, NIGHT);
        c.rect(
            49 - i,
            39 + i,
            61 + 2 * i,
            2,
            if snow { PAPER } else { roof },
        );
        if i % 5 == 0 {
            c.rect(49 - i, 40 + i, 61 + 2 * i, 1, if snow { SKY } else { SEA });
        }
    }
    for j in 0..31 {
        c.rect(79 - j, 31 + j, 2 * j + 1, 3, NIGHT);
        c.rect(
            79 - j,
            31 + j,
            2 * j + 1,
            2,
            if snow { WHITE } else { GOLD },
        );
        c.rect(79 - j / 2, 33 + j, 1 + j, 2, timber);
    }
    c.oval(79, 52, 7, 7, shadow);
    c.oval(79, 52, 6, 6, GOLD);
    c.rect(78, 46, 2, 13, NAVY);
    c.rect(73, 51, 13, 2, NAVY);
    for x in [41, 100] {
        c.frame(x, 68, 17, 14, NIGHT, if sky.night() { GOLD } else { SKY });
        c.rect(x + 1, 69, 15, 5, if sky.night() { PAPER } else { WHITE });
        c.rect(x + 7, 69, 2, 12, shadow);
        c.rect(x + 1, 74, 15, 2, shadow);
        c.rect(x - 1, 82, 19, 2, PAPER);
    }
    c.frame(69, 65, 21, 27, shadow, roof);
    c.frame(72, 68, 15, 10, NIGHT, GOLD);
    c.rect(79, 69, 1, 8, shadow);
    c.rect(85, 82, 2, 2, PAPER);
    for x in [36, 62, 94, 120] {
        c.rect(x, 64, 4, 29, shadow);
        c.rect(x, 64, 2, 28, trim);
        c.rect(x - 1, 88, 6, 5, NAVY);
    }
    for i in 0..3 {
        c.rect(68 - i * 2, 90 + i * 3, 23 + 4 * i, 3, shadow);
        c.rect(68 - i * 2, 90 + i * 3, 23 + 4 * i, 1, trim);
    }
    pieces::paint(c, 56, 93, [13, 9, 6][site], 0, 1, t);
    c.star(94, 70, 2 + wave(t, 30, 1), GOLD);
    scenery::air(c, sky, t);
}

impl Cabin {
    pub(super) fn screen(&self, c: &mut Canvas, state: &GameState, v: &Visit) {
        let money = format!("¥{}", state.money);
        let home = self.home(state);
        match self.mode {
            Mode::Porch | Mode::Deed => {
                let (title, price, town) = SITES[self.plot];
                let place = ["MnBemidji", "MnDuluth", "MnBrainerd"][self.plot];
                property(c, self.plot, Sky::at(&state.time, place), v.time());
                c.header("CABINS", &money);
                c.rect(0, 100, 160, 30, NIGHT);
                if self.mode == Mode::Porch {
                    c.center(103, &format!("< {title}  ¥{price} >"), GOLD);
                    c.center(114, &format!("{town}   FURNISHED"), MINT);
                    c.footer("A BUY SEL VISIT START LOG");
                } else {
                    c.center(103, &format!("BUY {title} FOR ¥{price}?"), GOLD);
                    c.center(114, "1 ROOM    8 FURNISHINGS", PAPER);
                    c.footer("A CONFIRM        B CANCEL");
                }
            }
            Mode::Walk | Mode::Edit | Mode::Finish => {
                self.interior(c, state, v);
                let room = ROOMS[self.room as usize];
                if self.mode == Mode::Walk {
                    if let Some(card) = &self.guest {
                        c.header(room, &format!("AT {}", card.host));
                        c.footer("A USE START NOTE B LEAVE");
                    } else {
                        let facing = self.player.offset(self.dir);
                        let focus = facing.and_then(|tile| {
                            if let Some(pet) = self.pets.iter().find(|pet| pet.at == tile) {
                                let mon = state.storage.party.pokemon[pet.slot].as_ref()?;
                                return Some(mon.nickname.as_str());
                            }
                            let piece = tile.piece(home, self.room)?;
                            Some(GOODS[home.floor[piece].kind as usize].0)
                        });
                        c.header(room, focus.unwrap_or(SITES[home.plot as usize].0));
                        c.footer("A USE SEL EDIT START DESK");
                    }
                    if c.0.pixels.is_empty() {
                        let mut description =
                            format!("X{} Y{}  ", self.player.x + 1, self.player.y + 1);
                        for p in home.floor.iter().filter(|p| p.room == self.room) {
                            description.push_str(&format!(
                                "{} {},{}  ",
                                GOODS[p.kind as usize].0,
                                p.x + 1,
                                p.y + 1
                            ));
                        }
                        c.0.labels.push(description);
                    }
                } else if self.mode == Mode::Finish {
                    c.header(
                        &format!("U/D {}", WALLS[self.wall as usize]),
                        &format!("L/R {}", BOARDS[self.boards as usize]),
                    );
                    c.footer("A FINISH         B CANCEL");
                } else {
                    let piece = self
                        .held
                        .or_else(|| self.cursor.piece(home, self.room).map(|i| home.floor[i]));
                    let title = piece.map_or("EMPTY TILE", |p| GOODS[p.kind as usize].0);
                    let angle = piece.map_or("", |p| ["S", "W", "N", "E"][p.rotation as usize]);
                    c.header(
                        title,
                        &format!("{} {},{}", angle, self.cursor.x + 1, self.cursor.y + 1),
                    );
                    if let Some(reason) = self.placement_error {
                        c.frame(5, 18, 150, 15, RED, NIGHT);
                        c.center(22, reason, RED);
                    }
                    c.footer(if self.placement_error.is_some() {
                        "MOVE PIECE       B CANCEL"
                    } else if self.held.is_some() {
                        "A SET  SEL TURN  B CANCEL"
                    } else if piece.is_some() {
                        "A MOVE SEL TURN START BOX"
                    } else {
                        "A CATALOG         B DONE"
                    });
                }
            }
            Mode::Desk => {
                c.header("CABIN DESK", &money);
                for (i, name) in DESK.iter().enumerate() {
                    let y = 18 + i as i32 * 12;
                    if i == self.selection {
                        c.frame(4, y - 2, 114, 12, GOLD, NAVY);
                    }
                    c.text(9, y, name, if i == self.selection { GOLD } else { PAPER });
                }
                for (i, kind) in [0, 12, 16].into_iter().enumerate() {
                    pieces::paint(c, 139, 48 + 36 * i as i32, kind, 0, 2, v.time());
                }
                c.footer("A CHOOSE         B RETURN");
            }
            Mode::AddRoom => {
                c.header("NEW WING", &money);
                pieces::paint(c, 80, 69, 4, 0, 3, v.time());
                c.center(
                    82,
                    &format!("BUILD THE {}?", ROOMS[home.rooms as usize]),
                    GOLD,
                );
                c.center(
                    97,
                    &format!("PRICE ¥{}", u32::from(home.rooms) * 1600),
                    PAPER,
                );
                c.center(113, "15 MORE DISPLAY SPACES", MINT);
                c.footer("A BUILD          B CANCEL");
            }
            Mode::Catalog | Mode::Price => {
                let (name, price, hint) = GOODS[self.kind];
                c.header("WORKSHOP", &money);
                if self.mode == Mode::Price {
                    pieces::paint(c, 80, 73, self.kind as u8, 0, 3, v.time());
                    c.center(81, &format!("BUY {name}?"), GOLD);
                    c.center(94, &format!("¥{price} WHEN PLACED"), MINT);
                    c.center(111, "CANCEL PLACEMENT FOR FREE", PAPER);
                    c.footer("A PREVIEW          B BACK");
                    return;
                }
                let page = self.kind / 6;
                c.center(
                    18,
                    &format!(
                        "< {}   {}/4 >",
                        ["COMFORT", "WORKSHOP", "COLLECTION", "TROPHIES"][page],
                        page + 1
                    ),
                    MINT,
                );
                for i in 0..6 {
                    let idx = page * 6 + i;
                    let x = 12 + 47 * (i % 3) as i32;
                    let y = 29 + 34 * (i / 3) as i32;
                    let on = idx == self.kind;
                    c.frame(
                        x,
                        y,
                        42,
                        33,
                        if on { GOLD } else { SEA },
                        if on { SEA } else { NAVY },
                    );
                    pieces::paint(c, x + 21, y + 31, idx as u8, 0, 2, v.time());
                    if home.available(idx as u8) > 0 {
                        c.star(x + 5, y + 6, 2, MINT);
                    } else if idx >= 16 && home.goods[idx] == 0 {
                        c.text(x + 2, y + 2, "?", RED);
                    }
                }
                let qty = home.available(self.kind as u8);
                let value = if qty > 0 {
                    format!("BOX {qty}")
                } else if self.kind < 16 {
                    format!("¥{price}")
                } else if home.goods[self.kind] == 1 {
                    "PLACED".into()
                } else {
                    "LOCKED".into()
                };
                c.center(99, &format!("{name}  {value}"), GOLD);
                c.center(109, hint, PAPER);
                c.center(119, "UP/DOWN PICK   L/R PAGE", SKY);
                c.footer("A CHOOSE           B BACK");
            }
            _ => self.draw_social(c, state),
        }
    }
}
