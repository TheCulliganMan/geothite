//! Minnesota landscape identities. Connected views classify each source map
//! independently so an indoor room never acquires the climate of its town.

#[path = "minnesota/fixtures.rs"]
pub(crate) mod fixtures;
#[path = "minnesota/habitat.rs"]
pub(crate) mod habitat;

/// The city loader certifies one fresh glyph for the entire spillway block.
/// Its allocated slot can vary between packs. The shore uses a fixed slot.
pub(crate) fn rapids(tile: &crystal_render_api::VisualTileSource) -> bool {
    tile.subtile_column < 4
        && tile.subtile_row < 4
        && matches!(
            (tile.tileset_id.as_ref(), tile.metatile_id, tile.tile_index),
            ("mn_minneapolis_city", 0x99, 0..=0xff) | ("mn_north_shore", 0x80, 0x20)
        )
}

/// The Kettle divider tapers across four custom drawings. The blue pixels
/// on the sides of its upper courses are wet rock, not separate channels.
pub(crate) fn kettle_divider(s: &crystal_render_api::VisualTileSource) -> bool {
    if !(0x89..=0x8c).contains(&s.metatile_id)
        || s.tileset_id.as_ref() != "mn_north_shore"
        || s.subtile_column >= 4
        || s.subtile_row >= 4
    {
        return false;
    }
    let row = match (s.metatile_id, s.subtile_row) {
        (0x89, 0) => [0x2b, 0x2c, 0x2c, 0x2d],
        (0x8b, 2) => [0x3b, 0x3c, 0x4c, 0x4d],
        (0x8b, 3) | (0x8c, 0 | 1) => [0x3b, 0x3c, 0x3d, 0x14],
        (0x8c, 2) => [0x3b, 0x4b, 0x4d, 0x14],
        (0x8c, 3) => [0x4b, 0x4d, 0x14, 0x14],
        _ => [0x3b, 0x3c, 0x3c, 0x3d],
    };
    s.tile_index == row[s.subtile_column as usize]
}

/// The southeast quadrant is the only open water in the compiled spur.
pub(crate) fn kettle_channel(s: &crystal_render_api::VisualTileSource) -> bool {
    s.metatile_id == 0x8c && s.subtile_column >= 2 && s.subtile_row >= 2 && kettle_divider(s)
}

pub(crate) fn chunk(name: &str) -> Option<&str> {
    let (region, suffix) = name.split_at_checked(name.len().checked_sub(6)?)?;
    match suffix.as_bytes() {
        [
            b'C',
            b'0'..=b'9',
            b'0'..=b'9',
            b'R',
            b'0'..=b'9',
            b'0'..=b'9',
        ] => Some(region),
        _ => None,
    }
}

pub(crate) fn route(map: &str) -> bool {
    let Some(name) = map.strip_prefix("Mn") else {
        return false;
    };
    if let Some(region) = chunk(name) {
        return matches!(region.as_bytes(), [b'R', b'0'..=b'9', b'0'..=b'9'])
            || matches!(
                region,
                "BoundarySafari"
                    | "MississippiConfluence"
                    | "MississippiLowerWoods"
                    | "MississippiUpstreamWoods"
            );
    }
    matches!(
        name,
        "BemidjiNorthwoods"
            | "DetroitLakesApproach"
            | "DevilsKettle"
            | "ElyShorePass"
            | "FieldMargin"
            | "FormerShores"
            | "LakeItasca"
            | "LayeredFen"
            | "MaraisCedarApproach"
            | "MilleLacs"
            | "MississippiWinonaMouth"
            | "PreservePineEntry"
            | "RainyRiverIcefields"
            | "StaplesRailJunction"
            | "TallTaleTrail"
            | "BlueClayHollow"
            | "CedarHollow"
            | "RootHollow"
            | "WillowInlet"
            | "StillrootGrove"
    )
}

pub(crate) fn outdoors(map: &str) -> bool {
    route(map)
        || matches!(
            map,
            "MnBemidji"
                | "MnBoundaryWaters"
                | "MnBrainerd"
                | "MnDetroitLakes"
                | "MnMankato"
                | "MnDuluth"
                | "MnEly"
                | "MnSoudan"
                | "MnGrandMarais"
                | "MnGrandRapids"
                | "MnInternationalFalls"
                | "MnLeechLake"
                | "MnMinneapolis"
                | "MnMoorhead"
                | "MnRochester"
                | "MnStCloud"
                | "MnStPaul"
                | "MnStateFairgrounds"
                | "MnWinona"
        )
}

pub(crate) fn shore(map: &str) -> bool {
    matches!(
        map,
        "MnDuluth"
            | "MnGrandMarais"
            | "MnDevilsKettle"
            | "MnLeechLake"
            | "MnMilleLacs"
            | "MnLakeItasca"
            | "MnBoundaryWaters"
    ) || matches!(chunk(map), Some("MnR11" | "MnR18" | "MnBoundarySafari"))
}

/// Runtime-ground authority; old standalone geometry fixtures retain legacy authored climate.
pub(crate) fn snow_at(ground: Option<bool>, map: &str, point: [f32; 2]) -> f32 {
    SnowLine::for_ground(ground, map).cover(point)
}

pub(crate) fn frame_snow_cover(frame: &crystal_render_api::VisualWorldFrame, map: &str, point: [f32; 2]) -> f32 {
    snow_at(frame.snow_ground, map, point)
}

pub(crate) fn snowy(map: &str) -> bool {
    matches!(
        map,
        "MnEly"
            | "MnSoudan"
            | "MnElyShorePass"
            | "MnInternationalFalls"
            | "MnRainyRiverIcefields"
            | "MnGrandRapids"
            | "MnBemidji"
            | "MnBemidjiNorthwoods"
            | "MnR08C00R00"
            | "MnR08C01R00"
            | "MnR14C01R00"
            | "MnR14C01R01"
            | "MnR20C00R00"
            | "MnR20C00R01"
    ) || matches!(chunk(map), Some("MnR09" | "MnR12" | "MnR13" | "MnR17"))
}

/// Static cover in map-local 8px cells. The melt zones follow the weather
/// lines in the authored map, which are expressed in 16px movement squares.
#[derive(Clone, Copy)]
pub(crate) enum SnowLine {
    Clear,
    Winter,
    Eastward(f32, f32),
    Southward,
    Westward,
}

impl SnowLine {
    /// Share live snow cover across the route floor, rocks and tree line.
    pub(crate) fn for_ground(ground: Option<bool>, map: &str) -> Self {
        match ground {
            _ if map == "MnStillrootGrove" => Self::Winter,
            Some(true) if outdoors(map) => Self::Winter,
            Some(_) => Self::Clear,
            None => Self::for_map(map),
        }
    }

    pub(crate) fn for_map(map: &str) -> Self {
        match map {
            "MnElyShorePass" => Self::Eastward(16., 8.),
            "MnR20C01R00" | "MnR20C01R01" => Self::Eastward(76., 48.),
            "MnR10C00R00" => Self::Eastward(128., 68.),
            "MnR08C00R01" | "MnR08C01R01" => Self::Southward,
            "MnR14C00R00" | "MnR14C00R01" => Self::Westward,
            _ if snowy(map) => Self::Winter,
            _ => Self::Clear,
        }
    }

    pub(crate) fn cover(self, [x, z]: [f32; 2]) -> f32 {
        match self {
            Self::Clear => 0.,
            Self::Winter => 1.,
            Self::Eastward(end, width) => (end - x) / width,
            Self::Southward => (64. - z) / 52.,
            Self::Westward => (x - 68.) / 48.,
        }
        .clamp(0., 1.)
    }
}

pub(crate) fn snow_cover(map: &str, point: [f32; 2]) -> f32 {
    SnowLine::for_map(map).cover(point)
}

pub(crate) fn prairie(map: &str) -> bool {
    matches!(chunk(map), Some("MnR02" | "MnR16"))
        || matches!(map, "MnFieldMargin" | "MnFormerShores")
}

pub(crate) fn mine(map: &str) -> bool {
    matches!(
        map,
        "MnIronDrillCore"
            | "MnIronHaulage"
            | "MnIronPumpGallery"
            | "MnIronSump"
            | "MnIronVentilation"
            | "MnR05RockCut"
    )
}

/// Frozen chambers share the same cutaway, sliding surface and low stops.
/// Whether the local 3D renderer has an authored glacial chamber for this map.
pub fn ice_cave(map: &str) -> bool {
    crate::mesh::glacier::chamber(map).is_some()
}

/// Whether this Minnesota map uses the cave cutaway and its underground lighting.
pub fn cave(map: &str) -> bool {
    mine(map)
        || ice_cave(map)
        || matches!(
            map,
            "MnDriftlessLampGallery"
                | "MnInnerBasin"
                | "MnIronDrillApproach"
                | "MnR10CaveB1F"
                | "MnR13CaveB1F"
                | "MnR17CaveB1F"
        )
        || (map.starts_with("MnR") && map.ends_with("Cave1F"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_weather_is_global_but_stillroot_and_enclosed_rooms_keep_identity() {
        use crystal_render_api::VisualWorldFrame;
        let mut frame=VisualWorldFrame{snow_ground:Some(false),..Default::default()};
        for map in ["MnWinona","MnEly","MnR12C00R00","MnRainyRiverIcefields"]{
            assert_eq!(frame_snow_cover(&frame,map,[2.,8.]),0.);
        }
        assert_eq!(frame_snow_cover(&frame,"MnStillrootGrove",[2.,8.]),1.);
        frame.snow_ground=Some(true);
        for map in ["MnWinona","MnEly","MnR12C00R00","MnRainyRiverIcefields"]{
            assert_eq!(frame_snow_cover(&frame,map,[2.,8.]),1.);
        }
        assert_eq!(frame_snow_cover(&frame,"MnElyLodge",[2.,8.]),0.);
        assert_eq!(frame_snow_cover(&frame,"MnVoyageursIceB1F",[2.,8.]),0.);
    }
    #[test]
    fn snow_ends_at_authorable_green_connections() {
        for (map, cold, warm) in [
            ("MnElyShorePass", [8., 0.], [16., 0.]),
            ("MnR20C01R00", [28., 2.], [76., 2.]),
            ("MnR10C00R00", [60., 10.], [128., 10.]),
            ("MnR08C01R01", [0., 12.], [0., 64.]),
            ("MnR14C00R01", [116., 8.], [68., 8.]),
        ] {
            assert_eq!(snow_cover(map, cold), 1., "{map}");
            assert_eq!(snow_cover(map, warm), 0., "{map}");
            assert_eq!(
                snow_cover(map, [(cold[0] + warm[0]) * 0.5, (cold[1] + warm[1]) * 0.5]),
                0.5
            );
        }
        for map in [
            "MnBoundaryWaters",
            "MnPreservePineEntry",
            "MnGrandMarais",
            "MnR11C00R03",
        ] {
            assert_eq!(snow_cover(map, [0., 0.]), 0., "{map}");
        }
    }

    #[test]
    fn towns_and_connected_trails_exclude_their_interiors() {
        for map in [
            "MnR01C00R00",
            "MnMississippiLowerWoodsC01R02",
            "MnWinona",
            "MnBoundaryWaters",
        ] {
            assert!(outdoors(map), "{map}");
        }
        for map in [
            "MnWinonaHome2F",
            "MnElyPokecenter1F",
            "MnR11SplitRockLighthouse",
            "MnR12Cave1F",
            "MnBrainerdGym",
            "Route29",
        ] {
            assert!(!outdoors(map) && !shore(map) && !snowy(map), "{map}");
        }
    }
}
