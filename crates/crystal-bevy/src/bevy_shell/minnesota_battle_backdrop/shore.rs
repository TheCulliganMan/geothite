//! Turf, stone and open water at the two battle picture baselines.
use super::{Ink, Scene, Shore, WIDTH};

impl Scene {
    pub(super) fn foothold(&mut self, x: i32, y: i32, radius: i32, shore: Shore) {
        let palette = match shore {
            Shore::Grass => [0x28605c, 0x64a267, 0xb6cf79, 0xe1e494],
            Shore::Snow => [0x6187a6, 0x9bcfe4, 0xd4eaf5, 0xf2fcff],
            Shore::Rock => [0x414b64, 0x737488, 0xae9e9a, 0xe4c7a2],
            Shore::Wheat => [0x9a5c40, 0xd99446, 0xeebb61, 0xfce18e],
            Shore::Water => {
                self.wake(x, y, radius);
                return;
            }
            Shore::IceHole => {
                self.ice_fishing_hole(x, y);
                return;
            }
        };
        self.bank(x, y, radius, shore, palette);
    }

    pub(super) fn ground_foothold(&mut self, x: i32, y: i32, radius: i32, shore: Shore) {
        // On an actual dry prairie or forest clearing, the two fighters
        // stand on one continuous ground plane, not raised lake islets.
        // A shallow irregular worn patch keeps the baseline visible.
        let (shade,edge,light)=match shore {
            Shore::Snow=>(0x86a9bd,0xb9d1dd,0xf3fbff),
            Shore::Wheat=>(0xb68248,0xd8b66c,0xf9e5a7),
            _=>(0x557d5d,0x7b9d68,0xc8dba4),
        };
        for dy in -6_i32..=6 {
            let half=radius/2-dy*dy*radius/144;
            let drift=(dy*7+x).rem_euclid(3)-1;
            self.wash(y+dy, x-half+drift, half*2, edge, 12-(dy.abs()/2));
            if dy>=-2&&dy<=3 {
                self.wash(y+dy,x-half/2,half,shade,12-dy.abs()*2);
            }
        }
        for (dx,dy,w) in [(-10,-4,6),(13,4,5),(-15,3,4),(9,-5,3)] {
            self.wash(y+dy,x+dx,w,light,17);
        }
        if shore==Shore::Snow {
            for (dx,dy) in [(-16,0),(-13,2),(17,-1),(19,1)] {
                self.wash(y+dy,x+dx,2,shade,14);
            }
        } else {
            for (dx,dy) in [(-19,1),(-15,-2),(18,1),(22,-1)] {
                self.ray((x+dx,y+dy),(x+dx-1,y+dy-2),edge);
            }
        }
    }

    pub(super) fn bank(&mut self, x: i32, y: i32, radius: i32, shore: Shore, palette: [Ink; 4]) {
        let [shade, edge, bed, sun] = palette;
        // Reach from the edge of the picture to the uneven tip of the bank.
        // Slightly different profiles on either side keep the inlet open.
        let near = x < WIDTH / 2;
        let profile: &[i32] = if near {
            &[
                13, 18, 25, 26, 29, 28, 32, 35, 35, 36, 33, 32, 28, 24, 23, 16, 11, 10, 5,
            ]
        } else {
            &[8, 18, 23, 28, 29, 32, 35, 36, 34, 31, 29, 22, 18, 9]
        };
        let top = y - profile.len() as i32 / 2;
        for (row, reach) in profile.iter().enumerate() {
            let extension = *reach * radius / 36;
            let (left, width) = if near {
                let left = self.columns().start;
                (left, x + extension + 1 - left)
            } else {
                (x - extension, self.columns().end - x + extension)
            };
            let py = top + row as i32;
            self.wash(py + 6, left, width, 0x264360, 9);
            self.span(left, py + 4, width, shade);
            self.span(left, py + 2, width, edge);
            self.span(left, py, width, if row < 2 { edge } else { bed });
            let ledge = if near { left + width - 5 } else { left };
            self.span(ledge, py, 5, if row < 2 { bed } else { sun });
        }
        self.contact_shadow(x, y, radius, edge, shade);
        self.span(x - radius / 3, y - 4, radius / 2, sun);
        self.span(x + radius / 3, y + 4, radius / 5, sun);

        let direction = if near { 1 } else { -1 };
        let tip = x + direction * (radius - 10);
        // A few broken stones mark the edge facing the water. Keep the
        // center plain so pale feet read against the contact shadow.
        for (offset, dy, r) in [(0, -1, 3), (-6, 1, 2), (4, 1, 1)] {
            let px = tip + direction * offset;
            self.span(px - r, y + dy + 1, r * 2 + 1, edge);
            self.span(px - r, y + dy, r * 2, sun);
        }
        if matches!(shore, Shore::Grass | Shore::Wheat) {
            for (offset, height) in [(2, 3), (7, 5), (11, 3), (16, 4)] {
                let px = tip - direction * offset;
                let py = y - 3 - offset / 6;
                self.ray((px, py), (px - 2, py - height), shade);
                self.ray((px, py), (px + 2, py - height + 1), edge);
                self.span(px - 1, py, 3, edge);
                self.span(px - 2, py - height, 1, sun);
            }
        }
        if shore == Shore::Grass && near {
            self.cattails();
        } else if shore == Shore::Rock || shore == Shore::Snow {
            for (offset, height) in [(4, 3), (11, 5), (17, 2)] {
                let px = if near { offset } else { WIDTH - offset };
                let py = top + 4;
                for i in 0..height {
                    let r = height - i / 2;
                    self.span(px - r, py - i, 2 * r + 1, shade);
                    self.span(px - r, py - i, r + i / 2, edge);
                    self.span(px - r, py - i, 1, sun);
                }
                self.span(px - height / 2, py - height, height, sun);
            }
        }
    }

    fn cattails(&mut self) {
        for (x, y, lean) in [(2, 76, -1), (7, 69, 1), (12, 73, -2)] {
            let root = x + lean;
            let x = x + Self::orbit(self.1 + lean, 1).1;
            self.ray((root, 90), (x, y), 0x275c57);
            self.post(x, y, 2, 6, 0x784344);
            self.post(x, y, 1, 4, 0xd28455);
            self.span(x, y - 1, 1, 0xe9c46d);
        }
        for (x, top, bend) in [
            (3, 79, 4),
            (6, 76, -4),
            (9, 80, -5),
            (12, 77, 4),
            (13, 82, 6),
        ] {
            let bend = bend + Self::orbit(self.1 + x / 5, 1).1;
            self.ray((x, 90), (x + bend, top), 0x22645a);
            self.ray((x + 1, 90), (x + bend, top + 2), 0x619949);
        }
        self.span(0, 91, 15, 0x64a267);
        self.span(10, 92, 8, 0x64a267);
    }

    fn contact_shadow(&mut self, x: i32, y: i32, radius: i32, edge: Ink, shade: Ink) {
        // Broad flat ends keep the tiny oval from tapering to a single pixel.
        let depth = (radius / 14).max(1);
        for dy in -depth..=depth {
            let half = radius / 2 - dy * dy * radius / (5 * depth * depth);
            self.span(x - half, y + 1 + dy, half * 2 + 1, edge);
        }
        self.span(x - radius / 3, y + 1, 2 * (radius / 3) + 1, shade);
    }

    fn ice_fishing_hole(&mut self, x: i32, y: i32) {
        // Only a real rod cast at an authenticated authored opening uses
        // this tiny dark pool. A snow lip and blue ice wall ring hold the
        // water, with a little confined movement and no open-lake wake.
        self.oval(x, y + 2, 16, 5, 0x7faec6);
        self.oval(x, y + 1, 15, 5, 0xe6f4f8);
        self.oval(x, y + 1, 12, 4, 0x507e9e);
        self.oval(x, y, 10, 3, 0x1a496a);
        self.span(x - 7, y + 1, 14, 0x316a89);
        let ripple = Self::orbit(self.1, 2).1;
        self.span(x - 6 + ripple, y + 1, 6, 0x88b9cc);
        self.span(x - 5, y - 4, 9, 0xf1fbff);
    }

    fn wake(&mut self, x: i32, y: i32, radius: i32) {
        self.contact_shadow(x, y, radius, 0x518fa4, 0x396c87);
        let swell = Self::orbit(self.1, 4).1;
        for side in [-1, 1] {
            for (dy, inset, width) in [
                (-3, 15, 8),
                (-2, 9, 6),
                (0, 6, 4),
                (1, 4, 3),
                (2, 7, 6),
                (3, 12, 8),
                (4, 19, 9),
                (5, 26, 10),
            ] {
                let px = x + side * (radius - inset);
                let left = if side < 0 { px } else { px - width };
                self.wash(y + dy, left, width, 0xd2faff, 19 + side * swell);
            }
        }
        self.wash(y + 6, x - 12, 22, 0xd2faff, 12 - swell);
    }
}
