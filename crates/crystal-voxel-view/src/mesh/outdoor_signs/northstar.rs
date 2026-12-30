//! A common cedar back, regional cast metalwork and the native atlas
//! inscription. Each plate fits the original live rectangular opening.
use std::sync::OnceLock;

use bevy::math::{IVec2, Quat, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use crate::mesh::SurfaceMeshData;
use crate::minnesota;
use crate::minnesota::habitat::Habitat;
use crate::model_storage::{include_model, pieces};
use crate::scenery_finish::SOURCE_PAINT_UV;

const FIGURES: [&str; 10] = [
    "Numeral0", "Numeral1", "Numeral2", "Numeral3", "Numeral4",
    "Numeral5", "Numeral6", "Numeral7", "Numeral8", "Numeral9",
];

pub(super) struct Board {
    frame: &'static str,
    relief: &'static str,
    number: Option<[usize; 2]>,
    snow: f32,
    pub(super) early_wood: bool,
    pub(super) garden_floor: bool,
    pub(super) rose_walk: Option<IVec2>,
    pub(super) wayside: Option<&'static str>,
    pub(super) headwaters: bool,
}

impl Board {
    pub(super) fn at(view: &VisualWorldFrame, tile: &VisualTile, binding: &super::Binding) -> Self {
        let owner = view.source_map_at(tile.column, tile.row);
        let at = view.source_grid_origin_at(tile.column, tile.row)
            + IVec2::new(tile.column as i32, tile.row as i32);
        let point = (at + IVec2::ONE).as_vec2().to_array();
        let number = minnesota::chunk(owner)
            .and_then(|map| map.strip_prefix("MnR"))
            .and_then(|route| route.parse::<usize>().ok())
            .filter(|id| (1..=20).contains(id))
            .map(|id| [id / 10, id % 10]);
        let (frame, relief) = match Habitat::at(owner, point) {
            Habitat::Iron => ("IronFrame", "IronRelief"),
            Habitat::Prairie => ("WheatFrame", "WheatRelief"),
            Habitat::Lakes | Habitat::Superior | Habitat::Fen | Habitat::Bottomland => {
                ("ShoreFrame", "ShoreRelief")
            }
            Habitat::Town => ("TownFrame", "TownRelief"),
            _ => ("PineFrame", "PineRelief"),
        };
        Self {
            frame,
            relief,
            number,
            snow: minnesota::frame_snow_cover(view, owner, point),
            wayside: super::waysides::at(owner, at),
            rose_walk: (owner == "MnR04C00R00"
                && matches!((binding.tileset, binding.block),
                    ("park", 0x15 | 0x17) | ("mn_river_park", 0x73)
                )).then_some(at),
            // Keep the native inscription on plain wood in canoe country.
            early_wood: owner.starts_with("MnBoundarySafariC")
                || matches!(owner, "MnBoundaryWaters" | "MnPreservePineEntry")
                || super::early_wood_site(owner, at.to_array(), binding),
            headwaters: owner == "MnLakeItasca"
                && at.to_array() == [38, 42]
                && binding.block == 0x78
                && binding.origin == [2, 2],
            garden_floor: owner == "MnWinona" && at.to_array() == [24, 20]
                && binding.block == 0x45 && binding.origin == [0, 0],
        }
    }

    pub(super) fn append(
        &self,
        mesh: &mut SurfaceMeshData,
        [west, east, north, south]: [f32; 4],
        height: f32,
        [left, right, bottom, top, front]: [f32; 5],
    ) -> Option<()> {
        static COLLECTION: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        let parts = COLLECTION
            .get_or_init(|| {
                pieces::read(
                    include_model!("models/northstar_architecture/waymarkers.glb"),
                    180_000,
                )
            })
            .as_ref()?;
        let anchor = Vec3::new((west + east) * 0.5, 0., north + (south - north) * front);
        let scale = Vec3::new((east - west) / 1.88, height / 1.95, (south - north) / 0.57);
        let mut place = |part: &pieces::Piece, offset: Vec3, size: Vec3| {
            let origin = anchor + offset * scale;
            part.append(mesh, origin, size * scale, Quat::IDENTITY, |p, n, base, _| {
                let h = (origin.y + p.y) / height;
                let wash = 0.62 + 0.38 * (h * 2.85).clamp(0., 1.);
                let start = if self.early_wood { 0.932 } else { 0.872 };
                let frost = self.snow * ((h - start) * 28.).clamp(0., 1.)
                    * ((n.y - 0.37) * 1.73).clamp(0., 1.);
                let color = (base * wash).lerp(Vec3::new(0.78, 0.88, 0.97), frost);
                (color, SOURCE_PAINT_UV)
            });
        };
        if self.early_wood {
            place(parts.get("VillageOak")?, Vec3::ZERO, Vec3::ONE);
            return Some(());
        }
        // Resolve every part before emitting geometry. A missing asset can
        // fall back to its ordinary sign without leaving a partial frame.
        let cedar = parts.get("Cedar")?;
        let frame = parts.get(self.frame)?;
        let relief = parts.get(self.relief)?;
        let window = parts.get("Window")?;
        let badge = if let Some([a, b]) = self.number {
            (parts.get(FIGURES[a])?, Some(parts.get(FIGURES[b])?))
        } else {
            (parts.get("Compass")?, None)
        };
        place(cedar, Vec3::ZERO, Vec3::ONE);
        place(frame, Vec3::ZERO, Vec3::ONE);
        place(
            window,
            Vec3::new((left + right - 1.) * 0.94, (top + bottom) * 0.975, 0.),
            Vec3::new((right - left) * 1.88, (top - bottom) * 1.95, 1.),
        );
        if bottom < 0.5 {
            // The long inscription occupies the full panel. Split the
            // relief into two wings, clear of the live lettering.
            for side in [-1., 1.] {
                place(relief, Vec3::new(side * 0.567, 0.189, 0.021), Vec3::new(0.294, 0.464, 0.475));
            }
        } else {
            place(relief, Vec3::ZERO, Vec3::ONE);
        }
        if let Some(second) = badge.1 {
            place(badge.0, Vec3::new(-0.108, 0.525, 0.036), Vec3::ONE);
            place(second, Vec3::new(0.108, 0.525, 0.036), Vec3::ONE);
        } else {
            place(badge.0, Vec3::new(0., 0.525, 0.036), Vec3::ONE);
        }
        if self.has_snow() {
            self.snow_cap(mesh, anchor, scale);
        }
        Some(())
    }
    pub(super) fn has_snow(&self) -> bool {
        self.snow >= 0.5
    }

    fn snow_cap(&self, mesh: &mut SurfaceMeshData, anchor: Vec3, scale: Vec3) {
        // Follow the standing seams in build-northstar-waymarkers. The
        // two insets leave the brass ridge and the drip edges uncovered.
        let pitch = match self.frame {
            "PineFrame" => 0.129,
            "WheatFrame" => 0.086,
            "IronFrame" => 0.032,
            "ShoreFrame" => 0.074,
            _ => 0.064,
        };
        let pt = |x, z: f32, span| {
            let rise = pitch * (1. - (z - 0.167).abs() / span);
            anchor + scale * Vec3::new(x, 1.797 + rise, -z)
        };
        for (a, b, span) in [(-0.027, 0.137, 0.206), (0.191, 0.347, 0.192)] {
            let quad = [pt(-0.906, a, span), pt(0.906, a, span),
                        pt(0.906, b, span), pt(-0.906, b, span)];
            let n = (quad[1] - quad[0]).cross(quad[3] - quad[0]).normalize_or_zero();
            crate::mesh::append_quad(
                mesh, quad.map(|v| v.to_array()), n.to_array(),
                [SOURCE_PAINT_UV; 4], [0.78, 0.88, 0.97, 1.],
            );
        }
    }
}
