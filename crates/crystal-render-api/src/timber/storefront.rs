//! Fitted shop counters on the original St. Paul and expanded Minneapolis plans.
//! Keep the map address because several adjacent fixtures share a stock drawing.

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shop {
    Cafe,
    Bakery,
    BerryStand,
    Mail,
    FoodHall,
    GardenStand,
    Crafts,
    Riverside,
    Coop,
    Garden,
    Market,
}

/// A single island, a section of counter or a shelf against the wall.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Display {
    Coffee,
    Sketchbook,
    Breakfast,
    Rolls,
    Loaves,
    Cakes,
    Blooms,
    Ferns,
    Potting,
    Sill,
    Orchard,
    Barrow,
    Picnic,
    Kettle,
    EastShelf,
    PottingShelf,
    Stove,
    Glasshouse,
    MarketWindow,
    Lockers,
    ParcelWindow,
    Jam,
    Lemonade,
    Shortcake,
    Post,
    Scales,
    Parcels,
    Lunch,
    Soup,
    Supper,
    Roses,
    Iris,
    Seedlings,
    Textiles,
    Weaving,
    Tailor,
    Packs,
    Canoe,
    Boots,
    Grain,
    Workshop,
    Bulk,
}

impl Display {
    /// Width and depth in walking squares.
    pub fn size(self) -> [usize; 2] {
        match self {
            Self::Sill | Self::EastShelf | Self::PottingShelf | Self::Stove => [1, 1],
            Self::Grain => [2, 1],
            Self::Barrow | Self::Bulk => [1, 2],
            _ => [2, 2],
        }
    }
}

use Display::{
    Barrow, Blooms, Boots, Breakfast, Bulk, Cakes, Canoe, Coffee, EastShelf, Ferns, Glasshouse,
    Grain, Iris, Jam, Kettle, Lemonade, Loaves, Lockers, Lunch, MarketWindow, Orchard, Packs,
    ParcelWindow, Parcels, Picnic, Post, Potting, Rolls, Roses, Scales, Seedlings, Shortcake, Sill,
    Sketchbook, Soup, Supper, Tailor, Textiles, Weaving, Workshop,
};
use Shop::{
    Bakery, BerryStand, Cafe, Coop, Crafts, FoodHall, Garden, GardenStand, Mail, Market, Riverside,
};

// Original metatile, northwest walking square and fitted display.
// Each fixture stays inside one metatile, including the half-width barrow.
const SITES: &[(Shop, u16, usize, usize, Display)] = &[
    (Cafe, 0x4a, 4, 4, Coffee),
    (Cafe, 0x4b, 6, 4, Sketchbook),
    (Cafe, 0x4c, 8, 4, Breakfast),
    (Bakery, 0x4a, 4, 4, Rolls),
    (Bakery, 0x4b, 6, 4, Loaves),
    (Bakery, 0x4c, 8, 4, Cakes),
    (BerryStand, 0x4a, 4, 4, Jam),
    (BerryStand, 0x4b, 6, 4, Lemonade),
    (BerryStand, 0x4c, 8, 4, Shortcake),
    (Mail, 0x4a, 4, 4, Post),
    (Mail, 0x4b, 6, 4, Scales),
    (Mail, 0x4c, 8, 4, Parcels),
    (FoodHall, 0x4a, 4, 4, Lunch),
    (FoodHall, 0x4b, 6, 4, Soup),
    (FoodHall, 0x4c, 8, 4, Supper),
    (GardenStand, 0x4a, 4, 4, Roses),
    (GardenStand, 0x4b, 6, 4, Iris),
    (GardenStand, 0x4c, 8, 4, Seedlings),
    (Crafts, 0x4a, 4, 4, Textiles),
    (Crafts, 0x4b, 6, 4, Weaving),
    (Crafts, 0x4c, 8, 4, Tailor),
    (Riverside, 0x4a, 4, 4, Packs),
    (Riverside, 0x4b, 6, 4, Canoe),
    (Riverside, 0x4c, 8, 4, Boots),
    (Coop, 0x1c, 12, 0, Lockers),
    (Coop, 0x1c, 14, 0, ParcelWindow),
    (Coop, 0x03, 4, 4, Grain),
    (Coop, 0x4b, 8, 4, Scales),
    (Coop, 0x4c, 11, 4, Bulk),
    (Coop, 0x4a, 14, 4, Workshop),
    (Garden, 0x4a, 4, 4, Blooms),
    (Garden, 0x4b, 8, 4, Ferns),
    (Garden, 0x1c, 12, 4, Potting),
    (Garden, 0x44, 4, 1, Sill),
    (Garden, 0x44, 5, 1, Sill),
    (Garden, 0x45, 6, 1, Sill),
    (Garden, 0x45, 7, 1, Sill),
    (Garden, 0x46, 8, 1, Sill),
    (Garden, 0x47, 10, 1, Sill),
    (Garden, 0x47, 11, 1, Sill),
    (Garden, 0x1c, 12, 0, Glasshouse),
    (Garden, 0x1c, 14, 0, Glasshouse),
    (Garden, 0x1c, 16, 0, Glasshouse),
    (Garden, 0x4c, 17, 4, Display::PottingShelf),
    (Garden, 0x4c, 17, 5, Display::PottingShelf),
    (Market, 0x1c, 12, 0, MarketWindow),
    (Market, 0x1c, 14, 0, MarketWindow),
    (Market, 0x4a, 4, 4, Orchard),
    (Market, 0x4c, 9, 4, Barrow),
    (Market, 0x4b, 12, 4, Picnic),
    (Market, 0x1c, 12, 6, Kettle),
    (Market, 0x20, 15, 3, EastShelf),
    (Market, 0x20, 15, 4, EastShelf),
    (Market, 0x20, 15, 5, EastShelf),
    (Market, 0x4d, 15, 6, EastShelf),
    (Market, 0x4d, 15, 7, Display::Stove),
];

// Four quadrant tags per site, beyond the residential fittings.
const BASE: u16 = 0x1900;

/// Select only installed shop plans. The caller supplies metatile dimensions,
/// the live metatile ID and a solid 16px square.
pub fn tag(map: &str, bank: &str, size: [usize; 2], block: u16, at: [usize; 2]) -> Option<u16> {
    let shop = match (map, bank, size) {
        ("MnStPaulLowertownCafe", "mn_shop_stpaullowertowncafe", [6, 4]) => Cafe,
        ("MnStPaulWestSeventhBakery", "mn_shop_stpaulwestseventhbakery", [6, 4]) => Bakery,
        ("MnStPaulFairBerrySnack", "mn_shop_stpaulfairberrysnack", [6, 4]) => BerryStand,
        ("MnStPaulFairFestivalMail", "mn_shop_stpaulfairfestivalmail", [6, 4]) => Mail,
        ("MnStPaulFairFoodHall", "mn_shop_stpaulfairfoodhall", [6, 4]) => FoodHall,
        ("MnStPaulFairGardenStand", "mn_shop_stpaulfairgardenstand", [6, 4]) => GardenStand,
        ("MnStPaulLowertownCrafts", "mn_shop_stpaullowertowncrafts", [6, 4]) => Crafts,
        ("MnStPaulRiversideSupplies", "mn_shop_stpaulriversidesupplies", [6, 4]) => Riverside,
        ("MnMinneapolisSupplyCoop", "mn_shop_minneapolissupplycoop", [8, 4]) => Coop,
        ("MnMinneapolisGardenShop", "mn_shop_minneapolisgardenshop", [9, 4]) => Garden,
        ("MnMinneapolisSouthMarket", "mn_shop_minneapolissouthmarket", [8, 4]) => Market,
        _ => return None,
    };
    let [x, y] = at;
    let index = SITES.iter().position(|&(room, id, west, north, piece)| {
        let [w, d] = piece.size();
        room == shop
            && id == block
            && (west..west + w).contains(&x)
            && (north..north + d).contains(&y)
    })?;
    let (_, _, west, north, _) = SITES[index];
    Some(BASE + (4 * index + 2 * (y - north) + x - west) as u16)
}

/// Recover the display, its map position and the offset within its footprint.
pub fn section(tag: u16) -> Option<(Display, [usize; 2], [usize; 2])> {
    let slot = usize::from(tag.checked_sub(BASE)?);
    let &(_, _, x, y, piece) = SITES.get(slot / 4)?;
    let offset = [slot % 2, slot / 2 % 2];
    let [w, d] = piece.size();
    (offset[0] < w && offset[1] < d).then_some((piece, [x, y], offset))
}
