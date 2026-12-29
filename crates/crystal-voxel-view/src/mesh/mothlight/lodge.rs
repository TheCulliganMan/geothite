//! North Shore dining groups, continuous carved panels and quilted cedar beds.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};
use crystal_render_api::VisualTileSource;
use crystal_render_api::timber::Pane;

use super::{Joinery, Part, windows};
use crate::mesh::housewares::{self, Suite};


fn panel(name: &'static str, yaw: f32) -> Option<Part> {
    Suite::Eaves.has(name).then_some(Part::Hall(Feature::Panel(name, yaw)))
}

fn casement(view: &'static str, yaw: f32) -> Option<Part> {
    let opening = windows::assemble(Pane { view, width: 2, column: 0 })?;
    Suite::Eaves.has("Brace").then_some(Part::Hall(Feature::Window(opening, yaw)))
}

pub(super) fn hall(cell: &VisualTileSource, x: i32, z: i32) -> Option<Part> {
    if matches!(cell.metatile_id, 0x40 | 0x6b) {
        return Some(Part::Cedar);
    }
    // The top half is the aisle to both bookcases, including the cake clue.
    if matches!(cell.metatile_id, 0x51 | 0x43) {
        let recipes = cell.metatile_id == 0x51;
        let models = if recipes { ["Recipes", "Cookbook"] } else { ["Gingham", "Sifter"] };
        return (cell.subtile_column == 0 && cell.subtile_row == 2
            && models.iter().all(|&m| Suite::Cookbooks.has(m))
            && (!recipes || Suite::Library.has("stack")))
            .then_some(Part::Shelf);
    }
    if cell.subtile_column != 0 || cell.subtile_row != 0 {
        return None;
    }
    let turn = if x == 0 { FRAC_PI_2 } else { -FRAC_PI_2 };
    Some(match cell.metatile_id {
        0x45 if z == 56 && matches!(x, 0 | 48)
            && Suite::Eaves.has("Sill") && Suite::Eaves.has("Cap") => Part::Hall(Feature::Corner),
        0x41 | 0x45 if z == 56 => return panel("Sill", PI),
        0x41 | 0x45 if z == 0 => return panel("Mullion", 0.),
        0x45 => return panel("Star", turn),
        0x44 | 0x52 => {
            let view = match z.div_euclid(4) {
                4 => "isleView2x0",
                5 => "isleView2x5",
                7 => "isleView2x3",
                8 => "isleView2x1",
                10 => "isleView2x4",
                11 => "isleView2x6",
                _ => "isleView2x3",
            };
            return casement(view, turn);
        }
        0x50 if Suite::Eaves.has("Stair") => Part::Hall(Feature::Steps("Stair")),
        0x4f if Suite::Marquetry.has("Exit") => Part::Hall(Feature::Rug("Exit", 0.)),
        0x42 | 0x63 if ["Linen", "Bentwood", "Lamp", "Raspberry", "Napkins"]
            .iter().all(|&m| Suite::Supper.has(m)) => Part::Dining,
        0x46 if Suite::Vault.has("Vault") && Suite::Hearth.has("Coals") => Part::Hall(Feature::Vault),
        0x53 if Suite::Marquetry.has("Gallery") && Suite::Marquetry.has("Inlay") => {
            Part::Hall(Feature::Gallery)
        }
        0x62 if Suite::Marquetry.has("Runner") => Part::Hall(Feature::Rug("Runner", 0.)),
        0x67 if Suite::Marquetry.has("Crest") => Part::Hall(Feature::Rug("Crest", 0.)),
        id @ (0x68 | 0x69) if Suite::Marquetry.has("Border") => {
            Part::Hall(Feature::Rug("Border", if id == 0x68 { 0. } else { PI }))
        }
        _ => return None,
    })
}
pub(super) fn loft(cell: &VisualTileSource, x: i32, z: i32) -> Option<Part> {
    if cell.metatile_id == 0x40 {
        return Some(Part::Cedar);
    }
    if cell.subtile_column != 0 || cell.subtile_row != 0 {
        return None;
    }
    let turn = if x == 0 { FRAC_PI_2 } else { -FRAC_PI_2 };
    Some(match cell.metatile_id {
        0x43 | 0x46 | 0x48 if Suite::LoftBeds.has("Cedar") => Part::Bed,
        0x45 if Suite::Eaves.has("Landing") => Part::Hall(Feature::Steps("Landing")),
        0x4b if Suite::Eaves.has("Pair") => Part::Hall(Feature::Pair),
        0x42 | 0x4a if z == 20 => return panel("Sill", PI),
        0x42 => return panel("Star", 0.),
        0x4a => return panel("Mullion", if z == 0 { 0. } else { turn }),
        0x41 if z == 4 => return casement(match x {
            0 => "isleView2x0",
            8 => "isleView2x1",
            16 => "isleView2x2",
            24 => "isleView2x3",
            _ => "isleView2x4",
        }, 0.),
        0x41 => return casement(if x == 0 { "isleView2x5" } else { "isleView2x6" }, turn),
        _ => return None,
    })
}

impl Joinery<'_> {
    pub(super) fn dining(&mut self, clue: bool, napkins: bool) {
        self.floor(8, 8);
        let at = Vec3::from_array(self.point([4., 0., 4.]));
        let unit = housewares::unit(&self.grid);
        let out = &mut self.mesh.solid;
        let set = Suite::Supper;
        let first = out.positions.len();
        set.attach(out, "Linen", at, unit, Quat::IDENTITY);
        let cloth = at + unit * Vec3::Y * 14.781;
        set.attach(out, "Lamp", cloth, unit, Quat::IDENTITY);
        if clue {
            // The northwest plate sits on the read event at (3, 13).
            let plate = cloth + unit * Vec3::new(-7.26, 0., -7.26);
            set.attach(out, "Raspberry", plate, unit, Quat::IDENTITY);
        } else if napkins {
            set.attach(out, "Napkins", cloth, unit, Quat::IDENTITY);
        }
        out.cutaway_ranges.push(first..out.positions.len());
        // Chairs occupy the four offset wall squares. Leave all corners open.
        for (x, z, yaw) in [
            (-8., -24., 0.),
            (24., -8., -FRAC_PI_2),
            (8., 24., PI),
            (-24., 8., FRAC_PI_2),
        ] {
            let start = out.positions.len();
            let chair = at + unit * Vec3::new(x, 0., z);
            set.attach(out, "Bentwood", chair, unit, Quat::from_rotation_y(yaw));
            out.cutaway_ranges.push(start..out.positions.len());
        }
    }


    pub(super) fn shelf(&mut self, recipes: bool) {
        self.floor(4, 2);
        let unit = housewares::unit(&self.grid);
        let at = Vec3::from_array(self.point([2., 0., 1.]));
        let out = &mut self.mesh.solid;
        let start = out.positions.len();
        let model = if recipes { "Recipes" } else { "Gingham" };
        Suite::Cookbooks.attach(out, model, at, unit, Quat::IDENTITY);
        let top = |x, z| at + unit * Vec3::new(x, 13.785, z);
        if recipes {
            Suite::Cookbooks.attach(
                out, "Cookbook", top(-7.716, -0.076), unit, Quat::from_rotation_y(-0.104),
            );
            Suite::Library.attach(
                out, "stack", top(7.551, -0.115), unit, Quat::from_rotation_y(0.173),
            );
        } else {
            Suite::Cookbooks.attach(out, "Sifter", top(-6.089, 0.), unit, Quat::IDENTITY);
        }
        out.cutaway_ranges.push(start..out.positions.len());
    }

    pub(super) fn bed(&mut self) {
        self.floor(4, 8);
        let at = Vec3::from_array(self.point([2., 0., 4.]));
        let unit = housewares::unit(&self.grid);
        let frame = &mut self.mesh.solid;
        let start = frame.positions.len();
        Suite::LoftBeds.attach(frame, "Cedar", at, unit, Quat::IDENTITY);
        frame.cutaway_ranges.push(start..frame.positions.len());
        self.quilt();
    }

    fn quilt(&mut self) {
        // The 16 by 24 star field runs across both blocks. Map it once,
        // gathering the outer rows into the mattress beneath the linen.
        let seam = |i: f32, j: f32| {
            let x = (i - 8.) / 8.;
            let v = j / 24.;
            let top = 13.284 + 0.817 * (1. - x * x) - 2.471 * x.powi(10) - 2.786 * v.powi(14);
            let h = top + 0.167 * (i * 1.341 + j * 0.436).sin() + 0.15 * (j * 1.397).cos();
            [2. + x * 13.307 / 8., h / 8., 4. + (38.186 * v - 10.565) / 8.]
        };
        let first = self.mesh.textured.positions.len();
        for row in 0..24 {
            for col in 0..16 {
                let (i, j) = (col as f32, row as f32);
                let (u, v) = (1. + i / 8., 3. + j / 8.);
                self.panel(
                    [u, v, u + 0.125, v + 0.125],
                    [seam(i, j), seam(i, j + 1.), seam(i + 1., j + 1.), seam(i + 1., j)],
                );
            }
        }
        let sheet = &mut self.mesh.textured;
        sheet.cutaway_ranges.push(first..sheet.positions.len());
    }

}

#[derive(Clone, Copy)]
pub(super) enum Feature {
    Gallery,
    Vault,
    Rug(&'static str, f32),
    Steps(&'static str),
    Pair,
    Window(windows::Opening, f32),
    Panel(&'static str, f32),
    Corner,
}

impl Feature {
    pub(super) fn size(self) -> (usize, usize) {
        match self {
            Self::Gallery => (20, 12),
            Self::Vault => (12, 12),
            Self::Pair => (16, 8),
            Self::Rug(..) | Self::Steps(_) | Self::Window(..) | Self::Panel(..) | Self::Corner => (4, 4),
        }
    }

    pub(super) fn matches(self, first: u16, id: u16, x: usize, z: usize) -> bool {
        // The hall panels are packed row-major, with separate runs for
        // the central stone surround and each of the two gallery walls.
        let (width, _) = self.size();
        id == first + (z / 4 * (width / 4) + x / 4) as u16
    }

    pub(super) fn install(self, frame: &mut Joinery<'_>) {
        let (w, d) = self.size();
        let unit = housewares::unit(&frame.grid);
        let center = Vec3::from_array(frame.point([w as f32 * 0.5, 0., d as f32 * 0.5]));
        if matches!(self, Self::Rug(..) | Self::Pair | Self::Steps(_)) {
            frame.floor(w, d);
        }
        let out = &mut frame.mesh.solid;
        let start = out.positions.len();
        match self {
            Self::Rug(name, yaw) => {
                Suite::Marquetry.attach(out, name, center, unit, Quat::from_rotation_y(yaw));
                return;
            }
            Self::Pair => {
                Suite::Eaves.attach(out, "Pair", center, unit, Quat::IDENTITY);
                return;
            }
            Self::Steps(name) => {
                // The ladder trigger is the northwest square of this block.
                let at = center - Vec3::new(8., 0., 8.) * unit;
                Suite::Eaves.attach(out, name, at, unit, Quat::IDENTITY);
                return;
            }
            Self::Corner => {
                let sill = center - unit * Vec3::Z * 8.;
                let post = center - unit * Vec3::Z * 15.072;
                Suite::Eaves.attach(out, "Sill", sill, unit, Quat::from_rotation_y(PI));
                Suite::Eaves.attach(out, "Cap", post, unit, Quat::IDENTITY);
            }
            Self::Window(_, yaw) | Self::Panel(_, yaw) => {
                let turn = Quat::from_rotation_y(yaw);
                let at = center + turn * Vec3::Z * unit * 8.;
                if let Self::Panel(node, _) = self {
                    Suite::Eaves.attach(out, node, at, unit, turn);
                } else if let Self::Window(opening, _) = self {
                    Suite::Eaves.attach(out, "Brace", at, unit, turn);
                    opening.place(out, at, unit, turn);
                }
            }
            Self::Gallery | Self::Vault => {
                // The visitor reads the mural from the south edge of row seven.
                let at = center + unit * Vec3::Z * 48.;
                if matches!(self, Self::Gallery) {
                    for node in ["Gallery", "Inlay"] {
                        Suite::Marquetry.attach(out, node, at, unit, Quat::IDENTITY);
                    }
                } else {
                    Suite::Vault.attach(out, "Vault", at, unit, Quat::IDENTITY);
                    let grate = at + unit * Vec3::new(0., -1.746, -16.916);
                    Suite::Hearth.attach(out, "Coals", grate, unit * 2.191, Quat::IDENTITY);
                }
            }
        }
        out.cutaway_ranges.push(start..out.positions.len());
    }
}
