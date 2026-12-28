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
        // Two different modern roofs on the exact existing footprint.
        // Pulse has a stepped research floor and circular atrium, while
        // Device Works has two real north-light sheds and a separate office.
        self.rect(1, 4, w - 2, h - 5, LINE);
        self.rect(3, 5, w - 6, 22, roof[1]);
        self.rect(5, 7, w - 10, 16, roof[2]);
        self.courses(2, 23, w - 4, &[LINE, wall[4], wall[3], wall[1]]);
        let center=self.door;
        if fab {
            for (a,b) in [(6,36),(40,70)] {
                // A folded sawtooth panel face with a proper glazed end
                // and continuous seams. The right tower is not a third shed.
                for x in a..b {
                    let upper=20-((x-a)*13/(b-a));
                    self.rect(x, upper, 1, 22-upper, if x%7==0 {SLATE[1]}else{SLATE[3]});
                    self.dot(x,upper,if self.snow{SNOW}else{SLATE[4]});
                }
                self.rect(b-4,7,4,15,LINE);
                self.rect(b-3,8,2,12,COPPER[4]);
                for y in [10,14,18]{self.rect(b-3,y,2,1,ICE);}
                self.rect(a,22,b-a,1,SLATE[1]);
            }
            // Upper engineering office flat roof and a projecting steel
            // and glass ribbon tied to the actual entrance below.
            let a=76;
            self.rect(a,4,w-a-3,20,LINE);
            self.rect(a+2,5,w-a-7,11,SLATE[2]);
            self.rect(a+3,6,w-a-9,9,SLATE[3]);
            self.rect(a+2,16,w-a-7,7,COPPER[1]);
            for x in (a+4..w-6).step_by(8) {
                self.rect(x,17,6,5,COPPER[3]);
                self.rect(x,17,5,1,ICE);
                self.rect(x+5,17,1,5,SLATE[4]);
            }
            for x in [84,101,112]{
                self.rect(x,7,7,6,LINE);
                self.rect(x+1,8,5,4,SLATE[3]);
                self.rect(x+2,9,4,1,SLATE[1]);
            }
            if self.snow {self.rect(a+2,5,w-a-7,1,SNOW);self.rect(a+2,16,w-a-7,1,ICE);}
        } else {
            // Two levels of research glass: a setback roof, metallic sill,
            // then a full-height curtain wall that ends at the rotunda.
            let end=center-20;
            self.rect(5,4,end-5,20,LINE);
            self.rect(7,5,end-9,11,SLATE[3]);
            self.rect(9,7,end-13,7,SLATE[2]);
            for x in (11..end-6).step_by(15) {
                self.rect(x,8,11,5,LINE);
                self.rect(x+1,9,9,3,SLATE[3]);
                self.rect(x+3,10,5,1,SLATE[4]);
            }
            self.rect(7,16,end-9,7,COPPER[1]);
            for x in (9..end-4).step_by(8) {
                self.rect(x,17,6,5,COPPER[3]);
                self.rect(x,17,5,1,ICE);
                self.rect(x+5,17,1,5,SLATE[4]);
            }
            // Faceted circular atrium crown: plan ellipse with radial roof
            // ribs and two glazed vertical tiers attached to the canopy.
            for y in 9..26 {
                let dy=y-14;
                for x in center-19..=center+19 {
                    let dx=x-center;
                    if dx*dx*49+dy.clamp(-7,7)*dy.clamp(-7,7)*361<=361*49 {
                        let pane=if (dx+19).rem_euclid(6)==0 {SLATE[4]}else if dx<0 {COPPER[3]}else{COPPER[2]};
                        self.dot(x,y,pane);
                    }
                }
            }
            for y in 4..=14 {
                for x in center-20..=center+20 {
                    let dx=x-center;let dy=y-9;
                    let d=dx*dx*25+dy*dy*400;
                    if d<=10000 {
                        self.dot(x,y,if d>8100 {if self.snow {SNOW}else{COPPER[4]}}else if (dx%9==0)||(dy==0) {SLATE[4]}else{COPPER[1]});
                    }
                }
            }
            self.rect(center-17,17,35,1,SLATE[4]);
            self.rect(center-15,24,31,2,COPPER[4]);
            self.rect(center+22,9,w-center-28,12,LINE);
            self.rect(center+23,10,w-center-30,10,COPPER[2]);
            self.rect(center+24,11,w-center-32,1,ICE);
            if self.snow {self.rect(7,5,end-9,1,SNOW);self.rect(7,16,end-9,1,ICE);}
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
                self.rect(x + 4, 45, 4, 1, roof[3]);
                self.rect(x + 3, 46, 2, 1, roof[4]);
                if self.night {
                    self.rect(x + 2, 46, 4, 3, GOLD | LIT);
                    self.fixtures.pane(x + 2, 45, 4, 4);
                }
            }
        }
        // A glazed testing gallery at Pulse Lab; a roll-up calibration/loading
        // bay beside the Device Works office. Neither projects into the door.
        if fab && left >= 34 {
            self.rect(7, 38, 26, h - 43, LINE);
            self.rect(9, 40, 22, h - 47, SLATE[2]);
            for y in (42..h - 7).step_by(3) {
                self.rect(10, y, 20, 1, SLATE[1]);
                self.rect(10, y + 1, 20, 1, SLATE[3]);
            }
            self.rect(16, h - 12, 7, 2, BRASS);
            self.rect(6, h - 6, 28, 2, wall[4]);
        } else if !fab && right + 23 < w - 7 {
            let x = right + 2;
            self.rect(x, 39, 22, h - 44, LINE);
            self.rect(x + 2, 41, 18, h - 48, roof[1]);
            for (i, dy) in [0, 0, 0, -2, 2, -4, 0, 0, 0, 0, 0, 0, 0, 0]
                .into_iter()
                .enumerate()
            {
                self.rect(
                    x + 4 + i as i32,
                    45 + dy,
                    1,
                    2,
                    if self.night { GOLD | LIT } else { ICE },
                );
            }
            self.rect(x + 2, h - 7, 18, 1, roof[3]);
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
        if fab {
            self.rect(c - 14, 36, 29, 3, BEAM);
            self.rect(c - 13, 37, 27, 1, roof[3]);
            self.rect(c - 13, 35, 27, 1, if self.snow { SNOW } else { roof[4] });
        } else {
            for i in 0..5 {
                let spread=14-i*2;
                self.rect(c-spread,38-i,spread*2+1,1,if i==4&&self.snow{SNOW}else if i==0{BEAM}else{COPPER[3]});
                self.dot(c-spread,38-i,SLATE[4]);
                self.dot(c+spread,38-i,SLATE[4]);
            }
        }
        if self.night {
            self.fixtures.signs.push([w / 2, 32]);
        }
    }
}
