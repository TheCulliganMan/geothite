//! The Driftless trail and the eastern Rochester windbreak share one grid.

use super::super::{Fill, Paint, Sheet, regional_canopies};
use super::{Art, BattleTransitionTile, Kind, ResolvedRenderSource, grove, landscape};
use crate::bevy_shell::tileset_collision_tokens;

pub(in crate::bevy_shell) struct RochesterJoin<'a> {
    town: &'a regional_canopies::Art<'a>,
    route: &'a Art<'a>,
    east: i32,
    north: i32,
}

impl<'a> RochesterJoin<'a> {
    pub(in crate::bevy_shell) fn new(
        sources: &[ResolvedRenderSource<'_>],
        town_sheet: &'a Sheet<'a>,
        route_sheet: &'a Sheet<'a>,
    ) -> Option<Self> {
        let town = sources.iter().find(|s| s.map.map_name == "MnRochester")?;
        let route = sources.iter().find(|s| s.map.map_name == "MnR01C00R00")?;
        let east = route.origin_x - town.origin_x;
        let north = town.origin_y - route.origin_y;
        if town.tileset.tileset_id != "johto_modern"
            || route.tileset.tileset_id != "mn_outdoor_johto_stairs"
            || east != town.width
            || !town.map.attributes.connections.iter().any(|link| {
                link.target_map == route.map.map_name
                    && link.direction.eq_ignore_ascii_case("east")
                    && link.offset * 4 == -north
            })
            || !route.map.attributes.connections.iter().any(|link| {
                link.target_map == town.map.map_name
                    && link.direction.eq_ignore_ascii_case("west")
                    && link.offset * 4 == north
            })
            || ![town, route].iter().all(|s| {
                tileset_collision_tokens(s.tileset, 1)
                    .is_some_and(|cells| cells.iter().map(String::as_str).eq(["FLOOR"; 4]))
            })
        {
            return None;
        }
        Some(Self {
            town: town_sheet.regional_canopies.as_ref()?,
            route: route_sheet.south.as_ref()?,
            east,
            north,
        })
    }

    pub(in crate::bevy_shell) fn draw(
        &self,
        slot: usize,
        map: &str,
        [x, y]: [i32; 2],
        block: u16,
        glyph: u8,
        tile: &mut BattleTransitionTile,
    ) -> Option<Paint<'static>> {
        let (x, y) = match map {
            "MnRochester" => (x - self.east, y + self.north),
            "MnR01C00R00" => (x, y),
            _ => return None,
        };
        if !(-12..2).contains(&x) || tile.priority_from_row.is_some() {
            return None;
        }
        // Carry the fine city gravel out into the trail, gradually thinning
        // it in source pixels. Leave the adjacent verge and stair marks alone.
        if block == 1 && glyph == 6 && (-8..0).contains(&x) && self.route.block(0, y) == Some(1) {
            let old = tile.clone();
            self.route.ground(tile, x, y, Kind::Trail);
            tile.palette[0] = old.palette[0];
            tile.palette[1] = old.palette[1];
            for (i, ink) in tile.indices.iter_mut().enumerate() {
                let px = x * 8 + (i % 8) as i32;
                let py = y * 8 + (i / 8) as i32;
                if (landscape::variation(px, py) % 64) < (-px) as usize {
                    *ink = old.indices[i].min(1);
                }
            }
            return Some(Paint {
                slot,
                fill: Fill::Tile,
            });
        }
        // Both halves must sample the very same staggered anchors, including
        // trees whose branches cross the join. Test actual collision-backed
        // crowns on each map, leaving openings, props and clearings intact.
        let forest = |col: i32, row: i32| {
            if col < 0 {
                self.town
                    .is_forest(col + self.east / 2, row - self.north / 2)
            } else {
                self.route.forest(col, row)
            }
        };
        if !forest(x.div_euclid(2), y.div_euclid(2)) {
            return None;
        }
        grove::southern_stand(tile, self.route.snow, x, y, 0, forest, |_, _| None);
        let edge = tile.palette[0];
        tile.palette = self.route.light.illuminate(tile.palette);
        if !self.route.snow && edge == grove::SOUTH_FOREST_GROUND {
            tile.palette[0] = self.route.base_lawn;
        }
        Some(Paint {
            slot,
            fill: Fill::Tile,
        })
    }
}
