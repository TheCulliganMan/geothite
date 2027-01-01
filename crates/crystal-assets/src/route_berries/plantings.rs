//! Hand-picked walking tiles on the native daytime route maps.
//! Coordinates are local to each section. The last field is a stable harvest
//! ID suffix shared with saved games. Keep it when moving a tree.
use crystal_core::northstar::berries::Berry;
use crystal_core::northstar::berries::Berry::{
    Blueberry, Cloudberry, Cranberry, Gooseberry, Haskap, Juneberry, Raspberry, Thimbleberry,
};

type Site = (u16, u16, Berry, &'static str);
type Section = (&'static str, &'static [Site]);

// Additional crops recur on neighboring stretches of their native habitat.
pub(super) fn regional(section: &str) -> &'static [Berry] {
    use Berry::{
        ArcticRaspberry, Bearberry, BlackCurrant, BlackRaspberry, Blackberry, Buffaloberry,
        Bunchberry, Chokeberry, Dewberry, Hackberry, Lingonberry, Nannyberry, Partridgeberry,
        RedCurrant, WildStrawberry, Wintergreen,
    };
    match section.get(3..5) {
        Some("01") => &[WildStrawberry, BlackRaspberry, Dewberry],
        Some("02") => &[Blackberry, WildStrawberry, BlackRaspberry],
        Some("03") => &[Hackberry, Nannyberry, BlackCurrant],
        Some("04") => &[Chokeberry, Hackberry, Nannyberry],
        Some("05") => &[Dewberry, BlackRaspberry, BlackCurrant],
        Some("06") => &[Wintergreen, Bunchberry, Partridgeberry],
        Some("07") => &[RedCurrant, Nannyberry],
        Some("08") => &[Bearberry, Chokeberry],
        Some("09") => &[Bearberry, Wintergreen],
        Some("10") => &[Bunchberry, Bearberry],
        Some("11") => &[Lingonberry, Bunchberry],
        Some("12") => &[Lingonberry, RedCurrant, Wintergreen, Bunchberry, Partridgeberry],
        Some("13") => &[ArcticRaspberry, RedCurrant],
        Some("14") => &[BlackCurrant, RedCurrant],
        Some("15") => &[Dewberry, Buffaloberry],
        Some("16") => &[Buffaloberry, Chokeberry],
        Some("17") => &[Bearberry, Wintergreen, Bunchberry],
        Some("18") => &[Nannyberry, Partridgeberry],
        Some("19") => &[Blackberry, WildStrawberry],
        Some("20") => &[ArcticRaspberry, Partridgeberry],
        _ => &[],
    }
}

pub(super) const PLANTINGS: &[Section] = &[
    // Route 1 — Driftless Trail
    (
        "MnR01C00R00",
        &[
            (6, 3, Blueberry, "5_23"),
            (7, 8, Cranberry, "20_36"),
            (10, 15, Raspberry, "36_25"),
            (3, 20, Blueberry, "5_17"),
            (57, 37, Cranberry, "bank_57_37"),
            (8, 27, Gooseberry, "47_36"),
            (56, 16, Haskap, "51_28"),
            (49, 19, Thimbleberry, "53_25"),
            (6, 13, Raspberry, "20_15"),
            (9, 3, Thimbleberry, "bank_9_3"),
        ],
    ),
    // Route 2 — Prairie Farm Road
    (
        "MnR02C00R00",
        &[
            (4, 2, Haskap, "37_8"),
            (12, 4, Raspberry, "54_18"),
            (2, 27, Cranberry, "bank_2_27"),
            (16, 33, Blueberry, "29_23"),
            (22, 33, Juneberry, "55_2"),
            (41, 22, Gooseberry, "14_11"),
            (49, 29, Raspberry, "22_29"),
            (16, 38, Haskap, "40_24"),
        ],
    ),
    // Route 3 — Minnesota Valley
    (
        "MnR03C00R00",
        &[
            (2, 5, Blueberry, "15_9"),
            (26, 10, Cranberry, "32_41"),
            (40, 27, Haskap, "16_26"),
            (2, 40, Blueberry, "24_30"),
            (14, 45, Cranberry, "bank_14_45"),
        ],
    ),
    (
        "MnR03C00R01",
        &[
            (2, 5, Raspberry, "38_6"),
            (9, 8, Gooseberry, "19_5"),
            (40, 6, Haskap, "12_9"),
            (23, 12, Thimbleberry, "bank_23_12"),
        ],
    ),
    // Route 4 — Twin Cities Park
    (
        "MnR04C00R00",
        &[
            (8, 2, Raspberry, "4_13"),
            (21, 2, Blueberry, "43_18"),
            (43, 8, Juneberry, "33_17"),
            (53, 11, Gooseberry, "19_16"),
            (11, 14, Thimbleberry, "bank_11_14"),
            (5, 27, Haskap, "50_14"),
            (10, 28, Raspberry, "8_21"),
            (20, 23, Blueberry, "bank_20_23"),
            (53, 27, Gooseberry, "bank_53_27"),
            (41, 30, Juneberry, "44_32"),
        ],
    ),
    // Route 5 — River Bluffs
    (
        "MnR05C00R00",
        &[
            (2, 9, Cranberry, "17_35"),
            (9, 4, Blueberry, "40_29"),
            (20, 4, Thimbleberry, "bank_20_4"),
            (33, 2, Blueberry, "31_42"),
            (32, 14, Gooseberry, "24_5"),
            (50, 10, Haskap, "bank_50_10"),
            (24, 32, Blueberry, "bank_24_32"),
            (34, 31, Haskap, "bank_34_31"),
            (59, 35, Juneberry, "24_18"),
        ],
    ),
    (
        "MnR05C00R01",
        &[
            (2, 16, Cranberry, "26_16"),
            (6, 25, Juneberry, "20_26"),
            (23, 18, Blueberry, "15_18"),
            (59, 8, Thimbleberry, "bank_59_8"),
            (32, 2, Haskap, "27_6"),
            (49, 4, Blueberry, "bank_49_4"),
            (44, 38, Raspberry, "16_8"),
        ],
    ),
    (
        "MnR05C00R02",
        &[(53, 2, Haskap, "24_6"), (17, 8, Raspberry, "bank_17_8")],
    ),
    // Route 6 — Pine Country Road
    (
        "MnR06C00R00",
        &[
            (6, 6, Blueberry, "40_4"),
            (27, 2, Haskap, "20_7"),
            (53, 5, Thimbleberry, "bank_53_5"),
            (61, 16, Blueberry, "45_35"),
            (51, 18, Haskap, "40_44"),
            (34, 31, Juneberry, "37_30"),
            (59, 37, Cranberry, "47_34"),
            (43, 41, Gooseberry, "bank_43_41"),
        ],
    ),
    (
        "MnR06C00R01",
        &[
            (6, 8, Cranberry, "28_17"),
            (11, 28, Blueberry, "36_17"),
            (20, 35, Haskap, "20_33"),
            (59, 15, Thimbleberry, "bank_59_15"),
            (45, 32, Cranberry, "bank_45_32"),
            (59, 3, Blueberry, "20_21"),
        ],
    ),
    // Route 7 — Leech Lake Approach
    (
        "MnR07C00R00",
        &[
            (2, 7, Cranberry, "35_14"),
            (11, 2, Blueberry, "18_10"),
            (6, 14, Raspberry, "bank_6_14"),
            (36, 6, Haskap, "19_30"),
            (54, 2, Juneberry, "16_19"),
            (60, 15, Thimbleberry, "bank_60_15"),
            (2, 32, Gooseberry, "47_41"),
            (12, 42, Blueberry, "29_38"),
        ],
    ),
    (
        "MnR07C00R01",
        &[
            (5, 5, Thimbleberry, "bank_5_5"),
            (21, 9, Blueberry, "14_19"),
            (59, 13, Haskap, "37_19"),
            (2, 22, Juneberry, "49_5"),
            (30, 32, Cranberry, "27_16"),
            (30, 40, Cloudberry, "bank_30_40"),
        ],
    ),
    // Route 8 — Northern Lake Circuit
    (
        "MnR08C00R00",
        &[
            (4, 6, Cranberry, "55_19"),
            (10, 4, Raspberry, "51_40"),
            (55, 2, Juneberry, "31_2"),
            (59, 6, Blueberry, "49_11"),
            (10, 26, Raspberry, "bank_10_26"),
            (18, 39, Cranberry, "bank_18_39"),
            (37, 37, Juneberry, "31_40"),
        ],
    ),
    (
        "MnR08C01R00",
        &[
            (7, 7, Thimbleberry, "bank_7_7"),
            (11, 18, Gooseberry, "bank_11_18"),
            (9, 32, Thimbleberry, "bank_9_32"),
        ],
    ),
    (
        "MnR08C00R01",
        &[
            (10, 4, Blueberry, "23_7"),
            (13, 13, Haskap, "18_27"),
            (5, 32, Blueberry, "24_36"),
            (14, 28, Gooseberry, "3_36"),
            (31, 28, Juneberry, "17_19"),
        ],
    ),
    ("MnR08C01R01", &[(13, 40, Blueberry, "4_6")]),
    // Route 9 — Iron Range West
    (
        "MnR09C00R00",
        &[
            (2, 25, Blueberry, "8_32"),
            (30, 3, Haskap, "bank_30_3"),
            (47, 29, Juneberry, "50_39"),
            (53, 45, Blueberry, "25_44"),
        ],
    ),
    (
        "MnR09C01R00",
        &[(5, 43, Raspberry, "16_44"), (48, 18, Gooseberry, "52_44")],
    ),
    (
        "MnR09C00R01",
        &[
            (8, 9, Blueberry, "12_3"),
            (16, 20, Juneberry, "42_12"),
            (38, 10, Cloudberry, "bank_38_10"),
        ],
    ),
    (
        "MnR09C01R01",
        &[
            (9, 20, Cranberry, "bank_9_20"),
            (50, 6, Thimbleberry, "bank_50_6"),
            (57, 15, Blueberry, "27_2"),
        ],
    ),
    // Route 10 — Iron Range Descent
    (
        "MnR10C00R00",
        &[
            (6, 16, Thimbleberry, "58_23"),
            (6, 30, Haskap, "32_35"),
            (14, 36, Cranberry, "20_30"),
            (27, 36, Juneberry, "13_18"),
            (32, 16, Raspberry, "39_22"),
            (44, 17, Gooseberry, "22_22"),
            (60, 12, Haskap, "bank_60_12"),
        ],
    ),
    (
        "MnR10C01R00",
        &[
            (4, 2, Blueberry, "26_27"),
            (25, 3, Juneberry, "bank_25_3"),
            (14, 29, Cranberry, "bank_14_29"),
        ],
    ),
    // Route 11 — North Shore Trail
    (
        "MnR11C00R00",
        &[
            (46, 4, Thimbleberry, "45_9"),
            (30, 20, Haskap, "35_14"),
            (48, 32, Cranberry, "bank_48_32"),
            (14, 43, Blueberry, "42_24"),
            (28, 40, Thimbleberry, "38_14"),
        ],
    ),
    (
        "MnR11C00R01",
        &[
            (4, 5, Juneberry, "bank_4_5"),
            (13, 8, Blueberry, "37_18"),
            (33, 14, Thimbleberry, "37_6"),
            (9, 24, Raspberry, "bank_9_24"),
            (17, 31, Blueberry, "30_41"),
            (26, 38, Haskap, "12_40"),
        ],
    ),
    (
        "MnR11C00R02",
        &[
            (34, 5, Thimbleberry, "38_22"),
            (4, 15, Blueberry, "34_10"),
            (25, 7, Raspberry, "bank_25_7"),
        ],
    ),
    (
        "MnR11C00R03",
        &[
            (25, 3, Thimbleberry, "44_17"),
            (43, 1, Juneberry, "39_3"),
            (33, 13, Blueberry, "48_27"),
            (54, 22, Thimbleberry, "44_34"),
            (41, 31, Raspberry, "bank_41_31"),
            (54, 31, Cranberry, "bank_54_31"),
            (49, 24, Haskap, "bank_49_24"),
            (33, 39, Blueberry, "bank_33_39"),
            (34, 12, Juneberry, "bank_34_12"),
        ],
    ),
    // Route 12 — Gunflint Trail
    (
        "MnR12C00R00",
        &[
            (6, 4, Blueberry, "25_15"),
            (12, 10, Thimbleberry, "61_31"),
            (19, 8, Cranberry, "13_28"),
            (13, 15, Raspberry, "bank_13_15"),
            (9, 24, Blueberry, "41_39"),
            (2, 32, Cloudberry, "bank_2_32"),
            (11, 39, Cranberry, "33_37"),
            (19, 43, Haskap, "20_32"),
            (57, 19, Blueberry, "44_39"),
            (61, 27, Thimbleberry, "bank_61_27"),
            (55, 39, Blueberry, "bank_55_39"),
        ],
    ),
    (
        "MnR12C00R01",
        &[
            (58, 4, Cloudberry, "19_8"),
            (6, 13, Juneberry, "bank_6_13"),
            (21, 13, Cranberry, "30_11"),
        ],
    ),
    // Route 13 — Boundary Waters and Ely
    (
        "MnR13C00R00",
        &[
            (2, 6, Blueberry, "74_3"),
            (12, 2, Thimbleberry, "52_3"),
            (22, 13, Raspberry, "bank_22_13"),
            (10, 24, Cranberry, "95_17"),
            (14, 29, Cloudberry, "bank_14_29"),
            (18, 37, Blueberry, "113_5"),
            (42, 36, Thimbleberry, "31_4"),
            (83, 6, Haskap, "121_3"),
            (95, 4, Thimbleberry, "33_13"),
            (104, 2, Blueberry, "98_8"),
            (121, 12, Cloudberry, "bank_121_12"),
            (113, 21, Raspberry, "bank_113_21"),
            (68, 38, Blueberry, "106_23"),
            (83, 42, Cranberry, "29_34"),
            (101, 43, Gooseberry, "77_27"),
            (121, 36, Thimbleberry, "27_25"),
        ],
    ),
    (
        "MnR13C00R01",
        &[
            (2, 11, Blueberry, "91_6"),
            (9, 19, Juneberry, "92_26"),
            (41, 12, Cranberry, "30_20"),
            (7, 39, Haskap, "24_2"),
            (20, 43, Thimbleberry, "105_10"),
            (42, 34, Blueberry, "112_18"),
            (72, 12, Cranberry, "109_32"),
            (112, 4, Blueberry, "27_20"),
            (123, 16, Cranberry, "bank_123_16"),
            (115, 24, Haskap, "29_33"),
            (123, 32, Thimbleberry, "104_26"),
        ],
    ),
    (
        "MnR13C00R02",
        &[
            (4, 7, Blueberry, "85_3"),
            (16, 20, Raspberry, "bank_16_20"),
            (19, 4, Thimbleberry, "109_7"),
            (42, 15, Cranberry, "39_16"),
            (52, 6, Blueberry, "115_9"),
            (58, 11, Haskap, "29_8"),
            (69, 10, Blueberry, "96_15"),
            (75, 27, Cloudberry, "35_27"),
            (91, 14, Cranberry, "bank_91_14"),
            (105, 4, Thimbleberry, "114_22"),
            (119, 22, Cranberry, "bank_119_22"),
        ],
    ),
    // Route 14 — Headwaters Trail
    (
        "MnR14C00R00",
        &[
            (25, 4, Blueberry, "51_37"),
            (6, 24, Gooseberry, "15_40"),
            (14, 28, Blueberry, "60_39"),
            (26, 7, Haskap, "23_40"),
            (20, 26, Cranberry, "36_39"),
            (25, 43, Gooseberry, "bank_25_43"),
            (37, 43, Juneberry, "17_22"),
            (15, 45, Blueberry, "7_43"),
        ],
    ),
    (
        "MnR14C00R01",
        &[(2, 3, Cranberry, "19_8"), (29, 11, Juneberry, "bank_29_11")],
    ),
    (
        "MnR14C01R00",
        &[
            (9, 17, Haskap, "28_31"),
            (19, 4, Cranberry, "bank_19_4"),
            (28, 12, Thimbleberry, "bank_28_12"),
            (26, 28, Blueberry, "14_10"),
            (14, 35, Gooseberry, "17_28"),
            (14, 11, Raspberry, "26_30"),
        ],
    ),
    (
        "MnR14C01R01",
        &[
            (2, 8, Blueberry, "bank_2_8"),
            (22, 13, Cloudberry, "bank_22_13"),
        ],
    ),
    // Route 15 — Central Lakes West
    (
        "MnR15C00R00",
        &[
            (4, 17, Juneberry, "43_9"),
            (45, 6, Haskap, "42_22"),
            (2, 12, Thimbleberry, "bank_2_12"),
            (5, 13, Blueberry, "6_12"),
            (9, 9, Blueberry, "25_23"),
            (20, 8, Juneberry, "56_22"),
            (18, 20, Cranberry, "30_30"),
            (32, 30, Haskap, "54_23"),
            (49, 6, Thimbleberry, "bank_49_6"),
            (55, 27, Thimbleberry, "bank_55_27"),
        ],
    ),
    // Route 16 — Red River Prairie
    (
        "MnR16C00R00",
        &[
            (2, 5, Raspberry, "45_28"),
            (10, 9, Blueberry, "59_28"),
            (2, 18, Juneberry, "2_21"),
            (12, 36, Cranberry, "bank_12_36"),
            (32, 27, Raspberry, "61_37"),
            (58, 6, Blueberry, "bank_58_6"),
            (61, 17, Haskap, "33_21"),
        ],
    ),
    (
        "MnR16C01R00",
        &[
            (3, 4, Raspberry, "25_17"),
            (14, 30, Haskap, "7_7"),
            (9, 43, Blueberry, "6_16"),
            (27, 10, Thimbleberry, "bank_27_10"),
            (21, 33, Juneberry, "19_7"),
        ],
    ),
    // Route 17 — Border Pines
    (
        "MnR17C00R00",
        &[
            (4, 5, Blueberry, "25_10"),
            (14, 4, Raspberry, "bank_14_4"),
            (20, 12, Cranberry, "34_12"),
            (29, 4, Haskap, "37_4"),
            (47, 5, Juneberry, "25_20"),
            (55, 12, Blueberry, "22_29"),
            (2, 20, Thimbleberry, "bank_2_20"),
            (10, 29, Gooseberry, "23_40"),
            (55, 31, Cranberry, "41_44"),
            (22, 41, Haskap, "17_45"),
        ],
    ),
    (
        "MnR17C00R01",
        &[
            (3, 12, Blueberry, "12_3"),
            (8, 21, Thimbleberry, "bank_8_21"),
            (28, 19, Blueberry, "18_19"),
            (55, 17, Thimbleberry, "bank_55_17"),
            (10, 29, Juneberry, "26_5"),
            (12, 41, Blueberry, "27_34"),
            (43, 41, Haskap, "bank_43_41"),
        ],
    ),
    (
        "MnR17C00R02",
        &[
            (3, 8, Thimbleberry, "bank_3_8"),
            (14, 11, Cranberry, "bank_14_11"),
            (40, 11, Blueberry, "bank_40_11"),
            (53, 4, Thimbleberry, "bank_53_4"),
        ],
    ),
    // Route 18 — Mille Lacs Shore
    (
        "MnR18C00R00",
        &[
            (10, 5, Cranberry, "39_6"),
            (16, 7, Juneberry, "16_2"),
            (21, 3, Thimbleberry, "bank_21_3"),
            (31, 6, Raspberry, "3_10"),
            (40, 4, Haskap, "57_9"),
            (50, 2, Thimbleberry, "bank_50_2"),
            (60, 5, Cranberry, "10_34"),
            (6, 22, Blueberry, "60_10"),
            (5, 59, Cranberry, "bank_5_59"),
            (9, 73, Blueberry, "29_12"),
        ],
    ),
    (
        "MnR18C01R00",
        &[
            (8, 2, Cloudberry, "bank_8_2"),
            (11, 74, Thimbleberry, "bank_11_74"),
        ],
    ),
    // Route 19 — Prairie Forest Link
    (
        "MnR19C00R00",
        &[
            (13, 6, Juneberry, "50_10"),
            (24, 6, Gooseberry, "35_22"),
            (6, 15, Blueberry, "60_13"),
            (3, 34, Blueberry, "29_37"),
            (13, 40, Haskap, "26_25"),
            (38, 8, Thimbleberry, "bank_38_8"),
            (43, 9, Blueberry, "24_43"),
            (53, 18, Raspberry, "bank_53_18"),
            (45, 32, Juneberry, "39_29"),
            (38, 43, Gooseberry, "bank_38_43"),
        ],
    ),
    ("MnR19C00R01", &[(7, 2, Blueberry, "bank_7_2")]),
    // Route 20 — Voyageurs Border Loop
    (
        "MnR20C00R00",
        &[
            (2, 30, Cranberry, "6_27"),
            (22, 28, Thimbleberry, "bank_22_28"),
            (37, 32, Blueberry, "55_39"),
            (58, 38, Raspberry, "bank_58_38"),
            (54, 30, Thimbleberry, "bank_54_30"),
        ],
    ),
    ("MnR20C00R01", &[(6, 1, Cloudberry, "bank_6_1")]),
    (
        "MnR20C01R00",
        &[
            (4, 20, Cranberry, "bank_4_20"),
            (9, 44, Blueberry, "19_35"),
            (24, 27, Thimbleberry, "30_35"),
            (36, 28, Blueberry, "6_38"),
            (59, 26, Cranberry, "bank_59_26"),
        ],
    ),
    (
        "MnR20C01R01",
        &[
            (12, 12, Cranberry, "47_3"),
            (55, 7, Blueberry, "bank_55_7"),
            (42, 10, Haskap, "bank_42_10"),
        ],
    ),
];
