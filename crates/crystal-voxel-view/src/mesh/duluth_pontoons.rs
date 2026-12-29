//! The gangway descends from the quay. Offshore rafts float at lake level.
//! Install after the shores are fitted so a shore slope cannot twist the
//! beams, drums or hatch covers across the width of the deck.

use bevy::math::{IVec2, Quat, Vec3};
use crystal_render_api::harbor_props::{Landing, landing_glyph};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::housewares::{self, Suite};
use super::{GridGeometry, TerrainMeshData};

const OWNER: &str = "MnDuluth";
const LABEL: &str = "northstar/duluth-native-pontoon";

pub(super) struct Deck {
    first: usize,
    landing: Landing,
    winter: bool,
}

impl Deck {
    fn kit(&self) -> Suite {
        match self.landing {
            Landing::Boarding => Suite::Boatworks,
            _ => Suite::Pontoon,
        }
    }

    fn parts(&self) -> impl Iterator<Item = &'static str> {
        let (name, cap) = match self.landing {
            Landing::Boarding => ("Pier", "PierSnow"),
            Landing::Launch => ("Launch", "LaunchSnow"),
            Landing::Sounding => ("Sounding", "SoundingSnow"),
            Landing::Rescue => ("Rescue", "RescueSnow"),
        };
        std::iter::once(name).chain(self.winter.then_some(cap))
    }

    fn indices(&self, stride: usize) -> impl Iterator<Item = usize> {
        let [_, _, w, d] = self.landing.plot();
        let first = self.first;
        (0..d as usize).flat_map(move |j| {
            let start = first + j * stride;
            start..start + w as usize
        })
    }
}

fn position(frame: &VisualWorldFrame, tile: &VisualTile) -> IVec2 {
    frame.scenery_grid_origin_at(tile.column, tile.row)
        + IVec2::new(tile.column as i32, tile.row as i32)
}

pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    reserved: &mut [bool],
) -> Vec<Deck> {
    let mut result = Vec::new();
    for (first, tile) in cells.iter().enumerate() {
        let s = &tile.source;
        if !matches!(
            (s.metatile_id, s.subtile_column, s.tile_index),
            (0x91 | 0x9d, 2, 0xc4) | (0x9a, 0, 0xce)
        )
            || frame.scenery_map_at(tile.column, tile.row) != OWNER
        {
            continue;
        }
        let p = position(frame, tile);
        let Some(landing) = Landing::at(p.x, p.y) else { continue };
        let [x, y, w, d] = landing.plot();
        if p != IVec2::new(x, y) || first % grid.width + w as usize > grid.width
            || first / grid.width + d as usize > grid.height
        {
            continue;
        }
        let winter = crate::minnesota::frame_snow_cover(
            frame, OWNER, [x as f32 + w as f32 * 0.5, y as f32 + d as f32 * 0.5],
        ) >= 0.5;
        let deck = Deck { first, landing, winter };
        let exact = deck.indices(grid.width).enumerate().all(|(j, i)| {
            let t = cells[i];
            let s = &t.source;
            let px = x + j as i32 % w;
            let py = y + j as i32 / w;
            !reserved[i] && s.tileset_id.as_ref() == "mn_duluth_expanded"
                && frame.scenery_map_at(t.column, t.row) == OWNER
                && position(frame, t) == IVec2::new(px, py)
                && landing_glyph(
                    px, py, s.metatile_id, s.subtile_column as usize, s.subtile_row as usize,
                    s.tile_index,
                )
        });
        if exact && deck.parts().all(|name| deck.kit().has(name)) {
            for i in deck.indices(grid.width) {
                reserved[i] = true;
            }
            result.push(deck);
        }
    }
    result
}

pub(super) fn claim(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    decks: &mut Vec<Deck>,
    claimed: &mut [bool],
) {
    decks.retain(|deck| {
        if deck.indices(grid.width).any(|i| claimed[i] || mesh.authored_cells[i].is_some()) {
            return false;
        }
        for i in deck.indices(grid.width) {
            mesh.authored_cells[i] = Some(match deck.landing {
                Landing::Boarding => "northstar/north-bell-boarding-pier",
                _ => LABEL,
            });
            claimed[i] = true;
        }
        true
    });
}

pub(super) fn append(mesh: &mut TerrainMeshData, grid: &GridGeometry, decks: &[Deck]) {
    let unit = housewares::unit(grid);
    for deck in decks {
        let [_, _, w, d] = deck.landing.plot();
        let (x, _, z, _) = grid.bounds(deck.first % grid.width, deck.first / grid.width);
        let center = Vec3::new(
            x + w as f32 * grid.tile_width * 0.5, 0., z + d as f32 * grid.tile_height * 0.5,
        );
        let first = mesh.solid.positions.len();
        for name in deck.parts() {
            deck.kit().attach(&mut mesh.solid, name, center, unit, Quat::IDENTITY);
        }
        // Sample both center lanes for each crossbeam. The open-water
        // boundary has a separate terrace field and must never pull down
        // the outboard corners of the planks or the shackle sockets.
        let across = deck.landing == Landing::Boarding;
        let (axis, origin, spacing, span) = if across {
            (0, x, grid.tile_width, w)
        } else {
            (2, z, grid.tile_height, d)
        };
        let level = |section: usize| {
            let (i, step) = if across {
                (deck.first + section + d as usize / 2 * grid.width, grid.width)
            } else {
                (deck.first + section * grid.width + w as usize / 2, 1)
            };
            (mesh.footing_heights[i - step] + mesh.footing_heights[i]) * 0.5
        };
        let surface = &mut mesh.solid;
        for i in first..surface.positions.len() {
            let p = &mut surface.positions[i];
            let row = ((p[axis] - origin) / spacing - 0.5).clamp(0., (span - 1) as f32);
            let a = level(row.floor() as usize);
            let b = level(row.ceil() as usize);
            p[1] += a + (b - a) * row.fract();
            if a != b {
                let mut normal = Vec3::from_array(surface.normals[i]);
                let slope = (b - a) / spacing;
                let vertical = normal.y;
                normal[axis] -= slope * vertical;
                surface.normals[i] = normal.normalize_or_zero().to_array();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Deck, Landing, Quat, Vec3};
    use crate::mesh::SurfaceMeshData;

    #[test]
    fn floating_decks_and_ice_stay_clear_of_surf_cells() {
        for landing in [Landing::Launch, Landing::Sounding, Landing::Rescue, Landing::Boarding] {
            let deck = Deck { first: 0, landing, winter: true };
            let [_, _, w, d] = landing.plot();
            assert_eq!(deck.indices(256).count(), (w * d) as usize);
            let mut mesh = SurfaceMeshData::default();
            for name in deck.parts() {
                assert!(deck.kit().attach(
                    &mut mesh, name, Vec3::ZERO, Vec3::ONE, Quat::IDENTITY,
                ));
            }
            assert!(mesh.positions.iter().all(|[x, y, z]| {
                x.abs() <= w as f32 * 4. && z.abs() <= d as f32 * 4. && *y <= if landing == Landing::Boarding { 6. } else { 1. }
            }));
        }
    }
}
