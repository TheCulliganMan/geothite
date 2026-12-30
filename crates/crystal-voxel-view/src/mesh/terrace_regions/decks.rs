//! The boards, fasteners and underside of a bridge have different vertex
//! spacing. Seat the complete span and the walker's feet on one plane
//! between the trail landings, independent of the camera's visible bays.

use std::sync::Arc;

use bevy::math::IVec2;
use crystal_core::northstar::harbor_props::{LAKEWALK, lakewalk_glyph};
use crystal_core::northstar::trestles;
use crystal_render_api::shore_walk::Course;
use crystal_render_api::{VisualTerraceDatum, VisualTileSource};

use super::TerraceSourceRegion;
use crate::mesh::prairie_timber;
use crate::mesh::terraces::water_owns_height;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Run {
    East,
    South(Course),
    FromWestBank,
    FromEastBank,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Deck {
    start: IVec2,
    size: IVec2,
    run: Run,
}

impl Deck {
    fn at(map: &str, p: IVec2, s: &VisualTileSource) -> Option<Self> {
        let (x, z) = (p.x, p.y);
        let bank = s.tileset_id.as_ref();
        let (block, glyph) = (s.metatile_id, s.tile_index);
        if let Some((course, column)) = Course::at(map, bank, x, z, block, glyph) {
            return Some(Self {
                start: IVec2::new(x - column as i32, z - z.rem_euclid(4)),
                size: IVec2::new(12, 4),
                run: Run::South(course),
            });
        }
        let (run, [west, north, width, depth]) = if map == "MnDuluth"
            && bank == "mn_duluth_expanded"
            && lakewalk_glyph(
                x, z, block, usize::from(s.subtile_column), usize::from(s.subtile_row), glyph,
            )
        {
            (Run::FromWestBank, LAKEWALK)
        } else if matches!(
            (map, bank),
            ("MnR15C00R00", "mn_shiner_narrows") | ("MnR16C00R00", "mn_prairie_headwaters")
        ) && let Some(offset) = prairie_timber::deck_position(map, p, block, glyph)
        {
            // Only the timber half of the mixed river drawings belongs here.
            // The southern crossing straddles two regions and keeps its own fit.
            let (run, width) = match (map, block) {
                ("MnR15C00R00", _) => (Run::FromEastBank, 14),
                (_, 0xc7 | 0xc8) => (Run::FromWestBank, 16),
                (_, 0xca | 0xcb) if z < 58 => (Run::East, 32),
                _ => return None,
            };
            (run, [x - offset.x, z - offset.y, width, 4])
        } else {
            (Run::East, trestles::deck_at(map, bank, x, z, block, glyph)?)
        };
        Some(Self {
            start: IVec2::new(west, north),
            size: IVec2::new(width, depth),
            run,
        })
    }

    fn seat(
        self,
        region: &TerraceSourceRegion,
        width: usize,
        origin: IVec2,
        datum: &mut Arc<VisualTerraceDatum>,
    ) {
        let offset = origin + self.start - datum.origin;
        let extent = datum.size.as_ivec2();
        if offset.min_element() < 0 || (offset + self.size).cmpgt(extent).any() {
            return;
        }
        let source_at = |delta: IVec2| {
            let q = self.start + delta;
            if q.min_element() < 0 || q.x as usize >= width {
                return None;
            }
            let (pos, source, _) = region.cells.get(q.y as usize * width + q.x as usize)?;
            (*pos == origin + q).then_some(source)
        };
        let (w, d) = (self.size.x, self.size.y);
        for z in 0..d {
            for x in 0..w {
                let local = IVec2::new(x, z);
                let Some(s) = source_at(local) else { return };
                if Self::at(&region.map, self.start + local, s) != Some(self) {
                    return;
                }
            }
        }

        let index = |q: IVec2| (q.y * extent.x + q.x) as usize;
        let (a, b) = match self.run {
            Run::South(_) => {
                let north = offset + IVec2::new(w / 2, 0);
                let south = north + IVec2::new(0, d - 1);
                (datum.levels[index(north)][0], datum.levels[index(south)][1])
            }
            Run::East | Run::FromWestBank | Run::FromEastBank => {
                let west = offset + IVec2::new(0, d / 2);
                let east = west + IVec2::new(w - 1, 0);
                let entry = datum.levels[index(west)][0];
                let end = datum.levels[index(east)][3];
                // A fishing pier has one landing. The free end must never
                // inherit the water height, even when the shore is terraced.
                match self.run {
                    Run::FromWestBank => (entry, entry),
                    Run::FromEastBank => (end, end),
                    _ => (entry, end),
                }
            }
        };
        let levels = Arc::make_mut(&mut Arc::make_mut(datum).levels);
        // Share the edge with the dry approach. Wet faces and cells
        // belonging to the next map keep their own waterline and height.
        for z in -1..=d {
            for x in -1..=w {
                let local = IVec2::new(x, z);
                let cell = offset + local;
                if cell.min_element() < 0 || cell.cmpge(extent).any()
                    || source_at(local).is_none_or(water_owns_height)
                {
                    continue;
                }
                let corners = [IVec2::ZERO, IVec2::Y, IVec2::ONE, IVec2::X];
                for (h, corner) in levels[index(cell)].iter_mut().zip(corners) {
                    let p = local + corner;
                    if p.min_element() < 0 || p.cmpgt(self.size).any() {
                        continue;
                    }
                    let t = match self.run {
                        Run::South(_) => p.y as f32 / d as f32,
                        _ => p.x as f32 / w as f32,
                    };
                    *h = a + (b - a) * t;
                }
            }
        }
    }
}

pub(super) fn level(
    regions: &[TerraceSourceRegion],
    datum: &mut Option<Arc<VisualTerraceDatum>>,
) {
    let Some(datum) = datum else { return };
    for region in regions {
        if region.map != "MnDuluth" && !region.map.starts_with("MnR") {
            continue;
        }
        let Some(&(origin, _, _)) = region.cells.first() else { continue };
        let width = region.cells.iter().take_while(|(p, _, _)| p.y == origin.y).count();
        for (pos, s, _) in &region.cells {
            if s.subtile_column != 0
                || !matches!(
                    (s.subtile_row, s.metatile_id),
                    (0, 0x41 | 0x48 | 0x51 | 0x82 | 0x85 | 0x8b | 0xd7) | (2, 0xc7 | 0xca)
                )
            {
                continue;
            }
            let local = *pos - origin;
            if let Some(deck) = Deck::at(&region.map, local, s)
                && deck.start == local
            {
                deck.seat(region, width, origin, datum);
            }
        }
    }
}
