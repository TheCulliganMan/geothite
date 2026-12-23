//! The field office, listening gallery and relay. Connected devices share a
//! cabinet rather than repeating a miniaturized machine in every square.

mod stores;
use super::{
    AMBER, BLUE, CORAL, DARK, GOLD, ICE, INK, IRON, LIGHT, MINT, Plan, RED, Room, SLATE, STEEL,
    TEAL, WHITE,
};

impl Plan<'_> {
    pub(super) fn headquarters(&mut self) {
        match self.room {
            Room::Dispatch => self.dispatch(),
            Room::Cargo => self.cargo(),
            Room::Operations => self.operations(),
            Room::Maintenance => self.maintenance(),
            Room::Records => self.records(),
            Room::Transfer => self.transfer(),
            Room::Relay => self.relay(),
            Room::Intake => return,
        }
        let locks: &[(i32, i32)] = match self.room {
            Room::Operations => &[(6, 8), (16, 14)],
            Room::Records => &[(18, 16)],
            Room::Maintenance => &[(14, 6)],
            Room::Transfer => &[(16, 6), (20, 16)],
            _ => &[],
        };
        for &(x, y) in locks {
            self.shutter(x, y, true);
        }
        let (x, y) = match self.room {
            Room::Cargo => (12, 14),
            Room::Operations => (8, 8),
            Room::Records => (10, 14),
            Room::Maintenance => (6, 8),
            Room::Transfer => (10, 10),
            Room::Relay => (12, 8),
            _ => return,
        };
        self.tag(x * 16, y * 16);
    }

    fn dispatch(&mut self) {
        self.lane(8, 4, 4, 6, 0x879fba);
        self.lane(10, 10, 2, 4, 0x879fba);
        self.lane(13, 3, 5, 6, 0x8092a7);
        self.rect(160, 224, 32, 16, SLATE);
        self.stripes(160, 224, 32, 5, GOLD);
        self.badge(144, 8);
        for x in [32, 96] {
            self.terminal(x, 32);
        }
        if self.solid(5, 2) {
            self.shutter(4, 2, false);
        }
        self.desk(128, 32, 64);
        self.grille(192, 32, 16, 64);
        self.grille(192, 128, 16, 32);
        self.grille(208, 144, 80, 16);
        if self.solid(12, 6) {
            self.grille(192, 96, 16, 32);
            self.bevel(193, 99, 14, 15, [LIGHT, RED, DARK]);
            self.rect(198, 102, 4, 8, INK);
            self.rect(196, 103, 8, 4, GOLD);
        }
        self.cabinet(32, 128, 32);
        self.terminal(32, 160);
        self.terminal(128, 160);
        self.tag(128, 160);
        self.grille(224, 192, 64, 32);
        self.screen(236, 194, 40, 20, ICE);
    }

    fn rack(&mut self, x: i32, y: i32, h: i32) {
        self.bevel(x, y, 32, h, [STEEL, IRON, DARK]);
        for v in (y + 4..y + h - 8).step_by(10) {
            self.rect(x + 4, v, 24, 8, INK);
            self.rect(x + 5, v + 1, 22, 1, SLATE);
            for u in (6..18).step_by(3) {
                self.rect(x + u, v + 3, 2, 4, IRON);
            }
            self.rect(x + 20, v + 4, 2, 2, ICE);
            self.rect(x + 24, v + 4, 2, 2, if v % 30 == 4 { CORAL } else { MINT });
        }
    }

    fn operations(&mut self) {
        // The central cross aisle serves the phone bank and the two stairs.
        self.lane(4, 16, 3, 4, 0x7198ab);
        self.lane(9, 10, 4, 10, 0x7198ab);
        self.lane(2, 14, 7, 2, 0x7198ab);
        self.lane(13, 14, 9, 2, 0x7198ab);
        self.lane(22, 16, 7, 4, 0x7198ab);
        self.lane(19, 3, 4, 4, 0x7198ab);
        self.lane(4, 3, 4, 4, 0x7198ab);
        for y in [227, 251] {
            for x in (36..350).step_by(16) {
                if !(142..208).contains(&x) && !(256..288).contains(&x) {
                    self.rect(x, y, 9, 2, LIGHT);
                }
            }
        }
        // Trunk lines join the north wall switchboard to both listening
        // desks. The return shutter and the pad landing remain clear.
        self.conduit(48, 32, 96, true, CORAL);
        self.conduit(156, 32, 96, true, ICE);
        self.drain(80, 109, 56);
        self.drain(158, 180, 36);
        self.drain(158, 291, 36);
        self.drain(52, 327, 72);
        self.drain(371, 326, 72);
        self.bay(342, 183, 84, 82, LIGHT);
        self.conduit(397, 160, 32, true, ICE);
        self.conduit(416, 124, 64, false, ICE);
        self.conduit(288, 201, 64, false, ICE);
        self.drain(307, 135, 52);
        self.drain(429, 213, 40);
        self.badge(352, 8);
        self.rack(192, 32, 96);
        self.rack(256, 32, 192);
        self.rack(256, 256, 96);
        self.screen(32, 128, 64, 21, CORAL);
        self.desk(32, 144, 64);
        self.screen(128, 128, 96, 22, MINT);
        self.desk(128, 144, 96);
        // Two off-hook receivers and a row of live call lights.
        for x in [60, 185] {
            self.bevel(x - 2, 143, 30, 15, [STEEL, SLATE, DARK]);
            self.rect(x + 2, 147, 19, 4, INK);
            for u in [x, x + 16] {
                self.bevel(u, 145, 8, 9, [BLUE, IRON, INK]);
            }
            for k in 0..4 {
                self.rect(x + 3 + k * 5, 154, 3, 2, if k == 1 { MINT } else { CORAL });
            }
        }
        self.rack(384, 96, 64);
        // The east cabinet records calls on two reels.
        self.bevel(384, 96, 32, 30, [STEEL, IRON, DARK]);
        for x in [393, 406] {
            self.disc(x, 106, 7, INK);
            self.disc(x, 106, 5, STEEL);
            self.disc(x, 106, 3, IRON);
            self.dot(x, 106, WHITE);
        }
        self.rect(393, 113, 14, 2, INK);
        self.rect(389, 118, 21, 4, INK);
        self.rect(390, 119, 12, 2, CORAL);
        // A bank of televisions shows where the seized calls are being
        // routed. Each monitor has its own signal and status lamp.
        self.bevel(352, 192, 64, 64, [LIGHT, IRON, INK]);
        for (x, y, ink) in [
            (354, 195, ICE),
            (384, 195, CORAL),
            (354, 216, GOLD),
            (384, 216, MINT),
        ] {
            self.screen(x, y, 30, 21, ink);
        }
        self.desk(352, 240, 64);
        self.badge(256, 97);
    }

    fn coil(&mut self, x: i32, y: i32, h: i32) {
        self.bevel(x, y, 32, h, [STEEL, IRON, DARK]);
        self.rect(x + 6, y + 3, 20, h - 6, INK);
        self.rect(x + 12, y + 4, 8, h - 8, ICE);
        self.rect(x + 14, y + 4, 3, h - 8, WHITE);
        for v in (y + 8..y + h - 9).step_by(8) {
            self.bevel(x + 4, v, 24, 6, [MINT, TEAL, DARK]);
        }
        for v in [y + 1, y + h - 9] {
            self.bevel(x + 3, v, 26, 8, [LIGHT, SLATE, DARK]);
        }
    }

    fn relay(&mut self) {
        self.lane(3, 10, 15, 2, 0x6c8ca9);
        self.lane(20, 3, 3, 13, 0x7896ad);
        self.lane(4, 3, 3, 6, 0x7896ad);
        self.lane(10, 3, 4, 6, 0x7896ad);
        self.coil(128, 32, 128);
        self.coil(224, 32, 128);
        self.coil(288, 32, 32);
        self.rack(288, 96, 128);
        self.rack(224, 192, 96);
        self.turbine(96, 128, ICE);
        self.screen(192, 128, 32, 20, CORAL);
        self.desk(192, 144, 32);
        self.rect(256, 64, 32, 64, INK);
        self.pipe(258, 64, 64, true, TEAL);
        self.pipe(273, 64, 64, true, IRON);
        self.valve(271, 96);
        for x in [96, 128, 160, 192] {
            self.turbine(x, 192, ICE);
        }
        self.bevel(320, 32, 32, 16, [GOLD, RED, DARK]);
        self.rect(325, 35, 22, 10, INK);
        for u in [328, 334, 340] {
            self.rect(u, 38, 4, 4, CORAL);
        }
        self.stripes(320, 26, 32, 6, GOLD);
        self.badge(176, 12);
        for x in [56, 162, 324] {
            self.stripes(x, 269, 32, 5, AMBER);
        }
    }
}
