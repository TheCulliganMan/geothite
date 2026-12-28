//! Exact authored 2D field designs shared by the volumetric actor renderer.
//! Selection remains game-side and continues to use original script identities.
use super::{Cut, Design, Hair, Hat, Mark, field_design};

pub const CIVILIAN_WARDROBES: &[Design] = &[
    field_design(
        "mn_resident_scientist_wardrobe_gray",
        false,
        [1.45, 1.05],
        [
            0xc79370, 0xaca8a0, 0xe8ebdf, 0x4e4d61, 0xaf7959, 0xd8bd81, 0x423739,
        ],
        (Hair::Fringe, Hat::None, Cut::Coat, Mark::Spectacles),
    ),
    field_design(
        "mn_resident_scientist_wardrobe_copper",
        false,
        [1.40, 1.02],
        [
            0xe9b396, 0x6f4431, 0xf0e8d4, 0x405872, 0x468f94, 0xdeab59, 0x363840,
        ],
        (Hair::Wave, Hat::None, Cut::Coat, Mark::Badge),
    ),
    field_design(
        "mn_resident_scientist_wardrobe_teal",
        true,
        [1.36, 0.98],
        [
            0x855039, 0x2b2333, 0xe7f1e6, 0x284c66, 0x6699b4, 0xe1b75a, 0x352b37,
        ],
        (Hair::Braids, Hat::None, Cut::Coat, Mark::Badge),
    ),
    field_design(
        "mn_resident_scientist_wardrobe_blond",
        true,
        [1.38, 0.95],
        [
            0xf7cfaa, 0xb98849, 0xf8f0dd, 0x465a63, 0x71a473, 0xb47b43, 0x49353d,
        ],
        (Hair::Bob, Hat::None, Cut::Coat, Mark::Spectacles),
    ),
    field_design(
        "mn_resident_scientist_wardrobe_scrubs",
        false,
        [1.42, 1.05],
        [
            0xaa7050, 0x43332b, 0x3d9c8f, 0x2f6159, 0xd5f3e1, 0xefc261, 0x374046,
        ],
        (Hair::Crop, Hat::None, Cut::Work, Mark::Medic),
    ),
    field_design(
        "mn_resident_scientist_wardrobe_young",
        true,
        [1.32, 0.96],
        [
            0xf3c6a6, 0x875e3e, 0x558bad, 0x3f647e, 0xeaf0eb, 0xd77075, 0x343648,
        ],
        (Hair::Pony, Hat::None, Cut::Work, Mark::Medic),
    ),
    field_design(
        "mn_local_geologist_wardrobe_copper",
        false,
        [1.43, 1.08],
        [
            0xefbd90, 0x80513b, 0x426985, 0x425260, 0xe3d2a4, 0xedb74a, 0x493a32,
        ],
        (Hair::Crop, Hat::Hardhat, Cut::Work, Mark::Lamp),
    ),
    field_design(
        "mn_local_geologist_wardrobe_deep",
        true,
        [1.38, 1.02],
        [
            0x8c5036, 0x45342b, 0xc87c3e, 0x42515f, 0xf8d579, 0xdda744, 0x46352c,
        ],
        (Hair::Braids, Hat::Hardhat, Cut::Jacket, Mark::Map),
    ),
    field_design(
        "mn_local_geologist_wardrobe_amber",
        false,
        [1.39, 1.04],
        [
            0xe6b480, 0x6b4b34, 0x9b753d, 0x4b535f, 0xfae1b2, 0xd46d3b, 0x413434,
        ],
        (Hair::Wave, Hat::None, Cut::Vest, Mark::Spectacles),
    ),
    field_design(
        "mn_local_surveyor_wardrobe_senior",
        false,
        [1.42, 1.05],
        [
            0xd5ab8d, 0xb8b2a8, 0x507273, 0x4d484d, 0xf4e4c0, 0xba8f57, 0x4a3735,
        ],
        (Hair::Fringe, Hat::Cap, Cut::Jacket, Mark::Radio),
    ),
    field_design(
        "mn_local_surveyor_wardrobe_teal",
        true,
        [1.35, 0.97],
        [
            0x784331, 0x2c2831, 0x30664c, 0x41513b, 0xdcc999, 0xdaa84c, 0x42322e,
        ],
        (Hair::Pony, Hat::Backcap, Cut::Vest, Mark::Map),
    ),
    field_design(
        "mn_local_surveyor_wardrobe_copper",
        false,
        [1.40, 1.01],
        [
            0xefbd90, 0x80513b, 0x426985, 0x425260, 0xe3d2a4, 0xedb74a, 0x493a32,
        ],
        (Hair::Wave, Hat::Hardhat, Cut::Work, Mark::Radio),
    ),
    field_design(
        "mn_local_botanist_wardrobe_blond",
        true,
        [1.36, 0.95],
        [
            0xf4cdab, 0xb38a49, 0xf0eddf, 0x495a53, 0x8dae68, 0xce943e, 0x48382f,
        ],
        (Hair::Pony, Hat::None, Cut::Coat, Mark::Map),
    ),
    field_design(
        "mn_local_botanist_wardrobe_deep",
        false,
        [1.42, 1.02],
        [
            0x925c3d, 0x3f302a, 0x3a6b46, 0x3e503e, 0xdbd1a5, 0xe1a451, 0x40332e,
        ],
        (Hair::Crop, Hat::None, Cut::Vest, Mark::Map),
    ),
    field_design(
        "mn_local_botanist_wardrobe_silver",
        true,
        [1.39, 1.01],
        [
            0xc79370, 0xaca8a0, 0xe8ebdf, 0x4e4d61, 0xaf7959, 0xd8bd81, 0x423739,
        ],
        (Hair::Bun, Hat::None, Cut::Coat, Mark::Pin),
    ),
    field_design(
        "mn_resident_nurse_wardrobe_teal",
        true,
        [1.39, 0.98],
        [
            0x9d6349, 0x38282c, 0xfff5e4, 0x456975, 0x8bbfb0, 0xc8495e, 0x46353b,
        ],
        (Hair::Braids, Hat::Nurse, Cut::Dress, Mark::Medic),
    ),
    field_design(
        "mn_resident_nurse_wardrobe_blue",
        true,
        [1.37, 0.97],
        [
            0xf3c6a6, 0x875e3e, 0x558bad, 0x3f647e, 0xeaf0eb, 0xd77075, 0x343648,
        ],
        (Hair::Bob, Hat::None, Cut::Work, Mark::Medic),
    ),
    field_design(
        "mn_resident_nurse_wardrobe_auburn",
        true,
        [1.41, 1.02],
        [
            0xc88e6c, 0x9a6a45, 0xc1a0ad, 0x615773, 0xfcf4e9, 0xbe455e, 0x473944,
        ],
        (Hair::Pony, Hat::Nurse, Cut::Coat, Mark::Medic),
    ),
    field_design(
        "mn_resident_nurse_wardrobe_deep",
        true,
        [1.36, 0.98],
        [
            0x68402e, 0x2d2332, 0xa85873, 0x634356, 0xf7edde, 0xeebb67, 0x46303e,
        ],
        (Hair::Puffs, Hat::None, Cut::Work, Mark::Medic),
    ),
    field_design(
        "mn_local_pharmacist_wardrobe_silver",
        false,
        [1.42, 1.02],
        [
            0xc79370, 0xaca8a0, 0xe8ebdf, 0x4e4d61, 0xaf7959, 0xd8bd81, 0x423739,
        ],
        (Hair::Wave, Hat::None, Cut::Coat, Mark::Spectacles),
    ),
    field_design(
        "mn_local_pharmacist_wardrobe_teal",
        false,
        [1.37, 1.03],
        [
            0xaa7050, 0x43332b, 0x3d9c8f, 0x2f6159, 0xd5f3e1, 0xefc261, 0x374046,
        ],
        (Hair::Crop, Hat::None, Cut::Coat, Mark::Medic),
    ),
    field_design(
        "mn_resident_clerk_wardrobe_copper",
        false,
        [1.36, 1.04],
        [
            0xdf9e73, 0x955336, 0xaf6553, 0x405362, 0xf4e4c0, 0x78b6a8, 0x47343b,
        ],
        (Hair::Shag, Hat::Cap, Cut::Work, Mark::Badge),
    ),
    field_design(
        "mn_resident_clerk_wardrobe_deep",
        false,
        [1.43, 1.06],
        [
            0x78503c, 0x332c35, 0x69a2b6, 0x3d5765, 0xfaf0cf, 0xdc874b, 0x3b3038,
        ],
        (Hair::Crop, Hat::None, Cut::Shirt, Mark::Badge),
    ),
    field_design(
        "mn_resident_clerk_wardrobe_blond",
        false,
        [1.34, 0.97],
        [
            0xf1c699, 0xac8348, 0xb99a56, 0x4a6480, 0xfaf0c9, 0x8c6d47, 0x473345,
        ],
        (Hair::Wave, Hat::None, Cut::Blazer, Mark::Spectacles),
    ),
    field_design(
        "mn_resident_receptionist_wardrobe_copper",
        true,
        [1.38, 1.01],
        [
            0xdf9e73, 0x955336, 0xaf6553, 0x405362, 0xf4e4c0, 0x78b6a8, 0x47343b,
        ],
        (Hair::Bob, Hat::None, Cut::Blazer, Mark::Badge),
    ),
    field_design(
        "mn_resident_receptionist_wardrobe_blue",
        true,
        [1.36, 0.96],
        [
            0x78503c, 0x332c35, 0x69a2b6, 0x3d5765, 0xfaf0cf, 0xdc874b, 0x3b3038,
        ],
        (Hair::Pony, Hat::None, Cut::Shirt, Mark::Spectacles),
    ),
    field_design(
        "mn_resident_teacher_wardrobe_silver",
        true,
        [1.37, 1.00],
        [
            0xd5ab8d, 0xb8b2a8, 0x507273, 0x4d484d, 0xf4e4c0, 0xba8f57, 0x4a3735,
        ],
        (Hair::Bob, Hat::None, Cut::Blazer, Mark::Spectacles),
    ),
    field_design(
        "mn_resident_teacher_wardrobe_red",
        true,
        [1.35, 0.95],
        [
            0xf5bd9c, 0x733e35, 0xa64550, 0x3d4562, 0xf6e2c4, 0xedb968, 0x592e39,
        ],
        (Hair::Pony, Hat::None, Cut::Skirt, Mark::Satchel),
    ),
    field_design(
        "mn_resident_teacher_wardrobe_deep",
        true,
        [1.39, 0.99],
        [
            0x774231, 0x302433, 0x365d84, 0x3b4164, 0xb7d9d0, 0xebc267, 0x3d2e39,
        ],
        (Hair::Braids, Hat::None, Cut::Coat, Mark::Pin),
    ),
    field_design(
        "mn_resident_teacher_wardrobe_gold",
        true,
        [1.33, 0.94],
        [
            0xf9c9a4, 0xc1a05e, 0x326e90, 0x655143, 0xfcf0ca, 0xdfa04c, 0x473838,
        ],
        (Hair::Wave, Hat::Band, Cut::Dress, Mark::Bow),
    ),
    field_design(
        "mn_resident_gentleman_wardrobe_gray",
        false,
        [1.43, 1.04],
        [
            0xd5ab8d, 0xb8b2a8, 0x507273, 0x4d484d, 0xf4e4c0, 0xba8f57, 0x4a3735,
        ],
        (Hair::Fringe, Hat::None, Cut::Blazer, Mark::Spectacles),
    ),
    field_design(
        "mn_resident_gentleman_wardrobe_navy",
        false,
        [1.46, 1.11],
        [
            0xbb7a56, 0x322837, 0x405779, 0x343e51, 0xeddbba, 0xdca547, 0x332d3a,
        ],
        (Hair::Crop, Hat::Visor, Cut::Peacoat, Mark::Beard),
    ),
    field_design(
        "mn_resident_gentleman_wardrobe_bronze",
        false,
        [1.39, 0.97],
        [
            0xe6b480, 0x6b4b34, 0x9b753d, 0x4b535f, 0xfae1b2, 0xd46d3b, 0x413434,
        ],
        (Hair::Wave, Hat::None, Cut::Formal, Mark::Case),
    ),
    field_design(
        "mn_resident_gentleman_wardrobe_olive",
        false,
        [1.42, 1.05],
        [
            0x875039, 0xd5c6ac, 0x835341, 0x3a4f5c, 0xe9d7ab, 0xbe9c60, 0x49343b,
        ],
        (Hair::Bob, Hat::Alpine, Cut::Vest, Mark::Mustache),
    ),
    field_design(
        "mn_resident_pokefan_m_wardrobe_green",
        false,
        [1.39, 1.07],
        [
            0x925c3d, 0x3f302a, 0x3a6b46, 0x3e503e, 0xdbd1a5, 0xe1a451, 0x40332e,
        ],
        (Hair::Shag, Hat::Backcap, Cut::Jersey, Mark::Pack),
    ),
    field_design(
        "mn_resident_pokefan_m_wardrobe_copper",
        false,
        [1.35, 1.03],
        [
            0xe7ab7b, 0x9b4d2d, 0xb86939, 0x425b65, 0xf8e1b9, 0xe4b24d, 0x593832,
        ],
        (Hair::Wave, Hat::None, Cut::Vest, Mark::Watch),
    ),
    field_design(
        "mn_resident_pokefan_m_wardrobe_blond",
        false,
        [1.43, 0.99],
        [
            0xf9c9a4, 0xc1a05e, 0x326e90, 0x655143, 0xfcf0ca, 0xdfa04c, 0x473838,
        ],
        (Hair::Crop, Hat::Cap, Cut::Work, Mark::Pin),
    ),
    field_design(
        "mn_resident_pokefan_m_wardrobe_deep",
        false,
        [1.36, 1.10],
        [
            0x774231, 0x302433, 0x365d84, 0x3b4164, 0xb7d9d0, 0xebc267, 0x3d2e39,
        ],
        (Hair::Hawk, Hat::None, Cut::Track, Mark::Sport),
    ),
    field_design(
        "mn_resident_pokefan_f_wardrobe_teal",
        true,
        [1.36, 1.04],
        [
            0x9b6045, 0x583a28, 0x277f78, 0x4b4860, 0xd8ead6, 0xd79b4c, 0x452d35,
        ],
        (Hair::Braids, Hat::Band, Cut::Tunic, Mark::Bag),
    ),
    field_design(
        "mn_resident_pokefan_f_wardrobe_gold",
        true,
        [1.38, 0.96],
        [
            0xe6ac73, 0x845538, 0xbd8b46, 0x48566b, 0xfff0c6, 0xdc7955, 0x523638,
        ],
        (Hair::Pony, Hat::Cap, Cut::Jacket, Mark::Pack),
    ),
    field_design(
        "mn_resident_pokefan_f_wardrobe_silver",
        true,
        [1.32, 1.01],
        [
            0xd5ab8d, 0xb8b2a8, 0x507273, 0x4d484d, 0xf4e4c0, 0xba8f57, 0x4a3735,
        ],
        (Hair::Bob, Hat::None, Cut::Dress, Mark::Spectacles),
    ),
    field_design(
        "mn_resident_lass_wardrobe_gold",
        true,
        [1.11, 0.91],
        [
            0xf7cda6, 0xb5934c, 0x4994b5, 0x65543f, 0xffedcc, 0xec9f47, 0x513b35,
        ],
        (Hair::Bob, Hat::Band, Cut::Jacket, Mark::Satchel),
    ),
    field_design(
        "mn_resident_lass_wardrobe_copper",
        true,
        [1.14, 0.94],
        [
            0xe7ad78, 0xad5036, 0xc85a48, 0x466380, 0xfee5af, 0xf6b75a, 0x563634,
        ],
        (Hair::Pony, Hat::Cap, Cut::Shorts, Mark::Pack),
    ),
    field_design(
        "mn_resident_lass_wardrobe_deep",
        true,
        [1.15, 0.95],
        [
            0x85503a, 0x3a2736, 0x578d62, 0x4c545b, 0xdfe6a7, 0xe4ab55, 0x442e36,
        ],
        (Hair::Braids, Hat::None, Cut::Skirt, Mark::Bow),
    ),
    field_design(
        "mn_resident_lass_wardrobe_plum",
        true,
        [1.12, 0.98],
        [
            0xa46546, 0x5a3c2c, 0x926393, 0x4e5e74, 0xe7d5be, 0xefad5d, 0x503438,
        ],
        (Hair::Puffs, Hat::None, Cut::Dress, Mark::Pin),
    ),
    field_design(
        "mn_resident_youngster_wardrobe_deep",
        false,
        [1.11, 0.98],
        [
            0x85503a, 0x3a2736, 0x578d62, 0x4c545b, 0xdfe6a7, 0xe4ab55, 0x442e36,
        ],
        (Hair::Crop, Hat::None, Cut::Shorts, Mark::Pack),
    ),
    field_design(
        "mn_resident_youngster_wardrobe_gold",
        false,
        [1.12, 0.94],
        [
            0xf7cda6, 0xb5934c, 0x4994b5, 0x65543f, 0xffedcc, 0xec9f47, 0x513b35,
        ],
        (Hair::Wave, Hat::Backcap, Cut::Jersey, Mark::Sport),
    ),
    field_design(
        "mn_resident_youngster_wardrobe_red",
        false,
        [1.09, 0.95],
        [
            0xe7ad78, 0xad5036, 0xc85a48, 0x466380, 0xfee5af, 0xf6b75a, 0x563634,
        ],
        (Hair::Windswept, Hat::Band, Cut::Track, Mark::Satchel),
    ),
    field_design(
        "mn_resident_youngster_wardrobe_teal",
        false,
        [1.15, 0.95],
        [
            0xbe8a60, 0x3d2b2d, 0x308a8d, 0x6e5446, 0xfeedbc, 0xdc7650, 0x46373d,
        ],
        (Hair::Shag, Hat::Bucket, Cut::Work, Mark::Pin),
    ),
    field_design(
        "mn_resident_granny_wardrobe_gray",
        true,
        [1.20, 1.06],
        [
            0x875039, 0xd5c6ac, 0x835341, 0x3a4f5c, 0xe9d7ab, 0xbe9c60, 0x49343b,
        ],
        (Hair::Fringe, Hat::None, Cut::Coat, Mark::Spectacles),
    ),
    field_design(
        "mn_resident_granny_wardrobe_warm",
        true,
        [1.27, 0.96],
        [
            0xd5ab8d, 0xb8b2a8, 0x507273, 0x4d484d, 0xf4e4c0, 0xba8f57, 0x4a3735,
        ],
        (Hair::Bob, Hat::Straw, Cut::Vest, Mark::Basket),
    ),
    field_design(
        "mn_resident_granny_wardrobe_rose",
        true,
        [1.25, 1.04],
        [
            0xca8666, 0x583337, 0x9c5268, 0x304f62, 0xecd7b5, 0xefb779, 0x43313b,
        ],
        (Hair::Bun, Hat::None, Cut::Tunic, Mark::Bag),
    ),
    field_design(
        "mn_resident_gramps_wardrobe_dark",
        false,
        [1.28, 1.06],
        [
            0x875039, 0xd5c6ac, 0x835341, 0x3a4f5c, 0xe9d7ab, 0xbe9c60, 0x49343b,
        ],
        (Hair::Crop, Hat::Alpine, Cut::Vest, Mark::Beard),
    ),
    field_design(
        "mn_resident_gramps_wardrobe_copper",
        false,
        [1.32, 0.99],
        [
            0xe6b480, 0x6b4b34, 0x9b753d, 0x4b535f, 0xfae1b2, 0xd46d3b, 0x413434,
        ],
        (Hair::Wave, Hat::None, Cut::Blazer, Mark::Spectacles),
    ),
    field_design(
        "mn_resident_gramps_wardrobe_gray",
        false,
        [1.21, 1.03],
        [
            0xd5ab8d, 0xb8b2a8, 0x507273, 0x4d484d, 0xf4e4c0, 0xba8f57, 0x4a3735,
        ],
        (Hair::Fringe, Hat::Knit, Cut::Coat, Mark::Mustache),
    ),
    field_design(
        "mn_resident_twin_wardrobe_brown",
        true,
        [1.05, 0.93],
        [
            0xbe8a60, 0x3d2b2d, 0x308a8d, 0x6e5446, 0xfeedbc, 0xdc7650, 0x46373d,
        ],
        (Hair::Pony, Hat::Band, Cut::Skirt, Mark::Bow),
    ),
    field_design(
        "mn_resident_twin_wardrobe_blond",
        true,
        [1.04, 0.95],
        [
            0xf7cda6, 0xb5934c, 0x4994b5, 0x65543f, 0xffedcc, 0xec9f47, 0x513b35,
        ],
        (Hair::Bob, Hat::None, Cut::Dress, Mark::Satchel),
    ),
    field_design(
        "mn_resident_twin_wardrobe_deep",
        true,
        [1.07, 0.94],
        [
            0x85503a, 0x3a2736, 0x578d62, 0x4c545b, 0xdfe6a7, 0xe4ab55, 0x442e36,
        ],
        (Hair::Braids, Hat::Cap, Cut::Shorts, Mark::Pack),
    ),
    field_design(
        "mn_resident_super_nerd_wardrobe_red",
        false,
        [1.34, 0.98],
        [
            0xe7ab7b, 0x9b4d2d, 0xb86939, 0x425b65, 0xf8e1b9, 0xe4b24d, 0x593832,
        ],
        (Hair::Wave, Hat::None, Cut::Vest, Mark::Spectacles),
    ),
    field_design(
        "mn_resident_super_nerd_wardrobe_deep",
        false,
        [1.32, 1.00],
        [
            0x774231, 0x302433, 0x365d84, 0x3b4164, 0xb7d9d0, 0xebc267, 0x3d2e39,
        ],
        (Hair::Crop, Hat::None, Cut::Coat, Mark::Spectacles),
    ),
    field_design(
        "mn_resident_super_nerd_wardrobe_gold",
        false,
        [1.35, 0.96],
        [
            0xf9c9a4, 0xc1a05e, 0x326e90, 0x655143, 0xfcf0ca, 0xdfa04c, 0x473838,
        ],
        (Hair::Shag, Hat::None, Cut::Jacket, Mark::Game),
    ),
    field_design(
        "mn_resident_sailor_wardrobe_deep",
        false,
        [1.41, 1.10],
        [
            0x925537, 0x332732, 0x245874, 0x354459, 0xe4ded1, 0xd66b55, 0x313040,
        ],
        (Hair::Shag, Hat::Sailor, Cut::Peacoat, Mark::Beard),
    ),
    field_design(
        "mn_resident_sailor_wardrobe_gray",
        false,
        [1.39, 1.06],
        [
            0xd5ab8d, 0xb8b2a8, 0x507273, 0x4d484d, 0xf4e4c0, 0xba8f57, 0x4a3735,
        ],
        (Hair::Fringe, Hat::Sailor, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_resident_sailor_wardrobe_copper",
        false,
        [1.43, 1.12],
        [
            0xefbd90, 0x80513b, 0x426985, 0x425260, 0xe3d2a4, 0xedb74a, 0x493a32,
        ],
        (Hair::Crop, Hat::Knit, Cut::Vest, Mark::Rescue),
    ),
    field_design(
        "mn_resident_gym_guide_wardrobe_red",
        false,
        [1.39, 1.02],
        [
            0xf5bd9c, 0x733e35, 0xa64550, 0x3d4562, 0xf6e2c4, 0xedb968, 0x592e39,
        ],
        (Hair::Wave, Hat::None, Cut::Blazer, Mark::Bow),
    ),
    field_design(
        "mn_resident_gym_guide_wardrobe_deep",
        false,
        [1.43, 1.06],
        [
            0xbb7a56, 0x322837, 0x405779, 0x343e51, 0xeddbba, 0xdca547, 0x332d3a,
        ],
        (Hair::Crop, Hat::Visor, Cut::Police, Mark::Badge),
    ),
    field_design(
        "mn_resident_gym_guide_wardrobe_blond",
        false,
        [1.42, 0.98],
        [
            0xf9c9a4, 0xc1a05e, 0x326e90, 0x655143, 0xfcf0ca, 0xdfa04c, 0x473838,
        ],
        (Hair::Fringe, Hat::None, Cut::Formal, Mark::Spectacles),
    ),
    field_design(
        "mn_resident_fisher_wardrobe_gray",
        false,
        [1.39, 1.08],
        [
            0xe0ad88, 0xb7b6a9, 0x517747, 0x514a42, 0xeacb8c, 0xcda94a, 0x503832,
        ],
        (Hair::Fringe, Hat::Knit, Cut::Vest, Mark::Tackle),
    ),
    field_design(
        "mn_resident_fisher_wardrobe_deep",
        false,
        [1.36, 1.03],
        [
            0x895136, 0x382735, 0x2e787b, 0x3b4956, 0xd4e9cd, 0xdba74d, 0x3f343a,
        ],
        (Hair::Shag, Hat::Backcap, Cut::Work, Mark::Tackle),
    ),
    field_design(
        "mn_resident_fisher_wardrobe_copper",
        false,
        [1.43, 1.09],
        [
            0x8c5036, 0x45342b, 0xc87c3e, 0x42515f, 0xf8d579, 0xdda744, 0x46352c,
        ],
        (Hair::Wave, Hat::Visor, Cut::Peacoat, Mark::Tackle),
    ),
    field_design(
        "mn_resident_fishing_guru_wardrobe_gray",
        false,
        [1.38, 1.10],
        [
            0xe0ad88, 0xb7b6a9, 0x517747, 0x514a42, 0xeacb8c, 0xcda94a, 0x503832,
        ],
        (Hair::Crop, Hat::Alpine, Cut::Vest, Mark::Beard),
    ),
    field_design(
        "mn_resident_fishing_guru_wardrobe_deep",
        false,
        [1.39, 1.04],
        [
            0x875039, 0xd5c6ac, 0x835341, 0x3a4f5c, 0xe9d7ab, 0xbe9c60, 0x49343b,
        ],
        (Hair::Wave, Hat::Knit, Cut::Peacoat, Mark::Tackle),
    ),
    field_design(
        "mn_resident_cooltrainer_m_wardrobe_gold",
        false,
        [1.40, 0.98],
        [
            0xe6ac73, 0x845538, 0xbd8b46, 0x48566b, 0xfff0c6, 0xdc7955, 0x523638,
        ],
        (Hair::Wave, Hat::None, Cut::Track, Mark::Sport),
    ),
    field_design(
        "mn_resident_cooltrainer_m_wardrobe_deep",
        false,
        [1.43, 1.03],
        [
            0x774231, 0x302433, 0x365d84, 0x3b4164, 0xb7d9d0, 0xebc267, 0x3d2e39,
        ],
        (Hair::Hawk, Hat::Band, Cut::Jacket, Mark::Pack),
    ),
    field_design(
        "mn_resident_cooltrainer_f_wardrobe_red",
        true,
        [1.39, 0.95],
        [
            0xf5bd9c, 0x733e35, 0xa64550, 0x3d4562, 0xf6e2c4, 0xedb968, 0x592e39,
        ],
        (Hair::Pony, Hat::Band, Cut::Track, Mark::Sport),
    ),
    field_design(
        "mn_resident_cooltrainer_f_wardrobe_deep",
        true,
        [1.41, 0.96],
        [
            0x9b6045, 0x583a28, 0x277f78, 0x4b4860, 0xd8ead6, 0xd79b4c, 0x452d35,
        ],
        (Hair::Braids, Hat::None, Cut::Vest, Mark::Satchel),
    ),
    field_design(
        "mn_resident_beauty_wardrobe_gold",
        true,
        [1.39, 0.95],
        [
            0xf9c9a4, 0xc1a05e, 0x326e90, 0x655143, 0xfcf0ca, 0xdfa04c, 0x473838,
        ],
        (Hair::Wave, Hat::None, Cut::Dress, Mark::Bag),
    ),
    field_design(
        "mn_resident_beauty_wardrobe_deep",
        true,
        [1.42, 0.98],
        [
            0x7c4738, 0x39262e, 0x815778, 0x43475e, 0xf2dcba, 0xb6b86a, 0x3b2e39,
        ],
        (Hair::Puffs, Hat::Band, Cut::Tunic, Mark::Earrings),
    ),
    field_design(
        "mn_local_daytripper_wardrobe_gold",
        true,
        [1.36, 0.99],
        [
            0xe6ac73, 0x845538, 0xbd8b46, 0x48566b, 0xfff0c6, 0xdc7955, 0x523638,
        ],
        (Hair::Bob, Hat::Bucket, Cut::Vest, Mark::Bag),
    ),
    field_design(
        "mn_local_daytripper_wardrobe_deep",
        true,
        [1.38, 1.02],
        [
            0x9b6045, 0x583a28, 0x277f78, 0x4b4860, 0xd8ead6, 0xd79b4c, 0x452d35,
        ],
        (Hair::Braids, Hat::None, Cut::Peacoat, Mark::Satchel),
    ),
    field_design(
        "mn_local_traveler_wardrobe_gray",
        false,
        [1.41, 1.04],
        [
            0xd5ab8d, 0xb8b2a8, 0x507273, 0x4d484d, 0xf4e4c0, 0xba8f57, 0x4a3735,
        ],
        (Hair::Fringe, Hat::None, Cut::Peacoat, Mark::Satchel),
    ),
    field_design(
        "mn_local_traveler_wardrobe_deep",
        false,
        [1.37, 1.04],
        [
            0x774231, 0x302433, 0x365d84, 0x3b4164, 0xb7d9d0, 0xebc267, 0x3d2e39,
        ],
        (Hair::Shag, Hat::Cap, Cut::Jacket, Mark::Pack),
    ),
    field_design(
        "mn_local_naturalist_wardrobe_senior",
        false,
        [1.36, 1.04],
        [
            0x875039, 0xd5c6ac, 0x835341, 0x3a4f5c, 0xe9d7ab, 0xbe9c60, 0x49343b,
        ],
        (Hair::Fringe, Hat::Bucket, Cut::Vest, Mark::Spectacles),
    ),
    field_design(
        "mn_local_naturalist_wardrobe_gold",
        false,
        [1.38, 0.98],
        [
            0xf9c9a4, 0xc1a05e, 0x326e90, 0x655143, 0xfcf0ca, 0xdfa04c, 0x473838,
        ],
        (Hair::Wave, Hat::None, Cut::Coat, Mark::Map),
    ),
    field_design(
        "mn_local_nature_kid_wardrobe_deep",
        true,
        [1.10, 0.94],
        [
            0x85503a, 0x3a2736, 0x578d62, 0x4c545b, 0xdfe6a7, 0xe4ab55, 0x442e36,
        ],
        (Hair::Braids, Hat::None, Cut::Jacket, Mark::Pack),
    ),
    field_design(
        "mn_local_nature_kid_wardrobe_gold",
        true,
        [1.13, 0.93],
        [
            0xf7cda6, 0xb5934c, 0x4994b5, 0x65543f, 0xffedcc, 0xec9f47, 0x513b35,
        ],
        (Hair::Bob, Hat::Band, Cut::Shorts, Mark::Pin),
    ),
    field_design(
        "mn_local_school_kid_wardrobe_red",
        true,
        [1.11, 0.94],
        [
            0xe7ad78, 0xad5036, 0xc85a48, 0x466380, 0xfee5af, 0xf6b75a, 0x563634,
        ],
        (Hair::Pony, Hat::None, Cut::Skirt, Mark::Bow),
    ),
    field_design(
        "mn_local_school_kid_wardrobe_deep",
        true,
        [1.12, 0.96],
        [
            0xa46546, 0x5a3c2c, 0x926393, 0x4e5e74, 0xe7d5be, 0xefad5d, 0x503438,
        ],
        (Hair::Puffs, Hat::Band, Cut::Tunic, Mark::Satchel),
    ),
    field_design(
        "mn_local_walker_wardrobe_gray",
        false,
        [1.39, 1.02],
        [
            0xd5ab8d, 0xb8b2a8, 0x507273, 0x4d484d, 0xf4e4c0, 0xba8f57, 0x4a3735,
        ],
        (Hair::Fringe, Hat::None, Cut::Peacoat, Mark::Pack),
    ),
    field_design(
        "mn_local_walker_wardrobe_deep",
        false,
        [1.40, 1.06],
        [
            0x925c3d, 0x3f302a, 0x3a6b46, 0x3e503e, 0xdbd1a5, 0xe1a451, 0x40332e,
        ],
        (Hair::Crop, Hat::Knit, Cut::Vest, Mark::Satchel),
    ),
    field_design(
        "mn_local_birder_wardrobe_silver",
        true,
        [1.37, 1.00],
        [
            0xe0ad88, 0xb7b6a9, 0x517747, 0x514a42, 0xeacb8c, 0xcda94a, 0x503832,
        ],
        (Hair::Bob, Hat::None, Cut::Vest, Mark::Spectacles),
    ),
    field_design(
        "mn_local_birder_wardrobe_deep",
        true,
        [1.40, 0.98],
        [
            0x784331, 0x2c2831, 0x30664c, 0x41513b, 0xdcc999, 0xdaa84c, 0x42322e,
        ],
        (Hair::Braids, Hat::Backcap, Cut::Jacket, Mark::Pin),
    ),
    field_design(
        "mn_local_runner_wardrobe_deep",
        false,
        [1.11, 0.96],
        [
            0x85503a, 0x3a2736, 0x578d62, 0x4c545b, 0xdfe6a7, 0xe4ab55, 0x442e36,
        ],
        (Hair::Crop, Hat::Backcap, Cut::Track, Mark::Sport),
    ),
    field_design(
        "mn_local_runner_wardrobe_gold",
        false,
        [1.10, 0.93],
        [
            0xf7cda6, 0xb5934c, 0x4994b5, 0x65543f, 0xffedcc, 0xec9f47, 0x513b35,
        ],
        (Hair::Wave, Hat::Band, Cut::Shorts, Mark::Pin),
    ),
    field_design(
        "mn_local_millwright_wardrobe_gray",
        false,
        [1.46, 1.10],
        [
            0xa46c4e, 0x42443d, 0x687d88, 0x304c5d, 0xdce8dd, 0xefb25c, 0x363238,
        ],
        (Hair::Fringe, Hat::Hardhat, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_local_millwright_wardrobe_bright",
        false,
        [1.40, 1.05],
        [
            0x8c5036, 0x45342b, 0xc87c3e, 0x42515f, 0xf8d579, 0xdda744, 0x46352c,
        ],
        (Hair::Shag, Hat::Hardhat, Cut::Vest, Mark::Badge),
    ),
    field_design(
        "mn_local_camper_wardrobe_gold",
        false,
        [1.09, 0.93],
        [
            0xf7cda6, 0xb5934c, 0x4994b5, 0x65543f, 0xffedcc, 0xec9f47, 0x513b35,
        ],
        (Hair::Wave, Hat::Cap, Cut::Shorts, Mark::Pack),
    ),
    field_design(
        "mn_local_camper_wardrobe_deep",
        false,
        [1.12, 0.96],
        [
            0x85503a, 0x3a2736, 0x578d62, 0x4c545b, 0xdfe6a7, 0xe4ab55, 0x442e36,
        ],
        (Hair::Crop, Hat::Hood, Cut::Jacket, Mark::Pack),
    ),
    field_design(
        "mn_local_spectator_wardrobe_gold",
        false,
        [1.37, 1.01],
        [
            0xe6ac73, 0x845538, 0xbd8b46, 0x48566b, 0xfff0c6, 0xdc7955, 0x523638,
        ],
        (Hair::Wave, Hat::Cap, Cut::Jersey, Mark::Sport),
    ),
    field_design(
        "mn_local_spectator_wardrobe_deep",
        false,
        [1.40, 1.07],
        [
            0x7c4738, 0x39262e, 0x815778, 0x43475e, 0xf2dcba, 0xb6b86a, 0x3b2e39,
        ],
        (Hair::Crop, Hat::None, Cut::Track, Mark::Pin),
    ),
    field_design(
        "mn_local_apprentice_wardrobe_copper",
        false,
        [1.14, 0.98],
        [
            0xe7ad78, 0xad5036, 0xc85a48, 0x466380, 0xfee5af, 0xf6b75a, 0x563634,
        ],
        (Hair::Shag, Hat::Cap, Cut::Work, Mark::Pin),
    ),
    field_design(
        "mn_local_apprentice_wardrobe_gold",
        false,
        [1.12, 0.94],
        [
            0xf7cda6, 0xb5934c, 0x4994b5, 0x65543f, 0xffedcc, 0xec9f47, 0x513b35,
        ],
        (Hair::Wave, Hat::None, Cut::Vest, Mark::Satchel),
    ),
    field_design(
        "mn_local_lakeside_wardrobe_gray",
        false,
        [1.39, 1.07],
        [
            0xd5ab8d, 0xb8b2a8, 0x507273, 0x4d484d, 0xf4e4c0, 0xba8f57, 0x4a3735,
        ],
        (Hair::Fringe, Hat::Hood, Cut::Peacoat, Mark::Scarf),
    ),
    field_design(
        "mn_local_lakeside_wardrobe_deep",
        false,
        [1.36, 1.05],
        [
            0xbb7a56, 0x322837, 0x405779, 0x343e51, 0xeddbba, 0xdca547, 0x332d3a,
        ],
        (Hair::Crop, Hat::Knit, Cut::Vest, Mark::Scarf),
    ),
    field_design(
        "mn_local_archivist_wardrobe_copper",
        true,
        [1.39, 0.98],
        [
            0xca8666, 0x583337, 0x9c5268, 0x304f62, 0xecd7b5, 0xefb779, 0x43313b,
        ],
        (Hair::Bob, Hat::None, Cut::Blazer, Mark::Spectacles),
    ),
    field_design(
        "mn_local_archivist_wardrobe_deep",
        true,
        [1.40, 1.01],
        [
            0x774231, 0x302433, 0x365d84, 0x3b4164, 0xb7d9d0, 0xebc267, 0x3d2e39,
        ],
        (Hair::Bun, Hat::None, Cut::Coat, Mark::Spectacles),
    ),
    field_design(
        "mn_local_fairgoer_wardrobe_deep",
        true,
        [1.38, 1.04],
        [
            0x7c4738, 0x39262e, 0x815778, 0x43475e, 0xf2dcba, 0xb6b86a, 0x3b2e39,
        ],
        (Hair::Puffs, Hat::Bucket, Cut::Dress, Mark::Bag),
    ),
    field_design(
        "mn_local_fairgoer_wardrobe_gold",
        true,
        [1.36, 0.97],
        [
            0xf9c9a4, 0xc1a05e, 0x326e90, 0x655143, 0xfcf0ca, 0xdfa04c, 0x473838,
        ],
        (Hair::Bob, Hat::Band, Cut::Jacket, Mark::Bow),
    ),
    field_design(
        "mn_local_angler_wardrobe_gray",
        false,
        [1.42, 1.07],
        [
            0xd5ab8d, 0xb8b2a8, 0x507273, 0x4d484d, 0xf4e4c0, 0xba8f57, 0x4a3735,
        ],
        (Hair::Fringe, Hat::Knit, Cut::Peacoat, Mark::Tackle),
    ),
    field_design(
        "mn_local_angler_wardrobe_copper",
        false,
        [1.39, 1.04],
        [
            0x8c5036, 0x45342b, 0xc87c3e, 0x42515f, 0xf8d579, 0xdda744, 0x46352c,
        ],
        (Hair::Wave, Hat::Backcap, Cut::Jacket, Mark::Tackle),
    ),
    field_design(
        "mn_local_reader_wardrobe_gray",
        true,
        [1.37, 1.01],
        [
            0xd5ab8d, 0xb8b2a8, 0x507273, 0x4d484d, 0xf4e4c0, 0xba8f57, 0x4a3735,
        ],
        (Hair::Bob, Hat::None, Cut::Coat, Mark::Spectacles),
    ),
    field_design(
        "mn_local_reader_wardrobe_deep",
        true,
        [1.39, 0.97],
        [
            0x774231, 0x302433, 0x365d84, 0x3b4164, 0xb7d9d0, 0xebc267, 0x3d2e39,
        ],
        (Hair::Braids, Hat::None, Cut::Vest, Mark::Satchel),
    ),
    field_design(
        "mn_local_artisan_wardrobe_deep",
        false,
        [1.43, 1.10],
        [
            0xa46c4e, 0x42443d, 0x687d88, 0x304c5d, 0xdce8dd, 0xefb25c, 0x363238,
        ],
        (Hair::Crop, Hat::Band, Cut::Work, Mark::Pin),
    ),
    field_design(
        "mn_local_artisan_wardrobe_gold",
        false,
        [1.38, 1.04],
        [
            0xe6b480, 0x6b4b34, 0x9b753d, 0x4b535f, 0xfae1b2, 0xd46d3b, 0x413434,
        ],
        (Hair::Shag, Hat::Cap, Cut::Vest, Mark::Badge),
    ),
    field_design(
        "mn_local_outfitter_wardrobe_gray",
        false,
        [1.40, 1.07],
        [
            0xe0ad88, 0xb7b6a9, 0x517747, 0x514a42, 0xeacb8c, 0xcda94a, 0x503832,
        ],
        (Hair::Fringe, Hat::Alpine, Cut::Vest, Mark::Pack),
    ),
    field_design(
        "mn_local_outfitter_wardrobe_deep",
        false,
        [1.43, 1.08],
        [
            0x784331, 0x2c2831, 0x30664c, 0x41513b, 0xdcc999, 0xdaa84c, 0x42322e,
        ],
        (Hair::Crop, Hat::Backcap, Cut::Work, Mark::Satchel),
    ),
    field_design(
        "mn_local_ribbon_wardrobe_blond",
        true,
        [1.11, 0.94],
        [
            0xf7cda6, 0xb5934c, 0x4994b5, 0x65543f, 0xffedcc, 0xec9f47, 0x513b35,
        ],
        (Hair::Bob, Hat::Band, Cut::Dress, Mark::Bow),
    ),
    field_design(
        "mn_local_ribbon_wardrobe_deep",
        true,
        [1.13, 0.96],
        [
            0x85503a, 0x3a2736, 0x578d62, 0x4c545b, 0xdfe6a7, 0xe4ab55, 0x442e36,
        ],
        (Hair::Braids, Hat::None, Cut::Skirt, Mark::Pin),
    ),
    field_design(
        "mn_local_deckhand_wardrobe_gray",
        false,
        [1.45, 1.10],
        [
            0x925537, 0x332732, 0x245874, 0x354459, 0xe4ded1, 0xd66b55, 0x313040,
        ],
        (Hair::Fringe, Hat::Sailor, Cut::Peacoat, Mark::Rescue),
    ),
    field_design(
        "mn_local_deckhand_wardrobe_copper",
        false,
        [1.40, 1.05],
        [
            0xefbd90, 0x80513b, 0x426985, 0x425260, 0xe3d2a4, 0xedb74a, 0x493a32,
        ],
        (Hair::Crop, Hat::Knit, Cut::Vest, Mark::Badge),
    ),
    field_design(
        "mn_local_baker_wardrobe_gray",
        true,
        [1.36, 1.02],
        [
            0x875039, 0xd5c6ac, 0x835341, 0x3a4f5c, 0xe9d7ab, 0xbe9c60, 0x49343b,
        ],
        (Hair::Bun, Hat::None, Cut::Work, Mark::Basket),
    ),
    field_design(
        "mn_local_baker_wardrobe_gold",
        true,
        [1.37, 1.00],
        [
            0xe6b480, 0x6b4b34, 0x9b753d, 0x4b535f, 0xfae1b2, 0xd46d3b, 0x413434,
        ],
        (Hair::Pony, Hat::Band, Cut::Dress, Mark::Pin),
    ),
    field_design(
        "mn_local_guide_wardrobe_gold",
        true,
        [1.37, 0.98],
        [
            0xc38a60, 0x6e4a34, 0x698956, 0x4b5a47, 0xe9c892, 0xc39344, 0x41362e,
        ],
        (Hair::Pony, Hat::Visor, Cut::Vest, Mark::Map),
    ),
    field_design(
        "mn_local_guide_wardrobe_deep",
        true,
        [1.39, 1.02],
        [
            0x784331, 0x2c2831, 0x30664c, 0x41513b, 0xdcc999, 0xdaa84c, 0x42322e,
        ],
        (Hair::Braids, Hat::None, Cut::Jacket, Mark::Map),
    ),
    field_design(
        "mn_local_gardener_wardrobe_gold",
        true,
        [1.37, 0.98],
        [
            0xb98158, 0x3c3028, 0x567957, 0x514a37, 0xe5d3a1, 0xc7b65a, 0x493b32,
        ],
        (Hair::Bob, Hat::Straw, Cut::Vest, Mark::Basket),
    ),
    field_design(
        "mn_local_gardener_wardrobe_silver",
        true,
        [1.34, 1.01],
        [
            0xe0ad88, 0xb7b6a9, 0x517747, 0x514a42, 0xeacb8c, 0xcda94a, 0x503832,
        ],
        (Hair::Bun, Hat::None, Cut::Work, Mark::Pin),
    ),
    field_design(
        "mn_local_painter_wardrobe_red",
        true,
        [1.37, 0.99],
        [
            0xf5bd9c, 0x733e35, 0xa64550, 0x3d4562, 0xf6e2c4, 0xedb968, 0x592e39,
        ],
        (Hair::Pony, Hat::Band, Cut::Work, Mark::Bag),
    ),
    field_design(
        "mn_local_painter_wardrobe_deep",
        true,
        [1.40, 1.01],
        [
            0x7c4738, 0x39262e, 0x815778, 0x43475e, 0xf2dcba, 0xb6b86a, 0x3b2e39,
        ],
        (Hair::Puffs, Hat::None, Cut::Jacket, Mark::Pin),
    ),
    field_design(
        "mn_local_spelunker_wardrobe_gray",
        false,
        [1.42, 1.04],
        [
            0xa46c4e, 0x42443d, 0x687d88, 0x304c5d, 0xdce8dd, 0xefb25c, 0x363238,
        ],
        (Hair::Fringe, Hat::Hardhat, Cut::Jacket, Mark::Lamp),
    ),
    field_design(
        "mn_local_spelunker_wardrobe_deep",
        false,
        [1.38, 1.04],
        [
            0x8c5036, 0x45342b, 0xc87c3e, 0x42515f, 0xf8d579, 0xdda744, 0x46352c,
        ],
        (Hair::Crop, Hat::Hardhat, Cut::Work, Mark::Map),
    ),
    field_design(
        "mn_local_fly_fisher_wardrobe_gray",
        false,
        [1.43, 1.07],
        [
            0xd2a17d, 0xbfc1bb, 0x708777, 0x42576a, 0xe7ddb5, 0xb97840, 0x493835,
        ],
        (Hair::Wave, Hat::Backcap, Cut::Work, Mark::Tackle),
    ),
    field_design(
        "mn_local_fly_fisher_wardrobe_deep",
        false,
        [1.39, 1.04],
        [
            0x895136, 0x382735, 0x2e787b, 0x3b4956, 0xd4e9cd, 0xdba74d, 0x3f343a,
        ],
        (Hair::Crop, Hat::None, Cut::Work, Mark::Tackle),
    ),
    field_design(
        "mn_local_seed_saver_wardrobe_gold",
        true,
        [1.35, 1.02],
        [
            0xe6ac73, 0x845538, 0xbd8b46, 0x48566b, 0xfff0c6, 0xdc7955, 0x523638,
        ],
        (Hair::Bob, Hat::Straw, Cut::Vest, Mark::Basket),
    ),
    field_design(
        "mn_local_seed_saver_wardrobe_deep",
        true,
        [1.36, 0.98],
        [
            0x925c3d, 0x3f302a, 0x3a6b46, 0x3e503e, 0xdbd1a5, 0xe1a451, 0x40332e,
        ],
        (Hair::Braids, Hat::Band, Cut::Work, Mark::Basket),
    ),
    field_design(
        "mn_local_garden_elder_wardrobe_gray",
        true,
        [1.25, 1.07],
        [
            0x875039, 0xd5c6ac, 0x835341, 0x3a4f5c, 0xe9d7ab, 0xbe9c60, 0x49343b,
        ],
        (Hair::Bun, Hat::Straw, Cut::Coat, Mark::Basket),
    ),
    field_design(
        "mn_local_garden_elder_wardrobe_light",
        true,
        [1.27, 0.96],
        [
            0xd5ab8d, 0xb8b2a8, 0x507273, 0x4d484d, 0xf4e4c0, 0xba8f57, 0x4a3735,
        ],
        (Hair::Bob, Hat::None, Cut::Vest, Mark::Spectacles),
    ),
    field_design(
        "mn_local_shipwright_wardrobe_gray",
        false,
        [1.44, 1.09],
        [
            0xb78c6d, 0xaca69c, 0x648991, 0x38515f, 0xf1d5a9, 0xd39150, 0x413538,
        ],
        (Hair::Wave, Hat::Band, Cut::Vest, Mark::Beard),
    ),
    field_design(
        "mn_local_shipwright_wardrobe_deep",
        false,
        [1.40, 1.10],
        [
            0x8c5036, 0x45342b, 0xc87c3e, 0x42515f, 0xf8d579, 0xdda744, 0x46352c,
        ],
        (Hair::Crop, Hat::Band, Cut::Vest, Mark::Mustache),
    ),
    field_design(
        "mn_local_porter_wardrobe_deep",
        false,
        [1.44, 1.08],
        [
            0xbb7a56, 0x322837, 0x405779, 0x343e51, 0xeddbba, 0xdca547, 0x332d3a,
        ],
        (Hair::Crop, Hat::Cap, Cut::Peacoat, Mark::Badge),
    ),
    field_design(
        "mn_local_porter_wardrobe_gold",
        false,
        [1.39, 1.02],
        [
            0xf9c9a4, 0xc1a05e, 0x326e90, 0x655143, 0xfcf0ca, 0xdfa04c, 0x473838,
        ],
        (Hair::Wave, Hat::Visor, Cut::Blazer, Mark::Case),
    ),
    field_design(
        "mn_local_trail_elder_wardrobe_gray",
        false,
        [1.30, 1.04],
        [
            0xe0ad88, 0xb7b6a9, 0x517747, 0x514a42, 0xeacb8c, 0xcda94a, 0x503832,
        ],
        (Hair::Fringe, Hat::Knit, Cut::Coat, Mark::Mustache),
    ),
    field_design(
        "mn_local_trail_elder_wardrobe_deep",
        false,
        [1.31, 1.06],
        [
            0x875039, 0xd5c6ac, 0x835341, 0x3a4f5c, 0xe9d7ab, 0xbe9c60, 0x49343b,
        ],
        (Hair::Crop, Hat::Alpine, Cut::Vest, Mark::Beard),
    ),
    field_design(
        "mn_local_riverwatch_wardrobe_gray",
        false,
        [1.40, 1.07],
        [
            0xd9af8c, 0xb8b3a9, 0x42666c, 0x4b4f58, 0xe5d9b1, 0xcc985c, 0x43343a,
        ],
        (Hair::Fringe, Hat::Alpine, Cut::Coat, Mark::Map),
    ),
    field_design(
        "mn_local_riverwatch_wardrobe_deep",
        false,
        [1.39, 1.05],
        [
            0x895136, 0x382735, 0x2e787b, 0x3b4956, 0xd4e9cd, 0xdba74d, 0x3f343a,
        ],
        (Hair::Crop, Hat::Knit, Cut::Jacket, Mark::Map),
    ),
    field_design(
        "mn_local_grandmother_wardrobe_deep",
        true,
        [1.20, 1.04],
        [
            0x875039, 0xd5c6ac, 0x835341, 0x3a4f5c, 0xe9d7ab, 0xbe9c60, 0x49343b,
        ],
        (Hair::Bun, Hat::None, Cut::Coat, Mark::Spectacles),
    ),
    field_design(
        "mn_local_grandmother_wardrobe_gold",
        true,
        [1.26, 0.98],
        [
            0xeec5a2, 0xb9afa8, 0x6b7998, 0x4b495f, 0xf4dfb8, 0xcc9665, 0x523a43,
        ],
        (Hair::Bob, Hat::None, Cut::Tunic, Mark::Basket),
    ),
    field_design(
        "mn_local_quilter_wardrobe_gray",
        true,
        [1.33, 1.04],
        [
            0xd5ab8d, 0xb8b2a8, 0x507273, 0x4d484d, 0xf4e4c0, 0xba8f57, 0x4a3735,
        ],
        (Hair::Bob, Hat::None, Cut::Tunic, Mark::Spectacles),
    ),
    field_design(
        "mn_local_quilter_wardrobe_deep",
        true,
        [1.38, 0.99],
        [
            0x7c4738, 0x39262e, 0x815778, 0x43475e, 0xf2dcba, 0xb6b86a, 0x3b2e39,
        ],
        (Hair::Braids, Hat::None, Cut::Dress, Mark::Bag),
    ),
    field_design(
        "mn_local_snack_vendor_wardrobe_gray",
        false,
        [1.41, 1.09],
        [
            0xe6b480, 0x6b4b34, 0x9b753d, 0x4b535f, 0xfae1b2, 0xd46d3b, 0x413434,
        ],
        (Hair::Fringe, Hat::Cap, Cut::Work, Mark::Badge),
    ),
    field_design(
        "mn_local_snack_vendor_wardrobe_deep",
        false,
        [1.37, 1.03],
        [
            0x78503c, 0x332c35, 0x69a2b6, 0x3d5765, 0xfaf0cf, 0xdc874b, 0x3b3038,
        ],
        (Hair::Crop, Hat::None, Cut::Vest, Mark::Pin),
    ),
    field_design(
        "mn_local_grower_wardrobe_silver",
        false,
        [1.39, 1.08],
        [
            0xe0ad88, 0xb7b6a9, 0x517747, 0x514a42, 0xeacb8c, 0xcda94a, 0x503832,
        ],
        (Hair::Fringe, Hat::Knit, Cut::Vest, Mark::Mustache),
    ),
    field_design(
        "mn_local_grower_wardrobe_deep",
        false,
        [1.43, 1.07],
        [
            0x925c3d, 0x3f302a, 0x3a6b46, 0x3e503e, 0xdbd1a5, 0xe1a451, 0x40332e,
        ],
        (Hair::Crop, Hat::Backcap, Cut::Work, Mark::Beard),
    ),
    field_design(
        "mn_duty_ranger_a_wardrobe_gray",
        false,
        [1.41, 1.08],
        [
            0xe0ad88, 0xb7b6a9, 0x517747, 0x514a42, 0xeacb8c, 0xcda94a, 0x503832,
        ],
        (Hair::Wave, Hat::Knit, Cut::Jacket, Mark::Beard),
    ),
    field_design(
        "mn_duty_ranger_a_wardrobe_deep",
        false,
        [1.44, 1.10],
        [
            0x784331, 0x2c2831, 0x30664c, 0x41513b, 0xdcc999, 0xdaa84c, 0x42322e,
        ],
        (Hair::Crop, Hat::Visor, Cut::Vest, Mark::Mustache),
    ),
    field_design(
        "mn_duty_ranger_b_wardrobe_gold",
        true,
        [1.37, 0.99],
        [
            0xc38a60, 0x6e4a34, 0x698956, 0x4b5a47, 0xe9c892, 0xc39344, 0x41362e,
        ],
        (Hair::Bob, Hat::Backcap, Cut::Vest, Mark::Badge),
    ),
    field_design(
        "mn_duty_ranger_b_wardrobe_deep",
        true,
        [1.40, 1.01],
        [
            0x784331, 0x2c2831, 0x30664c, 0x41513b, 0xdcc999, 0xdaa84c, 0x42322e,
        ],
        (Hair::Puffs, Hat::None, Cut::Jacket, Mark::Map),
    ),
    field_design(
        "mn_duty_city_a_wardrobe_deep",
        false,
        [1.46, 1.07],
        [
            0x85503a, 0x30233b, 0x345d87, 0x263953, 0x89abc6, 0xe8bd5a, 0x2f2936,
        ],
        (Hair::Crop, Hat::Visor, Cut::Police, Mark::Badge),
    ),
    field_design(
        "mn_duty_city_a_wardrobe_gold",
        false,
        [1.43, 1.03],
        [
            0xebba93, 0xb58349, 0x466f98, 0x334661, 0xdbedee, 0xddb351, 0x363749,
        ],
        (Hair::Wave, Hat::None, Cut::Police, Mark::Spectacles),
    ),
    field_design(
        "mn_duty_city_b_wardrobe_gold",
        true,
        [1.40, 0.98],
        [
            0xebba93, 0xb58349, 0x466f98, 0x334661, 0xdbedee, 0xddb351, 0x363749,
        ],
        (Hair::Bob, Hat::Cap, Cut::Police, Mark::Badge),
    ),
    field_design(
        "mn_duty_city_b_wardrobe_deep",
        true,
        [1.42, 1.03],
        [
            0x85503a, 0x30233b, 0x345d87, 0x263953, 0x89abc6, 0xe8bd5a, 0x2f2936,
        ],
        (Hair::Braids, Hat::None, Cut::Police, Mark::Badge),
    ),
    field_design(
        "mn_duty_patrol_a_wardrobe_deep",
        true,
        [1.41, 1.03],
        [
            0xb77853, 0x5b3e30, 0xab4846, 0x4d3543, 0xe2bd86, 0xbf793d, 0x40303a,
        ],
        (Hair::Braids, Hat::Alpine, Cut::Police, Mark::Radio),
    ),
    field_design(
        "mn_duty_patrol_a_wardrobe_gold",
        true,
        [1.39, 0.99],
        [
            0xf5bd9c, 0x733e35, 0xa64550, 0x3d4562, 0xf6e2c4, 0xedb968, 0x592e39,
        ],
        (Hair::Bob, Hat::Cap, Cut::Jacket, Mark::Badge),
    ),
    field_design(
        "mn_duty_patrol_b_wardrobe_gray",
        false,
        [1.45, 1.08],
        [
            0xb77853, 0x5b3e30, 0xab4846, 0x4d3543, 0xe2bd86, 0xbf793d, 0x40303a,
        ],
        (Hair::Fringe, Hat::Knit, Cut::Police, Mark::Mustache),
    ),
    field_design(
        "mn_duty_patrol_b_wardrobe_gold",
        false,
        [1.44, 1.05],
        [
            0xe6b480, 0x6b4b34, 0x9b753d, 0x4b535f, 0xfae1b2, 0xd46d3b, 0x413434,
        ],
        (Hair::Crop, Hat::Alpine, Cut::Police, Mark::Radio),
    ),
    field_design(
        "mn_duty_works_a_wardrobe_gold",
        true,
        [1.37, 1.02],
        [
            0xefbd90, 0x80513b, 0x426985, 0x425260, 0xe3d2a4, 0xedb74a, 0x493a32,
        ],
        (Hair::Pony, Hat::Hardhat, Cut::Work, Mark::Badge),
    ),
    field_design(
        "mn_duty_works_a_wardrobe_deep",
        true,
        [1.40, 1.05],
        [
            0x8c5036, 0x45342b, 0xc87c3e, 0x42515f, 0xf8d579, 0xdda744, 0x46352c,
        ],
        (Hair::Puffs, Hat::Hardhat, Cut::Vest, Mark::Radio),
    ),
    field_design(
        "mn_duty_works_b_wardrobe_deep",
        false,
        [1.45, 1.10],
        [
            0x8c5036, 0x45342b, 0xc87c3e, 0x42515f, 0xf8d579, 0xdda744, 0x46352c,
        ],
        (Hair::Shag, Hat::Hardhat, Cut::Work, Mark::Beard),
    ),
    field_design(
        "mn_duty_works_b_wardrobe_gray",
        false,
        [1.43, 1.06],
        [
            0xa46c4e, 0x42443d, 0x687d88, 0x304c5d, 0xdce8dd, 0xefb25c, 0x363238,
        ],
        (Hair::Fringe, Hat::Hardhat, Cut::Vest, Mark::Badge),
    ),
    field_design(
        "mn_duty_trail_a_wardrobe_gray",
        false,
        [1.43, 1.06],
        [
            0x895136, 0x382735, 0x2e787b, 0x3b4956, 0xd4e9cd, 0xdba74d, 0x3f343a,
        ],
        (Hair::Fringe, Hat::Knit, Cut::Coat, Mark::Mustache),
    ),
    field_design(
        "mn_duty_trail_a_wardrobe_deep",
        false,
        [1.41, 1.08],
        [
            0x784331, 0x2c2831, 0x30664c, 0x41513b, 0xdcc999, 0xdaa84c, 0x42322e,
        ],
        (Hair::Crop, Hat::Hood, Cut::Jacket, Mark::Badge),
    ),
    field_design(
        "mn_duty_trail_b_wardrobe_gold",
        true,
        [1.39, 0.98],
        [
            0xc38a60, 0x6e4a34, 0x698956, 0x4b5a47, 0xe9c892, 0xc39344, 0x41362e,
        ],
        (Hair::Bob, Hat::None, Cut::Peacoat, Mark::Badge),
    ),
    field_design(
        "mn_duty_trail_b_wardrobe_deep",
        true,
        [1.42, 1.00],
        [
            0x895136, 0x382735, 0x2e787b, 0x3b4956, 0xd4e9cd, 0xdba74d, 0x3f343a,
        ],
        (Hair::Braids, Hat::Knit, Cut::Coat, Mark::Badge),
    ),
    field_design(
        "mn_duty_lake_a_wardrobe_deep",
        true,
        [1.40, 1.01],
        [
            0x895136, 0x382735, 0x2e787b, 0x3b4956, 0xd4e9cd, 0xdba74d, 0x3f343a,
        ],
        (Hair::Puffs, Hat::Bucket, Cut::Vest, Mark::Badge),
    ),
    field_design(
        "mn_duty_lake_a_wardrobe_gold",
        true,
        [1.38, 0.99],
        [
            0xf9c9a4, 0xc1a05e, 0x326e90, 0x655143, 0xfcf0ca, 0xdfa04c, 0x473838,
        ],
        (Hair::Bob, Hat::Visor, Cut::Jacket, Mark::Rescue),
    ),
    field_design(
        "mn_duty_lake_b_wardrobe_gray",
        false,
        [1.42, 1.08],
        [
            0xa46c4e, 0x42443d, 0x687d88, 0x304c5d, 0xdce8dd, 0xefb25c, 0x363238,
        ],
        (Hair::Fringe, Hat::Knit, Cut::Vest, Mark::Beard),
    ),
    field_design(
        "mn_duty_lake_b_wardrobe_copper",
        false,
        [1.40, 1.06],
        [
            0x9b6045, 0x583a28, 0x277f78, 0x4b4860, 0xd8ead6, 0xd79b4c, 0x452d35,
        ],
        (Hair::Wave, Hat::Backcap, Cut::Work, Mark::Badge),
    ),
    field_design(
        "mn_duty_harbor_a_wardrobe_deep",
        false,
        [1.46, 1.10],
        [
            0x925537, 0x332732, 0x245874, 0x354459, 0xe4ded1, 0xd66b55, 0x313040,
        ],
        (Hair::Crop, Hat::Knit, Cut::Peacoat, Mark::Beard),
    ),
    field_design(
        "mn_duty_harbor_a_wardrobe_gold",
        false,
        [1.43, 1.05],
        [
            0xefba94, 0xaa6c43, 0x555184, 0x34334d, 0xbac7cc, 0xb84b50, 0x363641,
        ],
        (Hair::Wave, Hat::Sailor, Cut::Work, Mark::Badge),
    ),
    field_design(
        "mn_duty_harbor_b_wardrobe_gold",
        true,
        [1.40, 1.00],
        [
            0xebba93, 0xb58349, 0x466f98, 0x334661, 0xdbedee, 0xddb351, 0x363749,
        ],
        (Hair::Bob, Hat::Sailor, Cut::Peacoat, Mark::Badge),
    ),
    field_design(
        "mn_duty_harbor_b_wardrobe_deep",
        true,
        [1.42, 1.03],
        [
            0x925537, 0x332732, 0x245874, 0x354459, 0xe4ded1, 0xd66b55, 0x313040,
        ],
        (Hair::Braids, Hat::None, Cut::Work, Mark::Earrings),
    ),
    field_design(
        "mn_duty_rail_a_wardrobe_gold",
        true,
        [1.40, 0.98],
        [
            0xefba94, 0xaa6c43, 0x555184, 0x34334d, 0xbac7cc, 0xb84b50, 0x363641,
        ],
        (Hair::Bob, Hat::None, Cut::Blazer, Mark::Badge),
    ),
    field_design(
        "mn_duty_rail_a_wardrobe_deep",
        true,
        [1.41, 1.00],
        [
            0xbb7a56, 0x322837, 0x405779, 0x343e51, 0xeddbba, 0xdca547, 0x332d3a,
        ],
        (Hair::Braids, Hat::Cap, Cut::Formal, Mark::Spectacles),
    ),
    field_design(
        "mn_duty_rail_b_wardrobe_deep",
        false,
        [1.44, 1.08],
        [
            0xbb7a56, 0x322837, 0x405779, 0x343e51, 0xeddbba, 0xdca547, 0x332d3a,
        ],
        (Hair::Crop, Hat::Cap, Cut::Blazer, Mark::Badge),
    ),
    field_design(
        "mn_duty_rail_b_wardrobe_gray",
        false,
        [1.43, 1.03],
        [
            0xefba94, 0xaa6c43, 0x555184, 0x34334d, 0xbac7cc, 0xb84b50, 0x363641,
        ],
        (Hair::Fringe, Hat::Knit, Cut::Formal, Mark::Mustache),
    ),
];

pub const ADENA: Design = field_design(
    "mn_cabin_adena",
    true,
    [1.38, 0.95],
    [
        0xefaf84, 0x452519, 0x9e2847, 0x292a3a, 0x731e39, 0xbd4359, 0x563228,
    ],
    (Hair::Mane, Hat::None, Cut::Tunic, Mark::Pin),
);

pub const NEIGHBOR_LOOKS: &[Design] = &[
    // Match the cabin portrait's orange coat, mint knitwear and river boots.
    field_design(
        "mn_cabin_ryan",
        false,
        [1.38, 1.06],
        [
            0xe69663, 0x79412c, 0xc36531, 0x214653, 0x98c6b4, 0xe4bd4a, 0x364139,
        ],
        (Hair::Crop, Hat::Knit, Cut::Jacket, Mark::Pin),
    ),
    // Lakewalk, riverbank and neighborhood children.
    field_design(
        "mn_local_photo_kid",
        false,
        [1.09, 0.96],
        [
            0x995330, 0x312237, 0xea9a36, 0x29435f, 0xb5ebd2, 0x338077, 0x783740,
        ],
        (Hair::Shag, Hat::None, Cut::Shorts, Mark::Pin),
    ),
    field_design(
        "mn_local_beachcomber",
        false,
        [1.07, 0.95],
        [
            0xe69663, 0x663933, 0x1f7992, 0x283856, 0xffe8b8, 0xf47c52, 0x534038,
        ],
        (Hair::Crop, Hat::Bucket, Cut::Shorts, Mark::Pin),
    ),
    field_design(
        "mn_local_garden_kid",
        false,
        [1.09, 0.94],
        [
            0xbb7348, 0x373040, 0x418550, 0x314d65, 0xd7e884, 0xf3b535, 0x723938,
        ],
        (Hair::Shag, Hat::Backcap, Cut::Work, Mark::Pin),
    ),
    field_design(
        "mn_local_gift_kid",
        false,
        [1.05, 0.95],
        [
            0xf0ad77, 0x522a38, 0x4779af, 0x3c3252, 0xffedce, 0xe6495c, 0x913a48,
        ],
        (Hair::Wave, Hat::None, Cut::Jersey, Mark::Pin),
    ),
    field_design(
        "mn_local_juice_kid",
        false,
        [1.10, 0.96],
        [
            0x995232, 0x3b2235, 0xb14670, 0x3a395c, 0xffde94, 0x66cdb9, 0x6b3b34,
        ],
        (Hair::Crop, Hat::Visor, Cut::Shorts, Mark::Pin),
    ),
    field_design(
        "mn_local_balloon_kid",
        false,
        [1.05, 0.93],
        [
            0x81402b, 0x312337, 0xf7b240, 0x304f6e, 0xf7e7bc, 0xbf503e, 0x3d4f69,
        ],
        (Hair::Crop, Hat::Backcap, Cut::Shorts, Mark::Sash),
    ),
    // The elders' route and neighborhood activities.
    field_design(
        "mn_local_farmer",
        false,
        [1.32, 1.08],
        [
            0xffbc8b, 0xdad4ca, 0x3f734f, 0x344f6e, 0xc5db7d, 0xdc773c, 0x573737,
        ],
        (Hair::Fringe, Hat::Straw, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_local_garden_elder",
        true,
        [1.25, 1.02],
        [
            0xbc714b, 0xe3dcdb, 0x317455, 0x453663, 0xd4e77a, 0xf27f76, 0x503a3d,
        ],
        (Hair::Bun, Hat::None, Cut::Tunic, Mark::Spectacles),
    ),
    field_design(
        "mn_local_draftsman",
        false,
        [1.32, 1.01],
        [
            0xffbc8b, 0xdad4ca, 0x83454a, 0x323550, 0xeac47c, 0x4b98a8, 0x5b4034,
        ],
        (Hair::Fringe, Hat::None, Cut::Vest, Mark::Mustache),
    ),
    field_design(
        "mn_local_bird_elder",
        false,
        [1.32, 1.01],
        [
            0xffbc8b, 0xdad4ca, 0x346381, 0x334457, 0xf7d484, 0xda8137, 0x554031,
        ],
        (Hair::Fringe, Hat::Cap, Cut::Vest, Mark::Mustache),
    ),
    field_design(
        "mn_local_trail_elder",
        false,
        [1.32, 1.01],
        [
            0xffbc8b, 0xdad4ca, 0x9b503e, 0x36365b, 0xd9e2c1, 0x60ac91, 0x593740,
        ],
        (Hair::Fringe, Hat::Knit, Cut::Jacket, Mark::Beard),
    ),
    field_design(
        "mn_local_net_elder",
        false,
        [1.32, 1.01],
        [
            0xffbc8b, 0xdad4ca, 0x7f443d, 0x37344d, 0xa8dce1, 0xce9844, 0x5b4034,
        ],
        (Hair::Fringe, Hat::Bucket, Cut::Shirt, Mark::Mustache),
    ),
    field_design(
        "mn_local_mason",
        false,
        [1.32, 1.01],
        [
            0xffbc8b, 0xdad4ca, 0x7f443d, 0x37344d, 0xf0d1a5, 0xce9844, 0x5b4034,
        ],
        (Hair::Fringe, Hat::Hardhat, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_local_press_operator",
        false,
        [1.44, 0.99],
        [
            0xffbc8b, 0x605064, 0x36597a, 0x303452, 0xf1eee5, 0xb45142, 0x4e3432,
        ],
        (Hair::Crop, Hat::None, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_local_ski_guide",
        false,
        [1.39, 1.02],
        [
            0xe69663, 0x2e354a, 0x237978, 0x233551, 0xe2edd6, 0xf6b453, 0x22616d,
        ],
        (Hair::Windswept, Hat::Goggles, Cut::Peacoat, Mark::Ski),
    ),
    // River gear, patchwork and the bluff guides' helmet lamps.
    field_design(
        "mn_local_net_mender",
        false,
        [1.38, 1.06],
        [
            0xe69663, 0x79412c, 0x22647c, 0x33415a, 0xb0e0d4, 0xe68b37, 0x364139,
        ],
        (Hair::Crop, Hat::Knit, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_local_quilter",
        true,
        [1.25, 1.02],
        [
            0xbc714b, 0xe3dcdb, 0x884e82, 0x443766, 0xf4dbb7, 0x407ac1, 0x4a3543,
        ],
        (Hair::Bun, Hat::None, Cut::Dress, Mark::Spectacles),
    ),
    field_design(
        "mn_local_spelunker",
        false,
        [1.36, 1.09],
        [
            0xbc714b, 0x3a2931, 0xdc7529, 0x304369, 0xffdc85, 0x337574, 0x624038,
        ],
        (Hair::Shag, Hat::Hardhat, Cut::Jacket, Mark::Lamp),
    ),
    field_design(
        "mn_local_repairer",
        false,
        [1.40, 1.05],
        [
            0xffbc8b, 0x71402a, 0x336679, 0x273d57, 0xe9b54d, 0xab4932, 0x423036,
        ],
        (Hair::Wave, Hat::Backcap, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_local_sketcher",
        false,
        [1.37, 1.00],
        [
            0xbc714b, 0x3a3052, 0x5d4f8c, 0x2f334a, 0xffe8c5, 0xef7298, 0x5d3344,
        ],
        (Hair::Windswept, Hat::None, Cut::Vest, Mark::Pin),
    ),
    // Rochester homes, the bike path and the gym's sidewalk beat.
    field_design(
        "mn_local_night_nurse",
        true,
        [1.35, 0.96],
        [
            0xe69663, 0x673735, 0x387a8b, 0x285062, 0xf8ecd5, 0xea6973, 0x533a43,
        ],
        (Hair::Bun, Hat::None, Cut::Shirt, Mark::Badge),
    ),
    field_design(
        "mn_local_photographer",
        false,
        [1.36, 1.09],
        [
            0xbc714b, 0x3a2931, 0x386a94, 0x303b56, 0xffe0ad, 0xe7953a, 0x6a3f31,
        ],
        (Hair::Wave, Hat::Backcap, Cut::Jacket, Mark::Pin),
    ),
    field_design(
        "mn_local_rider",
        false,
        [1.25, 0.94],
        [
            0xbc714b, 0x2f313e, 0x27847f, 0x2a3553, 0xfceab7, 0xf4ac38, 0xd35a34,
        ],
        (Hair::Crop, Hat::Hardhat, Cut::Track, Mark::Spectacles),
    ),
    field_design(
        "mn_local_cyclist",
        true,
        [1.36, 0.98],
        [
            0xbc714b, 0x38293f, 0x855192, 0x2a2e52, 0xf3dccf, 0x5ed2c8, 0x5a386d,
        ],
        (Hair::Pony, Hat::Hardhat, Cut::Track, Mark::Cuffs),
    ),
    field_design(
        "mn_local_drummer",
        false,
        [1.37, 1.00],
        [
            0xbc714b, 0x3a3052, 0x373753, 0x282432, 0xe6dbaf, 0xd8494b, 0x822644,
        ],
        (Hair::Hawk, Hat::None, Cut::Jersey, Mark::Cuffs),
    ),
    // Clay, paper, yarn and brass.
    field_design(
        "mn_local_stitcher",
        true,
        [1.34, 0.98],
        [
            0xba6446, 0x412739, 0x985276, 0x362b58, 0xf4e3ac, 0x62cfbc, 0x653347,
        ],
        (Hair::Bun, Hat::Band, Cut::Tunic, Mark::Sash),
    ),
    field_design(
        "mn_local_typesetter",
        false,
        [1.12, 0.94],
        [
            0xe19463, 0x4a2944, 0x266175, 0x382948, 0xf4deae, 0xdd773b, 0x512f35,
        ],
        (Hair::Shag, Hat::None, Cut::Work, Mark::Pin),
    ),
    field_design(
        "mn_local_shift_lead",
        false,
        [1.39, 1.09],
        [
            0xcc7954, 0x4d2c31, 0x246375, 0x2d294b, 0xffcf83, 0xe75936, 0x583131,
        ],
        (Hair::Wave, Hat::Hardhat, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_local_painter",
        true,
        [1.36, 0.98],
        [
            0xb66845, 0x382036, 0x236171, 0x563e59, 0xf0dbb1, 0xe76551, 0x523038,
        ],
        (Hair::Puffs, Hat::Band, Cut::Work, Mark::Earrings),
    ),
    field_design(
        "mn_local_potter",
        true,
        [1.35, 1.05],
        [
            0xe49a6f, 0x56333e, 0xa94d38, 0x54426f, 0x8cd9da, 0xf4b061, 0x4c3951,
        ],
        (Hair::Bun, Hat::None, Cut::Work, Mark::Pin),
    ),
    field_design(
        "mn_local_printer",
        true,
        [1.38, 1.01],
        [
            0x85432f, 0x272538, 0x435478, 0x412f4c, 0xf7ebd0, 0xde5971, 0x4d3131,
        ],
        (Hair::Braids, Hat::Band, Cut::Tunic, Mark::Sash),
    ),
    field_design(
        "mn_local_artisan",
        false,
        [1.40, 1.10],
        [
            0xc17e56, 0x562937, 0x277d7f, 0x503753, 0xf4bd70, 0xe36738, 0x683a30,
        ],
        (Hair::Wave, Hat::Backcap, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_local_reader",
        true,
        [1.34, 0.97],
        [
            0xd88460, 0x4c2f55, 0x624699, 0x393452, 0xf7ddb2, 0xe9764f, 0x5e3650,
        ],
        (Hair::Bob, Hat::None, Cut::Tunic, Mark::Spectacles),
    ),
    field_design(
        "mn_local_archivist",
        false,
        [1.40, 0.98],
        [
            0xa35235, 0xc9bfbd, 0x246762, 0x33344b, 0xf6e7ce, 0xf3ae5b, 0x58382c,
        ],
        (Hair::Fringe, Hat::None, Cut::Vest, Mark::Spectacles),
    ),
    // Inns, kitchens and the market.
    field_design(
        "mn_local_innkeeper",
        false,
        [1.43, 1.07],
        [
            0xf9b486, 0x643845, 0x7c334e, 0x334663, 0xf5dcae, 0xe9a955, 0x462b42,
        ],
        (Hair::Wave, Hat::None, Cut::Formal, Mark::Bow),
    ),
    field_design(
        "mn_local_baker",
        true,
        [1.33, 1.04],
        [
            0x914535, 0x372036, 0xf9eed9, 0x597fa0, 0xec6946, 0x4e9fa3, 0x834738,
        ],
        (Hair::Bun, Hat::Band, Cut::Work, Mark::Pin),
    ),
    field_design(
        "mn_local_cook",
        false,
        [1.38, 1.09],
        [
            0xd18a5c, 0x5a302c, 0xf8efe1, 0x29534e, 0x57977c, 0xd9384a, 0x543835,
        ],
        (Hair::Crop, Hat::Band, Cut::Peacoat, Mark::Mustache),
    ),
    field_design(
        "mn_local_snack_vendor",
        false,
        [1.34, 1.02],
        [
            0xffbd83, 0x752f27, 0xd64438, 0x4f3d64, 0xf5ecaa, 0xf5ac34, 0x512639,
        ],
        (Hair::Shag, Hat::Visor, Cut::Jersey, Mark::Badge),
    ),
    field_design(
        "mn_local_orchardist",
        false,
        [1.36, 1.10],
        [
            0x9e5734, 0x3f3034, 0x508175, 0x364977, 0xf7dfbc, 0xb8393c, 0x71403b,
        ],
        (Hair::Crop, Hat::Straw, Cut::Vest, Mark::Basket),
    ),
    field_design(
        "mn_local_gardener",
        true,
        [1.32, 0.96],
        [
            0xb15f49, 0x30283e, 0x467642, 0x454563, 0xe4db93, 0xff8877, 0x7a403a,
        ],
        (Hair::Braids, Hat::Straw, Cut::Work, Mark::Pin),
    ),
    field_design(
        "mn_local_grower",
        false,
        [1.38, 1.07],
        [
            0xf3aa7a, 0x6d3930, 0x22624c, 0x634434, 0xc7d475, 0xe99e46, 0x613441,
        ],
        (Hair::Crop, Hat::Bucket, Cut::Shirt, Mark::Mustache),
    ),
    field_design(
        "mn_local_seed_saver",
        true,
        [1.34, 1.02],
        [
            0x814026, 0x382535, 0xa04661, 0x344f66, 0xeed85d, 0x6bd48f, 0x713d51,
        ],
        (Hair::Puffs, Hat::Band, Cut::Tunic, Mark::Basket),
    ),
    // Freight, tools and retail.
    field_design(
        "mn_local_courier",
        false,
        [1.34, 0.98],
        [
            0xa15635, 0x372835, 0x275eaf, 0x334061, 0xdfeeff, 0xf8c238, 0x673933,
        ],
        (Hair::Shag, Hat::Cap, Cut::Jacket, Mark::Satchel),
    ),
    field_design(
        "mn_local_porter",
        false,
        [1.41, 1.09],
        [
            0xe89b69, 0x513236, 0x463963, 0x34324c, 0xe2eaf4, 0xdfa02f, 0x352a32,
        ],
        (Hair::Wave, Hat::Visor, Cut::Peacoat, Mark::Badge),
    ),
    field_design(
        "mn_local_millwright",
        false,
        [1.40, 1.13],
        [
            0xa24d33, 0x382927, 0xc9622e, 0x295167, 0xd7ed94, 0xf4bb26, 0x5a3728,
        ],
        (Hair::Crop, Hat::Hardhat, Cut::Work, Mark::Beard),
    ),
    field_design(
        "mn_local_outfitter",
        false,
        [1.39, 1.04],
        [
            0xb4623d, 0x533229, 0x357770, 0x4d3937, 0xf4dc97, 0xf47137, 0x553231,
        ],
        (Hair::Wave, Hat::Cap, Cut::Vest, Mark::Pack),
    ),
    field_design(
        "mn_local_pharmacist",
        false,
        [1.37, 0.96],
        [
            0x81472f, 0x24233a, 0xf7f5de, 0x344452, 0x56ad9b, 0x7cbcd8, 0x424056,
        ],
        (Hair::Crop, Hat::None, Cut::Coat, Mark::Spectacles),
    ),
    field_design(
        "mn_local_ball_clerk",
        false,
        [1.36, 1.04],
        [
            0xf6bd87, 0x58353a, 0xe05142, 0x293c62, 0xfff1e4, 0x35bbdb, 0x50404b,
        ],
        (Hair::Shag, Hat::Cap, Cut::Jersey, Mark::Pin),
    ),
    field_design(
        "mn_local_tm_clerk",
        false,
        [1.36, 0.98],
        [
            0xbe7951, 0x34324b, 0x6043a3, 0x373458, 0xa8edef, 0xeff08b, 0x46333f,
        ],
        (Hair::Hawk, Hat::None, Cut::Track, Mark::Spark),
    ),
    field_design(
        "mn_local_dispatcher",
        false,
        [1.38, 1.06],
        [
            0xe69663, 0x79412c, 0xc36531, 0x214653, 0x98c6b4, 0xe4bd4a, 0x364139,
        ],
        (Hair::Crop, Hat::Knit, Cut::Work, Mark::Radio),
    ),
    // Harbor, Boundary Waters and the riverbanks.
    field_design(
        "mn_local_lake_fisher",
        false,
        [1.39, 1.03],
        [
            0xf9ba8e, 0x893b32, 0xc05a26, 0x204751, 0xffde84, 0x62d5cf, 0x503340,
        ],
        (Hair::Windswept, Hat::Bucket, Cut::Vest, Mark::Tackle),
    ),
    field_design(
        "mn_local_angler",
        false,
        [1.38, 1.09],
        [
            0x97482f, 0x3e2734, 0x7d532d, 0x294753, 0x869d54, 0xf9ad45, 0x35434f,
        ],
        (Hair::Crop, Hat::Bucket, Cut::Vest, Mark::Tackle),
    ),
    field_design(
        "mn_local_fly_fisher",
        false,
        [1.39, 1.03],
        [
            0xf9ba8e, 0x893b32, 0x1e7784, 0x4f5032, 0xfce8ac, 0xf96438, 0x593031,
        ],
        (Hair::Windswept, Hat::Backcap, Cut::Work, Mark::Tackle),
    ),
    field_design(
        "mn_local_keeper",
        false,
        [1.41, 1.11],
        [
            0xcd8866, 0xcccad4, 0x1b476a, 0x30405a, 0xf1dfb7, 0xe9b238, 0x3c3449,
        ],
        (Hair::Fringe, Hat::Knit, Cut::Peacoat, Mark::Beard),
    ),
    field_design(
        "mn_local_shipwright",
        false,
        [1.41, 1.10],
        [
            0xbc7044, 0x733737, 0x945038, 0x374863, 0xd8ebd5, 0xf4a242, 0x563748,
        ],
        (Hair::Wave, Hat::Band, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_local_deckhand",
        false,
        [1.38, 1.04],
        [
            0x8b422d, 0x29202d, 0xc84534, 0x263954, 0xeeeda1, 0x65c8d6, 0x2b3041,
        ],
        (Hair::Shag, Hat::Knit, Cut::Jersey, Mark::Rescue),
    ),
    field_design(
        "mn_local_canoeist",
        false,
        [1.38, 1.03],
        [
            0xffbc8a, 0x744230, 0xf37124, 0x36465f, 0x713f36, 0x469ead, 0x553748,
        ],
        (Hair::Crop, Hat::Backcap, Cut::Vest, Mark::Rescue),
    ),
    field_design(
        "mn_local_riverwatch",
        false,
        [1.36, 1.02],
        [
            0xa05a36, 0x382437, 0x294759, 0x324769, 0xe4d1a1, 0xf48739, 0x614138,
        ],
        (Hair::Shag, Hat::None, Cut::Peacoat, Mark::Scarf),
    ),
    field_design(
        "mn_local_lakeside",
        false,
        [1.38, 1.06],
        [
            0xe69663, 0x79412c, 0xc36531, 0x214653, 0x98c6b4, 0xe4bd4a, 0x364139,
        ],
        (Hair::Crop, Hat::Knit, Cut::Work, Mark::Scarf),
    ),
    // Field notes and outdoor classes.
    field_design(
        "mn_local_geologist",
        true,
        [1.37, 1.04],
        [
            0x995131, 0x2f2137, 0xcc682e, 0x43384f, 0xf7d381, 0x48b8c4, 0x573232,
        ],
        (Hair::Bob, Hat::Hardhat, Cut::Jacket, Mark::Lamp),
    ),
    field_design(
        "mn_local_botanist",
        true,
        [1.40, 0.97],
        [
            0xeea974, 0x6d3640, 0xe9e5cc, 0x36495a, 0x58a955, 0xa43262, 0x733a39,
        ],
        (Hair::Pony, Hat::None, Cut::Coat, Mark::Pin),
    ),
    field_design(
        "mn_local_surveyor",
        true,
        [1.38, 0.98],
        [
            0xae6144, 0x492939, 0x246581, 0x353b59, 0xd7f3f4, 0xecb245, 0x472944,
        ],
        (Hair::Bob, Hat::Cap, Cut::Jacket, Mark::Radio),
    ),
    field_design(
        "mn_local_birder",
        true,
        [1.36, 1.02],
        [
            0x86452f, 0x2b2240, 0x6a543c, 0x2e5054, 0x87ad72, 0xf1b548, 0x4c3433,
        ],
        (Hair::Pony, Hat::Bucket, Cut::Vest, Mark::Spectacles),
    ),
    field_design(
        "mn_local_naturalist",
        false,
        [1.32, 0.96],
        [
            0xe9996b, 0x7c4143, 0x659552, 0x504459, 0xe5c069, 0x346e93, 0x6c3735,
        ],
        (Hair::Shag, Hat::None, Cut::Jacket, Mark::Spectacles),
    ),
    field_design(
        "mn_local_guide",
        true,
        [1.35, 1.02],
        [
            0xd67854, 0x493335, 0x117478, 0x2e4261, 0xf7e8d6, 0xec8443, 0x623e30,
        ],
        (Hair::Bob, Hat::Backcap, Cut::Jacket, Mark::Map),
    ),
    field_design(
        "mn_local_skier",
        true,
        [1.37, 1.01],
        [
            0xa95535, 0x392238, 0xc43865, 0x3c376b, 0x8eeae1, 0xfbd23e, 0x37334a,
        ],
        (Hair::Pony, Hat::Goggles, Cut::Track, Mark::Ski),
    ),
    field_design(
        "mn_local_winter_hiker",
        true,
        [1.37, 1.04],
        [
            0xf6b278, 0x844231, 0x4265ab, 0x343059, 0xb7edf5, 0xf97143, 0x68423a,
        ],
        (Hair::Braids, Hat::Knit, Cut::Peacoat, Mark::Mittens),
    ),
    field_design(
        "mn_local_walker",
        false,
        [1.38, 1.06],
        [
            0xa05b3a, 0x413339, 0x4677ab, 0x313852, 0xf9cf9c, 0x95c44a, 0x683934,
        ],
        (Hair::Fringe, Hat::None, Cut::Jacket, Mark::Pack),
    ),
    field_design(
        "mn_local_traveler",
        false,
        [1.37, 1.02],
        [
            0xffba83, 0x553036, 0x944852, 0x37475d, 0xf2d690, 0x4f9d9e, 0x5b3946,
        ],
        (Hair::Wave, Hat::None, Cut::Shirt, Mark::Satchel),
    ),
    field_design(
        "mn_local_daytripper",
        true,
        [1.35, 0.97],
        [
            0xa25841, 0x252138, 0xa04568, 0x423c72, 0xfff3ca, 0x6aceba, 0x67394e,
        ],
        (Hair::Puffs, Hat::None, Cut::Blazer, Mark::Bag),
    ),
    // Fair visitors, students and apprentices.
    field_design(
        "mn_local_spectator",
        false,
        [1.39, 1.09],
        [
            0xbd764c, 0x523130, 0x733754, 0x38466c, 0xfbe8c3, 0xf1bc34, 0x563737,
        ],
        (Hair::Crop, Hat::Backcap, Cut::Jersey, Mark::Whistle),
    ),
    field_design(
        "mn_local_fairgoer",
        true,
        [1.35, 1.05],
        [
            0xefab7e, 0x984534, 0x197a93, 0x2d4e66, 0xffe896, 0xff8463, 0x692c3c,
        ],
        (Hair::Bun, Hat::Band, Cut::Dress, Mark::Bow),
    ),
    field_design(
        "mn_local_grandmother",
        true,
        [1.26, 1.01],
        [
            0xe99d62, 0xbab1cc, 0x307e6e, 0x4a4959, 0xf8edc6, 0xe78459, 0x5b3946,
        ],
        (Hair::Bob, Hat::None, Cut::Tunic, Mark::Spectacles),
    ),
    field_design(
        "mn_local_school_kid",
        true,
        [1.10, 0.94],
        [
            0x86442b, 0x36253a, 0x367c82, 0x474475, 0xf8d9b2, 0xf66c64, 0x74344b,
        ],
        (Hair::Bob, Hat::None, Cut::Skirt, Mark::Bow),
    ),
    field_design(
        "mn_local_camper",
        false,
        [1.09, 0.97],
        [
            0xd68954, 0x5b2c26, 0x586e39, 0x634c42, 0xf9d889, 0xee782c, 0x5c3433,
        ],
        (Hair::Shag, Hat::Bucket, Cut::Shorts, Mark::Pack),
    ),
    field_design(
        "mn_local_nature_kid",
        true,
        [1.10, 0.95],
        [
            0xf6ab6b, 0x7b3c2d, 0x2d9085, 0x35416e, 0xd9ea92, 0xfa9447, 0x623643,
        ],
        (Hair::Pony, Hat::Cap, Cut::Jacket, Mark::Pack),
    ),
    field_design(
        "mn_local_apprentice",
        false,
        [1.12, 0.97],
        [
            0x91492f, 0x241b2f, 0x395ea0, 0x33465c, 0xf7b932, 0xfc7f5c, 0x763532,
        ],
        (Hair::Crop, Hat::Backcap, Cut::Work, Mark::Pin),
    ),
    field_design(
        "mn_local_runner",
        false,
        [1.08, 0.95],
        [
            0xf7b582, 0x703b34, 0xe56a28, 0x314380, 0xfbf3c9, 0x279e9b, 0x944237,
        ],
        (Hair::Windswept, Hat::Band, Cut::Shorts, Mark::Sash),
    ),
    field_design(
        "mn_local_ribbon",
        true,
        [1.10, 0.94],
        [
            0xad5939, 0x352844, 0xa9437a, 0x66467e, 0xf4db80, 0x67d4e0, 0x653347,
        ],
        (Hair::Puffs, Hat::None, Cut::Dress, Mark::Bow),
    ),
];

pub const POST_CITY: [Design; 2] = [
    field_design(
        "mn_duty_city_a",
        false,
        [1.45, 1.05],
        [
            0xe69663, 0x2c2230, 0x3b5291, 0x202e4f, 0x6aa5cd, 0xffc336, 0x222638,
        ],
        (Hair::Crop, Hat::Visor, Cut::Police, Mark::Badge),
    ),
    field_design(
        "mn_duty_city_b",
        true,
        [1.41, 1.03],
        [
            0xa15a39, 0x302137, 0x185777, 0x192e46, 0xafe4e4, 0xf5ca55, 0x312b37,
        ],
        (Hair::Bun, Hat::Visor, Cut::Police, Mark::Badge),
    ),
];

pub const POST_PATROL: [Design; 2] = [
    field_design(
        "mn_duty_patrol_a",
        true,
        [1.40, 1.00],
        [
            0xf0a77c, 0x703533, 0x8c2842, 0x442638, 0xd9b785, 0x7a182e, 0x402635,
        ],
        (Hair::Pony, Hat::Alpine, Cut::Police, Mark::Radio),
    ),
    field_design(
        "mn_duty_patrol_b",
        false,
        [1.46, 1.07],
        [
            0x874536, 0x282337, 0xb54046, 0x422741, 0xb9977d, 0x5e2332, 0x231e32,
        ],
        (Hair::Wave, Hat::Alpine, Cut::Police, Mark::Radio),
    ),
];

pub const POST_RANGER: [Design; 2] = [
    field_design(
        "mn_duty_ranger_a",
        false,
        [1.38, 1.08],
        [
            0xde8d58, 0xcac2af, 0x206543, 0x334636, 0xc68e4d, 0xe7b756, 0x663731,
        ],
        (Hair::Fringe, Hat::Straw, Cut::Jacket, Mark::Mustache),
    ),
    field_design(
        "mn_duty_ranger_b",
        true,
        [1.36, 0.96],
        [
            0xb4694b, 0x352437, 0x348059, 0x203c35, 0xe9bf73, 0xc88238, 0x582f2c,
        ],
        (Hair::Braids, Hat::Straw, Cut::Jacket, Mark::Badge),
    ),
];

pub const POST_LAKE: [Design; 2] = [
    field_design(
        "mn_duty_lake_a",
        true,
        [1.40, 1.00],
        [
            0xf7b077, 0x813239, 0x136981, 0x124369, 0xead9a2, 0xf25c29, 0x2d3850,
        ],
        (Hair::Bob, Hat::Bucket, Cut::Vest, Mark::Badge),
    ),
    field_design(
        "mn_duty_lake_b",
        false,
        [1.39, 1.06],
        [
            0x9a5138, 0x352138, 0x124974, 0x293554, 0x58c8c3, 0xff9733, 0x1c3044,
        ],
        (Hair::Shag, Hat::Bucket, Cut::Vest, Mark::Badge),
    ),
];

pub const POST_HARBOR: [Design; 2] = [
    field_design(
        "mn_duty_harbor_a",
        false,
        [1.46, 1.05],
        [
            0xe29765, 0xaaa6a9, 0x203c6c, 0x182f4f, 0x85d1ef, 0xed5654, 0x1d2334,
        ],
        (Hair::Wave, Hat::Sailor, Cut::Peacoat, Mark::Beard),
    ),
    field_design(
        "mn_duty_harbor_b",
        true,
        [1.38, 1.01],
        [
            0x84412f, 0x31203a, 0x31668a, 0x25294a, 0xffe1c4, 0xcf334d, 0x252035,
        ],
        (Hair::Puffs, Hat::Sailor, Cut::Peacoat, Mark::Earrings),
    ),
];

pub const POST_RAIL: [Design; 2] = [
    field_design(
        "mn_duty_rail_a",
        true,
        [1.39, 1.00],
        [
            0xcf7546, 0x302335, 0x463176, 0x2b2446, 0xc3ada2, 0xdc4350, 0x331d36,
        ],
        (Hair::Bun, Hat::Cap, Cut::Blazer, Mark::Badge),
    ),
    field_design(
        "mn_duty_rail_b",
        false,
        [1.43, 1.07],
        [
            0xffbf8f, 0x6d4541, 0x273665, 0x25223c, 0xa2c7d2, 0xaa2537, 0x2e2636,
        ],
        (Hair::Windswept, Hat::Cap, Cut::Blazer, Mark::Spectacles),
    ),
];

pub const POST_TRAIL: [Design; 2] = [
    field_design(
        "mn_duty_trail_a",
        false,
        [1.44, 1.06],
        [
            0xad603d, 0x302636, 0x116268, 0x233548, 0x82d8cf, 0xe95731, 0x624331,
        ],
        (Hair::Shag, Hat::Knit, Cut::Coat, Mark::Badge),
    ),
    field_design(
        "mn_duty_trail_b",
        true,
        [1.42, 0.99],
        [
            0xe5956e, 0x613039, 0x2777ad, 0x313952, 0xeff8ea, 0xffb131, 0x5e3031,
        ],
        (Hair::Pony, Hat::Knit, Cut::Coat, Mark::Badge),
    ),
];

pub const POST_WORKS: [Design; 2] = [
    field_design(
        "mn_duty_works_a",
        true,
        [1.37, 1.04],
        [
            0x914b35, 0x282232, 0xd44a29, 0x2f3f56, 0x395376, 0xffcc32, 0x432c28,
        ],
        (Hair::Braids, Hat::Hardhat, Cut::Work, Mark::Badge),
    ),
    field_design(
        "mn_duty_works_b",
        false,
        [1.44, 1.06],
        [
            0xffb782, 0xa34b2f, 0x315e89, 0x313048, 0xca4922, 0xffaf2b, 0x603a33,
        ],
        (Hair::Crop, Hat::Hardhat, Cut::Work, Mark::Mustache),
    ),
];

pub const POST_ICE: [Design; 3] = [
    field_design(
        "mn_duty_ice_a",
        false,
        [1.38, 1.03],
        [
            0xffbc8b, 0x68392d, 0x335ecb, 0x234b9a, 0x293974, 0x93e4ff, 0x203968,
        ],
        (Hair::Crop, Hat::Band, Cut::Jacket, Mark::Radio),
    ),
    field_design(
        "mn_duty_ice_b",
        false,
        [1.40, 1.00],
        [
            0xbc714b, 0x25213a, 0x293862, 0x202d4b, 0x4d60ab, 0x89dbfe, 0x21305c,
        ],
        (Hair::Fringe, Hat::Band, Cut::Jacket, Mark::Radio),
    ),
    field_design(
        "mn_duty_ice_c",
        false,
        [1.47, 1.10],
        [
            0xdf9563, 0x8c8182, 0x485394, 0x2f355a, 0x202951, 0x95d2eb, 0x1c2948,
        ],
        (Hair::Windswept, Hat::Band, Cut::Jacket, Mark::Radio),
    ),
];

pub const NORTH_BELL_CREW: [Design; 9] = [
    field_design(
        "mn_north_bell_deck",
        false,
        [1.42, 1.06],
        [
            0xaa633d, 0x2e2236, 0xce4323, 0x323356, 0xffc053, 0xfff3bc, 0x292330,
        ],
        (Hair::Shag, Hat::Knit, Cut::Vest, Mark::Rescue),
    ),
    field_design(
        "mn_north_bell_mate",
        true,
        [1.41, 1.02],
        [
            0xe99a68, 0x6f3024, 0x20535c, 0x1d2845, 0xf3c87f, 0xeb6028, 0x482435,
        ],
        (Hair::Braids, Hat::Sailor, Cut::Peacoat, Mark::Radio),
    ),
    field_design(
        "mn_north_bell_cook",
        true,
        [1.37, 1.09],
        [
            0x915035, 0x312234, 0xffe5bd, 0x843b26, 0xb2d9cd, 0xd63e2d, 0x352837,
        ],
        (Hair::Bun, Hat::Band, Cut::Tunic, Mark::Scarf),
    ),
    field_design(
        "mn_north_bell_greaser",
        false,
        [1.39, 1.04],
        [
            0xe69968, 0x602f20, 0x346582, 0x2f364e, 0xc6a468, 0xf28428, 0x412436,
        ],
        (Hair::Windswept, Hat::Goggles, Cut::Work, Mark::Mustache),
    ),
    field_design(
        "mn_north_bell_loader",
        false,
        [1.43, 1.11],
        [
            0xc88258, 0xdfc9a1, 0x6b4450, 0x262638, 0xec9c35, 0xffde66, 0x432d28,
        ],
        (Hair::Crop, Hat::Hardhat, Cut::Work, Mark::Beard),
    ),
    field_design(
        "mn_north_bell_cadet",
        true,
        [1.34, 0.97],
        [
            0x915533, 0x2a1931, 0xb84524, 0x303357, 0xffc954, 0xf3ece1, 0x292530,
        ],
        (Hair::Pony, Hat::Hardhat, Cut::Jacket, Mark::Lamp),
    ),
    field_design(
        "mn_north_bell_captain",
        true,
        [1.46, 1.06],
        [
            0xc98253, 0x472335, 0x243875, 0x232440, 0xfff3cd, 0xffb83d, 0x2d2236,
        ],
        (Hair::Wave, Hat::Visor, Cut::Peacoat, Mark::Badge),
    ),
    field_design(
        "mn_north_bell_lookout",
        false,
        [1.40, 1.00],
        [
            0xefaa74, 0x64382d, 0xe4c99d, 0x2b485b, 0x36698b, 0xdf4126, 0x41303b,
        ],
        (Hair::Fringe, Hat::None, Cut::Shirt, Mark::Spectacles),
    ),
    field_design(
        "mn_nell_keeper",
        true,
        [1.34, 1.02],
        [
            0xe6a478, 0xb5accc, 0x64386d, 0x2e2942, 0xdba9ab, 0xffc957, 0x342336,
        ],
        (Hair::Bun, Hat::None, Cut::Dress, Mark::Amulet),
    ),
];

pub const LINK_TRADE: Design = field_design(
    "mn_resident_receptionist_wardrobe_link_trade",
    true,
    [1.34, 0.95],
    [
        0xf0b58b, 0x613322, 0xb9384b, 0x482b46, 0xffefd5, 0xf9c74c, 0x302738,
    ],
    (Hair::Pony, Hat::None, Cut::Blazer, Mark::Badge),
);

pub const LINK_BATTLE: Design = field_design(
    "mn_resident_receptionist_wardrobe_link_battle",
    false,
    [1.40, 0.96],
    [
        0x986044, 0x231c2d, 0x3265a4, 0x2a355d, 0xd9f7f9, 0x63c8c3, 0x242b3b,
    ],
    (Hair::Crop, Hat::None, Cut::Blazer, Mark::Badge),
);

pub const LINK_TIME: Design = field_design(
    "mn_resident_receptionist_wardrobe_link_time",
    true,
    [1.34, 0.95],
    [
        0xdca17a, 0x462136, 0xaa7830, 0x543849, 0xffe6a4, 0x9977d2, 0x302238,
    ],
    (Hair::Bob, Hat::None, Cut::Blazer, Mark::Spectacles),
);

/// Model identities for the six native family skin tones. Mom keeps her
/// blouse, hair and jewelry; the exact player family colors stay in 2D.
pub const FAMILY_MOM_LOOKS: [Design; 6] = [
    field_design(
        "mn_resident_mom_wardrobe_family_warm",
        true,
        [1.38, 1.00],
        [
            0xffb789, 0x82402d, 0x41856b, 0x384159, 0xf6e0b9, 0xd89137, 0x5d3a31,
        ],
        (Hair::Bob, Hat::None, Cut::Tunic, Mark::Pin),
    ),
    field_design(
        "mn_resident_mom_wardrobe_family_light",
        true,
        [1.38, 1.00],
        [
            0xffccaa, 0x82402d, 0x41856b, 0x384159, 0xf6e0b9, 0xd89137, 0x5d3a31,
        ],
        (Hair::Bob, Hat::None, Cut::Tunic, Mark::Pin),
    ),
    field_design(
        "mn_resident_mom_wardrobe_family_gold",
        true,
        [1.38, 1.00],
        [
            0xe99a59, 0x82402d, 0x41856b, 0x384159, 0xf6e0b9, 0xd89137, 0x5d3a31,
        ],
        (Hair::Bob, Hat::None, Cut::Tunic, Mark::Pin),
    ),
    field_design(
        "mn_resident_mom_wardrobe_family_tan",
        true,
        [1.38, 1.00],
        [
            0xce7651, 0x82402d, 0x41856b, 0x384159, 0xf6e0b9, 0xd89137, 0x5d3a31,
        ],
        (Hair::Bob, Hat::None, Cut::Tunic, Mark::Pin),
    ),
    field_design(
        "mn_resident_mom_wardrobe_family_brown",
        true,
        [1.38, 1.00],
        [
            0xa4513c, 0x82402d, 0x41856b, 0x384159, 0xf6e0b9, 0xd89137, 0x5d3a31,
        ],
        (Hair::Bob, Hat::None, Cut::Tunic, Mark::Pin),
    ),
    field_design(
        "mn_resident_mom_wardrobe_family_deep",
        true,
        [1.38, 1.00],
        [
            0x793c38, 0x82402d, 0x41856b, 0x384159, 0xf6e0b9, 0xd89137, 0x5d3a31,
        ],
        (Hair::Bob, Hat::None, Cut::Tunic, Mark::Pin),
    ),
];

/// Additional field-only designs retain the exact established appearance.
// These three story crew already have distinct exact trainer and field IDs.
// The original models used private wardrobe constants; make their cold-weather
// kit a shared regional identity so 2D, 3D and the Guide agree.
pub const ICE_CREW: &[Design] = &[
    field_design("mn_ice_dax", false, [1.43, 1.07],
        [0xa8714f, 0x39302c, 0x68634a, 0x3b3738, 0x88765a, 0xbc9d62, 0x9b8056],
        (Hair::Windswept, Hat::None, Cut::Coat, Mark::Ball)),
    field_design("mn_ice_tova", true, [1.38, 1.00],
        [0xe4a47b, 0x92543b, 0x5f6046, 0x49433e, 0x88765b, 0xc0a36b, 0x9b8056],
        (Hair::Pony, Hat::None, Cut::Peacoat, Mark::Radio)),
    field_design("mn_ice_bell", false, [1.48, 1.12],
        [0xe8b28a, 0x48403a, 0x514e42, 0x3d3a38, 0x77694d, 0xc0a36b, 0x94744f],
        (Hair::Wave, Hat::Cap, Cut::Coat, Mark::Badge)),
];
pub const EXTENDED_CAST_GROUPS: &[&[Design]] = &[
    ICE_CREW,
    CIVILIAN_WARDROBES,
    super::CROWD_WARDROBES,
    &[ADENA],
    NEIGHBOR_LOOKS,
    &POST_CITY,
    &POST_PATROL,
    &POST_RANGER,
    &POST_LAKE,
    &POST_HARBOR,
    &POST_RAIL,
    &POST_TRAIL,
    &POST_WORKS,
    &POST_ICE,
    &NORTH_BELL_CREW,
    &[LINK_TRADE],
    &[LINK_BATTLE],
    &[LINK_TIME],
    &FAMILY_MOM_LOOKS,
];
