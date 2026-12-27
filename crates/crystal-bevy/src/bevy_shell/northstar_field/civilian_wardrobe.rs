//! Reviewed civilian wardrobe. A role is not an identity: choose a distinct
//! regional design once by stable script/object label. The original remains
//! in rotation. Only the presentation changes; no NPC object or story data.
use crystal_render_api::northstar_cast::{Cut, Design, Hair, Hat, Mark, field_design};

pub(super) const DESIGNS: &[Design] = &[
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

fn family(source: &str) -> &[Design] {
    match source {
        "mn_resident_scientist" => &DESIGNS[0..6],
        "mn_local_geologist" => &DESIGNS[6..9],
        "mn_local_surveyor" => &DESIGNS[9..12],
        "mn_local_botanist" => &DESIGNS[12..15],
        "mn_resident_nurse" => &DESIGNS[15..19],
        "mn_local_pharmacist" => &DESIGNS[19..21],
        "mn_resident_clerk" => &DESIGNS[21..24],
        "mn_resident_receptionist" => &DESIGNS[24..26],
        "mn_resident_teacher" => &DESIGNS[26..30],
        "mn_resident_gentleman" => &DESIGNS[30..34],
        "mn_resident_pokefan_m" => &DESIGNS[34..38],
        "mn_resident_pokefan_f" => &DESIGNS[38..41],
        "mn_resident_lass" => &DESIGNS[41..45],
        "mn_resident_youngster" => &DESIGNS[45..49],
        "mn_resident_granny" => &DESIGNS[49..52],
        "mn_resident_gramps" => &DESIGNS[52..55],
        "mn_resident_twin" => &DESIGNS[55..58],
        "mn_resident_super_nerd" => &DESIGNS[58..61],
        "mn_resident_sailor" => &DESIGNS[61..64],
        "mn_resident_gym_guide" => &DESIGNS[64..67],
        "mn_resident_fisher" => &DESIGNS[67..70],
        "mn_resident_fishing_guru" => &DESIGNS[70..72],
        "mn_resident_cooltrainer_m" => &DESIGNS[72..74],
        "mn_resident_cooltrainer_f" => &DESIGNS[74..76],
        "mn_resident_beauty" => &DESIGNS[76..78],
        "mn_local_daytripper" => &DESIGNS[78..80],
        "mn_local_traveler" => &DESIGNS[80..82],
        "mn_local_naturalist" => &DESIGNS[82..84],
        "mn_local_nature_kid" => &DESIGNS[84..86],
        "mn_local_school_kid" => &DESIGNS[86..88],
        "mn_local_walker" => &DESIGNS[88..90],
        "mn_local_birder" => &DESIGNS[90..92],
        "mn_local_runner" => &DESIGNS[92..94],
        "mn_local_millwright" => &DESIGNS[94..96],
        "mn_local_camper" => &DESIGNS[96..98],
        "mn_local_spectator" => &DESIGNS[98..100],
        "mn_local_apprentice" => &DESIGNS[100..102],
        "mn_local_lakeside" => &DESIGNS[102..104],
        "mn_local_archivist" => &DESIGNS[104..106],
        "mn_local_fairgoer" => &DESIGNS[106..108],
        "mn_local_angler" => &DESIGNS[108..110],
        "mn_local_reader" => &DESIGNS[110..112],
        "mn_local_artisan" => &DESIGNS[112..114],
        "mn_local_outfitter" => &DESIGNS[114..116],
        "mn_local_ribbon" => &DESIGNS[116..118],
        "mn_local_deckhand" => &DESIGNS[118..120],
        "mn_local_baker" => &DESIGNS[120..122],
        "mn_local_guide" => &DESIGNS[122..124],
        "mn_local_gardener" => &DESIGNS[124..126],
        "mn_local_painter" => &DESIGNS[126..128],
        "mn_local_spelunker" => &DESIGNS[128..130],
        "mn_local_fly_fisher" => &DESIGNS[130..132],
        "mn_local_seed_saver" => &DESIGNS[132..134],
        "mn_local_garden_elder" => &DESIGNS[134..136],
        "mn_local_shipwright" => &DESIGNS[136..138],
        "mn_local_porter" => &DESIGNS[138..140],
        "mn_local_trail_elder" => &DESIGNS[140..142],
        "mn_local_riverwatch" => &DESIGNS[142..144],
        "mn_local_grandmother" => &DESIGNS[144..146],
        "mn_local_quilter" => &DESIGNS[146..148],
        "mn_local_snack_vendor" => &DESIGNS[148..150],
        "mn_local_grower" => &DESIGNS[150..152],
        "mn_duty_ranger_a" => &DESIGNS[152..154],
        "mn_duty_ranger_b" => &DESIGNS[154..156],
        "mn_duty_city_a" => &DESIGNS[156..158],
        "mn_duty_city_b" => &DESIGNS[158..160],
        "mn_duty_patrol_a" => &DESIGNS[160..162],
        "mn_duty_patrol_b" => &DESIGNS[162..164],
        "mn_duty_works_a" => &DESIGNS[164..166],
        "mn_duty_works_b" => &DESIGNS[166..168],
        "mn_duty_trail_a" => &DESIGNS[168..170],
        "mn_duty_trail_b" => &DESIGNS[170..172],
        "mn_duty_lake_a" => &DESIGNS[172..174],
        "mn_duty_lake_b" => &DESIGNS[174..176],
        "mn_duty_harbor_a" => &DESIGNS[176..178],
        "mn_duty_harbor_b" => &DESIGNS[178..180],
        "mn_duty_rail_a" => &DESIGNS[180..182],
        "mn_duty_rail_b" => &DESIGNS[182..184],
        _ => &[],
    }
}

// The same identifiable actor may appear in a second room or on another shift.
fn stable_index(key: &str, count: usize) -> usize {
    let hash = key.bytes().fold(2166136261_u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(16777619)
    });
    (hash as usize) % count
}

fn protected(id: &str) -> bool {
    [
        "TAMARACK",
        "MN_RYAN",
        "ADENA",
        "REED",
        "JOSIE",
        "VOSS",
        "CASEY",
        "CHAMPION",
        "RIVAL",
        "LEADER",
        "MOTHER",
        "MN_MOM",
        "DOROTHY",
        "MN_ICE_",
        "NORTH_BELL",
        "MN_NELL",
        "MN_RADIO_MEDIC",
    ]
    .iter()
    .any(|part| {
        id.as_bytes()
            .windows(part.len())
            .any(|w| w.eq_ignore_ascii_case(part.as_bytes()))
    })
}

fn explicit(id: &str, script: &str) -> Option<&'static Design> {
    // Distinct local staff are assigned intentionally, not based on race or
    // gender inferred from a name. Repeated names/scripts keep the same look.
    let source = match script {
        "MnLabFossilResearcher" => "mn_resident_scientist_wardrobe_gray",
        "MnLabFossilAssistant" => "mn_resident_scientist_wardrobe_blond",
        "MN_RC_RESEARCHER" => "mn_resident_scientist_wardrobe_copper",
        "MN_RC_PATIENT" => "mn_resident_scientist_wardrobe_young",
        "MnKindlitResearchAide" => "mn_resident_scientist_wardrobe_teal",
        "MN_BOUNDARY_SURVEY_ASSISTANT" => "mn_local_surveyor_wardrobe_senior",
        "MN_BOUNDARY_SURVEY_MEDIC" => "mn_resident_scientist_wardrobe_young",
        "MnPrairieTutor" => "mn_local_botanist_wardrobe_silver",
        "MN_DL_GEOLOGIST" => "mn_local_geologist_wardrobe_copper",
        "MN_DL_SAND" => "mn_local_geologist_wardrobe_deep",
        "MN_NDRILL_ENGINEER" => "mn_local_geologist_wardrobe_amber",
        "MN_DL_MEDIC" => "mn_resident_scientist_wardrobe_scrubs",
        "MN_RC_NIGHT_NURSE" => return None,
        _ if id == "MNROCHESTERFOSSILLAB_NPC2" => "mn_local_geologist_wardrobe_deep",
        _ => return None,
    };
    DESIGNS.iter().find(|d| d.source == source)
}

/// Choose only from the actor's actual role. Named story characters and
/// recurring medical identities cannot be randomized by a map reload.
/// Return None to preserve the existing design.
pub(super) fn select(base: &Design, id: &str, script: &str) -> Option<&'static Design> {
    // A moving scene instance is the same person as the resident who waits
    // at home. Keep the same stable wardrobe across both appearances.
    let (id, script) = match script {
        "MnN2SouthJoStreet" => ("MN_MP_DISPATCHER_PARTNER", "MN_MP_DISPATCHER_PARTNER"),
        "MnN2SouthEllisStreet" => ("MN_MP_RESCUED_DISPATCHER", "MN_MP_RESCUED_DISPATCHER"),
        _ => (id, script),
    };

    let script = script.strip_suffix("FieldHM").unwrap_or(script);
    if protected(id)
        || protected(script)
        || matches!(script, "MnGrandMaraisWelcome" | "MN_ROCHESTER_RECIPIENT")
    {
        return None;
    }
    if let Some(d) = explicit(id, script) {
        return Some(d);
    }
    if base.source == "mn_local_night_nurse" || script == "MN_RC_NIGHT_NURSE" {
        return None;
    }
    let choices = family(base.source);
    if choices.is_empty() {
        return None;
    }
    let key = if id.is_empty() { script } else { id };
    let at = stable_index(key, choices.len() + 1);
    at.checked_sub(1).map(|index| &choices[index])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn reviewed_residents_have_six_unique_poses_and_stable_ids() {
        let mut ids = HashSet::new();
        let mut poses = HashSet::new();
        for design in DESIGNS {
            assert!(ids.insert(design.source), "{}", design.source);
            let frames = design.walking_sheet(None);
            for frame in frames {
                assert!(poses.insert(frame), "{} duplicate pose", design.source);
                let pixels = frame.as_chunks::<4>().0;
                assert!(pixels.iter().all(|p| p[3] == 0 || p[3] == 255));
                assert!(
                    pixels[15 * 16..].iter().any(|p| p[3] != 0),
                    "{} floating pose",
                    design.source
                );
                let first = pixels.iter().position(|p| p[3] != 0).unwrap();
                let mut visited = [false; 256];
                let mut pending = vec![first];
                while let Some(i) = pending.pop() {
                    if visited[i] || pixels[i][3] == 0 {
                        continue;
                    }
                    visited[i] = true;
                    let (x, y) = (i % 16, i / 16);
                    for row in y.saturating_sub(1)..=(y + 1).min(15) {
                        for col in x.saturating_sub(1)..=(x + 1).min(15) {
                            pending.push(row * 16 + col);
                        }
                    }
                }
                assert!(
                    pixels
                        .iter()
                        .enumerate()
                        .all(|(i, p)| p[3] == 0 || visited[i]),
                    "{} detached pixels",
                    design.source
                );
            }
            for direction in 0..3 {
                assert_ne!(
                    &frames[direction][14 * 16 * 4..],
                    &frames[direction + 3][14 * 16 * 4..],
                    "{} motion",
                    design.source
                );
            }
        }
        let nurse = crystal_render_api::northstar_cast::find("mn_resident_nurse").unwrap();
        let first = select(nurse, "MN_MP_NURSE", "MN_MP_NURSE").unwrap_or(nurse);
        let again = select(nurse, "MN_MP_NURSE", "MN_MP_NURSEFieldHM").unwrap_or(nurse);
        assert_eq!(first.source, again.source);
        let teacher = crystal_render_api::northstar_cast::find("mn_resident_teacher").unwrap();
        let home = select(teacher, "MN_MP_DISPATCHER_PARTNER", "MN_MP_DISPATCHER_PARTNER").unwrap_or(teacher);
        let scene = select(teacher, "MnN2SouthJoStreet", "MnN2SouthJoStreet").unwrap_or(teacher);
        assert_eq!(home.source, scene.source, "Jo keeps the same character across the street and home");

        assert!(protected("MN_PROF_TAMARACK"));
        let base = crystal_render_api::northstar_cast::find("mn_resident_scientist").unwrap();
        let senior = select(base, "MNROCHESTERFOSSILLAB_NPC1", "MnLabFossilResearcher").unwrap();
        let aide = select(base, "MN_W_AIDE", "MnKindlitResearchAide").unwrap();
        assert_ne!(senior.source, aide.source);
        assert!(!senior.female && aide.female);
        assert!(
            select(
                base,
                "MNGRANDMARAISFIELDSTATION_NPC1",
                "MnGrandMaraisWelcome"
            )
            .is_none()
        );
        assert!(select(base, "MN_ROCHESTER_RECIPIENT", "MN_ROCHESTER_RECIPIENT").is_none());
        let clinic = select(base, "MN_RC_PATIENT", "MN_RC_PATIENT").unwrap();
        assert!(clinic.mark == Mark::Medic);
    }
}
