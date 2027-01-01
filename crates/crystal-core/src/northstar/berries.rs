//! Shared identities for the route fruit, its Pack entry and its field art.

/// Fruit found on Minnesota routes. Its item ID survives the end of the day.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Berry {
    Blueberry,
    Haskap,
    Thimbleberry,
    Juneberry,
    Cranberry,
    Gooseberry,
    Raspberry,
    Cloudberry,
    WildStrawberry,
    BlackRaspberry,
    Buffaloberry,
    BlackCurrant,
    ArcticRaspberry,
    RedCurrant,
    Lingonberry,
    Blackberry,
    Hackberry,
    Bearberry,
    Nannyberry,
    Bunchberry,
    Wintergreen,
    Dewberry,
    Partridgeberry,
    Chokeberry,
}

impl Berry {
    /// The full regional fruit catalog.
    pub const ALL: [Self; 24] = [
        Self::Blueberry,
        Self::Haskap,
        Self::Thimbleberry,
        Self::Juneberry,
        Self::Cranberry,
        Self::Gooseberry,
        Self::Raspberry,
        Self::Cloudberry,
        Self::WildStrawberry,
        Self::BlackRaspberry,
        Self::Buffaloberry,
        Self::BlackCurrant,
        Self::ArcticRaspberry,
        Self::RedCurrant,
        Self::Lingonberry,
        Self::Blackberry,
        Self::Hackberry,
        Self::Bearberry,
        Self::Nannyberry,
        Self::Bunchberry,
        Self::Wintergreen,
        Self::Dewberry,
        Self::Partridgeberry,
        Self::Chokeberry,
    ];

    /// Stable inventory and held-item key, independent of the tree's location.
    pub fn item(self) -> &'static str {
        match self {
            Self::Blueberry => "MN_BLUEBERRY",
            Self::Haskap => "MN_HASKAP",
            Self::Thimbleberry => "MN_THIMBLEBERRY",
            Self::Juneberry => "MN_JUNEBERRY",
            Self::Cranberry => "MN_CRANBERRY",
            Self::Gooseberry => "MN_GOOSEBERRY",
            Self::Raspberry => "MN_RASPBERRY",
            Self::Cloudberry => "MN_CLOUDBERRY",
            Self::WildStrawberry => "MN_WILD_STRAWBERRY",
            Self::BlackRaspberry => "MN_BLACK_RASPBERRY",
            Self::Buffaloberry => "MN_BUFFALOBERRY",
            Self::BlackCurrant => "MN_BLACK_CURRANT",
            Self::ArcticRaspberry => "MN_ARCTIC_RASPBERRY",
            Self::RedCurrant => "MN_RED_CURRANT",
            Self::Lingonberry => "MN_LINGONBERRY",
            Self::Blackberry => "MN_BLACKBERRY",
            Self::Hackberry => "MN_HACKBERRY",
            Self::Bearberry => "MN_BEARBERRY",
            Self::Nannyberry => "MN_NANNYBERRY",
            Self::Bunchberry => "MN_BUNCHBERRY",
            Self::Wintergreen => "MN_WINTERGREEN",
            Self::Dewberry => "MN_DEWBERRY",
            Self::Partridgeberry => "MN_PARTRIDGEBERRY",
            Self::Chokeberry => "MN_CHOKEBERRY",
        }
    }

    /// Short name for native menus.
    pub fn name(self) -> &'static str {
        match self {
            Self::WildStrawberry => "STRAWBERRY",
            Self::BlackRaspberry => "BLACK RASP",
            Self::Buffaloberry => "BUFFALOBERRY",
            Self::BlackCurrant => "BLACK CURRANT",
            Self::ArcticRaspberry => "ARCTIC RASP",
            Self::RedCurrant => "RED CURRANT",
            Self::Lingonberry => "LINGONBERRY",
            Self::Blackberry => "BLACKBERRY",
            Self::Hackberry => "HACKBERRY",
            Self::Bearberry => "BEARBERRY",
            Self::Nannyberry => "NANNYBERRY",
            Self::Bunchberry => "BUNCHBERRY",
            Self::Wintergreen => "WINTERGREEN",
            Self::Dewberry => "DEWBERRY",
            Self::Partridgeberry => "PARTRIDGEBERRY",
            Self::Chokeberry => "CHOKEBERRY",
            _ => self.item().trim_start_matches("MN_"),
        }
    }

    /// Full field-guide name, including the local species qualifier.
    pub fn field_name(self) -> &'static str {
        match self {
            Self::WildStrawberry => "WILD STRAWBERRY",
            Self::BlackRaspberry => "BLACK RASPBERRY",
            Self::Buffaloberry => "SILVER BUFFALOBERRY",
            Self::BlackCurrant => "WILD BLACK CURRANT",
            Self::ArcticRaspberry => "ARCTIC RASPBERRY",
            Self::RedCurrant => "SWAMP RED CURRANT",
            Self::Chokeberry => "BLACK CHOKEBERRY",
            _ => self.name(),
        }
    }

    /// Amount restored by an HP berry, including its early-game floor.
    pub fn healing(self, max_hp: u16) -> Option<u16> {
        match self {
            Self::Blueberry => Some((max_hp / 8).max(15)),
            Self::WildStrawberry => Some((max_hp / 10).max(10)),
            Self::Thimbleberry => Some((max_hp / 4).max(30)),
            Self::Haskap => Some(20),
            _ => None,
        }
    }

    /// Whether a successful targeted cure also restores an eighth of max HP.
    pub fn targeted_cure(self) -> bool {
        matches!(self, Self::Raspberry | Self::Cranberry | Self::Juneberry | Self::Lingonberry)
    }

    /// Daily picking allowance per plant.
    pub fn yield_count(self) -> u16 {
        match self {
            Self::Buffaloberry | Self::ArcticRaspberry | Self::Lingonberry | Self::Cloudberry => 1,
            _ => 2,
        }
    }

    /// Identify a local berry without claiming generic fruit or prepared foods.
    pub fn from_item(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|berry| berry.item() == id)
    }

    /// Sunlit skin, flesh and shaded skin in sRGB for both views and the Pack.
    pub fn colors(self) -> [[u8; 3]; 3] {
        match self {
            Self::Blueberry => [[182, 228, 255], [80, 141, 255], [50, 51, 152]],
            Self::Haskap => [[207, 193, 255], [133, 98, 238], [66, 38, 150]],
            Self::Thimbleberry => [[255, 202, 140], [255, 77, 46], [170, 26, 48]],
            Self::Juneberry => [[255, 194, 234], [203, 92, 190], [105, 42, 120]],
            Self::Cranberry => [[255, 182, 182], [223, 33, 70], [119, 17, 61]],
            Self::Gooseberry => [[255, 255, 171], [209, 222, 64], [124, 123, 30]],
            Self::Raspberry => [[255, 195, 202], [255, 78, 132], [170, 28, 91]],
            Self::Cloudberry => [[255, 248, 160], [255, 175, 39], [188, 77, 27]],
            Self::WildStrawberry => [[247, 172, 174], [235, 49, 54], [129, 26, 29]],
            Self::BlackRaspberry => [[187, 170, 193], [85, 44, 102], [46, 24, 56]],
            Self::Buffaloberry => [[243, 183, 163], [225, 76, 26], [123, 41, 14]],
            Self::BlackCurrant => [[178, 171, 199], [64, 47, 115], [35, 25, 63]],
            Self::ArcticRaspberry => [[236, 171, 207], [208, 46, 135], [114, 25, 74]],
            Self::RedCurrant => [[252, 172, 174], [249, 49, 54], [136, 26, 29]],
            Self::Lingonberry => [[232, 164, 174], [198, 29, 54], [108, 15, 29]],
            Self::Blackberry => [[173, 173, 192], [50, 51, 99], [27, 28, 54]],
            Self::Hackberry => [[213, 190, 196], [151, 94, 108], [83, 51, 59]],
            Self::Bearberry => [[250, 181, 167], [244, 70, 35], [134, 38, 19]],
            Self::Nannyberry => [[177, 181, 209], [62, 72, 141], [34, 39, 77]],
            Self::Bunchberry => [[251, 174, 163], [245, 54, 27], [134, 29, 14]],
            Self::Wintergreen => [[237, 162, 181], [210, 24, 72], [115, 13, 39]],
            Self::Dewberry => [[179, 174, 203], [66, 54, 126], [36, 29, 69]],
            Self::Partridgeberry => [[243, 164, 171], [227, 28, 45], [124, 15, 24]],
            Self::Chokeberry => [[182, 169, 186], [73, 42, 83], [40, 23, 45]],
        }
    }
}

/// A presentation key only. Harvest state belongs to the tree's daily event flag.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct BerryTree {
    pub fruit: Berry,
    pub ripe: bool,
    pub snow: bool,
}

impl BerryTree {
    /// Model identity for a native field actor, including its current appearance.
    pub fn source(self) -> String {
        let crop = if self.ripe { "ripe" } else { "picked" };
        let ground = if self.snow { "snow" } else { "green" };
        format!("berry:{}:{crop}:{ground}", self.fruit.item())
    }

    /// Decode only complete regional tree identities published by the field.
    pub fn from_source(source: &str) -> Option<Self> {
        let (item, state) = source.strip_prefix("berry:")?.split_once(':')?;
        let fruit = Berry::from_item(item)?;
        let (ripe, snow) = match state {
            "ripe:green" => (true, false),
            "picked:green" => (false, false),
            "ripe:snow" => (true, true),
            "picked:snow" => (false, true),
            _ => return None,
        };
        Some(Self { fruit, ripe, snow })
    }
}
