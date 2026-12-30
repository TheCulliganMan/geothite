//! Local trail marks, paving and water details in movement coordinates.
//! Keep the order lexical for lookup. A map may contain multiple stretches of
//! the same surface, such as the two sides of a narrows or a winding path.

mod motifs;

use self::motifs::{
    ARCH, ASTER, LOOBIT_TRACKS, BRAID, CARE, CLOVER, CUP, DRIFT, EDDY, FERN, SPIRE_IMPRINT, FROST,
    VELVAWN_SNOW, LILY, MAPLE, MILLWHEEL, Motif, NORTH_STAR, VELVAWN_TRACKS, PENNANTS, PINE_SEAL, RED_SLAG,
    ROSETTE, SAIL, SEAMS, SEDGE, SHALE, SHARDS, SHIMMER, SHOAL, SHOP, SLABS, SLATE, LOOBIT_SNOW,
    THISTLE, WAKE, WHEAT, WHITE_CAP,
};
use super::Print;

type Sites = (Motif, &'static [(i32, i32)]);

struct Scene {
    map: &'static str,
    details: &'static [Sites],
}

pub(super) fn draw(map: &str, put: &mut impl FnMut(Print, super::OutdoorDetail)) {
    let Ok(index) = OUTDOORS.binary_search_by(|scene| scene.map.cmp(map)) else {
        return;
    };
    for &(motif, sites) in OUTDOORS[index].details {
        for &(x, y) in sites {
            put(Print {
                x,
                y,
                art: motif.art,
                inks: motif.inks,
            }, motif.kind);
        }
    }
}

/// A real local thistle plant, not a flat path decal or a generic flower bed.
pub(super) fn thistle(print:&Print)->bool {print.art==THISTLE.art && print.inks==THISTLE.inks}
pub(super) fn maple(print:&Print)->bool {print.art==MAPLE.art && print.inks==MAPLE.inks}
pub(super) fn lily(print: &Print) -> bool { print.art == LILY.art && print.inks == LILY.inks }

/// Only authored, low vegetation: preserve the original stencil and leave
/// architectural decorations, tracks and water motifs alone.
pub(super) fn winter_vegetation_inks(print: &Print) -> Option<[[u8; 3]; 4]> {
    let is = |motif: Motif| print.art == motif.art && print.inks == motif.inks;
    if is(ASTER) || is(THISTLE) {
        Some([
            [238, 245, 249],
            [190, 186, 171],
            [152, 145, 127],
            [97, 127, 137],
        ])
    } else if is(SEDGE) || is(WHEAT) || is(MAPLE) {
        Some([
            [237, 239, 224],
            [192, 180, 151],
            [152, 141, 119],
            [106, 107, 111],
        ])
    } else if is(FERN) || is(CLOVER) {
        Some([
            [233, 244, 248],
            [181, 211, 218],
            [125, 158, 164],
            [88, 120, 138],
        ])
    } else {
        None
    }
}

/// These details are physical snow, not generic blue decoration. Their
/// old source sheets deliberately carried a winter theme; the actual live
/// ground season now determines whether these prints exist.
pub(super) fn snow_only(print: &Print) -> bool {
    [FROST, VELVAWN_SNOW, DRIFT, LOOBIT_SNOW]
        .into_iter()
        .any(|m| print.art == m.art && print.inks == m.inks)
}

const OUTDOORS: &[Scene] = &[
    Scene {
        map: "MnBemidji",
        details: &[
            (CUP, &[(10, 11)]),
            (CARE, &[(31, 11)]),
            (SHOP, &[(41, 21)]),
            (PINE_SEAL, &[(8, 11)]),
            (NORTH_STAR, &[(24, 24)]),
            (SLATE, &[(16, 10), (4, 24), (43, 24), (43, 26)]),
            (FROST, &[(24, 4), (8, 28), (21, 37), (28, 40)]),
            (VELVAWN_SNOW, &[(27, 9), (33, 10), (11, 19), (13, 28)]),
            (DRIFT, &[(24, 15), (32, 22), (19, 28), (11, 38), (13, 39)]),
            (LOOBIT_SNOW, &[(18, 22)]),
            (
                WHITE_CAP,
                &[(42, 32), (45, 36), (37, 38), (44, 43), (46, 44)],
            ),
            (SHOAL, &[(34, 32), (32, 39)]),
            (EDDY, &[(40, 31), (35, 45)]),
            (WAKE, &[(43, 35), (41, 39)]),
        ],
    },
    Scene {
        map: "MnBemidjiNorthwoods",
        details: &[
            (FROST, &[(11, 11)]),
            (VELVAWN_SNOW, &[(2, 17)]),
            (DRIFT, &[(8, 1)]),
            (SLATE, &[(9, 25)]),
        ],
    },
    Scene {
        map: "MnBlueClayHollow",
        details: &[
            (FERN, &[(15, 7), (8, 12), (15, 15)]),
            (LILY, &[(7, 8), (12, 5)]),
            (SHIMMER, &[(9, 6)]),
            (WAKE, &[(12, 10)]),
        ],
    },
    Scene {
        map: "MnBoundarySafariC00R00",
        details: &[
            (SEAMS, &[(28, 20)]),
            (VELVAWN_TRACKS, &[(36, 43)]),
            (ASTER, &[(56, 25)]),
            (LOOBIT_TRACKS, &[(26, 28)]),
            (SEDGE, &[(30, 44)]),
            (FERN, &[(33, 25)]),
            (SHIMMER, &[(17, 18), (9, 26), (44, 31), (21, 45)]),
            (LILY, &[(55, 7), (41, 13), (7, 15), (23, 37), (61, 46)]),
            (SHOAL, &[(32, 14), (51, 16), (12, 43)]),
        ],
    },
    Scene {
        map: "MnBoundarySafariC00R01",
        details: &[
            (VELVAWN_TRACKS, &[(12, 44)]),
            (LOOBIT_TRACKS, &[(28, 4), (37, 4), (36, 18)]),
            (SEDGE, &[(46, 1), (44, 13)]),
            (FERN, &[(62, 11)]),
            (ASTER, &[(2, 45)]),
            (
                LILY,
                &[(61, 1), (19, 11), (11, 21), (3, 33), (13, 35), (55, 45)],
            ),
            (SHOAL, &[(54, 17), (24, 20), (36, 35)]),
            (SHIMMER, &[(52, 8), (44, 26), (26, 45)]),
        ],
    },
    Scene {
        map: "MnBoundarySafariC00R02",
        details: &[
            (LOOBIT_TRACKS, &[(14, 8), (14, 10)]),
            (SHALE, &[(30, 5)]),
            (SEAMS, &[(37, 2)]),
            (VELVAWN_TRACKS, &[(26, 9)]),
            (SEDGE, &[(12, 2)]),
            (FERN, &[(8, 7)]),
            (ASTER, &[(24, 4)]),
            (SHIMMER, &[(47, 2)]),
            (SHOAL, &[(36, 11)]),
            (LILY, &[(1, 1)]),
        ],
    },
    Scene {
        map: "MnBoundarySafariC01R00",
        details: &[
            (SHALE, &[(54, 42)]),
            (SEAMS, &[(13, 32)]),
            (FERN, &[(32, 14), (47, 34)]),
            (ASTER, &[(39, 36), (48, 41)]),
            (LOOBIT_TRACKS, &[(2, 26), (19, 34)]),
            (SEDGE, &[(26, 31)]),
            (SHOAL, &[(48, 14), (8, 17), (9, 39)]),
            (LILY, &[(3, 7), (57, 21), (39, 23), (1, 37)]),
            (SHIMMER, &[(39, 15), (39, 45), (28, 46)]),
        ],
    },
    Scene {
        map: "MnBoundarySafariC01R01",
        details: &[
            (SEAMS, &[(20, 12)]),
            (ASTER, &[(11, 8), (36, 45)]),
            (LOOBIT_TRACKS, &[(8, 11), (4, 13)]),
            (SEDGE, &[(28, 25)]),
            (FERN, &[(43, 31)]),
            (
                LILY,
                &[(57, 1), (1, 2), (29, 15), (1, 24), (3, 46), (51, 46)],
            ),
            (SHIMMER, &[(20, 1), (45, 14), (18, 22), (10, 39)]),
            (SHOAL, &[(26, 7), (53, 35), (19, 43)]),
        ],
    },
    Scene {
        map: "MnBoundarySafariC01R02",
        details: &[
            (VELVAWN_TRACKS, &[(30, 1)]),
            (LOOBIT_TRACKS, &[(41, 2)]),
            (FERN, &[(34, 5)]),
            (SHIMMER, &[(50, 1), (17, 10)]),
            (LILY, &[(45, 7), (51, 7), (33, 11)]),
            (SHOAL, &[(26, 9)]),
        ],
    },
    Scene {
        map: "MnBoundaryWaters",
        details: &[
            (PINE_SEAL, &[(44, 23)]),
            (SLABS, &[(8, 24), (10, 24), (28, 28)]),
            (SEAMS, &[(44, 36), (32, 45)]),
            (BRAID, &[(32, 10), (24, 17), (26, 17)]),
            (MAPLE, &[(59, 25), (33, 36)]),
            (CLOVER, &[(36, 23), (35, 29), (51, 37)]),
            (ASTER, &[(41, 16), (10, 29), (37, 41)]),
            (FERN, &[(28, 8), (14, 33)]),
            (LILY, &[(6, 16), (78, 19), (107, 27)]),
            (SHIMMER, &[(15, 5), (19, 10), (82, 7), (87, 15), (104, 30)]),
            (SHOAL, &[(20, 14), (16, 19), (94, 9), (98, 34)]),
        ],
    },
    Scene {
        map: "MnBrainerd",
        details: &[
            (CARE, &[(9, 23)]),
            (SHOP, &[(19, 23)]),
            (CUP, &[(12, 37)]),
            (MILLWHEEL, &[(10, 37)]),
            (PINE_SEAL, &[(24, 19)]),
            (SEAMS, &[(33, 14), (49, 23), (33, 28)]),
            (BRAID, &[(32, 4), (14, 14)]),
            (MAPLE, &[(59, 25), (32, 42)]),
            (SLABS, &[(4, 24), (6, 24), (21, 37)]),
            (ASTER, &[(6, 12), (26, 14), (12, 30)]),
            (FERN, &[(54, 26), (20, 27)]),
            (CLOVER, &[(41, 19), (36, 36)]),
            (SHIMMER, &[(51, 6), (59, 10)]),
            (WHITE_CAP, &[(46, 6), (53, 7), (52, 13)]),
            (WAKE, &[(45, 16), (55, 16)]),
            (SHOAL, &[(44, 5), (43, 11)]),
            (EDDY, &[(50, 12), (50, 18)]),
        ],
    },
    Scene {
        map: "MnCedarHollow",
        details: &[
            (FERN, &[(9, 4), (9, 10), (14, 15)]),
            (MAPLE, &[(6, 7), (12, 11)]),
            (CLOVER, &[(16, 6)]),
        ],
    },
    Scene {
        map: "MnDetroitLakes",
        details: &[
            (CARE, &[(33, 11)]),
            (SHOP, &[(39, 19)]),
            (SAIL, &[(24, 19)]),
            (BRAID, &[(14, 10), (42, 18), (44, 18)]),
            (MAPLE, &[(8, 19), (45, 28)]),
            (SLABS, &[(24, 6), (16, 22), (18, 22)]),
            (SEAMS, &[(33, 18), (35, 28)]),
            (ASTER, &[(37, 7), (42, 12)]),
            (LOOBIT_TRACKS, &[(31, 4), (6, 5)]),
            (SEDGE, &[(28, 12), (26, 23)]),
            (FERN, &[(39, 24)]),
            (WAKE, &[(21, 26), (2, 34)]),
            (SHOAL, &[(5, 29), (20, 34)]),
            (LILY, &[(1, 25), (25, 30)]),
            (EDDY, &[(11, 30)]),
            (WHITE_CAP, &[(23, 27), (13, 31)]),
            (SHIMMER, &[(8, 25)]),
        ],
    },
    Scene {
        map: "MnDetroitLakesApproach",
        details: &[
            (VELVAWN_TRACKS, &[(9, 15), (1, 18)]),
            (SLABS, &[(26, 21)]),
            (SEAMS, &[(43, 18)]),
            (MAPLE, &[(17, 21)]),
            (CLOVER, &[(17, 12)]),
            (ASTER, &[(24, 25)]),
            (FERN, &[(6, 17)]),
        ],
    },
    Scene {
        map: "MnDevilsKettle",
        details: &[
            (SHALE, &[(18, 8), (24, 19), (30, 27)]),
            (SPIRE_IMPRINT, &[(18, 12), (25, 12)]),
            (SEAMS, &[(19, 17), (17, 25)]),
            (LOOBIT_TRACKS, &[(6, 17), (6, 19)]),
            (FERN, &[(26, 24)]),
            (ASTER, &[(21, 14)]),
            (WAKE, &[(8, 4), (14, 4)]),
            (WHITE_CAP, &[(10, 5), (16, 5), (15, 11), (11, 12)]),
            (SHOAL, &[(13, 16)]),
        ],
    },
    Scene {
        map: "MnDuluth",
        details: &[
            (CUP, &[(48, 33)]),
            (CARE, &[(69, 33), (102, 27)]),
            (
                SHOP,
                &[
                    (79, 41),
                    (86, 11),
                    (116, 23),
                    (24, 45),
                    (106, 59),
                    (12, 79),
                    (90, 79),
                ],
            ),
            (SAIL, &[(74, 50), (104, 59), (104, 85)]),
            (ARCH, &[(62, 43)]),
            (MILLWHEEL, &[(19, 41), (10, 67)]),
            (
                SEAMS,
                &[(39, 10), (39, 12), (4, 30), (25, 58), (56, 58), (119, 86)],
            ),
            (
                BRAID,
                &[(65, 4), (113, 23), (48, 34), (104, 38), (106, 38), (36, 44)],
            ),
            (
                MAPLE,
                &[
                    (84, 10),
                    (19, 12),
                    (4, 52),
                    (41, 60),
                    (43, 61),
                    (86, 72),
                    (88, 73),
                ],
            ),
            (
                SLABS,
                &[(100, 12), (102, 12), (55, 16), (70, 20), (82, 40), (22, 79)],
            ),
            (
                SHALE,
                &[(66, 30), (118, 31), (76, 32), (120, 59), (74, 61), (94, 83)],
            ),
            (
                ASTER,
                &[(15, 24), (7, 42), (121, 42), (14, 50), (16, 73), (8, 81)],
            ),
            (SEDGE, &[(118, 10), (4, 14), (30, 32), (56, 50), (26, 67)]),
            (FERN, &[(32, 21), (82, 21), (99, 25), (107, 29), (99, 75)]),
            (
                WHITE_CAP,
                &[
                    (67, 56),
                    (94, 64),
                    (96, 65),
                    (58, 75),
                    (60, 76),
                    (52, 82),
                    (25, 87),
                    (27, 88),
                    (1, 90),
                    (33, 90),
                ],
            ),
            (SHOAL, &[(49, 69), (1, 73), (71, 73), (74, 84)]),
            (
                WAKE,
                &[
                    (124, 51),
                    (36, 69),
                    (113, 72),
                    (125, 76),
                    (41, 77),
                    (32, 81),
                    (84, 89),
                    (16, 90),
                ],
            ),
            (EDDY, &[(125, 20), (65, 55), (50, 81), (51, 90)]),
            (SHIMMER, &[(89, 54), (63, 66), (41, 86), (63, 89)]),
        ],
    },
    Scene {
        map: "MnEly",
        details: &[
            (CARE, &[(11, 23)]),
            (SHOP, &[(27, 29)]),
            (NORTH_STAR, &[(25, 17)]),
            (PINE_SEAL, &[(13, 23)]),
            (
                VELVAWN_SNOW,
                &[(24, 2), (18, 10), (13, 11), (12, 15), (19, 28), (24, 28)],
            ),
            (SHIMMER, &[(8, 9)]),
            (EDDY, &[(7, 12)]),
            (DRIFT, &[(18, 18), (27, 23), (30, 27), (27, 31)]),
            (SLATE, &[(32, 12), (32, 14), (38, 14)]),
            (FROST, &[(18, 3), (33, 5), (6, 16), (34, 24)]),
            (LOOBIT_SNOW, &[(7, 22), (11, 28), (34, 11)]),
        ],
    },
    Scene {
        map: "MnElyShorePass",
        details: &[
            (FROST, &[(24, 11)]),
            (LOOBIT_SNOW, &[(1, 14)]),
            (DRIFT, &[(10, 9)]),
            (VELVAWN_SNOW, &[(10, 13)]),
        ],
    },
    Scene {
        map: "MnFieldMargin",
        details: &[
            (WHEAT, &[(13, 2), (6, 10), (12, 25)]),
            (LOOBIT_TRACKS, &[(15, 18)]),
            (SEAMS, &[(12, 14)]),
            (SEDGE, &[(22, 23), (16, 30)]),
            (THISTLE, &[(8, 4), (6, 23)]),
            (CLOVER, &[(19, 9)]),
        ],
    },
    Scene {
        map: "MnFormerShores",
        details: &[
            (LOOBIT_TRACKS, &[(16, 10)]),
            (SEAMS, &[(23, 16)]),
            (THISTLE, &[(15, 1), (26, 5), (16, 19)]),
            (SEDGE, &[(19, 5), (10, 25)]),
            (CLOVER, &[(6, 20), (20, 25)]),
            (WHEAT, &[(6, 8)]),
        ],
    },
    Scene {
        map: "MnGrandMarais",
        details: &[
            (CARE, &[(15, 10)]),
            (SHOP, &[(21, 10)]),
            (SAIL, &[(15, 29)]),
            (BRAID, &[(21, 11), (26, 21)]),
            (MAPLE, &[(2, 11), (7, 21)]),
            (SLABS, &[(18, 4), (32, 30)]),
            (SEAMS, &[(37, 13), (14, 14), (37, 15)]),
            (ASTER, &[(10, 7), (26, 29)]),
            (SEDGE, &[(30, 6), (16, 11)]),
            (FERN, &[(30, 15)]),
            (SHALE, &[(6, 15)]),
            (WAKE, &[(18, 22), (3, 35), (12, 35)]),
            (
                WHITE_CAP,
                &[(22, 17), (20, 23), (5, 36), (14, 36), (20, 36)],
            ),
            (SHOAL, &[(11, 24), (7, 28)]),
            (EDDY, &[(27, 36)]),
            (SHIMMER, &[(37, 36)]),
        ],
    },
    Scene {
        map: "MnGrandRapids",
        details: &[
            (CARE, &[(9, 23)]),
            (SHOP, &[(29, 31)]),
            (MILLWHEEL, &[(19, 28)]),
            (DRIFT, &[(4, 12), (11, 22), (38, 24), (40, 25)]),
            (SLATE, &[(4, 24), (23, 34)]),
            (FROST, &[(5, 18), (32, 29), (31, 35)]),
            (VELVAWN_SNOW, &[(42, 19), (27, 24)]),
            (LOOBIT_SNOW, &[(43, 12)]),
            (WAKE, &[(13, 35), (7, 41)]),
            (WHITE_CAP, &[(24, 41), (34, 41), (40, 41)]),
            (SHOAL, &[(22, 40), (17, 42)]),
            (EDDY, &[(29, 39), (27, 43)]),
        ],
    },
    Scene {
        map: "MnInternationalFalls",
        details: &[
            (CARE, &[(9, 9)]),
            (SHOP, &[(23, 11)]),
            (NORTH_STAR, &[(13, 14)]),
            (SLATE, &[(6, 14), (26, 14)]),
            (FROST, &[(18, 20), (20, 26)]),
            (VELVAWN_SNOW, &[(9, 21)]),
            (DRIFT, &[(19, 10)]),
        ],
    },
    Scene {
        map: "MnLakeItasca",
        details: &[
            (SHALE, &[(28, 33), (14, 35)]),
            (SEAMS, &[(46, 20), (36, 24)]),
            (VELVAWN_TRACKS, &[(16, 20)]),
            (LOOBIT_TRACKS, &[(2, 24), (36, 32), (19, 33)]),
            (FERN, &[(26, 20), (41, 22), (21, 23)]),
            (ASTER, &[(6, 23), (10, 26), (43, 27)]),
            (SEDGE, &[(20, 28), (28, 37)]),
            (LILY, &[(35, 7), (31, 19), (23, 41)]),
            (WAKE, &[(23, 9), (23, 16)]),
            (SHOAL, &[(36, 15)]),
            (EDDY, &[(28, 14)]),
            (SHIMMER, &[(29, 8)]),
        ],
    },
    Scene {
        map: "MnLayeredFen",
        details: &[
            (ASTER, &[(14, 12), (24, 15)]),
            (LOOBIT_TRACKS, &[(36, 19)]),
            (SEDGE, &[(30, 7)]),
            (FERN, &[(10, 23)]),
            (WAKE, &[(9, 2), (11, 8)]),
            (WHITE_CAP, &[(11, 3), (13, 9), (30, 22)]),
            (SHOAL, &[(17, 20)]),
            (LILY, &[(16, 5), (6, 9)]),
            (EDDY, &[(28, 21)]),
            (SHIMMER, &[(30, 16)]),
        ],
    },
    Scene {
        map: "MnLeechLake",
        details: &[
            (CARE, &[(11, 15)]),
            (PINE_SEAL, &[(13, 15)]),
            (SAIL, &[(11, 37)]),
            (MAPLE, &[(22, 14), (28, 22), (30, 23)]),
            (SLABS, &[(32, 4), (22, 26)]),
            (SEAMS, &[(18, 14), (33, 40)]),
            (BRAID, &[(22, 33)]),
            (LOOBIT_TRACKS, &[(8, 14), (48, 31)]),
            (SEDGE, &[(12, 28)]),
            (FERN, &[(35, 18)]),
            (ASTER, &[(53, 37)]),
            (SHOAL, &[(58, 17), (39, 24), (58, 35)]),
            (
                WHITE_CAP,
                &[(60, 18), (55, 23), (41, 25), (60, 29), (60, 36)],
            ),
            (LILY, &[(47, 7), (55, 7), (41, 13), (43, 43)]),
            (EDDY, &[(46, 20), (40, 37)]),
            (SHIMMER, &[(53, 22), (58, 28)]),
            (WAKE, &[(51, 13), (37, 31)]),
        ],
    },
    Scene {
        map: "MnMankato",
        details: &[
            (CARE, &[(21, 13)]),
            (SHOP, &[(33, 23)]),
            (CUP, &[(10, 13)]),
            (ARCH, &[(10, 14)]),
            (MILLWHEEL, &[(30, 22)]),
            (SHALE, &[(28, 4), (31, 7), (7, 23)]),
            (SHARDS, &[(27, 6), (32, 5)]),
            (LILY, &[(38, 9)]),
            (LOOBIT_TRACKS, &[(8, 26), (10, 28)]),
            (SLABS, &[(24, 4), (10, 23), (37, 23)]),
            (SEAMS, &[(45, 18), (30, 32)]),
            (BRAID, &[(21, 14), (38, 17), (40, 17)]),
            (MAPLE, &[(24, 26), (40, 33)]),
            (ASTER, &[(16, 7), (6, 11), (27, 14)]),
            (FERN, &[(6, 6), (14, 11)]),
            (CLOVER, &[(26, 8), (16, 16)]),
            (EDDY, &[(34, 28)]),
            (WHITE_CAP, &[(40, 27), (36, 29)]),
        ],
    },
    Scene {
        map: "MnMaraisCedarApproach",
        details: &[
            (SPIRE_IMPRINT, &[(19, 12), (26, 17)]),
            (SEAMS, &[(3, 14)]),
            (LOOBIT_TRACKS, &[(33, 20)]),
            (SHALE, &[(30, 12)]),
        ],
    },
    Scene {
        map: "MnMilleLacs",
        details: &[
            (SEAMS, &[(24, 8), (24, 10), (13, 18)]),
            (VELVAWN_TRACKS, &[(16, 11), (2, 12)]),
            (LOOBIT_TRACKS, &[(10, 12), (8, 17), (13, 30)]),
            (SHALE, &[(40, 11)]),
            (ASTER, &[(31, 10), (4, 29)]),
            (SEDGE, &[(10, 26), (8, 30)]),
            (FERN, &[(20, 15)]),
            (SHIMMER, &[(30, 29), (40, 29)]),
            (WHITE_CAP, &[(23, 27), (32, 30), (42, 30), (21, 33)]),
            (LILY, &[(26, 17), (43, 20), (26, 36), (43, 36)]),
            (WAKE, &[(36, 17), (30, 22)]),
            (SHOAL, &[(21, 26), (19, 32)]),
            (EDDY, &[(35, 35)]),
        ],
    },
    Scene {
        map: "MnMinneapolis",
        details: &[
            (CARE, &[(63, 27)]),
            (CUP, &[(64, 35)]),
            (SHOP, &[(71, 27), (9, 13), (47, 19), (54, 37), (62, 61)]),
            (ARCH, &[(28, 23)]),
            (MILLWHEEL, &[(22, 20), (64, 37), (69, 61)]),
            (ROSETTE, &[(44, 19), (28, 54)]),
            (SAIL, &[(11, 30)]),
            (SLABS, &[(40, 4), (76, 17)]),
            (SLATE, &[(4, 14), (15, 52)]),
            (MAPLE, &[(4, 46), (55, 47)]),
            (BRAID, &[(40, 49), (48, 60), (50, 60)]),
            (SEAMS, &[(44, 36)]),
            (ASTER, &[(62, 13)]),
            (FERN, &[(77, 48)]),
            (SHOAL, &[(15, 40), (21, 61)]),
            (EDDY, &[(32, 33), (6, 39)]),
            (SHIMMER, &[(35, 62)]),
            (WAKE, &[(33, 11)]),
        ],
    },
    Scene {
        map: "MnMississippiConfluenceC00R00",
        details: &[
            (WAKE, &[(2, 4)]),
            (WHITE_CAP, &[(4, 5), (1, 8)]),
            (SHOAL, &[(9, 8)]),
            (LILY, &[(9, 3)]),
        ],
    },
    Scene {
        map: "MnMississippiConfluenceC01R00",
        details: &[
            (SHALE, &[(16, 3), (18, 4)]),
            (SEAMS, &[(33, 19)]),
            (VELVAWN_TRACKS, &[(36, 21)]),
            (FERN, &[(54, 14), (26, 21)]),
            (ASTER, &[(14, 7)]),
            (LOOBIT_TRACKS, &[(27, 4)]),
            (SEDGE, &[(46, 15)]),
            (SHOAL, &[(10, 13), (4, 20)]),
            (WHITE_CAP, &[(6, 21)]),
            (LILY, &[(3, 9), (59, 11), (59, 19)]),
            (EDDY, &[(30, 10), (37, 11)]),
            (SHIMMER, &[(21, 11)]),
            (WAKE, &[(51, 21)]),
        ],
    },
    Scene {
        map: "MnMississippiConfluenceC02R00",
        details: &[
            (SEAMS, &[(44, 7)]),
            (VELVAWN_TRACKS, &[(18, 5)]),
            (MAPLE, &[(16, 2)]),
            (ASTER, &[(38, 2), (47, 2)]),
            (LOOBIT_TRACKS, &[(51, 6)]),
            (SEDGE, &[(10, 5)]),
            (FERN, &[(25, 4)]),
            (LILY, &[(38, 13), (23, 15), (33, 19)]),
            (EDDY, &[(61, 12), (30, 13)]),
            (SHIMMER, &[(1, 13), (53, 13)]),
            (WAKE, &[(47, 17)]),
            (SHOAL, &[(14, 12)]),
            (WHITE_CAP, &[(40, 14)]),
        ],
    },
    Scene {
        map: "MnMississippiConfluenceC03R00",
        details: &[
            (EDDY, &[(2, 12)]),
            (WHITE_CAP, &[(4, 13)]),
            (SHIMMER, &[(3, 1)]),
            (LILY, &[(3, 6)]),
        ],
    },
    Scene {
        map: "MnMississippiLowerWoodsC00R00",
        details: &[
            (SEDGE, &[(44, 32), (46, 41)]),
            (FERN, &[(32, 45)]),
            (ASTER, &[(61, 22)]),
            (LOOBIT_TRACKS, &[(40, 44)]),
            (SHIMMER, &[(59, 35)]),
            (LILY, &[(55, 41), (55, 46)]),
            (WAKE, &[(52, 37)]),
            (SHOAL, &[(61, 29)]),
        ],
    },
    Scene {
        map: "MnMississippiLowerWoodsC00R01",
        details: &[
            (FERN, &[(23, 13)]),
            (ASTER, &[(42, 3)]),
            (LOOBIT_TRACKS, &[(12, 15)]),
            (SEDGE, &[(30, 3)]),
            (LILY, &[(57, 1), (36, 11), (29, 15), (8, 23)]),
            (WAKE, &[(28, 9), (1, 27)]),
            (SHOAL, &[(37, 6), (14, 27)]),
            (EDDY, &[(47, 11)]),
            (SHIMMER, &[(21, 21)]),
            (WHITE_CAP, &[(10, 24)]),
        ],
    },
    Scene {
        map: "MnMississippiLowerWoodsC00R02",
        details: &[
            (SEAMS, &[(35, 18)]),
            (MAPLE, &[(35, 23)]),
            (ASTER, &[(62, 15), (39, 17)]),
            (LOOBIT_TRACKS, &[(26, 23)]),
            (SEDGE, &[(36, 14)]),
            (FERN, &[(31, 29)]),
            (WAKE, &[(50, 14), (45, 18)]),
            (WHITE_CAP, &[(52, 15)]),
            (SHOAL, &[(39, 37)]),
            (LILY, &[(55, 11), (59, 25)]),
            (EDDY, &[(43, 24)]),
            (SHIMMER, &[(38, 30)]),
        ],
    },
    Scene {
        map: "MnMississippiLowerWoodsC01R00",
        details: &[
            (VELVAWN_TRACKS, &[(27, 33)]),
            (MAPLE, &[(31, 35)]),
            (LOOBIT_TRACKS, &[(9, 23), (20, 35)]),
            (SEDGE, &[(1, 21), (26, 37)]),
            (FERN, &[(4, 27)]),
            (ASTER, &[(25, 41)]),
            (SHOAL, &[(15, 28), (43, 46)]),
            (LILY, &[(21, 23), (29, 23), (1, 35)]),
            (EDDY, &[(35, 26)]),
            (SHIMMER, &[(10, 34)]),
            (WHITE_CAP, &[(17, 29), (12, 35)]),
            (WAKE, &[(38, 39)]),
        ],
    },
    Scene {
        map: "MnMississippiLowerWoodsC01R01",
        details: &[
            (LOOBIT_TRACKS, &[(41, 26), (27, 32)]),
            (SHALE, &[(26, 28)]),
            (SEDGE, &[(50, 18), (14, 46)]),
            (FERN, &[(41, 35), (33, 37)]),
            (ASTER, &[(57, 6)]),
            (LILY, &[(41, 1), (49, 3), (45, 43)]),
            (WHITE_CAP, &[(43, 2)]),
            (EDDY, &[(45, 31), (26, 46)]),
            (SHIMMER, &[(48, 9)]),
            (WAKE, &[(37, 42)]),
            (SHOAL, &[(46, 23)]),
        ],
    },
    Scene {
        map: "MnMississippiLowerWoodsC01R02",
        details: &[
            (SHALE, &[(10, 17)]),
            (SEAMS, &[(4, 12)]),
            (VELVAWN_TRACKS, &[(8, 14)]),
            (FERN, &[(21, 6)]),
            (ASTER, &[(12, 6)]),
            (LOOBIT_TRACKS, &[(5, 16)]),
            (SEDGE, &[(4, 21)]),
            (EDDY, &[(25, 5), (30, 20)]),
            (WHITE_CAP, &[(32, 21)]),
            (SHIMMER, &[(17, 27)]),
            (LILY, &[(27, 1), (23, 23)]),
            (WAKE, &[(27, 12)]),
            (SHOAL, &[(9, 26)]),
        ],
    },
    Scene {
        map: "MnMississippiUpstreamWoodsC00R00",
        details: &[
            (ASTER, &[(51, 41)]),
            (LOOBIT_TRACKS, &[(42, 44)]),
            (SEDGE, &[(47, 45)]),
            (FERN, &[(55, 41)]),
            (SHIMMER, &[(2, 42), (11, 46)]),
            (WHITE_CAP, &[(4, 43), (33, 46)]),
            (LILY, &[(43, 35), (20, 45)]),
            (WAKE, &[(61, 31)]),
            (SHOAL, &[(31, 45)]),
            (EDDY, &[(53, 34)]),
        ],
    },
    Scene {
        map: "MnMississippiUpstreamWoodsC00R01",
        details: &[
            (FERN, &[(44, 1)]),
            (LILY, &[(17, 1)]),
            (WAKE, &[(30, 1)]),
            (SHOAL, &[(23, 1)]),
        ],
    },
    Scene {
        map: "MnMississippiUpstreamWoodsC00R02",
        details: &[
            (SEDGE, &[(59, 18), (58, 27)]),
            (FERN, &[(37, 30), (33, 37)]),
            (ASTER, &[(17, 27)]),
            (LOOBIT_TRACKS, &[(45, 33)]),
            (WAKE, &[(24, 32), (3, 36)]),
            (WHITE_CAP, &[(26, 33), (5, 37), (15, 37)]),
            (SHOAL, &[(32, 28), (21, 37)]),
            (LILY, &[(27, 27), (41, 27)]),
            (EDDY, &[(13, 36)]),
            (SHIMMER, &[(51, 30)]),
        ],
    },
    Scene {
        map: "MnMississippiUpstreamWoodsC01R00",
        details: &[
            (SHALE, &[(10, 19)]),
            (FERN, &[(31, 45), (22, 46)]),
            (ASTER, &[(17, 19), (23, 19)]),
            (LOOBIT_TRACKS, &[(2, 23)]),
            (SEDGE, &[(30, 38)]),
            (SHOAL, &[(19, 28), (13, 31)]),
            (LILY, &[(25, 29), (33, 33)]),
            (EDDY, &[(39, 38)]),
            (SHIMMER, &[(5, 30)]),
            (WHITE_CAP, &[(21, 29), (7, 31)]),
            (WAKE, &[(36, 43)]),
        ],
    },
    Scene {
        map: "MnMississippiUpstreamWoodsC01R01",
        details: &[
            (ASTER, &[(29, 9), (48, 21)]),
            (LOOBIT_TRACKS, &[(55, 17), (53, 23)]),
            (SEDGE, &[(32, 15), (40, 37)]),
            (FERN, &[(24, 15)]),
            (LILY, &[(33, 1), (53, 41), (45, 43)]),
            (EDDY, &[(19, 6), (27, 21)]),
            (SHIMMER, &[(47, 38), (36, 46)]),
            (WAKE, &[(49, 33)]),
            (SHOAL, &[(38, 23)]),
        ],
    },
    Scene {
        map: "MnMississippiUpstreamWoodsC01R02",
        details: &[
            (VELVAWN_TRACKS, &[(23, 13)]),
            (LOOBIT_TRACKS, &[(20, 10), (1, 23)]),
            (MAPLE, &[(23, 10)]),
            (SEDGE, &[(28, 15)]),
            (FERN, &[(23, 19)]),
            (ASTER, &[(29, 13)]),
            (EDDY, &[(35, 1), (27, 22)]),
            (SHIMMER, &[(40, 11)]),
            (LILY, &[(12, 23), (1, 29)]),
            (WAKE, &[(6, 26)]),
            (WHITE_CAP, &[(29, 23), (8, 27)]),
            (SHOAL, &[(18, 22)]),
        ],
    },
    Scene {
        map: "MnMississippiWinonaMouth",
        details: &[
            (LOOBIT_TRACKS, &[(15, 2)]),
            (SHALE, &[(18, 2)]),
            (SHIMMER, &[(27, 6)]),
            (LILY, &[(9, 3)]),
            (WAKE, &[(27, 1)]),
        ],
    },
    Scene {
        map: "MnMoorhead",
        details: &[
            (CARE, &[(17, 9)]),
            (SHOP, &[(25, 13)]),
            (MILLWHEEL, &[(18, 13)]),
            (SEAMS, &[(30, 12)]),
            (BRAID, &[(12, 2)]),
            (MAPLE, &[(12, 21)]),
            (SLABS, &[(10, 12), (12, 12)]),
            (SHIMMER, &[(1, 5), (7, 17)]),
            (WHITE_CAP, &[(8, 3), (3, 6)]),
            (WAKE, &[(6, 9), (1, 19)]),
            (SHOAL, &[(3, 13), (6, 22)]),
            (EDDY, &[(6, 2)]),
        ],
    },
    Scene {
        map: "MnPreservePineEntry",
        details: &[
            (SEAMS, &[(12, 12), (19, 12)]),
            (MAPLE, &[(16, 29)]),
            (VELVAWN_TRACKS, &[(16, 1)]),
            (LOOBIT_TRACKS, &[(12, 6)]),
            (FERN, &[(16, 10)]),
            (CLOVER, &[(15, 14)]),
        ],
    },
    Scene {
        map: "MnR01C00R00",
        details: &[
            (SEAMS, &[(1, 24)]),
            (SPIRE_IMPRINT, &[(16, 18), (22, 10), (37, 15), (48, 18)]),
            (WHEAT, &[(47, 19), (53, 19)]),
            (LOOBIT_TRACKS, &[(18, 24), (20, 26), (48, 29)]),
            (SHARDS, &[(29, 15), (35, 11)]),
            (SHALE, &[(26, 18), (36, 24), (46, 29)]),
            (VELVAWN_TRACKS, &[(20, 36)]),
            (THISTLE, &[(25, 25)]),
            (MAPLE, &[(9, 29)]),
            (FERN, &[(34, 35)]),
            (SHOAL, &[(4, 38)]),
            (EDDY, &[(12, 37)]),
            (SHIMMER, &[(15, 31)]),
            (WAKE, &[(7, 34)]),
            (WHITE_CAP, &[(12, 33), (9, 35)]),
        ],
    },
    Scene {
        map: "MnR02C00R00",
        details: &[
            (WHEAT, &[(11, 14), (13, 15), (14, 34), (23, 35)]),
            (LOOBIT_TRACKS, &[(55, 14), (52, 20), (51, 24), (54, 34)]),
            (SEAMS, &[(21, 21), (39, 24)]),
            (THISTLE, &[(5, 31), (50, 39)]),
            (SEDGE, &[(46, 33)]),
            (CLOVER, &[(5, 35)]),
            (SHIMMER, &[(31, 1), (31, 8)]),
            (WAKE, &[(31, 42)]),
            (LILY, &[(31, 18)]),
            (EDDY, &[(31, 31)]),
        ],
    },
    Scene {
        map: "MnR03C00R00",
        details: &[
            (SHALE, &[(20, 1), (40, 42)]),
            (SEAMS, &[(17, 28), (28, 28)]),
            (VELVAWN_TRACKS, &[(12, 38)]),
            (LOOBIT_TRACKS, &[(11, 14), (11, 16), (19, 16)]),
            (FERN, &[(22, 10), (27, 14)]),
            (ASTER, &[(13, 8), (28, 44)]),
            (SEDGE, &[(32, 33)]),
            (EDDY, &[(40, 4), (25, 21)]),
            (WHITE_CAP, &[(42, 5), (26, 6), (27, 22), (24, 37)]),
            (SHIMMER, &[(13, 2), (30, 5)]),
            (LILY, &[(33, 21), (19, 23), (19, 45)]),
            (WAKE, &[(24, 5), (22, 36)]),
            (SHOAL, &[(35, 12)]),
        ],
    },
    Scene {
        map: "MnR03C00R01",
        details: &[
            (SEAMS, &[(25, 7)]),
            (VELVAWN_TRACKS, &[(38, 7)]),
            (LOOBIT_TRACKS, &[(19, 5), (18, 12)]),
            (SHALE, &[(12, 9)]),
            (ASTER, &[(14, 2), (36, 4)]),
            (SEDGE, &[(22, 12)]),
            (FERN, &[(40, 4)]),
            (SHIMMER, &[(31, 13)]),
            (WHITE_CAP, &[(28, 11), (33, 14)]),
            (LILY, &[(29, 1)]),
            (WAKE, &[(23, 1)]),
        ],
    },
    Scene {
        map: "MnR04C00R00",
        details: &[
            (VELVAWN_TRACKS, &[(2, 18), (14, 18)]),
            (SLABS, &[(52, 18)]),
            (SEAMS, &[(21, 18)]),
            (MAPLE, &[(36, 18), (38, 19)]),
            (WHEAT, &[(5, 12), (9, 29)]),
            (ASTER, &[(12, 10), (45, 21)]),
            (THISTLE, &[(36, 10)]),
            (CLOVER, &[(52, 10)]),
        ],
    },
    Scene {
        map: "MnR05C00R00",
        details: &[
            (VELVAWN_TRACKS, &[(19, 31), (19, 46)]),
            (SEAMS, &[(25, 17), (50, 20)]),
            (MAPLE, &[(24, 4), (35, 20), (32, 31), (33, 43)]),
            (SLABS, &[(36, 30)]),
            (FERN, &[(27, 9)]),
            (CLOVER, &[(12, 33)]),
            (THISTLE, &[(19, 24)]),
            (EDDY, &[(58, 2), (58, 9)]),
            (WHITE_CAP, &[(60, 3), (54, 5), (62, 16)]),
            (SHIMMER, &[(57, 21), (61, 26)]),
            (WAKE, &[(45, 4), (52, 4)]),
            (SHOAL, &[(60, 15)]),
        ],
    },
    Scene {
        map: "MnR05C00R01",
        details: &[
            (SEAMS, &[(36, 33), (48, 38), (48, 40)]),
            (MAPLE, &[(28, 1), (29, 17), (41, 30), (9, 38)]),
            (SLABS, &[(12, 41), (26, 43), (28, 43)]),
            (VELVAWN_TRACKS, &[(36, 17), (14, 18), (12, 19)]),
            (FERN, &[(46, 30), (44, 38)]),
            (CLOVER, &[(21, 9), (6, 41)]),
            (THISTLE, &[(31, 12), (42, 35)]),
            (SHIMMER, &[(53, 34), (61, 45)]),
            (WAKE, &[(58, 35)]),
            (SHOAL, &[(55, 43)]),
            (EDDY, &[(53, 38)]),
            (WHITE_CAP, &[(55, 39)]),
        ],
    },
    Scene {
        map: "MnR05C00R02",
        details: &[
            (MAPLE, &[(22, 10)]),
            (SLABS, &[(5, 8)]),
            (VELVAWN_TRACKS, &[(14, 8)]),
            (SEAMS, &[(22, 6)]),
            (CLOVER, &[(19, 9)]),
            (THISTLE, &[(25, 8)]),
            (WAKE, &[(58, 2), (49, 12)]),
            (WHITE_CAP, &[(60, 3), (34, 14)]),
            (SHOAL, &[(60, 9), (42, 12)]),
            (EDDY, &[(16, 14), (56, 14)]),
            (SHIMMER, &[(32, 13)]),
        ],
    },
    Scene {
        map: "MnR06C00R00",
        details: &[
            (VELVAWN_TRACKS, &[(44, 6), (34, 19)]),
            (LOOBIT_TRACKS, &[(35, 10), (14, 23), (38, 42), (50, 45)]),
            (SHALE, &[(34, 31), (52, 34)]),
            (SEAMS, &[(25, 32)]),
            (SEDGE, &[(24, 23), (50, 28)]),
            (FERN, &[(44, 2), (51, 20)]),
            (ASTER, &[(45, 31), (44, 37)]),
            (EDDY, &[(2, 36), (30, 38)]),
            (WHITE_CAP, &[(16, 35), (4, 37), (32, 39), (12, 41)]),
            (SHIMMER, &[(22, 40), (16, 45)]),
            (LILY, &[(7, 27), (27, 46), (33, 46)]),
            (WAKE, &[(14, 34), (10, 40)]),
            (SHOAL, &[(5, 46)]),
        ],
    },
    Scene {
        map: "MnR06C00R01",
        details: &[
            (LOOBIT_TRACKS, &[(47, 8), (14, 18), (19, 21), (50, 21)]),
            (SHALE, &[(40, 18), (24, 19)]),
            (SEAMS, &[(57, 12), (17, 36)]),
            (VELVAWN_TRACKS, &[(56, 3)]),
            (SEDGE, &[(40, 1), (20, 8), (8, 29)]),
            (FERN, &[(6, 8), (25, 25)]),
            (ASTER, &[(14, 11), (7, 15)]),
            (SHIMMER, &[(20, 2), (34, 38)]),
            (LILY, &[(3, 1), (27, 1), (35, 27)]),
            (WAKE, &[(32, 9), (30, 24)]),
            (SHOAL, &[(12, 2), (32, 15)]),
            (WHITE_CAP, &[(14, 3), (22, 3)]),
            (EDDY, &[(29, 32)]),
        ],
    },
    Scene {
        map: "MnR07C00R00",
        details: &[
            (SHALE, &[(48, 29), (51, 41)]),
            (SEAMS, &[(28, 14), (16, 15)]),
            (VELVAWN_TRACKS, &[(16, 31), (16, 41)]),
            (LOOBIT_TRACKS, &[(20, 1), (20, 3), (8, 39), (23, 42)]),
            (FERN, &[(10, 23), (49, 24), (44, 38)]),
            (ASTER, &[(57, 32), (51, 35)]),
            (SEDGE, &[(24, 23), (8, 32)]),
            (LILY, &[(41, 13), (49, 13), (59, 19), (25, 35), (61, 39)]),
            (WAKE, &[(40, 31), (32, 33)]),
            (SHOAL, &[(44, 19), (34, 45)]),
            (EDDY, &[(37, 23), (55, 26)]),
            (SHIMMER, &[(34, 17), (61, 46)]),
        ],
    },
    Scene {
        map: "MnR07C00R01",
        details: &[
            (SEAMS, &[(10, 34), (20, 42), (20, 44)]),
            (VELVAWN_TRACKS, &[(47, 3), (31, 21)]),
            (
                LOOBIT_TRACKS,
                &[(55, 10), (48, 14), (19, 18), (55, 19), (16, 36)],
            ),
            (SHALE, &[(44, 20), (46, 21)]),
            (ASTER, &[(54, 4), (26, 15), (24, 27)]),
            (SEDGE, &[(20, 8), (14, 30)]),
            (FERN, &[(42, 11), (25, 41)]),
            (WAKE, &[(33, 10), (40, 26), (41, 37)]),
            (
                WHITE_CAP,
                &[(41, 6), (35, 11), (42, 27), (36, 31), (43, 38)],
            ),
            (SHOAL, &[(32, 2), (51, 38)]),
            (LILY, &[(61, 1), (61, 15), (37, 17), (60, 31)]),
            (EDDY, &[(39, 5), (34, 30)]),
            (SHIMMER, &[(60, 24), (49, 30)]),
        ],
    },
    Scene {
        map: "MnR08C00R00",
        details: &[
            (
                DRIFT,
                &[(31, 17), (18, 32), (29, 32), (37, 33), (42, 39), (40, 45)],
            ),
            (SLATE, &[(24, 4), (57, 26), (45, 33)]),
            (FROST, &[(14, 9), (7, 18), (60, 19), (62, 25), (8, 34)]),
            (
                VELVAWN_SNOW,
                &[(38, 2), (22, 13), (46, 15), (8, 26), (59, 43)],
            ),
            (LOOBIT_SNOW, &[(38, 10), (60, 10), (50, 27), (53, 34)]),
            (WAKE, &[(48, 21), (20, 22)]),
            (
                WHITE_CAP,
                &[(20, 17), (22, 23), (17, 27), (62, 33), (59, 35)],
            ),
            (SHOAL, &[(15, 15), (57, 34)]),
            (EDDY, &[(15, 26)]),
        ],
    },
    Scene {
        map: "MnR08C00R01",
        details: &[
            (SLABS, &[(35, 39), (37, 39), (47, 41)]),
            (SEAMS, &[(57, 40)]),
            (MAPLE, &[(19, 35)]),
            (VELVAWN_TRACKS, &[(25, 41)]),
            (ASTER, &[(30, 28), (30, 39)]),
            (FERN, &[(20, 40), (37, 43)]),
            (CLOVER, &[(28, 35), (24, 37)]),
            (EDDY, &[(36, 6), (35, 18), (53, 20), (45, 34)]),
            (WHITE_CAP, &[(38, 7), (62, 27), (54, 33), (47, 35)]),
            (SHIMMER, &[(54, 12), (44, 14), (37, 24), (61, 34)]),
            (WAKE, &[(61, 17), (45, 25), (52, 32)]),
            (SHOAL, &[(47, 7), (60, 26), (38, 31)]),
        ],
    },
    Scene {
        map: "MnR08C01R00",
        details: &[
            (FROST, &[(1, 11), (1, 32)]),
            (VELVAWN_SNOW, &[(4, 25), (1, 41)]),
            (DRIFT, &[(8, 12), (4, 30)]),
            (SLATE, &[(5, 12)]),
            (LOOBIT_SNOW, &[(3, 6)]),
            (WHITE_CAP, &[(1, 22)]),
        ],
    },
    Scene {
        map: "MnR08C01R01",
        details: &[
            (MAPLE, &[(8, 32)]),
            (VELVAWN_TRACKS, &[(1, 39)]),
            (SLABS, &[(8, 38)]),
            (CLOVER, &[(5, 35)]),
            (ASTER, &[(2, 36)]),
            (WAKE, &[(3, 16)]),
            (WHITE_CAP, &[(5, 17), (4, 30)]),
            (SHOAL, &[(1, 26)]),
            (EDDY, &[(1, 21)]),
            (SHIMMER, &[(1, 11)]),
        ],
    },
    Scene {
        map: "MnR09C00R00",
        details: &[
            (SLATE, &[(42, 42)]),
            (RED_SLAG, &[(54, 46)]),
            (VELVAWN_SNOW, &[(46, 30), (7, 35)]),
            (SHARDS, &[(31, 42), (20, 46)]),
            (DRIFT, &[(55, 22), (61, 40)]),
            (SHALE, &[(6, 46)]),
            (WAKE, &[(29, 26), (54, 28), (26, 39)]),
            (WHITE_CAP, &[(31, 27), (24, 29), (61, 30), (56, 36)]),
            (SHOAL, &[(23, 35), (61, 35)]),
            (EDDY, &[(25, 21), (54, 35)]),
        ],
    },
    Scene {
        map: "MnR09C00R01",
        details: &[
            (SHARDS, &[(37, 7), (6, 15)]),
            (DRIFT, &[(11, 10), (14, 16)]),
            (SHALE, &[(20, 1), (40, 11)]),
            (VELVAWN_SNOW, &[(3, 2)]),
            (WHITE_CAP, &[(28, 2), (23, 9), (27, 14)]),
            (SHOAL, &[(23, 5), (28, 6)]),
            (EDDY, &[(31, 11)]),
            (WAKE, &[(26, 1)]),
        ],
    },
    Scene {
        map: "MnR09C01R00",
        details: &[
            (SHALE, &[(32, 20), (34, 39), (22, 46)]),
            (SHARDS, &[(45, 20), (1, 46), (10, 46)]),
            (SLATE, &[(39, 34)]),
            (DRIFT, &[(56, 24), (3, 38), (24, 38)]),
            (VELVAWN_SNOW, &[(34, 27), (10, 30)]),
            (SHOAL, &[(1, 28)]),
            (EDDY, &[(2, 33)]),
            (WHITE_CAP, &[(6, 31)]),
        ],
    },
    Scene {
        map: "MnR09C01R01",
        details: &[
            (SHARDS, &[(25, 5), (29, 5)]),
            (SHALE, &[(28, 9)]),
            (VELVAWN_SNOW, &[(27, 2)]),
            (DRIFT, &[(24, 8)]),
        ],
    },
    Scene {
        map: "MnR10C00R00",
        details: &[
            (SLATE, &[(60, 22)]),
            (RED_SLAG, &[(58, 27)]),
            (SHARDS, &[(62, 26)]),
            (VELVAWN_TRACKS, &[(60, 16)]),
            (SHALE, &[(60, 19)]),
            (SHOAL, &[(46, 33), (44, 37)]),
            (WHITE_CAP, &[(62, 33), (46, 38)]),
            (EDDY, &[(54, 38), (60, 38)]),
            (SHIMMER, &[(52, 34)]),
            (WAKE, &[(60, 32)]),
        ],
    },
    Scene {
        map: "MnR10C01R00",
        details: &[
            (RED_SLAG, &[(23, 18), (23, 25), (25, 25)]),
            (SHALE, &[(8, 19), (20, 21), (3, 27), (16, 27)]),
            (SHARDS, &[(13, 20), (28, 21)]),
            (SLATE, &[(24, 21), (10, 28)]),
            (VELVAWN_TRACKS, &[(24, 14)]),
            (EDDY, &[(9, 36), (28, 38)]),
            (SHIMMER, &[(14, 32), (2, 38)]),
            (WAKE, &[(3, 32), (16, 38)]),
            (SHOAL, &[(29, 30), (22, 32)]),
            (WHITE_CAP, &[(5, 33), (24, 33)]),
        ],
    },
    Scene {
        map: "MnR11C00R00",
        details: &[
            (SPIRE_IMPRINT, &[(45, 13), (34, 33)]),
            (SEAMS, &[(61, 8), (44, 30)]),
            (LOOBIT_TRACKS, &[(40, 4), (40, 6), (34, 22)]),
            (SHALE, &[(38, 14), (22, 24), (35, 46)]),
            (ASTER, &[(39, 30), (49, 37)]),
            (SEDGE, &[(42, 24), (42, 35)]),
            (FERN, &[(49, 31)]),
            (WAKE, &[(19, 13), (61, 16), (25, 37), (61, 46)]),
            (EDDY, &[(51, 23), (60, 23)]),
            (SHIMMER, &[(60, 34), (55, 39)]),
            (WHITE_CAP, &[(21, 14), (54, 16)]),
            (SHOAL, &[(51, 45)]),
        ],
    },
    Scene {
        map: "MnR11C00R01",
        details: &[
            (SEAMS, &[(41, 17), (41, 19), (47, 44)]),
            (LOOBIT_TRACKS, &[(47, 6), (25, 21)]),
            (SHALE, &[(32, 1), (42, 2), (32, 20), (56, 20)]),
            (SPIRE_IMPRINT, &[(33, 36), (36, 46)]),
            (ASTER, &[(15, 6), (24, 6), (33, 6)]),
            (SEDGE, &[(26, 1), (30, 12)]),
            (FERN, &[(43, 35), (41, 42)]),
            (EDDY, &[(61, 27), (60, 35)]),
            (WHITE_CAP, &[(19, 15), (52, 29), (54, 30), (62, 36)]),
            (SHIMMER, &[(61, 2), (29, 29)]),
            (WAKE, &[(53, 2), (50, 36), (58, 46)]),
            (SHOAL, &[(56, 10), (19, 27)]),
        ],
    },
    Scene {
        map: "MnR11C00R02",
        details: &[
            (CARE, &[(33, 35)]),
            (LOOBIT_TRACKS, &[(51, 7), (17, 29), (26, 33)]),
            (SHALE, &[(34, 21), (33, 29), (38, 29), (50, 40), (36, 46)]),
            (SPIRE_IMPRINT, &[(1, 30), (3, 31), (34, 38)]),
            (SEAMS, &[(40, 7), (47, 19)]),
            (SEDGE, &[(22, 6), (26, 22)]),
            (FERN, &[(31, 25), (45, 25)]),
            (ASTER, &[(39, 25)]),
            (SHIMMER, &[(61, 27), (53, 31)]),
            (WAKE, &[(58, 8), (60, 15), (60, 36)]),
            (WHITE_CAP, &[(62, 2), (21, 15), (53, 15), (55, 32)]),
            (SHOAL, &[(51, 14), (61, 46)]),
            (EDDY, &[(54, 22)]),
        ],
    },
    Scene {
        map: "MnR11C00R03",
        details: &[
            (SHALE, &[(24, 1), (38, 1), (40, 2), (32, 30), (60, 34)]),
            (SPIRE_IMPRINT, &[(53, 11), (41, 29)]),
            (SEAMS, &[(49, 34), (49, 36), (47, 44)]),
            (LOOBIT_TRACKS, &[(34, 10), (44, 11)]),
            (FERN, &[(31, 2), (30, 34)]),
            (ASTER, &[(29, 7), (42, 35)]),
            (SEDGE, &[(24, 10)]),
            (WAKE, &[(51, 1), (61, 21), (37, 43)]),
            (WHITE_CAP, &[(62, 1), (49, 19)]),
            (SHOAL, &[(28, 41), (60, 46)]),
            (EDDY, &[(31, 19)]),
            (SHIMMER, &[(61, 12)]),
        ],
    },
    Scene {
        map: "MnR11C01R00",
        details: &[
            (SPIRE_IMPRINT, &[(4, 8), (6, 11)]),
            (SEAMS, &[(1, 12)]),
            (WHITE_CAP, &[(1, 18), (3, 19), (2, 29)]),
            (SHOAL, &[(4, 45)]),
            (WAKE, &[(4, 33), (2, 37)]),
            (EDDY, &[(5, 21)]),
            (SHIMMER, &[(3, 25)]),
        ],
    },
    Scene {
        map: "MnR11C01R01",
        details: &[
            (SHOAL, &[(2, 2), (15, 6), (21, 24), (2, 32)]),
            (
                WHITE_CAP,
                &[
                    (4, 3),
                    (17, 7),
                    (36, 11),
                    (3, 12),
                    (14, 18),
                    (23, 25),
                    (45, 27),
                    (33, 31),
                    (4, 33),
                    (14, 39),
                ],
            ),
            (
                WAKE,
                &[
                    (27, 3),
                    (22, 14),
                    (43, 16),
                    (30, 19),
                    (11, 27),
                    (20, 33),
                    (25, 45),
                ],
            ),
            (EDDY, &[(44, 5), (1, 21), (41, 35), (39, 43)]),
            (SHIMMER, &[(34, 10), (12, 17), (12, 38), (8, 46)]),
        ],
    },
    Scene {
        map: "MnR11C01R02",
        details: &[
            (
                WAKE,
                &[
                    (4, 2),
                    (14, 17),
                    (24, 23),
                    (11, 25),
                    (2, 29),
                    (12, 44),
                    (25, 44),
                    (1, 45),
                ],
            ),
            (
                WHITE_CAP,
                &[
                    (6, 3),
                    (31, 7),
                    (45, 14),
                    (32, 17),
                    (16, 18),
                    (26, 24),
                    (13, 26),
                    (4, 30),
                    (14, 45),
                    (27, 45),
                    (3, 46),
                ],
            ),
            (EDDY, &[(22, 2), (23, 12), (24, 32), (13, 34)]),
            (SHIMMER, &[(39, 2), (33, 27), (44, 37), (37, 43)]),
            (SHOAL, &[(14, 8), (1, 15), (44, 28)]),
        ],
    },
    Scene {
        map: "MnR11C01R03",
        details: &[
            (SPIRE_IMPRINT, &[(1, 34)]),
            (EDDY, &[(2, 2), (29, 35), (17, 37), (44, 46)]),
            (
                WHITE_CAP,
                &[
                    (4, 3),
                    (12, 17),
                    (14, 18),
                    (40, 27),
                    (42, 28),
                    (31, 36),
                    (19, 38),
                    (7, 46),
                ],
            ),
            (SHIMMER, &[(20, 2), (44, 8), (2, 13), (41, 37)]),
            (
                WAKE,
                &[
                    (37, 2),
                    (14, 9),
                    (2, 23),
                    (29, 25),
                    (18, 27),
                    (9, 30),
                    (30, 45),
                ],
            ),
            (SHOAL, &[(31, 13), (44, 17), (23, 18)]),
        ],
    },
    Scene {
        map: "MnR12C00R00",
        details: &[
            (VELVAWN_SNOW, &[(32, 17), (53, 21), (27, 34)]),
            (FROST, &[(15, 21), (1, 28), (13, 33), (15, 34)]),
            (LOOBIT_SNOW, &[(43, 19), (49, 37), (35, 44)]),
            (DRIFT, &[(50, 8), (23, 25), (19, 43)]),
            (SHOAL, &[(26, 29), (38, 30)]),
            (WHITE_CAP, &[(38, 24), (40, 25), (40, 31)]),
            (EDDY, &[(47, 27), (13, 45)]),
            (WAKE, &[(31, 26), (32, 31)]),
        ],
    },
    Scene {
        map: "MnR12C00R01",
        details: &[
            (FROST, &[(57, 1), (47, 3), (49, 4)]),
            (LOOBIT_SNOW, &[(40, 1), (22, 9)]),
            (DRIFT, &[(61, 7)]),
            (VELVAWN_SNOW, &[(30, 7)]),
            (EDDY, &[(11, 1)]),
            (WHITE_CAP, &[(27, 1), (13, 2)]),
            (WAKE, &[(19, 2)]),
            (SHOAL, &[(31, 2)]),
        ],
    },
    Scene {
        map: "MnR13C00R00",
        details: &[
            (LOOBIT_SNOW, &[(33, 9), (33, 11), (49, 14), (21, 25)]),
            (DRIFT, &[(32, 20), (13, 25), (27, 26)]),
            (VELVAWN_SNOW, &[(50, 26), (20, 40)]),
            (FROST, &[(26, 12), (40, 32)]),
            (WAKE, &[(6, 10), (45, 45)]),
            (WHITE_CAP, &[(8, 11), (16, 12), (8, 20), (13, 20), (53, 42)]),
            (SHOAL, &[(14, 11), (16, 16)]),
            (EDDY, &[(6, 19), (57, 46)]),
        ],
    },
    Scene {
        map: "MnR13C00R01",
        details: &[
            (DRIFT, &[(33, 13), (27, 20), (33, 46)]),
            (VELVAWN_SNOW, &[(16, 6), (37, 6), (38, 23)]),
            (FROST, &[(25, 9), (47, 35), (47, 46)]),
            (LOOBIT_SNOW, &[(41, 14), (27, 28), (27, 30), (47, 40)]),
            (
                WHITE_CAP,
                &[
                    (45, 1),
                    (54, 2),
                    (56, 3),
                    (52, 7),
                    (49, 18),
                    (43, 20),
                    (50, 25),
                ],
            ),
            (SHOAL, &[(50, 6), (59, 11), (57, 19)]),
            (EDDY, &[(50, 11), (47, 17)]),
            (WAKE, &[(44, 7), (48, 24)]),
        ],
    },
    Scene {
        map: "MnR13C00R02",
        details: &[
            (VELVAWN_SNOW, &[(21, 11), (38, 24)]),
            (FROST, &[(14, 12), (33, 27)]),
            (LOOBIT_SNOW, &[(36, 2), (29, 19)]),
            (DRIFT, &[(37, 16)]),
        ],
    },
    Scene {
        map: "MnR14C00R00",
        details: &[
            (SEAMS, &[(19, 8), (21, 17), (21, 19)]),
            (VELVAWN_TRACKS, &[(7, 42), (20, 46)]),
            (LOOBIT_TRACKS, &[(17, 17), (12, 18), (33, 20), (30, 35)]),
            (SHALE, &[(30, 17), (14, 31)]),
            (ASTER, &[(23, 12), (14, 44)]),
            (SEDGE, &[(26, 15)]),
            (FERN, &[(30, 23)]),
            (WAKE, &[(46, 25), (46, 34)]),
            (WHITE_CAP, &[(15, 13), (44, 15), (48, 26), (48, 35)]),
            (SHOAL, &[(46, 4), (51, 11)]),
            (LILY, &[(53, 19), (45, 41), (49, 46)]),
            (EDDY, &[(13, 12), (42, 14)]),
            (SHIMMER, &[(7, 8), (40, 21)]),
        ],
    },
    Scene {
        map: "MnR14C00R01",
        details: &[
            (VELVAWN_TRACKS, &[(13, 9)]),
            (LOOBIT_TRACKS, &[(26, 4), (31, 5)]),
            (SHALE, &[(21, 1)]),
            (SEAMS, &[(22, 8)]),
            (SEDGE, &[(10, 1)]),
            (FERN, &[(29, 11)]),
            (ASTER, &[(10, 6)]),
            (SHOAL, &[(46, 11)]),
            (WHITE_CAP, &[(46, 3), (48, 4), (48, 12)]),
            (LILY, &[(49, 1)]),
            (EDDY, &[(46, 6)]),
        ],
    },
    Scene {
        map: "MnR14C01R00",
        details: &[
            (SLATE, &[(1, 26), (15, 31)]),
            (FROST, &[(4, 12), (15, 18), (4, 45)]),
            (VELVAWN_SNOW, &[(9, 15), (9, 45), (20, 45)]),
            (DRIFT, &[(14, 10), (20, 26), (29, 27), (24, 29)]),
            (LOOBIT_SNOW, &[(21, 18)]),
        ],
    },
    Scene {
        map: "MnR14C01R01",
        details: &[
            (FROST, &[(15, 1), (15, 7)]),
            (VELVAWN_SNOW, &[(22, 7), (18, 11)]),
            (DRIFT, &[(4, 1), (6, 7)]),
            (SLATE, &[(19, 6)]),
            (LOOBIT_SNOW, &[(15, 10)]),
            (WHITE_CAP, &[(23, 1), (18, 2)]),
        ],
    },
    Scene {
        map: "MnR15C00R00",
        details: &[
            (SEAMS, &[(23, 11), (23, 13), (20, 26)]),
            (VELVAWN_TRACKS, &[(42, 6), (45, 19)]),
            (LOOBIT_TRACKS, &[(59, 13), (49, 28)]),
            (SHALE, &[(56, 21), (2, 23)]),
            (SHIMMER, &[(27, 4), (36, 9), (35, 18)]),
            (EDDY, &[(33, 6), (31, 16)]),
            (LILY, &[(29, 10), (38, 21)]),
            (WAKE, &[(34, 12)]),
            (WHITE_CAP, &[(33, 23)]),
        ],
    },
    Scene {
        map: "MnR16C00R00",
        details: &[
            (THISTLE, &[(11, 16), (54, 18), (59, 38), (40, 39)]),
            (WHEAT, &[(2, 19), (35, 20), (3, 29), (56, 30), (11, 43)]),
            (LOOBIT_TRACKS, &[(28, 20), (44, 24)]),
            (SEAMS, &[(51, 6), (42, 9)]),
            (CLOVER, &[(8, 22), (29, 31), (56, 45)]),
            (SEDGE, &[(10, 2), (24, 2), (10, 36)]),
            (EDDY, &[(17, 3), (20, 37), (25, 45)]),
            (SHIMMER, &[(18, 27), (11, 29), (23, 32)]),
            (WAKE, &[(17, 9), (14, 13), (18, 43)]),
            (LILY, &[(19, 17), (14, 21)]),
            (WHITE_CAP, &[(25, 33), (20, 44)]),
        ],
    },
    Scene {
        map: "MnR16C01R00",
        details: &[
            (WHEAT, &[(23, 1), (22, 18), (14, 24), (16, 25), (2, 31)]),
            (LOOBIT_TRACKS, &[(29, 12), (7, 16)]),
            (SEAMS, &[(9, 6), (16, 14)]),
            (THISTLE, &[(23, 8), (11, 13), (26, 23), (28, 24), (12, 33)]),
            (SEDGE, &[(16, 8), (22, 45)]),
            (CLOVER, &[(29, 3), (23, 33)]),
            (SHIMMER, &[(2, 43)]),
            (WAKE, &[(1, 37)]),
            (WHITE_CAP, &[(1, 2)]),
        ],
    },
    Scene {
        map: "MnR17C00R00",
        details: &[
            (VELVAWN_SNOW, &[(55, 25), (47, 29), (13, 45)]),
            (FROST, &[(37, 11), (16, 21), (10, 27)]),
            (LOOBIT_SNOW, &[(23, 25), (39, 29), (17, 31)]),
            (DRIFT, &[(36, 1), (29, 45)]),
        ],
    },
    Scene {
        map: "MnR17C00R01",
        details: &[
            (FROST, &[(45, 5), (37, 23), (37, 32)]),
            (LOOBIT_SNOW, &[(37, 11), (29, 13), (37, 13), (19, 23)]),
            (DRIFT, &[(26, 4), (14, 35), (27, 35)]),
            (VELVAWN_SNOW, &[(14, 8), (12, 9), (20, 15)]),
            (EDDY, &[(23, 26), (28, 26)]),
            (WHITE_CAP, &[(30, 27), (27, 30)]),
            (WAKE, &[(24, 22)]),
            (SHOAL, &[(31, 31)]),
        ],
    },
    Scene {
        map: "MnR17C00R02",
        details: &[
            (DRIFT, &[(35, 5), (37, 6), (31, 9)]),
            (SLATE, &[(31, 4), (22, 11)]),
            (FROST, &[(33, 14)]),
            (VELVAWN_SNOW, &[(39, 10), (37, 11)]),
        ],
    },
    Scene {
        map: "MnR18C00R00",
        details: &[
            (SHALE, &[(4, 10), (6, 11), (10, 27)]),
            (SPIRE_IMPRINT, &[(62, 11), (61, 37)]),
            (SEAMS, &[(50, 16), (12, 18), (12, 20)]),
            (LOOBIT_TRACKS, &[(32, 12), (32, 14), (11, 34)]),
            (SHOAL, &[(19, 28), (27, 31), (34, 45)]),
            (
                WHITE_CAP,
                &[
                    (40, 25),
                    (21, 29),
                    (52, 29),
                    (29, 32),
                    (54, 37),
                    (12, 45),
                    (62, 45),
                    (36, 46),
                ],
            ),
            (
                WAKE,
                &[(22, 20), (31, 24), (61, 24), (20, 37), (44, 38), (44, 46)],
            ),
            (EDDY, &[(37, 33), (53, 45), (22, 46)]),
            (SHIMMER, &[(50, 28), (52, 36), (1, 46)]),
        ],
    },
    Scene {
        map: "MnR18C01R00",
        details: &[
            (SPIRE_IMPRINT, &[(8, 11), (11, 19)]),
            (SEAMS, &[(4, 8)]),
            (LOOBIT_TRACKS, &[(12, 10)]),
            (SHALE, &[(1, 17), (3, 18)]),
            (WAKE, &[(7, 24), (13, 29), (4, 35)]),
            (WHITE_CAP, &[(9, 25), (2, 27), (6, 36)]),
            (EDDY, &[(7, 42), (13, 46)]),
            (SHIMMER, &[(7, 30), (1, 46)]),
            (SHOAL, &[(13, 38)]),
        ],
    },
    Scene {
        map: "MnR19C00R00",
        details: &[
            (MAPLE, &[(36, 22), (38, 23), (43, 37)]),
            (VELVAWN_TRACKS, &[(46, 13), (27, 37)]),
            (SLABS, &[(59, 13), (24, 46)]),
            (SEAMS, &[(11, 38)]),
            (FERN, &[(26, 26), (29, 31)]),
            (CLOVER, &[(36, 29), (35, 44)]),
            (ASTER, &[(53, 19), (11, 46)]),
            (WAKE, &[(55, 34), (54, 38)]),
            (SHOAL, &[(50, 42)]),
            (EDDY, &[(48, 32)]),
            (SHIMMER, &[(48, 37)]),
            (WHITE_CAP, &[(52, 35), (50, 38)]),
        ],
    },
    Scene {
        map: "MnR19C00R01",
        details: &[
            (VELVAWN_TRACKS, &[(24, 6)]),
            (CLOVER, &[(29, 4)]),
            (ASTER, &[(23, 10)]),
            (FERN, &[(20, 4)]),
        ],
    },
    Scene {
        map: "MnR20C00R00",
        details: &[
            (SLATE, &[(8, 30), (8, 32), (1, 44)]),
            (FROST, &[(58, 36), (55, 41), (50, 43)]),
            (
                VELVAWN_SNOW,
                &[(36, 32), (54, 33), (19, 36), (17, 37), (12, 46)],
            ),
            (DRIFT, &[(60, 22), (26, 28), (29, 42), (31, 43)]),
            (LOOBIT_SNOW, &[(16, 30)]),
            (
                WHITE_CAP,
                &[
                    (3, 3),
                    (42, 4),
                    (37, 10),
                    (4, 12),
                    (6, 13),
                    (13, 14),
                    (58, 14),
                    (15, 15),
                    (44, 15),
                    (36, 22),
                ],
            ),
            (SHOAL, &[(28, 4), (56, 13), (27, 16), (15, 23)]),
            (EDDY, &[(40, 3), (60, 4), (6, 21), (41, 46)]),
            (WAKE, &[(35, 9), (42, 14), (49, 24), (45, 32)]),
        ],
    },
    Scene {
        map: "MnR20C00R01",
        details: &[
            (FROST, &[(2, 1), (35, 1), (37, 6)]),
            (VELVAWN_SNOW, &[(14, 7), (20, 11), (34, 11)]),
            (DRIFT, &[(19, 4), (24, 7)]),
            (LOOBIT_SNOW, &[(31, 5)]),
            (SHOAL, &[(47, 11)]),
            (EDDY, &[(45, 1)]),
            (WAKE, &[(43, 6)]),
            (WHITE_CAP, &[(41, 2), (41, 12)]),
        ],
    },
    Scene {
        map: "MnR20C01R00",
        details: &[
            (MAPLE, &[(52, 36), (55, 43)]),
            (VELVAWN_TRACKS, &[(45, 27)]),
            (SLABS, &[(60, 36)]),
            (SEAMS, &[(43, 36)]),
            (CLOVER, &[(58, 26), (52, 33)]),
            (ASTER, &[(53, 30), (36, 43)]),
            (FERN, &[(59, 41)]),
            (WAKE, &[(45, 10), (53, 12), (9, 16), (36, 24)]),
            (
                WHITE_CAP,
                &[(20, 4), (47, 11), (11, 17), (21, 22), (31, 31)],
            ),
            (SHOAL, &[(1, 3), (40, 4), (19, 21), (29, 40)]),
            (EDDY, &[(9, 8), (27, 16), (29, 30)]),
            (SHIMMER, &[(18, 3), (1, 12), (40, 16)]),
        ],
    },
    Scene {
        map: "MnR20C01R01",
        details: &[
            (VELVAWN_TRACKS, &[(58, 1)]),
            (ASTER, &[(42, 1), (53, 2)]),
            (FERN, &[(52, 7)]),
            (CLOVER, &[(46, 6)]),
            (SHOAL, &[(29, 11)]),
            (WHITE_CAP, &[(31, 12)]),
            (EDDY, &[(30, 1)]),
            (SHIMMER, &[(30, 6)]),
        ],
    },
    Scene {
        map: "MnRainyRiverIcefields",
        details: &[
            (DRIFT, &[(8, 17), (9, 30), (11, 31)]),
            (VELVAWN_SNOW, &[(36, 11), (57, 44)]),
            (FROST, &[(19, 11), (27, 37)]),
            (LOOBIT_SNOW, &[(47, 24), (47, 26), (55, 33)]),
        ],
    },
    Scene {
        map: "MnRochester",
        details: &[
            (CARE, &[(15, 9), (20, 24)]),
            (SHOP, &[(29, 11)]),
            (CUP, &[(26, 19)]),
            (SPIRE_IMPRINT, &[(26, 13)]),
            (ROSETTE, &[(15, 10), (28, 19), (18, 22), (22, 22)]),
            (LILY, &[(31, 25)]),
            (SHIMMER, &[(33, 26)]),
            (SEAMS, &[(11, 17), (4, 18), (9, 26)]),
            (BRAID, &[(18, 13), (37, 18)]),
            (MAPLE, &[(7, 10)]),
            (SLABS, &[(18, 18), (20, 18)]),
            (CLOVER, &[(35, 7), (34, 13)]),
            (ASTER, &[(11, 4), (21, 4)]),
            (FERN, &[(27, 8), (30, 14)]),
        ],
    },
    Scene {
        map: "MnRootHollow",
        details: &[
            (SEDGE, &[(10, 7), (13, 11)]),
            (LILY, &[(7, 9), (18, 10)]),
            (SHOAL, &[(8, 12)]),
            (WAKE, &[(16, 9)]),
            (FERN, &[(9, 15), (15, 12)]),
        ],
    },
    Scene {
        map: "MnStCloud",
        details: &[
            (CARE, &[(7, 11)]),
            (SHOP, &[(15, 11)]),
            (CUP, &[(8, 29)]),
            (ARCH, &[(10, 29)]),
            (MILLWHEEL, &[(35, 12)]),
            (BRAID, &[(7, 12), (9, 12), (42, 15), (37, 9), (14, 28)]),
            (LOOBIT_TRACKS, &[(10, 32), (14, 32)]),
            (MAPLE, &[(40, 6), (26, 25)]),
            (SLABS, &[(22, 13), (21, 29), (23, 29)]),
            (SEAMS, &[(16, 13), (37, 30)]),
            (ASTER, &[(43, 10), (4, 33)]),
            (FERN, &[(43, 2), (34, 6)]),
            (CLOVER, &[(13, 6)]),
            (WAKE, &[(2, 21), (45, 33)]),
            (SHOAL, &[(18, 20), (45, 25)]),
            (EDDY, &[(28, 18), (34, 21)]),
            (SHIMMER, &[(44, 20), (11, 21)]),
            (WHITE_CAP, &[(30, 19)]),
        ],
    },
    Scene {
        map: "MnStPaul",
        details: &[
            (CARE, &[(13, 43), (53, 33)]),
            (
                SHOP,
                &[
                    (21, 35),
                    (5, 13),
                    (17, 15),
                    (11, 15),
                    (21, 21),
                    (5, 41),
                    (32, 41),
                    (23, 43),
                    (55, 41),
                    (7, 61),
                ],
            ),
            (CUP, &[(48, 33)]),
            (NORTH_STAR, &[(40, 17), (56, 50)]),
            (ARCH, &[(23, 44), (26, 51)]),
            (MILLWHEEL, &[(8, 12)]),
            (SAIL, &[(56, 55)]),
            (ROSETTE, &[(15, 14), (11, 16), (27, 20), (39, 44)]),
            (MAPLE, &[(45, 13), (35, 23), (75, 49)]),
            (BRAID, &[(28, 4), (27, 16), (62, 40), (42, 62)]),
            (ASTER, &[(63, 5), (3, 11), (3, 29), (27, 34), (25, 65)]),
            (CLOVER, &[(59, 23), (11, 41), (11, 61), (60, 65)]),
            (FERN, &[(46, 32), (73, 65)]),
            (SHOAL, &[(32, 50), (45, 52), (75, 57)]),
            (WHITE_CAP, &[(46, 48), (47, 53), (22, 54), (38, 56)]),
            (EDDY, &[(44, 47), (39, 50), (14, 51)]),
            (SHIMMER, &[(65, 52), (20, 53)]),
            (WAKE, &[(71, 53), (36, 55)]),
        ],
    },
    Scene {
        map: "MnStaplesRailJunction",
        details: &[
            (MILLWHEEL, &[(16, 12)]),
            (SLABS, &[(20, 14), (24, 14)]),
            (SEAMS, &[(10, 8)]),
            (MAPLE, &[(15, 8)]),
            (VELVAWN_TRACKS, &[(20, 10)]),
            (CLOVER, &[(9, 16), (2, 17)]),
            (ASTER, &[(11, 4), (19, 5)]),
            (FERN, &[(16, 17), (19, 17)]),
        ],
    },
    Scene {
        map: "MnStateFairgrounds",
        details: &[
            (
                PENNANTS,
                &[
                    (37, 13),
                    (12, 28),
                    (74, 30),
                    (6, 40),
                    (79, 42),
                    (81, 42),
                    (37, 45),
                    (77, 54),
                    (35, 65),
                ],
            ),
            (ROSETTE, &[(49, 33), (7, 55)]),
            (
                WHEAT,
                &[
                    (48, 2),
                    (71, 4),
                    (83, 12),
                    (85, 13),
                    (62, 26),
                    (64, 27),
                    (19, 32),
                    (37, 33),
                    (20, 43),
                    (44, 53),
                    (52, 59),
                ],
            ),
            (SEAMS, &[(89, 30), (89, 32), (64, 43), (66, 62), (16, 68)]),
            (SLABS, &[(21, 6), (59, 13), (28, 24), (20, 56)]),
            (THISTLE, &[(33, 2), (4, 30), (28, 36), (91, 50), (93, 62)]),
            (CLOVER, &[(5, 14), (26, 15), (73, 18), (46, 22), (79, 68)]),
            (ASTER, &[(51, 46), (61, 53), (4, 67), (56, 69)]),
        ],
    },
    Scene {
        map: "MnTallTaleTrail",
        details: &[
            (MILLWHEEL, &[(18, 17)]),
            (SEAMS, &[(12, 26), (8, 34)]),
            (MAPLE, &[(12, 11), (2, 25), (31, 26), (23, 31)]),
            (VELVAWN_TRACKS, &[(25, 20)]),
            (LOOBIT_TRACKS, &[(15, 34)]),
            (FERN, &[(29, 4), (26, 9), (31, 14)]),
            (CLOVER, &[(20, 8), (3, 11), (32, 20)]),
            (WAKE, &[(7, 7)]),
            (WHITE_CAP, &[(9, 8), (14, 14)]),
            (SHOAL, &[(7, 14)]),
            (EDDY, &[(13, 7)]),
        ],
    },
    Scene {
        map: "MnWillowInlet",
        details: &[
            (SEDGE, &[(8, 12), (16, 12), (5, 10)]),
            (LILY, &[(7, 7), (16, 10), (9, 5)]),
            (WAKE, &[(13, 9)]),
            (SHOAL, &[(15, 11)]),
            (FERN, &[(8, 15), (15, 14)]),
        ],
    },
    Scene {
        map: "MnWinona",
        details: &[
            (CARE, &[(17, 9)]),
            (SHOP, &[(7, 25)]),
            (NORTH_STAR, &[(15, 18)]),
            (SLABS, &[(15, 12), (20, 20)]),
            (LOOBIT_TRACKS, &[(7, 11), (6, 14), (5, 16)]),
            (BRAID, &[(22, 9), (22, 13)]),
            (CLOVER, &[(17, 10), (10, 20)]),
            (ASTER, &[(25, 23), (17, 24)]),
            (FERN, &[(4, 7)]),
            (SHOAL, &[(27, 1)]),
            (EDDY, &[(26, 6)]),
            (WHITE_CAP, &[(28, 16)]),
        ],
    },
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::OUTDOORS;

    #[test]
    fn outdoor_sites_are_distinct_well_formed_and_searchable() {
        assert_eq!(OUTDOORS.len(), 112);
        assert!(OUTDOORS.windows(2).all(|pair| pair[0].map < pair[1].map));
        for scene in OUTDOORS {
            let mut used = BTreeSet::new();
            super::draw(scene.map, &mut |print, _| {
                let width = print.art[0].len();
                assert!(width > 0 && width.is_multiple_of(8));
                assert!(print.art.len().is_multiple_of(8));
                assert!(print.art.iter().all(|row| row.len() == width
                    && row.bytes().all(|byte| matches!(byte, b'.' | b'0'..=b'3'))));
                for y in 0..print.art.len().div_ceil(16) {
                    for x in 0..width.div_ceil(16) {
                        let tile = (print.x + x as i32, print.y + y as i32);
                        assert!(used.insert(tile), "overlap in {} at {tile:?}", scene.map);
                    }
                }
            });
            assert!(!used.is_empty(), "missing artwork in {}", scene.map);
        }
    }
}

pub(super) fn route19_native_herb(map: &str, p: &super::Print) -> Option<super::MankatoPrint> {
    use super::MankatoPrint::{Aster, Clover, Fern};
    if map != "MnR19C00R00" { return None; }
    let (kind, motif) = match (p.x, p.y) {
        (36, 29) | (35, 44) => (Clover, CLOVER),
        (26, 26) | (29, 31) => (Fern, FERN),
        (53, 19) | (11, 46) => (Aster, ASTER),
        _ => return None,
    };
    (p.art == motif.art && p.inks == motif.inks).then_some(kind)
}

pub(super) fn boundary_braid(map: &str, p: &super::Print) -> bool {
    map == "MnBoundaryWaters" && matches!((p.x,p.y),(24,17)|(26,17)|(32,10))
        && p.art == BRAID.art && p.inks == BRAID.inks
}

pub(super) fn moorhead_paving_seal(p: &super::Print) -> Option<super::MankatoPrint> {
    use super::MankatoPrint::{Care, Millwheel, Shop};
    let (kind, motif) = match (p.x, p.y) {
        (17, 9) => (Care, CARE),
        (25, 13) => (Shop, SHOP),
        (18, 13) => (Millwheel, MILLWHEEL),
        _ => return None,
    };
    (p.art == motif.art && p.inks == motif.inks).then_some(kind)
}

pub(super) fn winona_service_seal(p: &super::Print) -> Option<super::MankatoPrint> {
    use super::MankatoPrint::{Care, Shop};
    let (kind, motif) = match (p.x, p.y) {
        (17, 9) => (Care, CARE),
        (7, 25) => (Shop, SHOP),
        _ => return None,
    };
    (p.art == motif.art && p.inks == motif.inks).then_some(kind)
}

pub(super) fn winona_forecourt_slabs(p:&super::Print)->bool {
    (p.x,p.y)==(15,12) && p.art==SLABS.art && p.inks==SLABS.inks
}

pub(super) fn rochester_stone_seams(p:&super::Print)->bool {
    matches!((p.x,p.y),(11,17)|(4,18)|(9,26)) && p.art==SEAMS.art && p.inks==SEAMS.inks
}
pub(super) fn mankato_slab_print(p:&super::Print)->bool {
    matches!((p.x,p.y),(24,4)|(10,23)|(37,23)) && p.art==SLABS.art && p.inks==SLABS.inks
}

pub(super) fn mankato_print(p: &super::Print) -> Option<super::MankatoPrint> {
    use super::MankatoPrint::*;
    let (kind, motif) = match (p.x, p.y) {
        (10, 13) => (Cup, CUP),
        (30, 22) => (Millwheel, MILLWHEEL),
        (38, 17) | (40, 17) => (Braid, BRAID),
        (21, 13) => (Care, CARE),
        (33, 23) => (Shop, SHOP),
        (10, 14) => (Arch, ARCH),
        (16, 7) | (6, 11) | (27, 14) => (Aster, ASTER),
        (6, 6) | (14, 11) => (Fern, FERN),
        (26, 8) | (16, 16) => (Clover, CLOVER),
        _ => return None,
    };
    (p.art == motif.art && p.inks == motif.inks).then_some(kind)
}

#[cfg(test)]
mod winter_lily_tests {
    use super::*;
    #[test]
    fn native_lily_records_overwinter_without_retiring_water_motion() {
        let mut site_count = 0;
        let mut map_count = 0;
        let mut other_water = 0;
        for scene in OUTDOORS {
            let mut has_lily = false;
            draw(scene.map, &mut |print, _| {
                let render = |snow, ice| super::super::seasonal_ground_inks(&print, snow, ice, true);
                if lily(&print) {
                    has_lily = true;
                    site_count += 1;
                    assert_eq!(render(false, false), Some(print.inks), "{} clear", scene.map);
                    assert_eq!(render(true, false), None, "{} open winter river", scene.map);
                    assert_eq!(render(true, true), None, "{} frozen lake", scene.map);
                } else if [EDDY, WAKE, SHOAL, SHIMMER, WHITE_CAP].into_iter().any(|motif|
                    print.art == motif.art && print.inks == motif.inks
                ) {
                    other_water += 1;
                    assert_eq!(render(false, false), Some(print.inks));
                    assert_eq!(render(true, false), Some(print.inks));
                }
            });
            if has_lily { map_count += 1; }
        }
        assert_eq!((site_count, map_count), (107, 41));
        assert!(other_water > 50, "non-lily river motion is not dormant");
    }
}
