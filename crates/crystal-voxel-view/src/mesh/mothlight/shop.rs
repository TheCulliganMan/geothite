//! Face the adding machine toward its customer, and turn the cases at
//! the ends of aisles without changing the service counter footprint.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};
use crystal_render_api::VisualTileSource;

use super::Joinery;
use crate::mesh::housewares::{self, Stand};

impl Joinery<'_> {
    pub(super) fn shop_wall(&mut self, name: &str) -> bool {
        let wall = housewares::Suite::RetailWall;
        if !wall.has("Wainscot") || !wall.has(name) {
            return false;
        }
        self.floor(2, 2);
        let at = Vec3::from_array(self.point([1., 0., 1.]));
        let unit = housewares::unit(&self.grid);
        let out = &mut self.mesh.solid;
        let first = out.positions.len();
        wall.attach(out, "Wainscot", at, unit, Quat::IDENTITY);
        wall.attach(out, name, at, unit, Quat::IDENTITY);
        out.cutaway_ranges.push(first..out.positions.len());
        if name.starts_with("Picture") {
            // Leave the two interior joins unbroken. Each piece keeps
            // its own source pixels, including local palette changes.
            let left = if matches!(name, "Picture" | "PictureLeft") { 0.128 } else { 0. };
            let right = if matches!(name, "Picture" | "PictureRight") { 1.872 } else { 2. };
            self.panel(
                [0., 0., 2., 2.],
                [
                    [left, 3.431, 1.338],
                    [left, 1.648, 1.338],
                    [right, 1.648, 1.338],
                    [right, 3.431, 1.338],
                ],
            );
        }
        true
    }

    pub(super) fn stock(
        &mut self,
        map: &str,
        cell: &VisualTileSource,
        name: &'static str,
        back: bool,
        low: bool,
    ) -> bool {
        let Some(stand) = Stand::stocked(map, name, back, low) else { return false };
        let turn = match (name, cell.metatile_id) {
            ("storeTill" | "storeBell", _) | ("storeLedger", 0x27) | ("storeCounter", 0x22) => {
                Quat::from_rotation_y(FRAC_PI_2)
            }
            ("storeLedger", 0x08) => Quat::from_rotation_y(-FRAC_PI_2),
            ("storeCounter", 0x0a) => Quat::from_rotation_y(FRAC_PI_2),
            (_, 0x0b) => Quat::from_rotation_y(FRAC_PI_2),
            (_, 0x07 | 0x12 | 0x23 | 0x28) => Quat::from_rotation_y(-FRAC_PI_2),
            _ => Quat::IDENTITY,
        };
        let at = Vec3::from_array(self.point([1., 0., 1.]));
        let unit = housewares::unit(&self.grid);
        self.floor(2, 2);
        let out = &mut self.mesh.solid;
        let first = out.positions.len();
        stand.attach(out, at, unit, turn);
        out.cutaway_ranges.push(first..out.positions.len());
        true
    }
}
