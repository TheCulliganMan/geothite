//! Public rooms and caverns. Inlays frame the clear approach to
//! each challenge. Worn mine strips and paired lines trace the working
//! aisles, breaking at walls, water and service hatches.

mod inlays;

use super::Print;
use inlays::{
    ANCHOR, Art, BOOK, BORDER, COMPASS, CROWN, DOME, DRAIN, FAN, FROST, HELIX, KNOT, LAMP, LOAF,
    MOTHOSAIC, PINE, POST, PRAIRIE, PULSE, QUILT_STAR, RAIL, RIPPLE, RIVET, SHALE, SPAR, STITCH, STRIPE,
    TREAD, TRILUME, TWIN, WAKE, WAVE, WIND, WING,
};

type Inks = [[u8; 3]; 4];
type Strip = (Art, &'static [(i32, i32)]);

/// Authored floor motifs with dimensional counterparts. The motif and
/// per-room inks travel together. A location by itself never selects art.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inlay {
    Trilume,
    Twin,
    Stripe,
    Drain,
    Rivet,
    Tread,
    Vent,
    Spar,
    Shale,
    Frost,
    Lamp,
    Key,
    Ripple,
    Wake,
}

/// Identify a complete native print by its rows, including transparent gaps.
pub fn inlay(print: &Print) -> Option<Inlay> {
    [
        (TRILUME, Inlay::Trilume),
        (TWIN, Inlay::Twin),
        (STRIPE, Inlay::Stripe),
        (DRAIN, Inlay::Drain),
        (RIVET, Inlay::Rivet),
        (TREAD, Inlay::Tread),
        (FAN, Inlay::Vent),
        (SPAR, Inlay::Spar),
        (SHALE, Inlay::Shale),
        (FROST, Inlay::Frost),
        (LAMP, Inlay::Lamp),
        (WING, Inlay::Key),
        (RIPPLE, Inlay::Ripple),
        (WAKE, Inlay::Wake),
    ]
    .into_iter()
    .find_map(|(art, kind)| (print.art == art).then_some(kind))
}

const BALSAM: Inks = [
    [250, 235, 158],
    [152, 189, 106],
    [62, 132, 98],
    [47, 86, 84],
];
const SPRUCE: Inks = [
    [255, 226, 168],
    [225, 162, 79],
    [66, 141, 115],
    [36, 82, 88],
];
const TEAL: Inks = [
    [212, 239, 212],
    [106, 180, 162],
    [56, 122, 129],
    [42, 67, 81],
];
const LAKE: Inks = [
    [221, 247, 226],
    [114, 198, 197],
    [53, 134, 170],
    [45, 85, 131],
];
const ICE: Inks = [
    [246, 255, 223],
    [167, 222, 245],
    [90, 153, 209],
    [68, 95, 154],
];
const ROSE: Inks = [
    [255, 237, 191],
    [235, 155, 110],
    [190, 78, 81],
    [116, 56, 83],
];
const NAVY: Inks = [
    [251, 236, 187],
    [219, 162, 82],
    [72, 103, 142],
    [48, 62, 95],
];
const HONEY: Inks = [
    [252, 242, 182],
    [234, 176, 85],
    [178, 115, 64],
    [94, 72, 74],
];
const RUST: Inks = [[251, 215, 151], [196, 125, 79], [117, 86, 77], [69, 59, 69]];

// Glazed species tiles keep their colors even when the surrounding trim changes.
fn glaze(art: Art, trim: Inks) -> Inks {
    if art == MOTHOSAIC {
        [[255, 230, 255], [206, 144, 255], [103, 86, 189], [47, 29, 78]]
    } else if art == TRILUME {
        [[255, 245, 153], [248, 166, 58], [39, 132, 143], [20, 48, 69]]
    } else {
        trim
    }
}

pub(super) fn draw(map: &str, put: &mut impl FnMut(Print)) {
    let (inks, details): (Inks, &[Strip]) = match map {
        "MnBoundaryIntake" => (
            TEAL,
            &[
                (DRAIN, &[(6, 8), (9, 14), (18, 14), (25, 18), (10, 6)]),
                (
                    TWIN,
                    &[
                        (6, 9),
                        (6, 10),
                        (6, 11),
                        (6, 14),
                        (6, 15),
                        (6, 16),
                        (18, 15),
                        (18, 16),
                        (10, 7),
                        (10, 8),
                    ],
                ),
                (
                    STRIPE,
                    &[
                        (10, 14),
                        (11, 14),
                        (12, 14),
                        (13, 14),
                        (14, 14),
                        (15, 14),
                        (16, 14),
                        (17, 14),
                    ],
                ),
                (RIVET, &[(10, 18), (11, 18), (12, 18), (13, 18)]),
            ],
        ),
        "MnBoundaryWatersSurveyShelter" => (
            SPRUCE,
            &[
                (COMPASS, &[(8, 7)]),
                (BORDER, &[(6, 7), (7, 7), (9, 7), (10, 7)]),
                (PINE, &[(5, 7), (11, 7)]),
            ],
        ),
        "MnDetroitLakesStation" => (
            LAKE,
            &[
                (WAVE, &[(10, 16), (11, 16), (12, 11), (13, 11)]),
                (STITCH, &[(9, 16), (12, 16)]),
                (BORDER, &[(10, 11), (11, 11), (14, 11), (15, 11)]),
            ],
        ),
        "MnDriftlessLampGallery" => (
            HONEY,
            &[
                (LAMP, &[(10, 10), (19, 17)]),
                (SPAR, &[(12, 8), (9, 14), (12, 21), (18, 22), (18, 8)]),
                (SHALE, &[(7, 18), (15, 6), (14, 24)]),
            ],
        ),
        "MnDuluthBoatBuilder" => (
            NAVY,
            &[
                (ANCHOR, &[(8, 7)]),
                (RAIL, &[(7, 6), (7, 7), (7, 8), (9, 6), (9, 7), (9, 8)]),
                (WAVE, &[(10, 8), (11, 8)]),
            ],
        ),
        "MnDuluthHarborWorkshop" => (
            RUST,
            &[
                (TREAD, &[(6, 8), (7, 8), (9, 8), (10, 8)]),
                (ANCHOR, &[(8, 8)]),
            ],
        ),
        "MnDuluthMaritimeCoop3F" => (
            LAKE,
            &[
                (COMPASS, &[(8, 7)]),
                (WAVE, &[(5, 7), (11, 7)]),
                (BORDER, &[(6, 7), (7, 7), (9, 7)]),
            ],
        ),
        "MnDuluthOreWarehouse1F" => (
            RUST,
            &[
                (RIVET, &[(6, 6), (7, 6), (8, 6), (9, 6)]),
                (TREAD, &[(7, 8), (8, 8), (9, 8)]),
            ],
        ),
        "MnDuluthOreWarehouse2F" => (
            HONEY,
            &[
                (TWIN, &[(7, 5), (7, 6), (7, 7)]),
                (TREAD, &[(8, 7), (9, 7)]),
                (RIVET, &[(7, 8), (7, 9)]),
            ],
        ),
        "MnDuluthTrainingAnnex" => (
            ROSE,
            &[
                (PULSE, &[(7, 7), (8, 7)]),
                (STITCH, &[(5, 7), (6, 7), (9, 7), (10, 7)]),
                (RAIL, &[(4, 6), (4, 7), (4, 8), (11, 6), (11, 7), (11, 8)]),
            ],
        ),
        "MnFairDairy" => (
            HONEY,
            &[
                (LOAF, &[(4, 4), (5, 4)]),
                (STITCH, &[(3, 4), (6, 4)]),
                (BORDER, &[(3, 5), (4, 5), (5, 5), (6, 5)]),
            ],
        ),
        "MnGrandMaraisFieldStation" => (
            LAKE,
            &[
                (COMPASS, &[(4, 4)]),
                (WAVE, &[(6, 5), (7, 5)]),
                (STITCH, &[(3, 4), (5, 4)]),
            ],
        ),
        "MnGrandMaraisLighthouse" => (
            HONEY,
            &[
                (LAMP, &[(4, 6), (5, 6)]),
                (WAVE, &[(3, 7), (4, 7), (5, 7), (6, 7)]),
            ],
        ),
        "MnGrandMaraisShoreGate" => (
            LAKE,
            &[
                (WAVE, &[(3, 4), (4, 4), (5, 4), (6, 4)]),
                (BORDER, &[(3, 5), (4, 5), (5, 5), (6, 5)]),
            ],
        ),
        "MnGrandRapidsSurveyDepot" => (
            SPRUCE,
            &[
                (COMPASS, &[(12, 13)]),
                (KNOT, &[(10, 13), (14, 13)]),
                (BORDER, &[(11, 13), (13, 13)]),
                (
                    RAIL,
                    &[(10, 12), (10, 11), (10, 10), (14, 12), (14, 11), (14, 10)],
                ),
                (WING, &[(8, 7), (9, 6), (15, 7)]),
            ],
        ),
        "MnIceCargoBasement" => (
            RUST,
            &[
                (
                    TREAD,
                    &[
                        (6, 8),
                        (7, 8),
                        (8, 8),
                        (9, 8),
                        (18, 8),
                        (19, 8),
                        (20, 8),
                        (21, 8),
                    ],
                ),
                (RIVET, &[(12, 4), (13, 4), (14, 4), (15, 4)]),
                (STRIPE, &[(13, 16), (14, 16), (15, 16), (16, 16), (17, 16)]),
                (DRAIN, &[(25, 15), (4, 14)]),
            ],
        ),
        "MnIceMaintenance" => (
            TEAL,
            &[
                (
                    DRAIN,
                    &[(5, 5), (11, 10), (5, 12), (17, 8), (24, 16), (26, 10)],
                ),
                (
                    TWIN,
                    &[
                        (5, 6),
                        (5, 7),
                        (5, 8),
                        (5, 9),
                        (5, 10),
                        (5, 11),
                        (17, 9),
                        (17, 10),
                        (24, 17),
                        (24, 18),
                        (24, 19),
                    ],
                ),
                (STRIPE, &[(6, 10), (7, 10), (8, 10), (9, 10), (10, 10)]),
            ],
        ),
        "MnIceOperations" => (
            ROSE,
            &[
                (FAN, &[(7, 12), (20, 11)]),
                (RAIL, &[(5, 11), (8, 12), (19, 11), (21, 11)]),
                (
                    STRIPE,
                    &[
                        (9, 12),
                        (10, 12),
                        (11, 12),
                        (12, 12),
                        (13, 12),
                        (22, 11),
                        (23, 11),
                        (24, 11),
                    ],
                ),
                (TREAD, &[(20, 17), (21, 17), (22, 17), (23, 17)]),
            ],
        ),
        "MnIceRecords" => (
            NAVY,
            &[
                (BOOK, &[(6, 6), (12, 6), (23, 6), (26, 6)]),
                (STITCH, &[(7, 6), (11, 6), (24, 6), (25, 6)]),
                (
                    BORDER,
                    &[
                        (7, 12),
                        (8, 12),
                        (9, 12),
                        (10, 12),
                        (11, 12),
                        (12, 12),
                        (13, 12),
                        (23, 15),
                        (24, 15),
                        (25, 15),
                        (26, 15),
                    ],
                ),
            ],
        ),
        "MnIceRelayFloor" => (
            TEAL,
            &[
                (
                    TWIN,
                    &[
                        (10, 5),
                        (10, 6),
                        (10, 7),
                        (10, 8),
                        (10, 9),
                        (21, 8),
                        (21, 9),
                        (21, 10),
                        (21, 11),
                        (21, 12),
                        (21, 13),
                    ],
                ),
                (DRAIN, &[(10, 10), (21, 14)]),
                (
                    STRIPE,
                    &[
                        (11, 10),
                        (12, 10),
                        (13, 10),
                        (14, 10),
                        (15, 10),
                        (17, 14),
                        (18, 14),
                        (19, 14),
                        (20, 14),
                    ],
                ),
            ],
        ),
        "MnIceTransfer" => (
            HONEY,
            &[
                (
                    TREAD,
                    &[
                        (9, 9),
                        (10, 9),
                        (11, 9),
                        (12, 9),
                        (13, 9),
                        (20, 9),
                        (21, 9),
                        (22, 9),
                        (23, 9),
                        (24, 9),
                    ],
                ),
                (RIVET, &[(12, 15), (13, 15), (14, 15), (15, 15)]),
                (STRIPE, &[(23, 15), (24, 15), (25, 15), (26, 15), (27, 15)]),
            ],
        ),
        "MnInnerBasin" => (
            LAKE,
            &[
                (RIPPLE, &[(16, 19), (13, 24), (23, 21), (26, 24)]),
                (WAKE, &[(12, 21), (19, 25), (25, 20)]),
                (SHALE, &[(9, 26), (30, 17), (21, 14)]),
                (SPAR, &[(8, 19), (32, 21), (17, 6)]),
            ],
        ),
        "MnIronDrillApproach" => (
            RUST,
            &[
                (TREAD, &[(10, 20), (11, 20), (12, 20), (13, 20)]),
                (
                    SHALE,
                    &[(7, 26), (6, 18), (11, 11), (17, 17), (16, 4), (19, 10)],
                ),
                (RIVET, &[(10, 12), (11, 12)]),
                (SPAR, &[(8, 21), (14, 7), (13, 13)]),
            ],
        ),
        "MnIronDrillCore" => (
            HONEY,
            &[
                (
                    TWIN,
                    &[(11, 18), (11, 19), (11, 20), (11, 21), (11, 22), (11, 23)],
                ),
                (
                    TREAD,
                    &[(13, 15), (14, 15), (15, 15), (16, 15), (17, 15), (18, 15)],
                ),
                (SPAR, &[(9, 26), (13, 20), (19, 9), (10, 8)]),
                (SHALE, &[(11, 10), (14, 6), (19, 13)]),
            ],
        ),
        "MnIronHaulage" => (
            RUST,
            &[
                (
                    RIVET,
                    &[
                        (20, 10),
                        (21, 10),
                        (22, 10),
                        (23, 10),
                        (24, 10),
                        (25, 10),
                        (28, 10),
                        (29, 10),
                        (30, 10),
                        (31, 10),
                        (32, 10),
                    ],
                ),
                (
                    TREAD,
                    &[(13, 8), (11, 8), (12, 8), (36, 8), (37, 8), (38, 8)],
                ),
                (SPAR, &[(15, 14), (7, 5), (30, 6), (42, 8)]),
            ],
        ),
        "MnIronPumpGallery" => (
            TEAL,
            &[
                (
                    TWIN,
                    &[(7, 8), (7, 10), (7, 11), (7, 12), (7, 13), (7, 14), (7, 15)],
                ),
                (DRAIN, &[(7, 16), (13, 16), (24, 16), (27, 16)]),
                (
                    STRIPE,
                    &[
                        (8, 16),
                        (9, 16),
                        (10, 16),
                        (11, 16),
                        (12, 16),
                        (25, 16),
                        (26, 16),
                    ],
                ),
                (SPAR, &[(10, 8), (29, 7), (31, 5)]),
            ],
        ),
        "MnIronSump" => (
            TEAL,
            &[
                (WAKE, &[(9, 10), (7, 15), (11, 13)]),
                (RIPPLE, &[(9, 12), (12, 9)]),
                (DRAIN, &[(7, 20), (23, 19)]),
                (TREAD, &[(7, 24), (8, 24), (9, 24), (22, 24), (23, 24)]),
                (SHALE, &[(6, 7), (21, 8), (24, 13)]),
            ],
        ),
        "MnIronVentilation" => (
            RUST,
            &[
                (FAN, &[(8, 8), (24, 16)]),
                (DRAIN, &[(13, 18), (18, 18)]),
                (STRIPE, &[(14, 18), (15, 18), (16, 18), (17, 18)]),
                (SHALE, &[(6, 13), (22, 9), (23, 25)]),
                (SPAR, &[(5, 19), (11, 14), (25, 21)]),
            ],
        ),
        "MnItascaGatehouse" => (
            BALSAM,
            &[
                (PINE, &[(3, 4), (6, 4)]),
                (WAVE, &[(4, 4), (5, 4)]),
                (BORDER, &[(3, 5), (4, 5), (5, 5), (6, 5)]),
            ],
        ),
        // The rebuilt axial ceremonial floor supplies its own compass and
        // bronze border. The old small-room stamps used only the left side
        // of the expanded floor and are absent from the actual 2D artwork.
        "MnLeagueChampion" => return,
        // The restored native archival hall is a burgundy and gold
        // record court. The pre-expansion blue prints hung across its now
        // blocked bookcases in 3D and were already suppressed in 2D.
        "MnLeagueHallOfFame" => return,
        "MnLeagueLobby" => (
            HONEY,
            &[
                (COMPASS, &[(4, 4), (5, 4)]),
                (STITCH, &[(3, 4), (6, 4)]),
                (BORDER, &[(3, 5), (4, 5), (5, 5), (6, 5)]),
            ],
        ),
        "MnLeagueRoom1" => (
            BALSAM,
            &[
                (MOTHOSAIC, &[(3, 9), (6, 9)]),
                (STITCH, &[(4, 9), (5, 9)]),
                (WING, &[(4, 12), (5, 13), (4, 14)]),
            ],
        ),
        "MnLeagueRoom2" => (
            RUST,
            &[
                (FAN, &[(3, 9), (6, 9)]),
                (BORDER, &[(4, 9), (5, 9)]),
                (RIVET, &[(4, 12), (5, 12), (4, 14), (5, 14)]),
            ],
        ),
        "MnLeagueRoom3" => (
            ICE,
            &[
                (FROST, &[(3, 9), (6, 9)]),
                (STITCH, &[(4, 9), (5, 9)]),
                (SPAR, &[(5, 11), (4, 12), (5, 14)]),
            ],
        ),
        "MnLeagueRoom4" => (
            ROSE,
            &[
                (KNOT, &[(3, 9), (6, 9)]),
                (PULSE, &[(4, 9), (5, 9)]),
                (BORDER, &[(4, 12), (5, 12), (4, 14), (5, 14)]),
            ],
        ),
        "MnMinneapolisBattleClub" => (
            ROSE,
            &[
                (KNOT, &[(6, 7), (13, 7), (6, 11), (13, 11)]),
                (
                    BORDER,
                    &[
                        (7, 7),
                        (8, 7),
                        (9, 7),
                        (10, 7),
                        (11, 7),
                        (12, 7),
                        (7, 11),
                        (8, 11),
                        (9, 11),
                        (10, 11),
                        (11, 11),
                        (12, 11),
                    ],
                ),
                (RAIL, &[(6, 8), (6, 9), (6, 10), (13, 8), (13, 9), (13, 10)]),
            ],
        ),
        "MnMinneapolisDispatchOffice" => (
            NAVY,
            &[
                (POST, &[(7, 7), (9, 7), (15, 7)]),
                (STRIPE, &[(6, 7), (8, 7), (10, 7), (14, 7), (16, 7)]),
                (TREAD, &[(11, 11), (12, 11), (13, 11)]),
            ],
        ),
        "MnMinneapolisFoundryMuseum" => (
            RUST,
            &[(RIVET, &[(3, 2), (4, 2)]), (TREAD, &[(3, 3), (4, 3)])],
        ),
        "MnMinneapolisRiverInn" => (
            LAKE,
            &[(WAVE, &[(1, 5), (2, 5)]), (STITCH, &[(1, 4), (2, 4)])],
        ),
        "MnMothlightLodge" => (
            HONEY,
            &[
                (MOTHOSAIC, &[(5, 10), (20, 10), (5, 18), (20, 18)]),
                (
                    WING,
                    &[
                        (6, 10),
                        (7, 9),
                        (19, 10),
                        (18, 9),
                        (6, 18),
                        (7, 17),
                        (19, 18),
                        (18, 17),
                    ],
                ),
                (
                    STITCH,
                    &[
                        (6, 26),
                        (7, 26),
                        (8, 26),
                        (9, 26),
                        (16, 26),
                        (17, 26),
                        (18, 26),
                        (19, 26),
                    ],
                ),
            ],
        ),
        "MnMothlightLoft" => (
            ROSE,
            &[
                (MOTHOSAIC, &[(4, 5), (8, 5), (12, 5)]),
                (STITCH, &[(5, 5), (9, 5), (13, 5)]),
            ],
        ),
        "MnNorthShorePieShop" => (
            ROSE,
            &[(LOAF, &[(1, 4), (5, 4)]), (STITCH, &[(1, 5), (5, 5)])],
        ),
        "MnR01Cave1F" => (
            HONEY,
            &[
                (SPAR, &[(15, 16), (38, 9)]),
                (TRILUME, &[(20, 7), (40, 17)]),
            ],
        ),
        "MnR01Farmhouse" => (
            HONEY,
            &[
                (PRAIRIE, &[(2, 6), (8, 6)]),
                (STITCH, &[(2, 7), (3, 7), (4, 7), (5, 7), (6, 7), (7, 7)]),
            ],
        ),
        "MnR03Cave1F" => (
            LAKE,
            &[
                (RIPPLE, &[(7, 17), (5, 23), (28, 17), (32, 21)]),
                (WAKE, &[(8, 21), (11, 15), (30, 19), (31, 23)]),
                (
                    SHALE,
                    &[
                        (13, 17),
                        (15, 15),
                        (23, 13),
                        (25, 8),
                        (32, 10),
                        (33, 15),
                        (27, 25),
                    ],
                ),
                (SPAR, &[(13, 24), (27, 10), (32, 27)]),
            ],
        ),
        "MnR05RockCut" => (
            RUST,
            &[
                (
                    SHALE,
                    &[
                        (5, 25),
                        (8, 23),
                        (9, 21),
                        (12, 18),
                        (15, 16),
                        (11, 15),
                        (13, 11),
                        (14, 7),
                    ],
                ),
                (SPAR, &[(7, 26), (8, 19), (16, 10)]),
                (TRILUME, &[(11, 19), (12, 9)]),
            ],
        ),
        "MnR09Cave1F" => (
            HONEY,
            &[
                (
                    SPAR,
                    &[
                        (6, 15),
                        (10, 13),
                        (9, 10),
                        (7, 6),
                        (13, 6),
                        (20, 5),
                        (23, 11),
                    ],
                ),
                (
                    SHALE,
                    &[(4, 16), (11, 11), (9, 4), (16, 8), (19, 10), (24, 12)],
                ),
                (TRILUME, &[(12, 8), (22, 6)]),
            ],
        ),
        "MnR10Cave1F" => (
            TEAL,
            &[
                (RIPPLE, &[(18, 38), (23, 42)]),
                (WAKE, &[(15, 39), (19, 43), (24, 37)]),
                (
                    SHALE,
                    &[
                        (11, 42),
                        (17, 35),
                        (25, 32),
                        (19, 29),
                        (16, 23),
                        (8, 20),
                        (11, 16),
                        (16, 10),
                        (23, 8),
                        (21, 3),
                    ],
                ),
                (
                    SPAR,
                    &[
                        (14, 40),
                        (24, 34),
                        (17, 27),
                        (8, 24),
                        (14, 19),
                        (11, 10),
                        (25, 5),
                    ],
                ),
                (TRILUME, &[(11, 21), (23, 12)]),
            ],
        ),
        "MnR11SplitRockLighthouse" => (
            NAVY,
            &[
                (LAMP, &[(5, 5), (6, 5)]),
                (WAVE, &[(4, 6), (5, 6), (6, 6), (7, 6)]),
                (STITCH, &[(4, 7), (7, 7)]),
            ],
        ),
        "MnR12Cave1F" => (
            LAKE,
            &[
                (RIPPLE, &[(14, 13), (18, 11), (23, 14), (20, 20)]),
                (WAKE, &[(14, 15), (25, 17), (18, 22), (25, 12)]),
                (SPAR, &[(10, 14), (11, 20), (8, 7), (29, 8), (30, 16)]),
                (SHALE, &[(6, 10), (10, 18), (13, 21), (30, 12), (25, 20)]),
            ],
        ),
        "MnR13Cave1F" => (
            TEAL,
            &[
                (RIPPLE, &[(12, 10), (18, 13)]),
                (WAKE, &[(13, 14), (15, 9), (16, 12)]),
                (
                    SHALE,
                    &[
                        (8, 19),
                        (7, 14),
                        (8, 10),
                        (12, 6),
                        (19, 7),
                        (21, 13),
                        (18, 17),
                    ],
                ),
                (SPAR, &[(10, 17), (9, 7), (21, 9), (14, 20)]),
            ],
        ),
        "MnR17Cave1F" => (
            SPRUCE,
            &[
                (
                    WING,
                    &[
                        (9, 24),
                        (10, 23),
                        (13, 22),
                        (14, 21),
                        (22, 23),
                        (23, 22),
                        (25, 17),
                        (24, 16),
                        (26, 12),
                        (27, 11),
                    ],
                ),
                (WAKE, &[(18, 20), (20, 17)]),
                (RIPPLE, &[(21, 20)]),
                (SHALE, &[(9, 15), (12, 12), (17, 8), (25, 9)]),
            ],
        ),
        "MnR19DetroitGate" => (
            LAKE,
            &[
                (WAVE, &[(3, 3), (6, 3)]),
                (STITCH, &[(4, 3), (5, 3)]),
                (BORDER, &[(3, 4), (4, 4), (5, 4), (6, 4)]),
            ],
        ),
        "MnR20Cave1F" => (
            ICE,
            &[
                (RIPPLE, &[(16, 13), (26, 14), (33, 13)]),
                (WAKE, &[(18, 11), (21, 15), (29, 12)]),
                (
                    SHALE,
                    &[
                        (6, 16),
                        (8, 12),
                        (10, 8),
                        (15, 6),
                        (21, 4),
                        (30, 5),
                        (34, 8),
                        (39, 10),
                        (41, 15),
                        (25, 17),
                    ],
                ),
                (SPAR, &[(9, 14), (19, 5), (32, 6), (38, 12), (43, 16)]),
            ],
        ),
        "MnRochesterFossilLab" => (
            HONEY,
            &[
                (TRILUME, &[(4, 5)]),
                (HELIX, &[(5, 5)]),
                (STITCH, &[(3, 5), (6, 5)]),
            ],
        ),
        "MnStCloudStation" => (
            ICE,
            &[
                (WIND, &[(9, 15), (12, 15)]),
                (
                    BORDER,
                    &[(10, 15), (11, 15), (9, 11), (10, 11), (11, 11), (12, 11)],
                ),
                (WING, &[(8, 12), (13, 12)]),
            ],
        ),
        "MnStPaulCapitolHall" => (
            NAVY,
            &[
                (DOME, &[(5, 5), (9, 5)]),
                (STITCH, &[(6, 5), (7, 5), (8, 5)]),
                (BORDER, &[(10, 3), (11, 3), (12, 3), (13, 3)]),
            ],
        ),
        "MnStPaulCapitolLibrary" => (
            RUST,
            &[
                (BOOK, &[(6, 8), (10, 8)]),
                (STITCH, &[(7, 8), (8, 8), (9, 8)]),
                (BORDER, &[(6, 9), (7, 9), (8, 9), (9, 9), (10, 9)]),
            ],
        ),
        "MnStPaulUnionDepot" => (
            HONEY,
            &[
                (DOME, &[(14, 19), (15, 19)]),
                (BORDER, &[(12, 19), (13, 19), (16, 19), (17, 19)]),
                (COMPASS, &[(14, 11), (15, 11)]),
                (KNOT, &[(12, 11), (17, 11)]),
                (STITCH, &[(13, 11), (16, 11)]),
            ],
        ),
        "MnStaplesStation" => (
            BALSAM,
            &[
                (PINE, &[(8, 14), (11, 14)]),
                (STITCH, &[(9, 14), (10, 14)]),
                (RIVET, &[(9, 11), (10, 11), (11, 11), (12, 11)]),
            ],
        ),
        "MnTallTaleForestGate" => (
            SPRUCE,
            &[
                (WING, &[(3, 4), (6, 4)]),
                (PINE, &[(4, 4), (5, 4)]),
                (BORDER, &[(3, 5), (4, 5), (5, 5), (6, 5)]),
            ],
        ),
        "MnVoyageursIce1F" => (
            ICE,
            &[
                (FROST, &[(7, 6), (19, 19), (33, 19), (33, 7)]),
                (
                    SPAR,
                    &[
                        (4, 4),
                        (8, 7),
                        (15, 14),
                        (17, 18),
                        (20, 15),
                        (27, 13),
                        (31, 10),
                        (34, 8),
                        (35, 18),
                    ],
                ),
            ],
        ),
        "MnVoyageursIceB1F" => (
            ICE,
            &[
                (FROST, &[(7, 5), (15, 15), (21, 8), (26, 16), (24, 23)]),
                (
                    SPAR,
                    &[
                        (4, 7),
                        (7, 15),
                        (10, 14),
                        (16, 12),
                        (19, 10),
                        (26, 19),
                        (22, 24),
                        (4, 21),
                    ],
                ),
            ],
        ),
        // The native field station now owns a dry ceramic survey floor.
        // Its original LCD room plan already suppressed this retired 4-wake
        // / 2-wave stencil; the dimensional compositor did not. There is
        // no water feature in these six live walking quadrants.
        "MnWinonaFieldStation" => return,
        "MnWinonaHome1F" => (HONEY, &[(QUILT_STAR, &[(2, 5)])]),
        "MnWinonaHome2F" => (LAKE, &[(QUILT_STAR, &[(2, 3)])]),
        "MnWinonaStation" => (
            RUST,
            &[
                (WAVE, &[(9, 14), (12, 14)]),
                (STITCH, &[(10, 14), (11, 14)]),
                (BORDER, &[(9, 11), (10, 11), (11, 11), (12, 11)]),
                (KNOT, &[(8, 11), (13, 11)]),
            ],
        ),
        _ => return,
    };
    for &(art, sites) in details {
        let inks = glaze(art, inks);
        for &(x, y) in sites {
            put(Print { x, y, art, inks });
        }
    }
}
