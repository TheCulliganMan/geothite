//! Model-only volumetric adaptations of the hand-inked native road wardrobes.
//! No generated field sprite replaces the original bitmap. Skin, clothing and
//! hair swatches come from route-variety-v1/wardrobes.json.
use super::designs::{Cut, Design, Hair, Hat, Mark, field_design};

pub(super) const WARDROBES: &[Design] = &[
    field_design(
        "mn_var_beekeeper",
        false,
        [1.40, 1.04],
        [
            0xd99362, 0x705044, 0xf8e8c9, 0xae945a, 0xf8e8c9, 0xe1a936, 0x372e36,
        ],
        (Hair::Crop, Hat::Bucket, Cut::Work, Mark::Net),
    ),
    field_design(
        "mn_var_forager",
        true,
        [1.35, 0.98],
        [
            0xa5684e, 0x9c7553, 0xad693e, 0x65705a, 0xd89a66, 0xd8ac62, 0x2d2c2e,
        ],
        (Hair::Bob, Hat::Straw, Cut::Jacket, Mark::Basket),
    ),
    field_design(
        "mn_var_photographer",
        true,
        [1.35, 0.96],
        [
            0xe5aa86, 0xca7146, 0x478c85, 0x617a83, 0x83c7aa, 0xf4b352, 0x2e303a,
        ],
        (Hair::Shag, Hat::Cap, Cut::Vest, Mark::Pack),
    ),
    field_design(
        "mn_var_botanist",
        true,
        [1.39, 0.99],
        [
            0xd6ad7b, 0xa56a48, 0x5e9357, 0x8a8053, 0x9abd65, 0xd1b865, 0x373832,
        ],
        (Hair::Pony, Hat::Cap, Cut::Coat, Mark::Map),
    ),
    field_design(
        "mn_var_canoe_guide",
        true,
        [1.40, 1.00],
        [
            0xa96b47, 0x745653, 0x45a0a1, 0x44758a, 0x94cfad, 0xf29945, 0x29303a,
        ],
        (Hair::Pony, Hat::Cap, Cut::Vest, Mark::Rescue),
    ),
    field_design(
        "mn_var_rockhound",
        false,
        [1.38, 1.06],
        [
            0xe4ab7b, 0x875c40, 0xd97837, 0x9e916a, 0xfbb44e, 0x7fb2b7, 0x36303a,
        ],
        (Hair::Crop, Hat::Hardhat, Cut::Work, Mark::Case),
    ),
    field_design(
        "mn_var_miner",
        false,
        [1.48, 1.20],
        [
            0xcb8c65, 0x735241, 0x444f78, 0x5d544d, 0x7788a8, 0xe2a83d, 0x584333,
        ],
        (Hair::Crop, Hat::Hardhat, Cut::Work, Mark::Lamp),
    ),
    field_design(
        "mn_var_forester",
        false,
        [1.45, 1.14],
        [
            0xefb396, 0xa65a30, 0xb9554b, 0x53695c, 0xdf8270, 0xb9a374, 0x2b2b34,
        ],
        (Hair::Shag, Hat::Knit, Cut::Work, Mark::Pack),
    ),
    field_design(
        "mn_var_weather_watcher",
        false,
        [1.42, 1.02],
        [
            0xbd8757, 0x88613f, 0xd69528, 0x758b92, 0xf7cd5c, 0x67b8c7, 0x242d39,
        ],
        (Hair::Fringe, Hat::Hood, Cut::Coat, Mark::Radio),
    ),
    field_design(
        "mn_var_fossil_researcher",
        false,
        [1.48, 1.06],
        [
            0xdeb083, 0xc98c50, 0x77845d, 0x65564e, 0xa9af85, 0xcca96b, 0x674e37,
        ],
        (Hair::Wave, Hat::None, Cut::Coat, Mark::Spectacles),
    ),
    field_design(
        "mn_var_fossil_researcher_silver",
        true,
        [1.43, 1.04],
        [0xc78959, 0xc2b9bc, 0x577a84, 0x5b493f, 0x96acaa, 0xcfaa79, 0x604437],
        (Hair::Bob, Hat::None, Cut::Jacket, Mark::Spectacles),
    ),
    field_design(
        "mn_var_fossil_researcher_copper",
        false,
        [1.37, 0.95],
        [0xae744a, 0x735040, 0x66765c, 0x684636, 0xa7ae87, 0xd8a156, 0x543b30],
        (Hair::Windswept, Hat::None, Cut::Vest, Mark::Satchel),
    ),
    field_design(
        "mn_var_courier",
        true,
        [1.39, 1.01],
        [
            0xa36b49, 0x6e5650, 0xa57b47, 0x59637d, 0xe0bc74, 0xcc8151, 0x282b34,
        ],
        (Hair::Braids, Hat::Knit, Cut::Coat, Mark::Satchel),
    ),
    field_design(
        "mn_var_ski_patroller",
        true,
        [1.39, 0.99],
        [
            0xd78a61, 0x8c736a, 0x417ea2, 0x56778f, 0x8fc8d2, 0xffaf54, 0x28323e,
        ],
        (Hair::Pony, Hat::Alpine, Cut::Track, Mark::Ski),
    ),
    field_design(
        "mn_var_night_naturalist",
        false,
        [1.44, 1.04],
        [
            0xa5684d, 0xa87543, 0x4e6b96, 0x56678b, 0x89b3b6, 0xe8cb6e, 0x242733,
        ],
        (Hair::Fringe, Hat::Cap, Cut::Jacket, Mark::Map),
    ),
    field_design(
        "mn_var_orchard_keeper",
        true,
        [1.36, 1.01],
        [
            0xf3bea0, 0xdfa668, 0xbb5270, 0x7f9062, 0xe5a5a4, 0xe3b345, 0x3c3840,
        ],
        (Hair::Bun, Hat::Straw, Cut::Dress, Mark::Basket),
    ),
    field_design(
        "mn_var_camp_cook",
        false,
        [1.40, 1.23],
        [
            0xb56d42, 0x8b8382, 0x3b8172, 0x5e493e, 0xf0d3a0, 0xd16b48, 0x50382c,
        ],
        (Hair::Crop, Hat::Band, Cut::Shirt, Mark::Pin),
    ),
    field_design(
        "mn_var_harbor_mechanic",
        false,
        [1.43, 1.09],
        [
            0xaf7452, 0x88633b, 0x4885a5, 0x8a8e78, 0x9bcad2, 0xf9a45a, 0x2d303b,
        ],
        (Hair::Crop, Hat::Goggles, Cut::Work, Mark::Radio),
    ),
    field_design(
        "mn_var_rice_harvester",
        true,
        [1.36, 1.00],
        [
            0xad7851, 0x75543c, 0x4a8665, 0xa47545, 0x90bf80, 0xd9b45f, 0x303035,
        ],
        (Hair::Pony, Hat::Straw, Cut::Work, Mark::Basket),
    ),
    field_design(
        "mn_var_runner",
        false,
        [1.35, 0.97],
        [
            0xa56746, 0x6d5b47, 0x5a9c91, 0x71808f, 0xb5d2b0, 0xe9a846, 0x2b3036,
        ],
        (Hair::Crop, Hat::Band, Cut::Track, Mark::Watch),
    ),
    field_design(
        "mn_var_field_ranger",
        false,
        [1.47, 1.02],
        [
            0xdcad83, 0x895a42, 0x61724b, 0x8f6d43, 0x95a375, 0xa24433, 0x604333,
        ],
        (Hair::Crop, Hat::Cap, Cut::Jacket, Mark::Map),
    ),
    field_design(
        "mn_var_snowmobile",
        false,
        [1.44, 1.08],
        [
            0xc78565, 0x825444, 0xc35d4d, 0x758298, 0xe99870, 0xf1b345, 0x322d36,
        ],
        (Hair::Crop, Hat::Hood, Cut::Peacoat, Mark::Goggles),
    ),
    field_design(
        "mn_var_schoolboy_copper",
        false,
        [1.06, 0.91],
        [
            0xe59c71, 0xa75528, 0xbc6039, 0x7192a9, 0xe7a65f, 0xefc35d, 0x372c36,
        ],
        (Hair::Shag, Hat::None, Cut::Blazer, Mark::Pack),
    ),
    field_design(
        "mn_var_schoolboy_moss",
        false,
        [1.06, 0.91],
        [
            0xaa6948, 0x62503f, 0x5d8b4b, 0x786f76, 0xa9c782, 0xd9b963, 0x252833,
        ],
        (Hair::Shag, Hat::None, Cut::Blazer, Mark::Pack),
    ),
    field_design(
        "mn_var_schoolboy_sky",
        false,
        [1.06, 0.91],
        [
            0xdf9a7c, 0xd9aa51, 0x508ab3, 0xaf8861, 0x9acddd, 0xe7aa42, 0x333745,
        ],
        (Hair::Shag, Hat::None, Cut::Blazer, Mark::Pack),
    ),
    field_design(
        "mn_var_schoolboy_maroon",
        false,
        [1.06, 0.91],
        [
            0x9f6150, 0x77544d, 0xa94f57, 0x6d8173, 0xe39488, 0xdcba5a, 0x302c36,
        ],
        (Hair::Shag, Hat::None, Cut::Blazer, Mark::Pack),
    ),
    field_design(
        "mn_var_schoolboy_teal",
        false,
        [1.06, 0.91],
        [
            0xc98154, 0x987346, 0x438b83, 0x7e8398, 0x99c1a0, 0xe6b559, 0x302d39,
        ],
        (Hair::Shag, Hat::None, Cut::Blazer, Mark::Pack),
    ),
    field_design(
        "mn_var_schoolboy_sand",
        false,
        [1.06, 0.91],
        [
            0xc18b60, 0x895341, 0xbd8444, 0x788eae, 0xe6b879, 0xdb8b40, 0x302b36,
        ],
        (Hair::Shag, Hat::None, Cut::Blazer, Mark::Pack),
    ),
    field_design(
        "mn_var_fisher_cedar",
        false,
        [1.44, 1.09],
        [
            0xf2bd8d, 0xbd7948, 0x468581, 0x9a988b, 0x88bcb2, 0xef9140, 0x19172c,
        ],
        (Hair::Crop, Hat::Bucket, Cut::Jacket, Mark::Tackle),
    ),
    field_design(
        "mn_var_fisher_ochre",
        false,
        [1.44, 1.09],
        [
            0xf9d5a0, 0xe2c56a, 0xb56a41, 0x354a61, 0xeeb174, 0xbed3b5, 0x19172c,
        ],
        (Hair::Crop, Hat::Bucket, Cut::Jacket, Mark::Tackle),
    ),
    field_design(
        "mn_var_fisher_lake",
        false,
        [1.44, 1.09],
        [
            0xffdbb5, 0x9c7467, 0x508ac0, 0xc2ad78, 0x9bc6df, 0xef9140, 0x19172c,
        ],
        (Hair::Crop, Hat::Bucket, Cut::Jacket, Mark::Tackle),
    ),
    field_design(
        "mn_var_camper_cedar",
        false,
        [1.13, 0.96],
        [
            0xf2bd8d, 0xbd7948, 0x468581, 0x9a988b, 0x88bcb2, 0x9acc54, 0x19172c,
        ],
        (Hair::Crop, Hat::Cap, Cut::Vest, Mark::Pack),
    ),
    field_design(
        "mn_var_camper_ochre",
        false,
        [1.13, 0.96],
        [
            0xf9d5a0, 0xe2c56a, 0xb56a41, 0x354a61, 0xeeb174, 0xf5f0d4, 0x19172c,
        ],
        (Hair::Crop, Hat::Cap, Cut::Vest, Mark::Pack),
    ),
    field_design(
        "mn_var_picnicker_cedar",
        true,
        [1.15, 0.94],
        [
            0xf2bd8d, 0xbd7948, 0x468581, 0x9a988b, 0x88bcb2, 0xd44044, 0x19172c,
        ],
        (Hair::Pony, Hat::Cap, Cut::Skirt, Mark::Basket),
    ),
    field_design(
        "mn_var_picnicker_ochre",
        true,
        [1.15, 0.94],
        [
            0xf9d5a0, 0xe2c56a, 0xb56a41, 0x354a61, 0xeeb174, 0xffdc84, 0x19172c,
        ],
        (Hair::Pony, Hat::Cap, Cut::Skirt, Mark::Basket),
    ),
    field_design(
        "mn_var_bug_catcher_cedar",
        false,
        [1.07, 0.94],
        [
            0xf2bd8d, 0xbd7948, 0xdd5043, 0x468581, 0xf6845c, 0xc0d6fb, 0x19172c,
        ],
        (Hair::Crop, Hat::Straw, Cut::Shorts, Mark::Net),
    ),
    field_design(
        "mn_var_bug_catcher_ochre",
        false,
        [1.07, 0.94],
        [
            0xf9d5a0, 0xe2c56a, 0xdd5043, 0xb56a41, 0xf6845c, 0xfff2d0, 0x19172c,
        ],
        (Hair::Crop, Hat::Straw, Cut::Shorts, Mark::Net),
    ),
    field_design(
        "mn_var_bird_keeper_cedar",
        false,
        [1.36, 1.02],
        [
            0xf2bd8d, 0xbd7948, 0x468581, 0x9a988b, 0x88bcb2, 0x67bcea, 0x19172c,
        ],
        (Hair::Windswept, Hat::None, Cut::Shirt, Mark::Cage),
    ),
    field_design(
        "mn_var_bird_keeper_ochre",
        false,
        [1.36, 1.02],
        [
            0xf9d5a0, 0xe2c56a, 0xb56a41, 0x354a61, 0xeeb174, 0x314c7a, 0x19172c,
        ],
        (Hair::Windswept, Hat::None, Cut::Shirt, Mark::Cage),
    ),
    field_design(
        "mn_var_hiker_cedar",
        false,
        [1.45, 1.17],
        [
            0xf2bd8d, 0x88694e, 0x468581, 0x9a988b, 0x88bcb2, 0xd98b35, 0x19172c,
        ],
        (Hair::Shag, Hat::Alpine, Cut::Work, Mark::Pack),
    ),
    field_design(
        "mn_var_hiker_ochre",
        false,
        [1.45, 1.17],
        [
            0xf9d5a0, 0x88694e, 0xb56a41, 0x354a61, 0xeeb174, 0xf7e9df, 0x19172c,
        ],
        (Hair::Shag, Hat::Alpine, Cut::Work, Mark::Pack),
    ),
    field_design(
        "mn_var_lass_cedar",
        true,
        [1.17, 0.94],
        [
            0xf2bd8d, 0xbd7948, 0x88bcb2, 0x9a988b, 0x468581, 0xbf7edb, 0x19172c,
        ],
        (Hair::Mane, Hat::None, Cut::Dress, Mark::Bow),
    ),
    field_design(
        "mn_var_lass_ochre",
        true,
        [1.17, 0.94],
        [
            0xf9d5a0, 0xe2c56a, 0xeeb174, 0x354a61, 0xb56a41, 0x9c65c5, 0x19172c,
        ],
        (Hair::Mane, Hat::None, Cut::Dress, Mark::Bow),
    ),
    field_design(
        "mn_var_youngster_cedar",
        false,
        [1.08, 0.93],
        [
            0xf2bd8d, 0xbd7948, 0x468581, 0x9a988b, 0x88bcb2, 0xffc440, 0x19172c,
        ],
        (Hair::Crop, Hat::Cap, Cut::Shorts, Mark::Ball),
    ),
    field_design(
        "mn_var_youngster_ochre",
        false,
        [1.08, 0.93],
        [
            0xf9d5a0, 0xe2c56a, 0xb56a41, 0x354a61, 0xeeb174, 0xfff4da, 0x19172c,
        ],
        (Hair::Crop, Hat::Cap, Cut::Shorts, Mark::Ball),
    ),
    field_design(
        "mn_var_cooltrainer_m_cedar",
        false,
        [1.32, 1.01],
        [
            0xf2bd8d, 0xbd7948, 0x468581, 0x9a988b, 0x88bcb2, 0xf99a43, 0x19172c,
        ],
        (Hair::Windswept, Hat::None, Cut::Track, Mark::Ball),
    ),
    field_design(
        "mn_var_cooltrainer_m_ochre",
        false,
        [1.32, 1.01],
        [
            0xf9d5a0, 0xe2c56a, 0xb56a41, 0x354a61, 0xeeb174, 0xfff1d5, 0x19172c,
        ],
        (Hair::Windswept, Hat::None, Cut::Track, Mark::Ball),
    ),
    field_design(
        "mn_var_cooltrainer_m_lake",
        false,
        [1.32, 1.01],
        [
            0xffdbb5, 0x9c7467, 0x508ac0, 0xc2ad78, 0x9bc6df, 0xf99a43, 0x19172c,
        ],
        (Hair::Windswept, Hat::None, Cut::Track, Mark::Ball),
    ),
    field_design(
        "mn_var_cooltrainer_f_cedar",
        true,
        [1.31, 0.96],
        [
            0xf2bd8d, 0xbd7948, 0x468581, 0x9a988b, 0x88bcb2, 0xff8e2c, 0x19172c,
        ],
        (Hair::Pony, Hat::Band, Cut::Track, Mark::Ball),
    ),
    field_design(
        "mn_var_cooltrainer_f_ochre",
        true,
        [1.31, 0.96],
        [
            0xf9d5a0, 0xe2c56a, 0xb56a41, 0x354a61, 0xeeb174, 0xfff4d6, 0x19172c,
        ],
        (Hair::Pony, Hat::Band, Cut::Track, Mark::Ball),
    ),
    field_design(
        "mn_var_cooltrainer_f_lake",
        true,
        [1.31, 0.96],
        [
            0xffdbb5, 0x9c7467, 0x508ac0, 0xc2ad78, 0x9bc6df, 0xff8e2c, 0x19172c,
        ],
        (Hair::Pony, Hat::Band, Cut::Track, Mark::Ball),
    ),
    field_design(
        "mn_var_ice_angler",
        false,
        [1.44, 1.10],
        [
            0xc98763, 0x8d5a3a, 0x386c89, 0x789493, 0x80b8c3, 0xdbb25d, 0x302b38,
        ],
        (Hair::Crop, Hat::Knit, Cut::Peacoat, Mark::Tackle),
    ),
    field_design(
        "mn_var_ice_angler_f",
        true,
        [1.38, 1.04],
        [
            0xab6c4f, 0x79514a, 0xad535c, 0x627f99, 0xdd9291, 0xeab759, 0x302b38,
        ],
        (Hair::Bun, Hat::Knit, Cut::Peacoat, Mark::Tackle),
    ),
    field_design(
        "mn_var_ore_surveyor",
        true,
        [1.39, 1.00],
        [
            0xe5aa86, 0x98673b, 0x5799a4, 0x8d8170, 0xa2d1c4, 0xe3b55a, 0x34313d,
        ],
        (Hair::Pony, Hat::Hardhat, Cut::Work, Mark::Lamp),
    ),
    field_design(
        "mn_var_quarry_worker",
        false,
        [1.47, 1.15],
        [
            0xaa7252, 0x74503a, 0xe1873d, 0x6e8594, 0xffc46a, 0xe9c25b, 0x34313d,
        ],
        (Hair::Crop, Hat::Hardhat, Cut::Work, Mark::Badge),
    ),
    field_design(
        "mn_var_tunnel_engineer",
        false,
        [1.42, 1.03],
        [
            0xd99474, 0xb87c44, 0x508eb3, 0x738b91, 0x98c4d0, 0xe8b256, 0x34313d,
        ],
        (Hair::Fringe, Hat::Hardhat, Cut::Jacket, Mark::Lamp),
    ),
    field_design(
        "mn_var_prospector",
        false,
        [1.45, 1.12],
        [
            0xb77c57, 0xbcb4a5, 0xb2804d, 0x8b7462, 0xd7b679, 0xd4ae66, 0x34313d,
        ],
        (Hair::Wave, Hat::Straw, Cut::Work, Mark::Beard),
    ),
    field_design(
        "mn_var_smelter",
        false,
        [1.47, 1.15],
        [
            0xd38c63, 0xa45736, 0xb3543a, 0x6d8894, 0xf9915b, 0xedbe54, 0x34313d,
        ],
        (Hair::Crop, Hat::Goggles, Cut::Work, Mark::Badge),
    ),
    field_design(
        "mn_var_wildlife_ranger",
        false,
        [1.42, 1.04],
        [
            0xae7055, 0x77534a, 0x548a64, 0xa18156, 0xa0c69b, 0xe4c681, 0x34313d,
        ],
        (Hair::Shag, Hat::Cap, Cut::Jacket, Mark::Map),
    ),
    field_design(
        "mn_var_fire_lookout",
        false,
        [1.48, 1.10],
        [
            0xd6a27a, 0xb7a895, 0xb97c3e, 0x6e7d8d, 0xf2bd66, 0xc4633f, 0x34313d,
        ],
        (Hair::Wave, Hat::Knit, Cut::Coat, Mark::Radio),
    ),
    field_design(
        "mn_var_park_ranger",
        false,
        [1.44, 1.07],
        [
            0xc68b5e, 0x977b64, 0x527e50, 0x927958, 0xa5bb79, 0xe6bc67, 0x34313d,
        ],
        (Hair::Crop, Hat::Alpine, Cut::Jacket, Mark::Badge),
    ),
    field_design(
        "mn_var_backcountry_guide",
        true,
        [1.38, 1.02],
        [
            0xa56d48, 0x78513e, 0x6b8f5d, 0x688b92, 0xb7cd8a, 0xd6a25a, 0x34313d,
        ],
        (Hair::Braids, Hat::Cap, Cut::Vest, Mark::Pack),
    ),
    field_design(
        "mn_var_river_warden",
        true,
        [1.38, 1.00],
        [
            0xe6a68a, 0xbb8e59, 0x489a99, 0x7788a1, 0x90c7b4, 0xe9b45f, 0x34313d,
        ],
        (Hair::Pony, Hat::Cap, Cut::Vest, Mark::Rescue),
    ),
    // Ivy's actual native dialogue card: chestnut, red shoulders, cream
    // collar and golden pin. Only the three named clinic/intake actors use it.
    field_design(
        "mn_story_ivy",
        true,
        [1.35, 0.96],
        [
            0xffc591, 0x974b36, 0xdb4443, 0x35415b, 0xfffae4, 0xffcc4b, 0x8f2b3f,
        ],
        (Hair::Bun, Hat::None, Cut::Skirt, Mark::Pin),
    ),
    field_design(
        "mn_var_miner_wardrobe_meg", true, [1.40, 1.03],
        [0xe3aa82,0x805842,0x475b91,0x374461,0x8b9cbe,0xe9ad37,0x594231],
        (Hair::Pony,Hat::Hardhat,Cut::Work,Mark::Lamp),
    ),
    field_design(
        "mn_var_field_ranger_wardrobe_beck", true, [1.42, 0.96],
        [0xd19966,0x775040,0x677552,0xae7d30,0x9caa72,0x9f4133,0x5b412e],
        (Hair::Braids,Hat::Cap,Cut::Jacket,Mark::Map),
    ),
 field_design("mn_city_cyclist_m_wardrobe_amber",false,[1.52,0.91],
 [0xe9af85,0xb1a5aa,0xb66b38,0x514b5b,0xd5b79f,0xd28a42,0x645047],
 (Hair::Wave,Hat::Cycle,Cut::Jacket,Mark::Mustache)),
 field_design("mn_city_cyclist_m_wardrobe_wine",false,[1.47,1.16],
 [0xb87647,0x34292d,0x873c55,0x30364f,0xeed7ba,0x9c435d,0x434453],
 (Hair::Crop,Hat::Cycle,Cut::Jersey,Mark::Sport)),
 field_design("mn_city_cyclist_f_wardrobe_braid",true,[1.43,0.98],
 [0xd9a16a,0x5c3f35,0x487784,0x493f50,0x825a82,0xe0a64d,0x9b783f],
 (Hair::Braids,Hat::Cycle,Cut::Jacket,Mark::Sport)),
 field_design("mn_city_cyclist_f_wardrobe_basket",true,[1.40,1.08],
 [0xeaba9b,0xba7654,0xc16c85,0x514c56,0xf1d1bc,0x465981,0x72505d],
 (Hair::Wave,Hat::Cycle,Cut::Jersey,Mark::Basket)),
 field_design("mn_portrait_gentleman_wardrobe_faye",true,[1.44,1.02],
 [0xc48253,0xc7b7b8,0xf1d9ad,0x78845c,0x7f2838,0xe5b34f,0x84383e],
 (Hair::Wave,Hat::None,Cut::Formal,Mark::Pin)),
 field_design("mn_var_river_warden_wardrobe_noah",false,[1.52,1.16],
 [0xd99d64,0x674033,0x697243,0x43496d,0xdf7939,0xd99c56,0x626a40],
 (Hair::Crop,Hat::Alpine,Cut::Jacket,Mark::Radio)),
 field_design("mn_portrait_cooltrainer_f_wardrobe_sol",true,[1.38,0.97],
 [0xb8754c,0x372638,0xe4a23f,0x454b75,0xf1d39c,0xb8304e,0xc8a266],
 (Hair::Puffs,Hat::Band,Cut::Track,Mark::Sport)),
 field_design("mn_portrait_pokefan_m_wardrobe_max",false,[1.39,1.17],
 [0xf0bc94,0xd9a53c,0x53668b,0x495a87,0xb699c7,0xe5b653,0x835236],
 (Hair::Windswept,Hat::None,Cut::Work,Mark::Ball)),
];
