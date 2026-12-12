//! The galleries carry actual room art. The two ends of a window, bookshelf
//! or transformer share the same slope, so it reads as a single installation.

use super::fixture::{BRASS, CEDAR, CREAM, Fixture, INK, Pigment, STEEL, WALNUT};

impl Fixture<'_> {
    // Close the sides and back of a sloping display. The occupied tile itself
    // is the base. A side view should never see through a panel to the floor.
    pub(super) fn display(
        &mut self,
        [w, e]: [f32; 2],
        [top, n]: [f32; 2],
        [sill, s]: [f32; 2],
        frame: Pigment,
    ) {
        self.picture([w, e], [top, n], [sill, s]);
        self.face([[w, 0., n], [w, top, n], [e, top, n], [e, 0., n]], frame);
        self.face([[e, 0., s], [e, sill, s], [w, sill, s], [w, 0., s]], frame);
        self.face([[w, 0., s], [w, sill, s], [w, top, n], [w, 0., n]], frame);
        self.face([[e, 0., n], [e, top, n], [e, sill, s], [e, 0., s]], frame);
    }

    pub(super) fn astrolabe(&mut self, name: &str, h: f32) {
        // Set the dial toward the player, high enough to clear the adjoining
        // rail. The map owns all four glints and the dark/lit ink change.
        let enamel = match name {
            "sun" => [0.96, 0.29, 0.045],
            "moon" => [0.13, 0.64, 0.96],
            _ => [0.66, 0.25, 0.95],
        };
        self.display([0.75, 15.25], [h, 2.], [6., 14.], INK);
        self.block([0., 16., 0.1, 2.4, 0., 16.], STEEL);
        self.block([0., 16., 2.4, 3., 0., 16.], BRASS);
        self.block([0., 16., h - 1.2, h, 0.4, 2.1], BRASS);
        self.block([0., 16., 5., 6., 14., 15.5], BRASS);
        for x in [0., 15.25] {
            self.block([x, x + 0.75, 3., h + 0.5, 1., 3.], BRASS);
            self.block([x, x + 0.75, 3., 6.5, 13., 15.], BRASS);
            self.face(
                [
                    [x, h + 0.2, 2.],
                    [x, 6.2, 14.],
                    [x + 0.75, 6.2, 14.],
                    [x + 0.75, h + 0.2, 2.],
                ],
                enamel,
            );
        }
        // The status jewel uses the face's live enamel. This stays readable
        // when viewed from the approach, even with animation disabled.
        self.block([5., 11., 3., 5., 14., 15.6], INK);
        self.inlay([5.6, 10.4], [4.8, 15.65], [3.3, 15.65], [1.5, 6., 1.5, 9.]);
    }

    pub(super) fn crest(&mut self, name: &str, h: f32) {
        if name == "care" {
            // Varel stands immediately behind this inset on the rail.
            self.display([0., 16.], [h, 0.], [2., 16.], WALNUT);
            return;
        }
        let pillars = match name {
            "prairie" | "pine" | "lake" => CEDAR,
            "capitol" | "harbor" => [0.58, 0.73, 0.82],
            _ => STEEL,
        };
        self.display([1., 15.], [h - 2., 3.], [4., 14.], INK);
        for x in [0., 14.8] {
            self.block([x, x + 1.2, 0., h, 1., 4.8], pillars);
            self.block([x, x + 1.2, 0., 5., 4.8, 15.], pillars);
        }
        self.block([0., 16., 0., 3., 0., 16.], INK);
        self.block([0., 16., 3., 4.1, 0., 15.5], BRASS);
        self.block([0., 16., h - 2., h, 0., 3.3], BRASS);
        for x in [1.5, 8., 14.5] {
            self.drum([x, 1.6], [h, h + 2.], [1.25, 0.4], CREAM);
        }
    }

    pub(super) fn bay(&mut self, name: &str, room: &str, h: f32) {
        let (frame, molding) = match room {
            "MnStCloudGym" => (STEEL, [0.57, 0.76, 0.9]),
            "MnStPaulGym" if name != "library" => (STEEL, CREAM),
            _ => (WALNUT, CEDAR),
        };
        self.display([0., 16.], [h - 3., 3.], [5., 12.5], frame);
        self.block([0., 16., 0.1, 4., 0., 15.], frame);
        self.block([0., 16., 4., 5., 1., 15.8], molding);
        self.block([0., 16., 3.3, 4., 14.9, 15.6], BRASS);
        self.block([0., 16., h - 3., h, 0., 3.5], molding);
        self.block([0., 16., h - 1., h - 0.3, 3.4, 4.], BRASS);
        for x in [2., 6., 10., 14.] {
            self.block([x - 0.8, x + 0.8, 1.1, 3.3, 15., 15.5], molding);
        }
        // Frame only the outside edges of paired panes, never the center of
        // a mural. The frame also casts a narrow shadow along the sill.
        let x = if self.at[0] % 2 == 0 { 0. } else { 15. };
        self.block([x, x + 1., 0.3, h - 2., 1., 4.], frame);
        self.face(
            [
                [x, h - 2., 3.],
                [x, 5.3, 13.],
                [x + 1., 5.3, 13.],
                [x + 1., h - 2., 3.],
            ],
            molding,
        );
        if name == "pennant" {
            self.block([7., 9., h, h + 3., 1., 3.], BRASS);
            self.drum([8., 2.], [h + 3., h + 5.], [1.9, 0.5], CREAM);
        } else if room != "MnStCloudGym" {
            // One half of a paired arched fanlight over each court bay.
            let mut rise = [0.4, 3.6, 5.4, 6.3, 6.6];
            if self.at[0] % 2 == 1 {
                rise.reverse();
            }
            for (i, pair) in rise.windows(2).enumerate() {
                let x = 4. * i as f32;
                let left = h + pair[0];
                let right = h + pair[1];
                self.face(
                    [
                        [x, left, 3.],
                        [x, h, 3.],
                        [x + 4., h, 3.],
                        [x + 4., right, 3.],
                    ],
                    frame,
                );
                self.face(
                    [
                        [x, left, 0.],
                        [x, left, 3.5],
                        [x + 4., right, 3.5],
                        [x + 4., right, 0.],
                    ],
                    BRASS,
                );
                let top = left.min(right);
                self.block([x + 1.35, x + 2.65, h, top, 0.3, 3.2], molding);
            }
        }
    }

    pub(super) fn archive(&mut self, name: &str) {
        // The pediment and stacks are a single continuous 32px illustration.
        // Both pitched halves meet at a height of thirteen source pixels.
        let top = name == "archive_arch";
        let (n, s, high, low) = if top {
            (3., 16., 24., 13.)
        } else {
            (0., 13., 13., 2.)
        };
        self.display([0., 16.], [high, n], [low, s], WALNUT);
        if top {
            self.block([0., 16., 0.1, 25., 0.2, 3.], CEDAR);
            self.block([0., 16., 24., 25., 3., 4.], BRASS);
        } else {
            self.block([0., 16., 0.1, 2., 13., 16.], CEDAR);
            self.block([0., 16., 1.5, 2., 13., 15.], BRASS);
        }
        let x = if self.at[0] % 2 == 0 { 0. } else { 14.6 };
        self.face(
            [
                [x, high + 0.5, n],
                [x, low + 0.5, s],
                [x + 1.4, low + 0.5, s],
                [x + 1.4, high + 0.5, n],
            ],
            BRASS,
        );
    }

    pub(super) fn electrodes(&mut self, h: f32) {
        // Four brass terminals leave the moving discharge between them clear.
        self.block([0., 16., 0.1, 2., 0., 16.], INK);
        self.picture([0., 16.], [2.1, 0.], [2.1, 16.]);
        for x in [3., 13.] {
            for z in [4., 12.] {
                self.drum([x, z], [2., h - 0.8], [2.4, 1.6], STEEL);
                self.drum([x, z], [h - 0.8, h], [1.8, 1.6], BRASS);
                self.inlay(
                    [x - 1., x + 1.],
                    [h + 0.1, z - 1.],
                    [h + 0.1, z + 1.],
                    [x - 1., z - 1., x + 1., z + 1.],
                );
            }
        }
    }

    pub(super) fn machine(&mut self, name: &str, h: f32) {
        let rim = match name {
            "gear" => BRASS,
            "coil" => [0.08, 0.71, 0.82],
            "fan" => [0.42, 0.65, 0.82],
            _ => STEEL,
        };
        self.display([0., 16.], [h, 2.], [3., 13.], INK);
        self.block([0., 16., 0.2, 2.8, 0., 15.6], STEEL);
        self.block([0., 16., 2.8, 3.4, 12.9, 15.7], rim);
        self.block([0., 16., h - 1., h, 0., 2.], rim);
        match name {
            "coil" => {
                // Porcelain insulators and a double copper winding.
                for x in [2., 14.] {
                    self.block([x - 1., x + 1., h, h + 4., 0., 2.], CREAM);
                }
                for y in [h + 1., h + 2.5] {
                    self.block([0., 16., y, y + 0.8, 1.2, 2.4], [0.83, 0.32, 0.1]);
                }
            }
            "fan" | "gear" => {
                // Raise the hub over the stationary center of the rotor.
                self.drum([8., 7.5], [7., 10.7], [1.7, 1.2], STEEL);
                self.drum([8., 7.5], [10.7, 11.3], [1.25, 1.], BRASS);
            }
            "breaker" | "control" => {
                for x in [1., 3., 5., 7., 9., 11., 13.] {
                    self.block([x, x + 1., 0.7, 2., 15.6, 16.], INK);
                }
            }
            _ => {}
        }
    }

    pub(super) fn lantern(&mut self, h: f32) {
        let beacon = h > 20.;
        let base = if beacon { [0.64, 0.79, 0.89] } else { CEDAR };
        self.drum([8., 8.], [0.15, 2.], [7.6, 6.8], INK);
        self.drum([8., 8.], [2., h - 6.], [5.3, 3.2], base);
        if beacon {
            self.drum([8., 8.], [9., 12.], [4.8, 4.4], [0.75, 0.08, 0.06]);
        }
        self.drum([8., 8.], [h - 6., h - 5.], [5., 5.5], STEEL);
        self.block([4.6, 11.4, h - 5., h, 4.6, 11.4], INK);
        // Sample the beacon's own color. A lit lens never illuminates a
        // neighboring unearned victory, including the Harbor lighthouses.
        self.inlay(
            [5., 11.],
            [h - 0.1, 11.5],
            [h - 4.8, 11.5],
            [6., 3., 10., 7.],
        );
        self.drum([8., 8.], [h, h + 2.], [5.6, 3.], STEEL);
        self.inlay([6., 10.], [h + 2.1, 6.], [h + 2.1, 10.], [6., 3., 10., 7.]);
    }

    pub(super) fn fittings(&mut self, name: &str, room: &str, h: f32) {
        let (base, rim) = if matches!(room, "MnRochesterGym" | "MnMankatoGym") || name == "book" {
            (WALNUT, CEDAR)
        } else {
            (INK, STEEL)
        };
        match name {
            "post" => {
                self.block([1., 15., 0.1, 2.5, 1., 15.], rim);
                self.block([3., 13., 2.5, h - 2., 3., 13.], base);
                for x in [3., 12.] {
                    self.block([x, x + 1., 2.5, h - 2., 12.9, 13.5], BRASS);
                }
                self.block([1., 15., h - 2., h, 1., 15.], rim);
                self.picture([1., 15.], [h + 0.1, 1.], [h + 0.1, 15.]);
            }
            "rail" | "bench" | "barrier" | "grille" => {
                self.block([0., 16., 0.1, 1.3, 3., 13.], base);
                for x in [1., 6., 11.] {
                    self.block([x, x + 1.6, 1.3, h - 1., 6., 11.], rim);
                }
                self.block([0., 16., h - 1., h, 3., 13.], rim);
                self.picture([0., 16.], [h + 0.1, 3.], [h + 0.1, 13.]);
                if matches!(name, "barrier" | "grille") {
                    self.picture([0., 16.], [h, 13.1], [1.3, 13.1]);
                }
            }
            _ => {
                self.block([0., 16., 0.1, h - 1., 0., 16.], base);
                self.block([0., 16., h - 1., h, 0., 16.], rim);
                self.picture([0., 16.], [h + 0.1, 0.], [h + 0.1, 16.]);
            }
        }
    }
}
