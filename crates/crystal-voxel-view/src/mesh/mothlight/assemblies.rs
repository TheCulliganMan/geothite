//! A case, sign or machine occupies several consecutive drawings. Reject
//! clipped runs, even at the seam between two copies of the same block.

use bevy::math::{Quat, Vec3};
use crystal_render_api::timber::residence::Fitting;
use crystal_render_api::timber::storefront::{self, Display};
use crystal_render_api::timber::{self, Drawing, Mount};
use crystal_render_api::VisualTileSource;

use super::Joinery;
use crate::mesh::housewares::{self, Exhibit, Suite};

#[path = "studios.rs"]
mod studios;

#[derive(Clone, Copy)]
pub(super) enum Assembly {
    Fitted(Fitting),
    Shop(Display, [usize; 2]),
    Case(Exhibit),
    Sign(&'static str),
    Bench,
    Pair(Suite, &'static str),
}

impl Assembly {
    pub(super) fn assemble(drawing: Drawing) -> Option<Self> {
        let Drawing { name, mount } = drawing;
        match mount {
            Mount::Case(0, 0) => Exhibit::new(name).map(Self::Case),
            Mount::Marquee(0) if Suite::Recital.has(name) => Some(Self::Sign(name)),
            Mount::Single if name == "benchL" && Suite::Recital.has("bench") => Some(Self::Bench),
            Mount::Single => {
                let suite = match name {
                    "keys" => Suite::Recital,
                    "press" => Suite::Pressroom,
                    _ => return None,
                };
                suite.has(name).then_some(Self::Pair(suite, name))
            }
            _ => None,
        }
    }

    pub(super) fn size(self) -> (usize, usize) {
        match self {
            Self::Shop(piece, _) => {
                let [w, d] = piece.size();
                (2 * w, 2 * d)
            }
            Self::Fitted(piece) => {
                let [w, d] = piece.size();
                (2 * w, 2 * d)
            }
            Self::Case(_) => (4, 4),
            Self::Sign(_) => (8, 2),
            Self::Bench | Self::Pair(..) => (4, 2),
        }
    }

    pub(super) fn matches(self, cell: &VisualTileSource, first: u16, x: usize, z: usize) -> bool {
        let expected = match self {
            Self::Shop(piece, at) => {
                return cell.metatile_id == first
                    && storefront::section(cell.tile_index) == Some((piece, at, [x / 2, z / 2]));
            }
            Self::Fitted(piece) => return piece.tag(x / 2, z / 2) == Some(cell.tile_index),
            Self::Case(exhibit) => {
                if cell.metatile_id != first {
                    return false;
                }
                Drawing { name: exhibit.name, mount: Mount::Case((x / 2) as u8, (z / 2) as u8) }
            }
            Self::Sign(name) => Drawing { name, mount: Mount::Marquee((x / 2) as u8) },
            Self::Bench => Drawing {
                name: if x < 2 { "benchL" } else { "benchR" },
                mount: Mount::Single,
            },
            Self::Pair(_, name) => {
                if usize::from(cell.subtile_column) != x || cell.metatile_id != first {
                    return false;
                }
                Drawing { name, mount: Mount::Single }
            }
        };
        timber::drawing(cell.tile_index) == Some(expected)
    }

    pub(super) fn place(self, room: &mut Joinery<'_>) {
        let (w, d) = self.size();
        room.floor(w, d);
        let unit = housewares::unit(&room.grid);
        let at = Vec3::from_array(room.point([w as f32 / 2., 0., d as f32 / 2.]));
        let out = &mut room.mesh.solid;
        let first = out.positions.len();
        match self {
            Self::Shop(piece, address) => studios::shop(piece, address, out, at, unit),
            Self::Fitted(piece) => studios::install(piece, out, at, unit),
            Self::Case(exhibit) => exhibit.place(out, at, unit),
            Self::Sign(node) => {
                Suite::Recital.attach(out, node, at, unit, Quat::IDENTITY);
            }
            Self::Bench => {
                Suite::Recital.attach(out, "bench", at, unit, Quat::IDENTITY);
            }
            Self::Pair(suite, node) => {
                suite.attach(out, node, at, unit, Quat::IDENTITY);
            }
        }
        out.cutaway_ranges.push(first..out.positions.len());
    }
}
