//! Timber finishes stay within one already claimed residential quadrant.
//! In particular the open aisle beneath the window gets no new geometry.

use bevy::math::Vec3;
use crystal_render_api::VisualTileSource;
use crystal_render_api::timber;

use super::rooms::Piece;
use super::{BRASS, CEDAR, CREAM, HONEY, INDIGO, Joinery, TEAL, WALNUT, Wood};
use crate::mesh::modeled_dungeons::cave_hatch;

impl Joinery<'_> {
    /// A chamfered shaft in the same local units as the squared joinery.
    pub(super) fn rail(&mut self, from: [f32; 3], to: [f32; 3], width: f32, color: Wood) {
        let [start, end] = [from, to].map(|p| Vec3::from_array(self.point(p)));
        let diameter = width * self.grid.tile_width.min(self.grid.tile_height);
        cave_hatch::beam(
            &mut self.mesh.solid,
            start,
            end,
            diameter,
            diameter,
            [color[0], color[1], color[2], 1.],
        );
    }

    pub(super) fn finish(&mut self, map: &str, cell: &VisualTileSource, piece: Piece) {
        let name = cell.tileset_id.as_ref();
        if !name.starts_with("mn_home_") {
            return;
        }
        let accent = match map {
            "MnDuluthPotteryHouse"
            | "MnMinneapolisArtsStudio"
            | "MnMinneapolisMusicRoom"
            | "MnGrandMaraisArtistHouse" => [0.51, 0.055, 0.091],
            "MnStPaulCapitolArchive"
            | "MnMinneapolisBookbinder"
            | "MnStPaulSummitPressHouse"
            | "MnDuluthReadingHall1F"
            | "MnDuluthReadingHall2F" => INDIGO,
            _ if name.starts_with("mn_home_traditional_house_") => TEAL,
            _ => CEDAR,
        };
        let left = cell.subtile_column == 0;
        match piece {
            Piece::Panel => {
                // One chamfered post on each outer jamb, with a pegged knee
                // brace. Paired quadrants leave a clear span over the picture.
                let (x, end) = if left { (0.11, 0.75) } else { (1.89, 1.25) };
                self.rail([x, 0.28, 1.91], [x, 3.82, 1.38], 0.18, CEDAR);
                self.rail([x, 3.01, 1.55], [end, 3.76, 1.43], 0.14, HONEY);
                self.timber([x, 3.1, 1.63], [0.09, 0.09, 0.06], BRASS);
                self.timber([1., 3.94, 0.75], [2., 0.08, 1.24], accent);
            }
            Piece::Display => {
                let x = if left { 0.09 } else { 1.91 };
                self.rail([x, 0.15, 1.92], [x, 2., 1.85], 0.15, HONEY);
                self.timber([1., 2.15, 1.8], [2., 0.08, 0.36], accent);
            }
            Piece::Table => {
                self.timber([1., 0.76, 1.78], [1.55, 0.21, 0.15], accent);
                for (x, end) in [(0.24, 0.76), (1.76, 1.24)] {
                    self.rail([x, 0.25, 1.76], [end, 0.8, 1.76], 0.12, HONEY);
                }
            }
            Piece::Counter | Piece::Chest => {
                for y in [0.21, 0.92] {
                    self.timber([1., y, 1.97], [1.82, 0.09, 0.05], accent);
                }
                for x in [0.13, 1.87] {
                    self.timber([x, 0.59, 1.965], [0.09, 0.7, 0.06], HONEY);
                }
            }
            Piece::Bed if timber::drawing(cell.tile_index).is_some_and(|d| d.name == "pillow") => {
                self.timber([1., 1.26, 0.1], [1.76, 0.57, 0.18], accent);
                for x in [0.12, 1.88] {
                    self.rail([x, 0.03, 0.13], [x, 1.68, 0.13], 0.21, WALNUT);
                    self.timber([x, 1.7, 0.13], [0.22, 0.1, 0.22], HONEY);
                }
                self.timber([1., 1.09, 0.92], [1.51, 0.15, 1.18], CREAM);
                self.mat([0.24, 0.33, 1.76, 1.51], 1.17, [0.24, 0.33, 1.76, 1.51]);
            }
            Piece::Planter | Piece::Bed => {}
        }
    }
}
