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
}

impl Berry {
    /// The full regional fruit catalog.
    pub const ALL: [Self; 8] = [
        Self::Blueberry,
        Self::Haskap,
        Self::Thimbleberry,
        Self::Juneberry,
        Self::Cranberry,
        Self::Gooseberry,
        Self::Raspberry,
        Self::Cloudberry,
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
