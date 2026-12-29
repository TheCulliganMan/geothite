//! Northstar's platform-scale Glacier Line car. Its origin is the middle
//! of the 160 x 32 drawing. The vestibules open over the original door
//! cells and the undercarriage is split around those openings.
use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};

use crate::mesh::{GridGeometry, SurfaceMeshData, housewares};
use crate::model_storage::{include_model, pieces};
use crate::train_station::source::Match;
use crate::train_station_models::door_motion;

pub(in crate::mesh) struct Streamliner {
    body: pieces::Piece,
    truck: pieces::Piece,
    doors: [pieces::Piece; 2],
}

impl Streamliner {
    pub(in crate::mesh) fn get() -> Option<&'static Self> {
        static STOCK: OnceLock<Option<Streamliner>> = OnceLock::new();
        STOCK.get_or_init(|| {
            let mut car =
                pieces::read(include_model!("models/northstar_rail/streamliner.glb"), 156_000)?;
            Some(Self {
                body: car.remove("Glacier")?,
                truck: car.remove("Bogie")?,
                doors: [car.remove("West")?, car.remove("East")?],
            })
        }).as_ref()
    }

    fn position(g: &GridGeometry, p: &Match) -> (Vec3, Vec3) {
        let (west, _, north, _) = g.bounds(p.column, p.row);
        let unit = housewares::unit(g);
        let anchor = Vec3::new(west, 0., north) + Vec3::new(80., 0., 16.) * unit;
        (anchor, unit)
    }

    pub(in crate::mesh) fn body(&self, mesh: &mut SurfaceMeshData, g: &GridGeometry, p: &Match) {
        let (at, unit) = Self::position(g, p);
        housewares::place(mesh, &self.body, at, unit, Quat::IDENTITY, false);
        for x in [-59., -21., 21., 59.] {
            let truck = at + Vec3::X * (x * unit.x);
            housewares::place(mesh, &self.truck, truck, unit, Quat::IDENTITY, false);
        }
    }

    pub(in crate::mesh) fn doors(
        &self,
        mesh: &mut SurfaceMeshData,
        g: &GridGeometry,
        p: &Match,
        open: f32,
    ) -> bool {
        if !open.is_finite() {
            return false;
        }
        let (at, unit) = Self::position(g, p);
        let (plug, slide) = door_motion(open);
        let distance = 4.021 + 8.598 * slide;
        let face = 14.143 + 1.338 * plug;
        for x in [-40., 40.] {
            for (piece, offset) in self.doors.iter().zip([-distance, distance]) {
                let leaf = at + Vec3::new(x + offset, 0., face) * unit;
                housewares::place(mesh, piece, leaf, unit, Quat::IDENTITY, false);
            }
        }
        true
    }
}
