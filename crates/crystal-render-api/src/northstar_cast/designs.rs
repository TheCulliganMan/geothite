//! The Northstar field sprites and skinned meshes share a single cast.
//! Dimensions are in scene metres and a lateral scale. Swatches are sRGB.

/// Hair silhouette, including the locks visible under headwear.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Hair {
    Bob,
    Crop,
    Wave,
    Fringe,
    Windswept,
    Pony,
    Mane,
    Braids,
    Hawk,
    Bun,
    Shag,
    Puffs,
}

/// Headwear or equipment worn over the hair.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Hat {
    None,
    Hardhat,
    Goggles,
    Visor,
    Hood,
    Band,
    Straw,
    Backcap,
    Cap,
    Alpine,
    Bucket,
    Sailor,
    Swim,
    Top,
    Knit,
    Cycle,
    Turban,
    Nurse,
}

/// Outfit silhouette shared by the field sprite and character model.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Cut {
    Vest,
    Work,
    Track,
    Formal,
    Jacket,
    Tunic,
    Peacoat,
    Skirt,
    Robe,
    Coat,
    Shirt,
    Jersey,
    Shorts,
    Race,
    Dress,
    Blazer,
    Gi,
    Police,
}

/// A character's distinguishing accessory, prop or facial detail.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Whistle,
    Beard,
    Spark,
    Scarf,
    Rescue,
    Monarch,
    Armor,
    Amulet,
    Pin,
    Cape,
    Spectacles,
    Map,
    Watch,
    Net,
    Pack,
    Basket,
    Tackle,
    Cage,
    Mustache,
    Goggles,
    Earrings,
    Bow,
    Ball,
    Satchel,
    Case,
    Wrap,
    Ski,
    Star,
    Sport,
    Guitar,
    Bag,
    Juggle,
    Cuffs,
    Badge,
    Lamp,
    Sash,
    Mittens,
    Radio,
    Medic,
    Game,
}

/// Appearance of one regional character, with colors in 0xRRGGBB format.
pub struct Design {
    /// Stable regional art and model identifier.
    pub source: &'static str,
    /// Which base figure the design uses.
    pub female: bool,
    /// Standing height in scene metres.
    pub height: f32,
    /// Lateral scale relative to the base figure.
    pub width: f32,
    pub skin: u32,
    pub hair_color: u32,
    pub top: u32,
    pub bottom: u32,
    pub trim: u32,
    pub accent: u32,
    pub boots: u32,
    pub hair: Hair,
    pub hat: Hat,
    pub cut: Cut,
    pub mark: Mark,
}

/// Defines walking art with a stable source ID, height and width, and RGB
/// swatches for skin, hair, top, bottom, trim, accent and boots, in that order.
/// Field-only designs need no entry in the indexed model catalog.
pub const fn look(
    source: &'static str,
    female: bool,
    [height, width]: [f32; 2],
    [skin, hair_color, top, bottom, trim, accent, boots]: [u32; 7],
    (hair, hat, cut, mark): (Hair, Hat, Cut, Mark),
) -> Design {
    Design {
        source,
        female,
        height,
        width,
        skin,
        hair_color,
        top,
        bottom,
        trim,
        accent,
        boots,
        hair,
        hat,
        cut,
        mark,
    }
}

/// Regional cast in model index order, including the two player bases.
pub const CAST: &[Design] = &[
    // Gym Leaders
    look(
        "mn_leader_varel",
        true,
        [1.36, 0.96],
        [
            0xffbc8b, 0x13445d, 0x116079, 0x214765, 0xfff1cf, 0xffc335, 0x93253c,
        ],
        (Hair::Bob, Hat::None, Cut::Vest, Mark::Whistle),
    ),
    look(
        "mn_leader_torven",
        false,
        [1.50, 1.13],
        [
            0xe69663, 0x9c3d24, 0xe89a29, 0x414059, 0x512e24, 0xff7226, 0xa96826,
        ],
        (Hair::Crop, Hat::Hardhat, Cut::Work, Mark::Beard),
    ),
    look(
        "mn_leader_avrin",
        true,
        [1.39, 0.95],
        [
            0xa15a39, 0x242037, 0x863bba, 0x571e72, 0xfff3de, 0xffc53b, 0xeba61d,
        ],
        (Hair::Wave, Hat::None, Cut::Track, Mark::Spark),
    ),
    look(
        "mn_leader_brannic",
        false,
        [1.53, 1.03],
        [
            0x81402b, 0xbfc7da, 0x39364a, 0x282335, 0xd7d4df, 0xc73346, 0x222038,
        ],
        (Hair::Fringe, Hat::None, Cut::Formal, Mark::Beard),
    ),
    look(
        "mn_leader_saven",
        false,
        [1.40, 0.99],
        [
            0xffbc8b, 0xffe094, 0x4686c7, 0x343753, 0xfff1d6, 0xffbd1d, 0x73402a,
        ],
        (Hair::Windswept, Hat::Goggles, Cut::Jacket, Mark::Scarf),
    ),
    look(
        "mn_leader_sivren",
        true,
        [1.39, 0.98],
        [
            0xe69663, 0x232338, 0x2b9166, 0x134760, 0xffe9c3, 0xe4313c, 0x273635,
        ],
        (Hair::Pony, Hat::None, Cut::Vest, Mark::Rescue),
    ),
    look(
        "mn_leader_orlis",
        false,
        [1.54, 1.14],
        [
            0xbc714b, 0x432e30, 0x3d6839, 0x604035, 0xffe6b2, 0xfab432, 0x502e22,
        ],
        (Hair::Mane, Hat::None, Cut::Tunic, Mark::Beard),
    ),
    look(
        "mn_leader_norek",
        false,
        [1.50, 1.12],
        [
            0xffbc8b, 0xd1d9e7, 0x284584, 0x283354, 0xecf4ff, 0xffb51f, 0x202035,
        ],
        (Hair::Crop, Hat::Visor, Cut::Peacoat, Mark::Beard),
    ),
    // League & story
    look(
        "mn_elite_fern",
        true,
        [1.41, 0.99],
        [
            0xe69663, 0x352337, 0xfff0cc, 0x353047, 0xe67732, 0xfea325, 0xc9672b,
        ],
        (Hair::Braids, Hat::None, Cut::Skirt, Mark::Monarch),
    ),
    look(
        "mn_elite_flint",
        false,
        [1.51, 1.13],
        [
            0xa15a39, 0x27202b, 0x4a5669, 0x33384b, 0xb0c0c8, 0xf39154, 0x32313d,
        ],
        (Hair::Hawk, Hat::None, Cut::Vest, Mark::Armor),
    ),
    look(
        "mn_elite_veil",
        false,
        [1.43, 0.94],
        [
            0xffdac2, 0xe4e2f6, 0x514282, 0x393258, 0xb6a1f2, 0xf5c85a, 0x493651,
        ],
        (Hair::Fringe, Hat::Hood, Cut::Robe, Mark::Amulet),
    ),
    look(
        "mn_elite_halden",
        false,
        [1.53, 1.05],
        [
            0xffcead, 0xd3d8e8, 0x882e47, 0x2d243b, 0xfff1da, 0xe2ae5e, 0x282334,
        ],
        (Hair::Wave, Hat::None, Cut::Formal, Mark::Pin),
    ),
    look(
        "mn_casey",
        false,
        [1.49, 1.07],
        [
            0xffbc8b, 0xbf4928, 0x232f52, 0x222a47, 0xf54c31, 0xffc243, 0x3c2940,
        ],
        (Hair::Windswept, Hat::None, Cut::Tunic, Mark::Cape),
    ),
    look(
        "mn_prof_tamarack",
        true,
        [1.36, 0.99],
        [
            0xffbc8b, 0xc5ceda, 0x39795f, 0x2b4154, 0xc3f3d7, 0xd68738, 0x75442d,
        ],
        (Hair::Bun, Hat::None, Cut::Coat, Mark::Spectacles),
    ),
    look(
        "mn_rival_reed",
        false,
        [1.35, 1.14],
        [
            0xffbc8b, 0x943726, 0x972d42, 0x30283a, 0xffe3ca, 0xf0a743, 0xe3d5bb,
        ],
        (Hair::Shag, Hat::None, Cut::Shirt, Mark::Map),
    ),
    look(
        "mn_timekeeper",
        false,
        [1.13, 0.96],
        [
            0xe69663, 0x2d2533, 0x12a9ad, 0x136881, 0xfffff2, 0xfbb72f, 0x0da2a3,
        ],
        (Hair::Shag, Hat::Band, Cut::Jersey, Mark::Watch),
    ),
    // Trainers
    look(
        "mn_portrait_bug_catcher",
        false,
        [1.09, 0.94],
        [
            0xe69663, 0x683c24, 0xf9eed5, 0x295aa7, 0x794825, 0x3fa77f, 0x694426,
        ],
        (Hair::Shag, Hat::Straw, Cut::Shorts, Mark::Net),
    ),
    look(
        "mn_portrait_camper",
        false,
        [1.17, 0.96],
        [
            0xffbc8b, 0x573332, 0x6ba541, 0xbb9051, 0xf4f2ce, 0x9acc54, 0x5b3722,
        ],
        (Hair::Shag, Hat::Backcap, Cut::Vest, Mark::Pack),
    ),
    look(
        "mn_portrait_picnicker",
        true,
        [1.19, 0.97],
        [
            0xffbc8b, 0x8f472b, 0x54a247, 0x396535, 0xfff1d6, 0xd44044, 0x8a4229,
        ],
        (Hair::Pony, Hat::Cap, Cut::Skirt, Mark::Basket),
    ),
    look(
        "mn_portrait_hiker",
        false,
        [1.49, 1.16],
        [
            0x81402b, 0x292032, 0x713c6c, 0x5e4233, 0xf7e9df, 0xd98b35, 0x643c2d,
        ],
        (Hair::Crop, Hat::Alpine, Cut::Vest, Mark::Beard),
    ),
    look(
        "mn_portrait_fisher",
        false,
        [1.42, 1.10],
        [
            0xffbc8b, 0x734332, 0x257488, 0x32475b, 0xbed3b5, 0xef9140, 0x29383f,
        ],
        (Hair::Crop, Hat::Bucket, Cut::Vest, Mark::Tackle),
    ),
    look(
        "mn_portrait_bird_keeper",
        false,
        [1.36, 1.00],
        [
            0xe69663, 0x1b345a, 0xfff1d6, 0x304978, 0x314c7a, 0x67bcea, 0x70432b,
        ],
        (Hair::Windswept, Hat::None, Cut::Work, Mark::Cage),
    ),
    look(
        "mn_portrait_sailor",
        false,
        [1.47, 1.10],
        [
            0xa15a39, 0x2a1c29, 0xf9f7ea, 0x344471, 0x204085, 0xd7443b, 0x2f2b3b,
        ],
        (Hair::Crop, Hat::Sailor, Cut::Jersey, Mark::Mustache),
    ),
    look(
        "mn_portrait_swimmer_f",
        true,
        [1.38, 0.98],
        [
            0x81402b, 0x202236, 0x138577, 0x0c6955, 0xfbe352, 0xfbd945, 0x115756,
        ],
        (Hair::Crop, Hat::Swim, Cut::Race, Mark::Goggles),
    ),
    // Trainers
    look(
        "mn_portrait_beauty",
        true,
        [1.41, 0.98],
        [
            0x81402b, 0x353073, 0x2c59b0, 0x243b8e, 0xb0dcff, 0xf5c137, 0x2c3775,
        ],
        (Hair::Mane, Hat::None, Cut::Dress, Mark::Earrings),
    ),
    look(
        "mn_portrait_lass",
        true,
        [1.15, 0.94],
        [
            0xbc714b, 0x5d3275, 0xfdf3f2, 0x7c50ab, 0x9c65c5, 0xbf7edb, 0x684276,
        ],
        (Hair::Puffs, Hat::None, Cut::Skirt, Mark::Bow),
    ),
    look(
        "mn_portrait_youngster",
        false,
        [1.08, 0.96],
        [
            0xffbc8b, 0x653824, 0x2453b1, 0x234ca7, 0xfff4da, 0xffc440, 0xcd3f35,
        ],
        (Hair::Shag, Hat::Backcap, Cut::Shorts, Mark::Ball),
    ),
    look(
        "mn_portrait_schoolboy",
        false,
        [1.11, 0.92],
        [
            0x81402b, 0x33213e, 0x653484, 0xce9f60, 0xfcedd5, 0xfac650, 0x6d4035,
        ],
        (Hair::Shag, Hat::None, Cut::Blazer, Mark::Satchel),
    ),
    look(
        "mn_portrait_teacher",
        true,
        [1.39, 0.97],
        [
            0xffbc8b, 0x365349, 0xfff1d9, 0x207657, 0x4a9481, 0xc13239, 0x4b3040,
        ],
        (Hair::Bob, Hat::None, Cut::Skirt, Mark::Spectacles),
    ),
    look(
        "mn_portrait_scientist",
        false,
        [1.45, 1.03],
        [
            0x81402b, 0x605b6c, 0xf7f3f0, 0x343248, 0x377ca8, 0x22d7c2, 0x383042,
        ],
        (Hair::Fringe, Hat::None, Cut::Coat, Mark::Spectacles),
    ),
    look(
        "mn_portrait_super_nerd",
        false,
        [1.26, 0.94],
        [
            0xffcead, 0x262538, 0xf8efe3, 0x8b5836, 0x414471, 0xcf3338, 0x583328,
        ],
        (Hair::Windswept, Hat::None, Cut::Shirt, Mark::Spectacles),
    ),
    look(
        "mn_portrait_gentleman",
        false,
        [1.50, 0.99],
        [
            0x81402b, 0x696376, 0x263763, 0x212846, 0xfaf0e4, 0xf7c335, 0x552e24,
        ],
        (Hair::Crop, Hat::Top, Cut::Formal, Mark::Case),
    ),
    // Trainers
    look(
        "mn_portrait_blackbelt_t",
        false,
        [1.48, 1.08],
        [
            0xbc714b, 0x302129, 0xf4efe4, 0xeee4d1, 0x272032, 0xc33831, 0x4e3327,
        ],
        (Hair::Shag, Hat::Band, Cut::Gi, Mark::Wrap),
    ),
    look(
        "mn_portrait_boarder",
        false,
        [1.40, 1.07],
        [
            0xbc714b, 0x473437, 0x764596, 0xe5f1fc, 0xd3b9f0, 0xffc732, 0x4a3260,
        ],
        (Hair::Shag, Hat::Knit, Cut::Jacket, Mark::Goggles),
    ),
    look(
        "mn_portrait_skier",
        true,
        [1.37, 0.96],
        [
            0xffdac2, 0x3c2130, 0xd62271, 0x49234b, 0xfff5ed, 0xed609d, 0x342832,
        ],
        (Hair::Pony, Hat::Cap, Cut::Track, Mark::Ski),
    ),
    look(
        "mn_portrait_cooltrainer_f",
        true,
        [1.33, 0.96],
        [
            0xffbc8b, 0x9f4231, 0xe35c2b, 0x62382c, 0xfff4d6, 0xff8e2c, 0xc14c26,
        ],
        (Hair::Pony, Hat::Band, Cut::Jacket, Mark::Star),
    ),
    look(
        "mn_portrait_cooltrainer_m",
        false,
        [1.39, 1.02],
        [
            0xbc714b, 0xe6e5ea, 0xd9572c, 0xb24226, 0xfff1d5, 0xf99a43, 0xefe2cd,
        ],
        (Hair::Wave, Hat::None, Cut::Track, Mark::Star),
    ),
    look(
        "mn_city_cyclist_f",
        true,
        [1.32, 0.95],
        [
            0xe69663, 0x272138, 0x1a9168, 0x202839, 0xf1fff0, 0x86edb2, 0x158965,
        ],
        (Hair::Bob, Hat::Cycle, Cut::Jersey, Mark::Sport),
    ),
    look(
        "mn_city_cyclist_m",
        false,
        [1.38, 1.01],
        [
            0xffbc8b, 0x503236, 0x235fb6, 0x172f57, 0x95d9ed, 0xff9c3d, 0x26467b,
        ],
        (Hair::Crop, Hat::Cycle, Cut::Track, Mark::Satchel),
    ),
    look(
        "mn_portrait_guitarist",
        false,
        [1.41, 0.98],
        [
            0xffcead, 0xebf5ff, 0xb72038, 0x2b2939, 0x292235, 0xd5d2d6, 0xb72832,
        ],
        (Hair::Hawk, Hat::None, Cut::Jacket, Mark::Guitar),
    ),
    // Trainers
    look(
        "mn_portrait_pokefan_f",
        true,
        [1.37, 1.05],
        [
            0xffbc8b, 0xba3069, 0x934199, 0x651e71, 0xfff4e7, 0xff82b0, 0x7c389c,
        ],
        (Hair::Puffs, Hat::None, Cut::Dress, Mark::Bag),
    ),
    look(
        "mn_portrait_pokefan_m",
        false,
        [1.40, 1.18],
        [
            0xe69663, 0x392331, 0xc8323c, 0x73253d, 0x292338, 0xfbf1d9, 0xa12f33,
        ],
        (Hair::Crop, Hat::None, Cut::Shirt, Mark::Ball),
    ),
    look(
        "mn_portrait_pokemaniac",
        false,
        [1.35, 0.94],
        [
            0xffcead, 0x772fa5, 0x773496, 0x312440, 0xd79be1, 0xd36af5, 0x68208f,
        ],
        (Hair::Shag, Hat::None, Cut::Coat, Mark::Amulet),
    ),
    look(
        "mn_portrait_juggler",
        false,
        [1.42, 1.03],
        [
            0xbc714b, 0x342338, 0x2764bb, 0x2a56aa, 0xfff3e5, 0xffc437, 0x282546,
        ],
        (Hair::Crop, Hat::Turban, Cut::Vest, Mark::Juggle),
    ),
    look(
        "mn_portrait_firebreather",
        false,
        [1.44, 1.16],
        [
            0xe69663, 0x2e2230, 0xe43173, 0xb42166, 0xfff2dd, 0xf99233, 0x30202b,
        ],
        (Hair::Bun, Hat::None, Cut::Vest, Mark::Cuffs),
    ),
    look(
        "mn_portrait_officer",
        false,
        [1.45, 1.05],
        [
            0xe69663, 0x2c2230, 0x3b5291, 0x202e4f, 0x293961, 0xffc336, 0x222638,
        ],
        (Hair::Crop, Hat::Visor, Cut::Police, Mark::Badge),
    ),
    look(
        "mn_portrait_lode",
        false,
        [1.40, 1.03],
        [
            0xffbc8b, 0x5a3030, 0xc1442d, 0x633728, 0xf9edcf, 0xffc54a, 0x623420,
        ],
        (Hair::Crop, Hat::Hardhat, Cut::Work, Mark::Lamp),
    ),
    look(
        "mn_portrait_executive_m",
        false,
        [1.52, 1.10],
        [
            0x81402b, 0x211d29, 0x472544, 0x292134, 0xf8e6db, 0xf0b345, 0x2e1c2d,
        ],
        (Hair::Crop, Hat::Visor, Cut::Formal, Mark::Sash),
    ),
    // Trainers
    look(
        "mn_portrait_ice_agent",
        false,
        [1.38, 1.03],
        [
            0xffbc8b, 0x68392d, 0x335ecb, 0x234b9a, 0xade2ff, 0xefc944, 0x203968,
        ],
        (Hair::Crop, Hat::Visor, Cut::Jacket, Mark::Mittens),
    ),
    look(
        "mn_portrait_ice_operative",
        true,
        [1.40, 0.99],
        [
            0xbc714b, 0x232235, 0x263564, 0x202d4b, 0x648fda, 0x89dbfe, 0x21305c,
        ],
        (Hair::Bob, Hat::Visor, Cut::Police, Mark::Radio),
    ),
    look(
        "mn_portrait_ice_enforcer",
        false,
        [1.53, 1.17],
        [
            0xd1927a, 0x41485c, 0x3f536c, 0x243346, 0x667b92, 0x8ed0e2, 0x242938,
        ],
        (Hair::Fringe, Hat::None, Cut::Peacoat, Mark::Cuffs),
    ),
    // Residents
    look(
        "mn_resident_officer",
        true,
        [1.41, 1.03],
        [
            0xa15a39, 0x2c2332, 0x234669, 0x1e3043, 0x91c8d1, 0xf5ca55, 0x312b37,
        ],
        (Hair::Bun, Hat::Visor, Cut::Police, Mark::Radio),
    ),
    look(
        "mn_resident_fisher",
        false,
        [1.38, 1.06],
        [
            0xe69663, 0x79412c, 0xc36531, 0x214653, 0x98c6b4, 0xe4bd4a, 0x364139,
        ],
        (Hair::Crop, Hat::Knit, Cut::Work, Mark::Tackle),
    ),
    look(
        "mn_resident_gramps",
        false,
        [1.32, 1.01],
        [
            0xffbc8b, 0xdad4ca, 0x7f443d, 0x37344d, 0xf0d1a5, 0xce9844, 0x5b4034,
        ],
        (Hair::Fringe, Hat::None, Cut::Shirt, Mark::Mustache),
    ),
    look(
        "mn_resident_teacher",
        true,
        [1.35, 0.96],
        [
            0xe69663, 0x673735, 0x9a3b51, 0x394267, 0xf9ddbf, 0xde9d61, 0x522a35,
        ],
        (Hair::Bun, Hat::None, Cut::Skirt, Mark::Pin),
    ),
    look(
        "mn_resident_pokefan_m",
        false,
        [1.36, 1.09],
        [
            0xbc714b, 0x3a2931, 0x36668c, 0x374059, 0xcaddcd, 0xeb9d36, 0x6a3f31,
        ],
        (Hair::Crop, Hat::Cap, Cut::Shirt, Mark::Watch),
    ),
    look(
        "mn_resident_gym_guide",
        false,
        [1.41, 1.04],
        [
            0xa15a39, 0x382535, 0x387382, 0x202f4f, 0xffeed2, 0xfbc648, 0x2d2935,
        ],
        (Hair::Wave, Hat::None, Cut::Blazer, Mark::Bow),
    ),
    look(
        "mn_resident_black_belt",
        false,
        [1.41, 1.05],
        [
            0xffbc8b, 0x332641, 0x325576, 0xefdfc0, 0x2d2b42, 0xe16c37, 0x363142,
        ],
        (Hair::Shag, Hat::Band, Cut::Gi, Mark::Cuffs),
    ),
    look(
        "mn_resident_clerk",
        false,
        [1.35, 0.97],
        [
            0xe69663, 0x482b33, 0x97d8d5, 0x254b62, 0x1d6964, 0xfbc954, 0x3d3540,
        ],
        (Hair::Wave, Hat::None, Cut::Work, Mark::Badge),
    ),
    look(
        "mn_resident_gentleman",
        false,
        [1.44, 0.99],
        [
            0xffbc8b, 0x605064, 0x505475, 0x2e3546, 0xe6e8e6, 0xb45142, 0x4e3432,
        ],
        (Hair::Crop, Hat::Alpine, Cut::Blazer, Mark::Mustache),
    ),
    look(
        "mn_resident_pokefan_f",
        true,
        [1.34, 1.04],
        [
            0xffdac2, 0xa25134, 0xe88649, 0x6b3344, 0xfff0c3, 0xfcce62, 0x672e2b,
        ],
        (Hair::Bob, Hat::None, Cut::Dress, Mark::Bag),
    ),
    look(
        "mn_resident_lass",
        true,
        [1.12, 0.95],
        [
            0x81402b, 0x43233b, 0xd86586, 0x533975, 0xffe9d7, 0xfbac49, 0x863245,
        ],
        (Hair::Braids, Hat::None, Cut::Skirt, Mark::Satchel),
    ),
    look(
        "mn_resident_nurse",
        true,
        [1.39, 0.98],
        [
            0xffbc8b, 0xcc496a, 0xfff9e9, 0xd05476, 0xf9d4d5, 0xd53158, 0xf4e2df,
        ],
        (Hair::Bun, Hat::Nurse, Cut::Dress, Mark::Medic),
    ),
    look(
        "mn_resident_granny",
        true,
        [1.25, 1.02],
        [
            0xbc714b, 0xe3dcdb, 0x8f608f, 0x493d61, 0xf1d9e0, 0xe5ad38, 0x4a3543,
        ],
        (Hair::Bun, Hat::None, Cut::Dress, Mark::Spectacles),
    ),
    look(
        "mn_resident_scientist",
        true,
        [1.40, 0.98],
        [
            0xa15a39, 0x2d2736, 0xf7f2e5, 0x283454, 0x684c94, 0x7edbd0, 0x453048,
        ],
        (Hair::Puffs, Hat::None, Cut::Coat, Mark::Spectacles),
    ),
    look(
        "mn_resident_youngster",
        false,
        [1.08, 0.96],
        [
            0xe69663, 0x5f392c, 0xb83649, 0x343e65, 0xf7d4a4, 0xf3ac46, 0xbd4938,
        ],
        (Hair::Shag, Hat::Cap, Cut::Shorts, Mark::Pack),
    ),
    look(
        "mn_resident_fishing_guru",
        false,
        [1.36, 1.08],
        [
            0xe69663, 0xe7c8a4, 0x438a72, 0x464e4a, 0xd8b27c, 0xf5b65f, 0x573831,
        ],
        (Hair::Fringe, Hat::Straw, Cut::Vest, Mark::Beard),
    ),
    look(
        "mn_resident_sailor",
        false,
        [1.40, 1.05],
        [
            0xffbc8b, 0x71402a, 0x244466, 0xe5e6d9, 0xf4f1eb, 0xd4573d, 0x303448,
        ],
        (Hair::Crop, Hat::Sailor, Cut::Jersey, Mark::Badge),
    ),
    look(
        "mn_resident_twin",
        true,
        [1.02, 0.94],
        [
            0xffbc8b, 0x673831, 0xe78242, 0xa3363a, 0xffe9bd, 0xfbcf50, 0x9c3f36,
        ],
        (Hair::Puffs, Hat::None, Cut::Dress, Mark::Bow),
    ),
    look(
        "mn_resident_cooltrainer_f",
        true,
        [1.36, 0.98],
        [
            0xbc714b, 0x38293f, 0x80559c, 0x2a2e52, 0xf3dccf, 0x5ed2c8, 0x5a386d,
        ],
        (Hair::Pony, Hat::Band, Cut::Track, Mark::Bag),
    ),
    look(
        "mn_resident_cooltrainer_m",
        false,
        [1.39, 1.02],
        [
            0xe69663, 0x2e354a, 0x237978, 0x233551, 0xe2edd6, 0xf6b453, 0x22616d,
        ],
        (Hair::Windswept, Hat::None, Cut::Jacket, Mark::Pack),
    ),
    look(
        "mn_resident_rocker",
        false,
        [1.37, 1.00],
        [
            0xbc714b, 0x3a3052, 0x373753, 0x282432, 0x7b416b, 0xf3c04d, 0x822644,
        ],
        (Hair::Hawk, Hat::None, Cut::Vest, Mark::Guitar),
    ),
    look(
        "mn_resident_beauty",
        true,
        [1.43, 0.96],
        [
            0xffbc8b, 0xb4522b, 0x248391, 0x185268, 0xbbe9d6, 0xffd553, 0x245865,
        ],
        (Hair::Mane, Hat::None, Cut::Dress, Mark::Earrings),
    ),
    look(
        "mn_resident_receptionist",
        true,
        [1.34, 0.95],
        [
            0x81402b, 0x34202b, 0x315789, 0x27335b, 0xf5f0e1, 0xd9515c, 0x2b2b39,
        ],
        (Hair::Bun, Hat::None, Cut::Blazer, Mark::Badge),
    ),
    look(
        "mn_resident_kimono_girl",
        true,
        [1.34, 0.96],
        [
            0xffdac2, 0x201c30, 0xb74159, 0x91294e, 0xf3d7b3, 0xf6b347, 0x892e3d,
        ],
        (Hair::Bun, Hat::None, Cut::Robe, Mark::Bow),
    ),
    look(
        "mn_resident_super_nerd",
        false,
        [1.25, 0.94],
        [
            0xbc714b, 0x2f313e, 0x437e8a, 0x775136, 0xffeccd, 0xe3b232, 0x493034,
        ],
        (Hair::Shag, Hat::None, Cut::Shirt, Mark::Spectacles),
    ),
    look(
        "mn_resident_gameboy_kid",
        false,
        [1.05, 0.93],
        [
            0x81402b, 0x312337, 0xf7b240, 0x304f6e, 0xf7e7bc, 0xbf503e, 0x3d4f69,
        ],
        (Hair::Crop, Hat::Backcap, Cut::Shorts, Mark::Game),
    ),
    look(
        "mn_resident_mom",
        true,
        [1.38, 1.00],
        [
            0xffbc8b, 0x82402d, 0x41856b, 0x384159, 0xf6e0b9, 0xd89137, 0x5d3a31,
        ],
        (Hair::Bob, Hat::None, Cut::Tunic, Mark::Pin),
    ),
    // Players
    look(
        "mn_player_m",
        false,
        [1.19, 0.99],
        [
            0xe69663, 0x2c2639, 0x246087, 0x293555, 0xfee5bb, 0xef5837, 0xc54534,
        ],
        (Hair::Shag, Hat::Cap, Cut::Jacket, Mark::Pack),
    ),
    look(
        "mn_player_f",
        true,
        [1.19, 0.97],
        [
            0xbc714b, 0x23304c, 0xd04c42, 0x294268, 0xffe9c3, 0x48bbbc, 0x228284,
        ],
        (Hair::Pony, Hat::Knit, Cut::Track, Mark::Pack),
    ),
    // Josie carries the same camera on the trail and in her challenge pose.
    look(
        "mn_trail_photographer",
        true,
        [1.24, 0.95],
        [
            0xffbc8b, 0xffd894, 0xbd612d, 0x323040, 0xffefcd, 0xd27b39, 0x472e29,
        ],
        (Hair::Shag, Hat::None, Cut::Vest, Mark::Pack),
    ),
    // Jo's named dialogue portrait has warm skin, auburn waves,
    // spectacles and a cranberry cardigan over a pale blouse. She is a resident,
    // not a random teacher or a battle-class look.
    look(
        "mn_story_jo",
        true,
        [1.38, 0.98],
        [
            0xffbb8b, 0x673735, 0x9a3b51, 0x29364b, 0xfff1d9, 0x9c533a, 0x4b3040,
        ],
        (Hair::Wave, Hat::None, Cut::Blazer, Mark::Spectacles),
    ),
];
