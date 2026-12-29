//! Shelving shared by the small family grocer and the department store.
//! Original wall stock sits back under a valance. The middle aisle has
//! a low lip in front so customers in the next aisle remain visible.

use bevy::math::{Quat, Vec3};

use super::{Prop, Suite};
use crate::mesh::SurfaceMeshData;

type Item = (Suite, &'static str, f32);

pub(in crate::mesh) struct Stand {
    base: (Suite, &'static str),
    item: Option<Item>,
    height: f32,
}

fn checkout(name: &str) -> Option<Stand> {
    let item = match name {
        "storeTill" | "storeRegister" => Some((Suite::Checkout, "Register", 1.)),
        "storeLedger" => Some((Suite::Library, "ledger", 0.908)),
        "storeWriting" => Some((Suite::Library, "note", 0.964)),
        "storeBell" | "storeChime" => Some((Suite::Stationery, "bell", 0.78)),
        "storeClear" => Some((Suite::Checkout, "Change", 1.)),
        "storeSprig" => Some((Suite::Florist, "sprouts", 0.779)),
        "storeCounter" | "storeEnd" => None,
        "storeFern" => {
            return Some(Stand {
                base: (Suite::Florist, "potleaf"),
                item: None,
                height: 0.,
            });
        }
        _ => return None,
    };
    let base = if matches!(name, "storeTill" | "storeRegister") { "TillStand" } else { "TillRail" };
    Some(Stand { base: (Suite::Checkout, base), item, height: 10.329 })
}

fn goods(name: &'static str) -> Option<(Suite, &'static str)> {
    use Suite::{Bakery, Chemist, DryGoods, Portage, Provisions, Specials, Sundries};

    Some(match name {
        "storeHarvest" | "storeBread" | "storePreserves" | "storeFlowers" => (Provisions, name),
        "storeFlasks" | "storeLetters" | "storeChest" | "storePack" | "storeRolls"
        | "storeLantern" => (DryGoods, name),
        "pack" => (DryGoods, "storePack"),
        "fieldBottles" => (DryGoods, "storeFlasks"),
        "post" => (DryGoods, "storeLetters"),
        "beacon" => (DryGoods, "storeLantern"),
        "jars" => (Provisions, "storePreserves"),
        "pansies" => (Provisions, "storeFlowers"),
        "baskets" => (Provisions, "storeHarvest"),
        "bread" => (Provisions, "storeBread"),
        "cord" | "linen" | "rolledMap" | "firewood" | "toolbox" | "waterproof" => (Portage, name),
        "cheese" | "toast" | "butter" | "berries" | "breadRoll" | "nest" => (Bakery, name),
        "soda" | "sparkling" | "tea" | "tins" => (Sundries, name),
        "vials" | "medicine" | "firstAid" => (Chemist, name),
        "discs" | "magnets" | "paintbox" | "bowls" => (Specials, name),
        "mittens" => (Suite::Sewing, "mitten"),
        "stitches" => (Suite::Sewing, "thread"),
        "spools" => (Suite::Sewing, "spools"),
        "books" => (Suite::Library, "stack"),
        "boots" | "float" | "bait" | "reel" => (Suite::Outfitter, name),
        "Vest" | "Ring" | "Vice" => (Suite::Returns, name),
        "gear" | "mallet" => (Suite::BenchTools, name),
        "kettle" => (Suite::Stoneware, name),
        "packages" => (Suite::BenchTools, "box"),
        "mplsBallPair" | "mplsMist" | "mplsCarbon" | "Balance" | "mplsCases" => {
            (Suite::Merchants, name)
        }
        "Mortar" | "Vitamins" => (Chemist, name),
        _ => return None,
    })
}

impl Prop {
    /// Use the same article as the matching indoor shop display.
    pub(in crate::mesh) fn merchandise(name: &'static str, origin: [f32; 3]) -> Option<Self> {
        let (suite, item) = goods(name)?;
        Some(Self::new(suite, item, origin))
    }
}

impl Stand {
    /// Samples rest directly on the shared island top.
    pub(in crate::mesh) fn sample(name: &'static str) -> Option<Item> {
        if let Some(stand) = checkout(name) {
            return stand.item;
        }
        let (suite, node) = goods(name)?;
        Some((suite, node, 1.))
    }

    /// A clerk's sample shares the same countertop height as the till.
    pub(in crate::mesh) fn counter(name: &'static str) -> Option<Self> {
        let stand = if let Some(counter) = checkout(name) {
            counter
        } else {
            let (suite, node) = goods(name)?;
            Stand {
                base: (Suite::Checkout, "TillRail"),
                item: Some((suite, node, 0.774)),
                height: 10.329,
            }
        };
        stand.complete().then_some(stand)
    }

    /// Assemble the stepped demonstration island only when all four
    /// samples and the floor's own brass sign are available.
    pub(in crate::mesh) fn island(
        out: &mut SurfaceMeshData,
        at: Vec3,
        unit: Vec3,
        sign: &str,
        names: [&'static str; 4],
    ) -> bool {
        let [Some(a), Some(b), Some(c), Some(d)] = names.map(goods) else { return false };
        let pieces = [a, b, c, d];
        if !Suite::Islands.has("Island") || !Suite::Islands.has(sign)
            || !pieces.iter().all(|(suite, node)| suite.has(node))
        {
            return false;
        }
        let place = |offset: Vec3| at + offset * unit;
        Suite::Islands.attach(out, "Island", at, unit, Quat::IDENTITY);
        Suite::Islands.attach(out, sign, place(Vec3::new(0., 7.558, -0.171)), unit, Quat::IDENTITY);
        for (i, (suite, node)) in pieces.into_iter().enumerate() {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let (height, z, scale) = if i < 2 {
                (11.252, -6.719, 0.796)
            } else {
                (8.097, 6.666, 0.739)
            };
            let center = place(Vec3::new(side * 6.988, height, z));
            suite.attach(out, node, center, unit * scale, Quat::from_rotation_y(side * 0.126));
        }
        true
    }

    pub(in crate::mesh) fn stocked(
        map: &str,
        name: &'static str,
        back: bool,
        low: bool,
    ) -> Option<Self> {
        let Some((suite, node)) = goods(name) else {
            return Self::counter(name);
        };
        let stand = {
            let warm = matches!(suite, Suite::Bakery | Suite::Provisions | Suite::Sundries)
                || map.starts_with("MnMankato") || map.starts_with("MnWinona");
            let (base, height, scale) = match (back, low) {
                (true, _) => (if warm { "Sundown" } else { "Backroom" }, 7.99, 0.898),
                (_, true) => (if warm { "Table" } else { "Bin" }, 4.36, 0.748),
                _ => (if warm { "Commode" } else { "Dresser" }, 7.677, 0.921),
            };
            let scale = if node == "storeLantern" && back { 0.802 } else { scale };
            Stand { base: (Suite::ShopFloor, base), item: Some((suite, node, scale)), height }
        };
        stand.complete().then_some(stand)
    }

    fn complete(&self) -> bool {
        self.base.0.has(self.base.1) && self.item.is_none_or(|(suite, name, _)| suite.has(name))
    }

    pub(in crate::mesh) fn attach(&self, out: &mut SurfaceMeshData, at: Vec3, unit: Vec3, turn: Quat) {
        let (suite, base) = self.base;
        suite.attach(out, base, at, unit, turn);
        if let Some((suite, node, scale)) = self.item {
            let front = if matches!(base, "Backroom" | "Sundown") { 1.557 } else { 0. };
            let offset = turn * Vec3::new(0., self.height, front);
            suite.attach(out, node, at + offset * unit, unit * scale, turn);
        }
    }
}
