//! Two modern, fictional Minnesota medical-device companies. Their glass
//! laboratory and metal-panel manufacturing shop share a district, not an
//! identical house silhouette. Doorways stay on the installed warp.
use super::{
    BEAM, BRASS, COPPER, EAVE, GOLD, ICE, LINE, LIT, SLATE, SNOW, STONE, Sprite, TRIM, WALL,
};

impl Sprite {
    pub(super) fn medtech(&mut self) {
        let fab = self.is_site("MN_MINNEAPOLIS_DEVICE_WORKS");
        let (w, h) = (self.w, self.h);
        let (roof, wall) = if fab { (SLATE, STONE) } else { (COPPER, SLATE) };
        self.roof = roof;
        self.wall = wall;
        self.depth = WALL;
        // Flat metal roof in perspective, low parapet, rooftop services.
        self.rect(1, 4, w - 2, h - 5, LINE);
        self.rect(3, 5, w - 6, 22, roof[1]);
        self.rect(5, 7, w - 10, 16, roof[3]);
        self.rect(7, 9, w - 14, 12, roof[2]);
        self.courses(2, 23, w - 4, &[LINE, wall[4], wall[3], wall[1]]);
        if fab {
            for x in [12, 36, 91] {
                self.rect(x, 8, 17, 13, LINE);
                self.rect(x + 1, 9, 15, 10, SLATE[3]);
                for y in (11..19).step_by(2) {
                    self.rect(x + 3, y, 11, 1, SLATE[1]);
                }
                self.rect(x + 15, 10, 1, 8, SLATE[4]);
            }
        } else {
            self.rect(12, 8, w - 24, 12, LINE);
            self.rect(14, 9, w - 28, 9, COPPER[1]);
            for x in (15..w - 15).step_by(12) {
                self.rect(x, 10, 10, 7, SLATE[2]);
                self.rect(x + 1, 10, 7, 1, ICE);
                self.rect(x + 2, 12, 4, 1, COPPER[3]);
            }
        }
        self.rect(3, 27, w - 6, h - 28, wall[2]);
        self.rect(4, 28, w - 8, h - 30, wall[3]);
        if fab {
            // Vertical precast panel joins and loading window.
            for x in (5..w - 4).step_by(12) {
                self.rect(x, 28, 1, h - 34, wall[1]);
                self.rect(x + 1, 28, 1, h - 34, wall[4]);
            }
        }
        self.depth = TRIM;
        let c = self.door;
        let (left, right) = (c - 13, c + 13);
        for (a, b) in [(7, left), (right, w - 7)] {
            if b - a < 12 {
                continue;
            }
            self.rect(a, 38, b - a, h - 44, LINE);
            self.rect(a + 2, 40, b - a - 4, h - 48, roof[0]);
            let count = (b - a) / 10;
            for i in 0..count {
                let x = a + 2 + i * (b - a - 3) / count;
                self.rect(x, 41, 1, h - 49, roof[3]);
                self.rect(x + 2, 42, 4, 1, ICE);
                self.dot(x + 3, 43, ICE);
                if self.night {
                    self.rect(x + 2, 46, 4, 3, GOLD | LIT);
                }
            }
        }
        // Wide enamel equipment-brand marquee. Simple 5px original lettering.
        self.depth = EAVE;
        let sign = if fab {
            [
                "###  ##  # #  #  ### ###    # #  #  ##  # #  ## ",
                "#  # #   # #  #  #   #      # # # # # # # # #   ",
                "#  # ##  # #  #  #   ##     # # # # ##  ##   #  ",
                "#  # #   # #  #  #   #      # # # # # # # #   # ",
                "###  ##   #   #  ### ###     #   #  # # # # ##  ",
            ]
        } else {
            [
                "##  # # #   ##  ###    #    #   ## ",
                "# # # # #   #   #      #   # #  # #",
                "##  # # #    #  ##     #   ###  ## ",
                "#   # # #     # #      #   # #  # #",
                "#    #  ### ##  ###    ### # #  ## ",
            ]
        };
        let n = sign[0].len() as i32;
        let sx = (w - n) / 2;
        self.rect(sx - 5, 28, n + 10, 9, LINE);
        self.rect(sx - 4, 29, n + 8, 7, roof[1]);
        self.motif(sx, 30, &sign, [SNOW | LIT; 5]);
        self.depth = WALL;
        self.rect(c - 10, 38, 21, h - 39, LINE);
        self.rect(c - 8, 40, 17, h - 43, roof[1]);
        self.rect(c - 6, 42, 13, h - 45, roof[0]);
        self.rect(c, 42, 1, h - 45, roof[3]);
        self.rect(c - 3, 47, 2, 1, BRASS);
        self.rect(c + 2, 47, 2, 1, BRASS);
        self.courses(c - 11, h - 5, 23, &[LINE, wall[4], wall[2], wall[1]]);
        self.rect(c - 13, 37, 27, 2, BEAM);
        self.rect(c - 12, 38, 25, 1, roof[3]);
        if self.night {
            self.fixtures.signs.push([w / 2, 32]);
        }
    }
}
