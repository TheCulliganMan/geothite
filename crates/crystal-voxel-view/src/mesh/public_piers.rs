//! The gangway descends from the quay. Offshore rafts float at lake level.
//! Install after the shores are fitted so a shore slope cannot twist the
//! beams, drums or hatch covers across the width of the deck.

use bevy::math::{IVec2, Quat, Vec3};
use crystal_render_api::harbor_props::{LAKEWALK, Landing, lakewalk_glyph, landing_glyph};
use crystal_render_api::northern_districts::landings::Pier;
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::housewares::{self, Suite};
use super::{GridGeometry, TerrainMeshData};

const OWNER: &str = "MnDuluth";
const LABEL: &str = "northstar/duluth-native-pontoon";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Site {
    Duluth(Landing),
    Lakewalk,
    Fishing(Pier),
}

impl Site {
    fn bounds(self) -> [i32; 4] {
        match self {
            Self::Duluth(landing) => landing.plot(),
            Self::Lakewalk => LAKEWALK,
            Self::Fishing(pier) => pier.bounds(),
        }
    }

    fn span(self, row: usize) -> std::ops::Range<usize> {
        match self {
            Self::Duluth(_) | Self::Lakewalk => 0..self.bounds()[2] as usize,
            Self::Fishing(pier) => pier.span(row),
        }
    }

    fn at(map: &str, t: &VisualTile, p: IVec2) -> Option<Self> {
        let s = &t.source;
        if map == OWNER {
            if s.tileset_id.as_ref() != "mn_duluth_expanded" {
                return None;
            }
            let (col, row) = (s.subtile_column as usize, s.subtile_row as usize);
            if lakewalk_glyph(p.x, p.y, s.metatile_id, col, row, s.tile_index) {
                return Some(Self::Lakewalk);
            }
            if !landing_glyph(p.x, p.y, s.metatile_id, col, row, s.tile_index) {
                return None;
            }
            return Landing::at(p.x, p.y).map(Self::Duluth);
        }
        if s.subtile_column as i32 != p.x.rem_euclid(4)
            || s.subtile_row as i32 != p.y.rem_euclid(4)
        {
            return None;
        }
        Pier::at(map, &s.tileset_id, p.x, p.y, s.metatile_id, s.tile_index).map(Self::Fishing)
    }
}

pub(super) struct Deck {
    first: usize,
    site: Site,
    winter: bool,
}

impl Deck {
    fn kit(&self) -> Suite {
        match self.site {
            Site::Duluth(Landing::Boarding) => Suite::Boatworks,
            Site::Duluth(_) => Suite::Pontoon,
            Site::Lakewalk => Suite::Lakewalk,
            Site::Fishing(_) => Suite::PublicPier,
        }
    }

    fn parts(&self) -> impl Iterator<Item = &'static str> {
        let (name, cap) = match self.site {
            Site::Duluth(Landing::Boarding) => ("Pier", "PierSnow"),
            Site::Duluth(Landing::Launch) => ("Launch", "LaunchSnow"),
            Site::Duluth(Landing::Sounding) => ("Sounding", "SoundingSnow"),
            Site::Duluth(Landing::Rescue) => ("Rescue", "RescueSnow"),
            Site::Lakewalk => ("Lakewalk", "LakewalkSnow"),
            Site::Fishing(Pier::Logging) => ("Logging", "LoggingSnow"),
            Site::Fishing(Pier::Sailing) => ("Sailing", "SailingSnow"),
            Site::Fishing(Pier::Mill) => ("Mill", "MillSnow"),
        };
        std::iter::once(name)
            .chain(self.winter.then_some(cap))
            .chain((self.site == Site::Lakewalk).then_some("Beacon"))
    }

    fn scale(&self, unit: Vec3) -> Vec3 {
        // The actual Pier GLB extends to +96.159 along its 192-pixel
        // boarding lot. Fit the complete base and snow cap together;
        // do not spill a railing into the adjacent surf source.
        if self.site == Site::Duluth(Landing::Boarding) {
            unit * Vec3::new(0.9975, 1., 1.)
        } else {
            unit
        }
    }

    fn indices(&self, stride: usize) -> impl Iterator<Item = usize> {
        let site = self.site;
        let [_, _, _, d] = site.bounds();
        let first = self.first;
        (0..d as usize).flat_map(move |j| {
            let start = first + j * stride;
            site.span(j).map(move |x| start + x)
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
    for (index, tile) in cells.iter().enumerate() {
        let s = &tile.source;
        if !matches!(s.metatile_id, 0x41 | 0x80 | 0x88 | 0x8c | 0x91 | 0x9a | 0x9d) {
            continue;
        }
        let owner = frame.scenery_map_at(tile.column, tile.row);
        let p = position(frame, tile);
        let Some(site) = Site::at(owner, tile, p) else { continue };
        let [x, y, w, d] = site.bounds();
        let inset = site.span(0).start;
        if p != IVec2::new(x + inset as i32, y) || index % grid.width < inset {
            continue;
        }
        let first = index - inset;
        if first % grid.width + w as usize > grid.width
            || first / grid.width + d as usize > grid.height
        {
            continue;
        }
        let winter = crate::minnesota::frame_snow_cover(
            frame, owner, [x as f32 + w as f32 * 0.5, y as f32 + d as f32 * 0.5],
        ) >= 0.5;
        let deck = Deck { first, site, winter };
        let exact = deck.indices(grid.width).all(|i| {
            let t = cells[i];
            let dx = (i - first) % grid.width;
            let dy = (i - first) / grid.width;
            let expected = IVec2::new(x + dx as i32, y + dy as i32);
            !reserved[i]
                && frame.scenery_map_at(t.column, t.row) == owner
                && position(frame, t) == expected
                && Site::at(owner, t, expected) == Some(site)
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
            mesh.authored_cells[i] = Some(match deck.site {
                Site::Duluth(Landing::Boarding) => "northstar/north-bell-boarding-pier",
                Site::Duluth(_) => LABEL,
                Site::Lakewalk => "northstar/lakewalk-overlook",
                Site::Fishing(_) => "northstar/public-fishing-pier",
            });
            claimed[i] = true;
        }
        true
    });
}

pub(super) fn append(mesh: &mut TerrainMeshData, grid: &GridGeometry, decks: &[Deck]) {
    let unit = housewares::unit(grid);
    for deck in decks {
        let [_, _, w, d] = deck.site.bounds();
        let (x, _, z, _) = grid.bounds(deck.first % grid.width, deck.first / grid.width);
        let center = Vec3::new(
            x + w as f32 * grid.tile_width * 0.5, 0., z + d as f32 * grid.tile_height * 0.5,
        );
        let first = mesh.solid.positions.len();
        for name in deck.parts() {
            let start = mesh.solid.positions.len();
            deck.kit().attach(&mut mesh.solid, name, center, deck.scale(unit), Quat::IDENTITY);
            if name == "Beacon" {
                let end = mesh.solid.positions.len();
                crate::city_lights::mark_window(&mut mesh.solid, start..end, start, false);
            }
        }
        // Sample both center lanes for each crossbeam. The open-water
        // boundary has a separate terrace field and must never pull down
        // the outboard corners of the planks or the shackle sockets.
        let across = matches!(
            deck.site,
            Site::Lakewalk | Site::Duluth(Landing::Boarding) | Site::Fishing(Pier::Logging | Pier::Sailing)
        );
        fit_deck(mesh, grid, first, deck.first, [w as usize, d as usize], across);
    }
}

/// Translate a complete crossbeam by the height of its two central walking
/// cells. A section may include one support sample from either adjacent bay
/// so that both sections interpolate the same height at their shared joint.
pub(super) fn fit_deck(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    first: usize,
    root: usize,
    [w, d]: [usize; 2],
    across: bool,
) {
    let (x, _, z, _) = grid.bounds(root % grid.width, root / grid.width);
    let (axis, origin, spacing, span) = if across {
        (0, x, grid.tile_width, w)
    } else {
        (2, z, grid.tile_height, d)
    };
    let level = |section: usize| {
        let (i, step) = if across {
            (root + section + d / 2 * grid.width, grid.width)
        } else {
            (root + section * grid.width + w / 2, 1)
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

#[cfg(test)]
mod tests {
    use super::{Deck, Landing, Quat, Site, Vec3};
    use crate::mesh::SurfaceMeshData;

    #[test]
    fn floating_decks_and_ice_stay_clear_of_surf_cells() {
        for landing in [Landing::Launch, Landing::Sounding, Landing::Rescue, Landing::Boarding] {
            let deck = Deck { first: 0, site: Site::Duluth(landing), winter: true };
            let [_, _, w, d] = landing.plot();
            assert_eq!(deck.indices(256).count(), (w * d) as usize);
            // Confirm complete authenticated base+cap counts, not just a
            // nonempty substitute. Clear and snow share the exact fit.
            let expected = match landing {
                Landing::Launch => [51_984, 9_684],
                Landing::Sounding => [66_204, 15_672],
                Landing::Rescue => [66_144, 15_396],
                Landing::Boarding => [57_876, 23_736],
            };
            let mut mesh = SurfaceMeshData::default();
            let mut base = SurfaceMeshData::default();
            let name = deck.parts().next().unwrap();
            assert!(deck.kit().attach(&mut base, name, Vec3::ZERO, deck.scale(Vec3::ONE), Quat::IDENTITY));
            assert_eq!(base.indices.len(), expected[0]);
            for (part, name) in deck.parts().enumerate() {
                let first = mesh.indices.len();
                assert!(deck.kit().attach(
                    &mut mesh, name, Vec3::ZERO, deck.scale(Vec3::ONE), Quat::IDENTITY,
                ), "missing {landing:?} {name}");
                assert_eq!(mesh.indices.len() - first, expected[part]);
            }
            assert!(mesh.positions.starts_with(&base.positions));
            assert_eq!(mesh.indices.len(), expected.iter().sum::<usize>());
            assert!(mesh.positions.iter().all(|[x, y, z]| {
                x.abs() <= w as f32 * 4. && z.abs() <= d as f32 * 4. && *y <= if landing == Landing::Boarding { 6. } else { 1. }
            }), "out-of-lot {landing:?}");
        }
    }
}
