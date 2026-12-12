//! Timber finishes stay within one already claimed residential quadrant.
//! In particular the open aisle beneath the window gets no new geometry.

use bevy::prelude::Vec3;
use crystal_render_api::VisualTileSource;
use crystal_render_api::timber::{self, Detail};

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
        let detail = timber::detail(cell.tile_index);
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
                if detail == Some(Detail::Lantern) {
                    self.timber([1., 2.33, 1.7], [0.62, 1.32, 0.45], WALNUT);
                    self.panel(
                        [0.63, 0.38, 1.37, 1.25],
                        [
                            [0.68, 3., 1.94],
                            [0.68, 1.65, 1.94],
                            [1.32, 1.65, 1.94],
                            [1.32, 3., 1.94],
                        ],
                    );
                    for y in [1.64, 3.04] {
                        self.timber([1., y, 1.7], [0.76, 0.12, 0.58], BRASS);
                    }
                }
            }
            Piece::Display => {
                let x = if left { 0.09 } else { 1.91 };
                self.rail([x, 0.15, 1.92], [x, 2., 1.85], 0.15, HONEY);
                self.timber([1., 2.15, 1.8], [2., 0.08, 0.36], accent);
                match detail {
                    Some(Detail::Books) => self.books(2.12, 0.94),
                    Some(Detail::Spools) => {
                        for (x, color) in [(0.51, INDIGO), (1., CEDAR), (1.49, TEAL)] {
                            self.rail([x, 2.12, 0.98], [x, 2.23, 0.98], 0.4, HONEY);
                            self.rail([x, 2.23, 0.98], [x, 2.66, 0.98], 0.31, color);
                            self.rail([x, 2.66, 0.98], [x, 2.74, 0.98], 0.4, HONEY);
                        }
                    }
                    Some(Detail::Jar | Detail::Lantern) => {
                        let glaze = if detail == Some(Detail::Jar) {
                            TEAL
                        } else {
                            CREAM
                        };
                        self.rail([1., 2.12, 0.93], [1., 2.73, 0.93], 0.67, glaze);
                        self.rail([1., 2.73, 0.93], [1., 2.84, 0.93], 0.5, BRASS);
                    }
                    _ => {}
                }
            }
            Piece::Table => {
                self.timber([1., 0.76, 1.78], [1.55, 0.21, 0.15], accent);
                for (x, end) in [(0.24, 0.76), (1.76, 1.24)] {
                    self.rail([x, 0.25, 1.76], [end, 0.8, 1.76], 0.12, HONEY);
                }
                if let Some(detail) = detail {
                    self.tableware(detail, cell.subtile_row == 0);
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
            Piece::Bed if detail == Some(Detail::Pillow) => {
                self.timber([1., 1.26, 0.1], [1.76, 0.57, 0.18], accent);
                for x in [0.12, 1.88] {
                    self.rail([x, 0.03, 0.13], [x, 1.68, 0.13], 0.21, WALNUT);
                    self.timber([x, 1.7, 0.13], [0.22, 0.1, 0.22], HONEY);
                }
                self.timber([1., 1.09, 0.92], [1.51, 0.15, 1.18], CREAM);
                self.mat([0.24, 0.33, 1.76, 1.51], 1.17, [0.24, 0.33, 1.76, 1.51]);
            }
            Piece::Planter if detail == Some(Detail::Flowers) => {
                for (x, y) in [(0.57, 1.98), (1., 2.29), (1.43, 2.1)] {
                    self.rail([1., 1.02, 1.33], [x, y, 1.1], 0.065, TEAL);
                    self.timber([x, y, 1.12], [0.26, 0.23, 0.21], CREAM);
                    self.timber([x, y, 1.24], [0.125, 0.11, 0.07], BRASS);
                }
            }
            Piece::Planter | Piece::Bed => {}
        }
    }

    fn books(&mut self, height: f32, z: f32) {
        for (layer, color) in [INDIGO, TEAL, CEDAR].into_iter().enumerate() {
            let x = [0.93, 1.07, 1.01][layer];
            let y = height + layer as f32 * 0.16;
            self.timber([x, y + 0.08, z], [1.13, 0.16, 0.77], color);
            self.timber([x, y + 0.08, z + 0.38], [0.96, 0.08, 0.027], CREAM);
        }
    }

    fn tableware(&mut self, detail: Detail, apron: bool) {
        // In the drawings the near row begins with the object and ends in
        // the skirt. The far row starts with a rail above the object.
        let z = if apron { 0.74 } else { 1.22 };
        let y = 1.17;
        match detail {
            Detail::OpenBook => {
                let start = z - 0.63;
                let end = z + 0.63;
                self.timber([1., y + 0.035, z], [1.6, 0.07, 1.3], INDIGO);
                for (x0, x1, left, right) in [(0.22, 1., 1.36, 1.25), (1., 1.78, 1.25, 1.36)] {
                    self.panel(
                        [x0, start, x1, end],
                        [
                            [x0, left, start],
                            [x0, left, end],
                            [x1, right, end],
                            [x1, right, start],
                        ],
                    );
                }
            }
            Detail::Books => self.books(y, z),
            Detail::Jar => {
                self.rail([1., y, z], [1., 1.82, z], 0.77, TEAL);
                self.rail([1., 1.82, z], [1., 2.05, z], 0.42, TEAL);
                self.rail([1., 2.05, z], [1., 2.15, z], 0.48, CREAM);
            }
            Detail::Lamp => {
                self.rail([1., y, z], [1., 1.31, z], 0.65, BRASS);
                self.rail([1., 1.31, z], [1., 1.99, z], 0.12, WALNUT);
                self.rail([1., 1.99, z], [1., 2.31, z], 0.91, CREAM);
                self.rail([1., 2.31, z], [1., 2.46, z], 0.62, HONEY);
            }
            Detail::Kettle => {
                self.rail([1., y, z], [1., 1.8, z], 1.06, TEAL);
                self.rail([1., 1.8, z], [1., 1.92, z], 0.77, CREAM);
                self.rail([0.61, 1.45, z], [0.2, 1.85, z], 0.21, TEAL);
                for x in [0.71, 1.29] {
                    self.rail([x, 1.91, z], [x, 2.26, z], 0.08, BRASS);
                }
                self.rail([0.67, 2.28, z], [1.33, 2.28, z], 0.13, WALNUT);
            }
            Detail::Brushes | Detail::Cup => {
                self.rail([1., y, z], [1., 1.67, z], 0.68, CREAM);
                self.rail([1., 1.67, z], [1., 1.69, z], 0.51, WALNUT);
                if detail == Detail::Cup {
                    self.rail([1.26, 1.27, z], [1.55, 1.27, z], 0.1, CREAM);
                    self.rail([1.26, 1.58, z], [1.55, 1.58, z], 0.1, CREAM);
                    self.rail([1.55, 1.23, z], [1.55, 1.62, z], 0.1, CREAM);
                } else {
                    for (x, h, paint) in
                        [(0.62, 2.09, TEAL), (1., 2.28, CEDAR), (1.41, 2.19, INDIGO)]
                    {
                        self.rail([1., 1.68, z], [x, h, z], 0.063, HONEY);
                        self.timber([x, h + 0.06, z], [0.12, 0.18, 0.11], paint);
                    }
                }
            }
            Detail::Pillow | Detail::Lantern | Detail::Flowers | Detail::Spools => {}
        }
    }
}
