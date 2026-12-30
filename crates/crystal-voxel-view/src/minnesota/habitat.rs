//! Shared provenance for forest stands, ground cover and water margins.
//! Positions are measured in 8-pixel cells in the owning exterior.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Habitat {
    Town,
    Prairie,
    Bluffs,
    Bottomland,
    Pine,
    Thicket,
    Fen,
    Granite,
    Superior,
    Lakes,
    Iron,
    Tamarack,
}

/// R19 enters at the northeast pines, bends at the oak fingers and
/// reaches the open meadow on the southwest.
pub(crate) fn prairie_weight([x, z]: [f32; 2]) -> f32 {
    (z - x * 0.5 + 16.) / 75.
}

/// The west landing and the island stand on high rock. A low saddle
/// crosses the trail to the sedge meadow below the second lake. These
/// coordinates remain local when a route sees the shore over a seam.
pub(crate) fn boundary_waters([x, z]: [f32; 2]) -> [f32; 2] {
    let saddle = ((x - 117.).abs() - 33.) / 24.;
    let dry = (43. - z + (x * 0.16).sin() * 5.) / 17.;
    let rock = saddle.min(dry).clamp(0., 1.);
    let marsh = ((z - 47. + (x * 0.071).sin() * 8.) / 16.)
        .min((x - 140.) / 37.)
        .clamp(0., 1.);
    [rock, marsh]
}

/// Preserve habitat boundaries bisect two of its six chunks. The four
/// main habitats meet at core x=64, y=72 (west) and y=56 (east). The
/// thicket covers x=0..16, y=30..38. One core square is two cells.
pub(crate) struct Preserve {
    pub east: f32,
    pub thicket: f32,
    pub marsh: f32,
    pub quiet: f32,
}

impl Preserve {
    pub(crate) fn at([x, z]: [f32; 2]) -> Self {
        Self {
            east: (x - 116.) / 24.,
            thicket: ((36. - x) / 8.).min((12. - (z - 68.).abs()) / 8.),
            marsh: (z - 132.) / 24.,
            quiet: (z - 100.) / 24.,
        }
    }
}

/// Stable source chart for connected route sections. The numbered route
/// native layouts are 64x48 core movement cells (128x96 visual cells).
/// Confluence uses its actual shorter western sections instead.
pub(crate) fn origin(map: &str) -> [f32; 2] {
    if let Some(family) = super::chunk(map) {
        let suffix = &map[family.len()..];
        let col = suffix[1..3].parse::<u8>().unwrap_or_default();
        let row = suffix[4..6].parse::<u8>().unwrap_or_default();
        if matches!(
            family.as_bytes(),
            [b'M', b'n', b'R', b'0'..=b'9', b'0'..=b'9']
        ) || family == "MnMississippiUpstreamWoods"
        {
            return [f32::from(col) * 128., f32::from(row) * 96.];
        }
        if family == "MnMississippiConfluence" {
            return [
                match col {
                    0 => 0.,
                    1 => 24.,
                    2 => 152.,
                    3 => 280.,
                    _ => 0.,
                },
                if col == 0 { 16. } else { 0. },
            ];
        }
    }
    match map {
        "MnBoundarySafariC01R00" => [128., 0.],
        "MnBoundarySafariC00R01" | "MnR19C00R01" => [0., 96.],
        "MnBoundarySafariC01R01" => [128., 96.],
        "MnBoundarySafariC00R02" => [0., 192.],
        "MnBoundarySafariC01R02" => [128., 192.],
        _ => [0.; 2],
    }
}

impl Habitat {
    pub(crate) fn oak_openings(point: [f32; 2]) -> Self {
        let meadow = prairie_weight(point);
        if meadow > 0.70 {
            Self::Prairie
        } else if meadow > 0.23 {
            Self::Bluffs
        } else {
            Self::Pine
        }
    }

    pub(crate) fn preserve(point: [f32; 2]) -> Self {
        let part = Preserve::at(point);
        if part.east >= 0.5 {
            if part.quiet >= 0.5 {
                Self::Lakes
            } else {
                Self::Granite
            }
        } else if part.marsh >= 0.5 {
            Self::Fen
        } else if part.thicket >= 0.5 {
            Self::Thicket
        } else {
            Self::Pine
        }
    }

    pub(crate) fn at(map: &str, [x, z]: [f32; 2]) -> Self {
        if super::prairie(map) {
            return Self::Prairie;
        }
        match super::chunk(map).unwrap_or(map) {
            "MnR01" | "MnR04" | "MnR05" | "MnTallTaleTrail" => Self::Bluffs,
            "MnMoorhead" | "MnMankato" => Self::Prairie,
            "MnR03"
            | "MnMississippiWinonaMouth"
            | "MnMississippiConfluence"
            | "MnMississippiLowerWoods"
            | "MnWillowInlet"
            | "MnMississippiUpstreamWoods" => Self::Bottomland,
            "MnLayeredFen" | "MnRootHollow" | "MnR14" | "MnLakeItasca" => Self::Fen,
            "MnCedarHollow" => Self::Pine,
            "MnBlueClayHollow" => Self::Lakes,
            "MnR09" | "MnR10" => Self::Iron,
            "MnR11"
            | "MnDevilsKettle"
            | "MnGrandMarais"
            | "MnDuluth"
            | "MnMaraisCedarApproach"
            | "MnElyShorePass" => Self::Superior,
            "MnR12" | "MnR13" => Self::Granite,
            "MnBoundaryWaters" => {
                let [rock, marsh] = boundary_waters([x, z]);
                if marsh > 0.48 {
                    Self::Fen
                } else if rock > 0.41 {
                    Self::Granite
                } else {
                    Self::Pine
                }
            }
            "MnR07"
            | "MnR08"
            | "MnR15"
            | "MnR18"
            | "MnMilleLacs"
            | "MnLeechLake"
            | "MnBrainerd"
            | "MnDetroitLakesApproach"
            | "MnDetroitLakes" => Self::Lakes,
            "MnR19" => Self::oak_openings([x, z + origin(map)[1]]),
            "MnR20" | "MnRainyRiverIcefields" => Self::Tamarack,
            "MnBoundarySafari" => {
                let [left, top] = origin(map);
                Self::preserve([x + left, z + top])
            }
            "MnWinona" | "MnRochester" | "MnMinneapolis" | "MnStPaul" | "MnStCloud"
            | "MnStateFairgrounds" => Self::Town,
            _ => Self::Pine,
        }
    }
}
