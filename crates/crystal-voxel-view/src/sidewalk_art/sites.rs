//! Curated full pavement blocks. Coordinates mark the intersection of
//! four 16px walking squares, keeping entrances and the older civic seals clear.

use bevy::prelude::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::pictures;

#[derive(Clone, Copy)]
pub(super) enum Paving {
    Path,
    Granite,
    Brick,
    Snow,
}

impl Paving {
    pub(super) fn drawing(self) -> (u16, u16) {
        match self {
            Self::Path => (0x01, 0x06),
            Self::Granite => (0x06, 0x2f),
            Self::Brick => (0x55, 0x5b),
            Self::Snow => (0x31, 0x39),
        }
    }
}

pub(super) struct Site {
    pub(super) map: &'static str,
    pub(super) center: IVec2,
    pub(super) paving: Paving,
    pub(super) picture: &'static str,
}

const fn street(map: &'static str, x: i32, y: i32, paving: Paving, picture: &'static str) -> Site {
    Site {
        map,
        center: IVec2::new(x, y),
        paving,
        picture,
    }
}

pub(super) static STREETS: &[Site] = &{
    use Paving::{Brick, Granite, Path, Snow};
    [
        street("MnWinona", 15, 13, Path, pictures::RIVERBOAT),
        street("MnRochester", 17, 11, Granite, pictures::CARILLON),
        street("MnMankato", 25, 25, Path, pictures::CONEFLOWER),
        street("MnMoorhead", 19, 13, Granite, pictures::WHEAT),
        street("MnStCloud", 25, 25, Path, pictures::ARCHES),
        street("MnMinneapolis", 53, 11, Path, pictures::MUSIC),
        street("MnMinneapolis", 21, 37, Path, pictures::BIKE),
        street("MnMinneapolis", 41, 47, Path, pictures::MARKET),
        street("MnStPaul", 29, 11, Brick, pictures::COFFEE),
        street("MnStPaul", 29, 43, Brick, pictures::BOOK),
        street("MnStPaul", 57, 59, Brick, pictures::STERNWHEEL),
        street("MnStateFairgrounds", 53, 13, Path, pictures::CORN),
        street("MnStateFairgrounds", 17, 63, Path, pictures::ROSETTE),
        street("MnBrainerd", 49, 23, Path, pictures::BOBBER),
        street("MnDetroitLakes", 19, 23, Path, pictures::PARASOL),
        street("MnBemidji", 25, 19, Path, pictures::TOQUE),
        street("MnLeechLake", 29, 23, Path, pictures::CATTAILS),
        street("MnLakeItasca", 17, 25, Path, pictures::LILY),
        street("MnMilleLacs", 19, 21, Path, pictures::SUNSET),
        street("MnGrandRapids", 17, 25, Path, pictures::LOG_DRIVE),
        street("MnInternationalFalls", 9, 15, Granite, pictures::MITTENS),
        street("MnBoundaryWaters", 33, 25, Path, pictures::PORTAGE),
        street("MnEly", 27, 17, Snow, pictures::CABIN),
        street("MnDuluth", 53, 55, Path, pictures::FREIGHTER),
        street("MnDuluth", 87, 73, Path, pictures::LIGHTHOUSE),
        street("MnDuluth", 45, 35, Path, pictures::PINES),
        street("MnGrandMarais", 15, 13, Path, pictures::PALETTE),
    ]
};

impl Site {
    pub(super) fn position(&self, frame: &VisualWorldFrame, heights: &[f32]) -> Option<Vec3> {
        let (origin, size) = if frame.source_regions.is_empty() && self.map == frame.map_id.as_ref()
        {
            (IVec2::ZERO, frame.source_map_size_core_tiles? * 2)
        } else {
            let region = frame
                .source_regions
                .iter()
                .find(|region| self.map == region.map_id.as_ref())?;
            (region.origin, region.size)
        };
        let local = self.center * 2 - IVec2::splat(2);
        let start = local + origin - frame.grid_origin;
        if (local + IVec2::splat(4)).cmpgt(size.as_ivec2()).any()
            || start.min_element() < 0
            || (start + IVec2::splat(4))
                .cmpgt(frame.grid_size.as_ivec2())
                .any()
        {
            return None;
        }

        let (block, glyph) = self.paving.drawing();
        let width = frame.grid_size.x as usize;
        let base = *heights.get(start.y as usize * width + start.x as usize)?;
        if !base.is_finite() {
            return None;
        }
        // Reject crops, terrace transitions and any replacement source. A
        // connected neighbor can own a block even as the camera crosses maps.
        for row in 0..4 {
            for col in 0..4 {
                let p = (start + IVec2::new(col, row)).as_uvec2();
                let index = p.y as usize * width + p.x as usize;
                let at = |tile: &&VisualTile| tile.column == p.x && tile.row == p.y;
                let tile = frame
                    .tiles
                    .get(index)
                    .filter(at)
                    .or_else(|| frame.tiles.iter().find(at))?;
                let source = &tile.source;
                if heights.get(index) != Some(&base)
                    || frame.source_map_at(p.x, p.y) != self.map
                    || tile.priority
                    || source.metatile_id != block
                    || source.tile_index != glyph
                    || source.subtile_column != col as u8
                    || source.subtile_row != row as u8
                {
                    return None;
                }
            }
        }
        let pos = ((start + IVec2::splat(2)).as_vec2() - frame.grid_size.as_vec2() * 0.5)
            * frame.tile_size;
        // Separate the enamel from the walk by a fraction of one source
        // pixel to keep it stable at oblique angles. Footing stays unchanged.
        Some(Vec3::new(pos.x, base + frame.tile_size.y * 0.003, pos.y))
    }
}
