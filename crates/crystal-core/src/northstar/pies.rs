//! The North Shore baker's recipe book. Only the filling determines a standard pie.
use super::berries::Berry;
use crate::models::Stat;

/// Flavor order is also the order of the baker's ingredient menu.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Flavor {
    Sweet, Bold, Bright, Tart, Earthy, Mellow, Fresh, Rich,
}

impl Flavor {
    /// Each row offers three interchangeable ingredients.
    pub const ALL: [Self; 8] = [
        Self::Sweet, Self::Bold, Self::Bright, Self::Tart, Self::Earthy, Self::Mellow, Self::Fresh, Self::Rich,
    ];

    /// Fruit in this flavor group.
    pub fn fruit(self) -> [Berry; 3] {
        match self {
            Self::Sweet => [Berry::Blueberry, Berry::WildStrawberry, Berry::Thimbleberry],
            Self::Bold => [Berry::Raspberry, Berry::BlackRaspberry, Berry::Buffaloberry],
            Self::Bright => [Berry::Haskap, Berry::BlackCurrant, Berry::ArcticRaspberry],
            Self::Tart => [Berry::Juneberry, Berry::RedCurrant, Berry::Lingonberry],
            Self::Earthy => [Berry::Blackberry, Berry::Hackberry, Berry::Bearberry],
            Self::Mellow => [Berry::Gooseberry, Berry::Nannyberry, Berry::Bunchberry],
            Self::Fresh => [Berry::Cranberry, Berry::Wintergreen, Berry::Cloudberry],
            Self::Rich => [Berry::Dewberry, Berry::Partridgeberry, Berry::Chokeberry],
        }
    }

    /// Brief name on a recipe card.
    pub fn label(self) -> &'static str {
        match self {
            Self::Sweet => "SWEET",
            Self::Bold => "BOLD",
            Self::Bright => "BRIGHT",
            Self::Tart => "TART",
            Self::Earthy => "EARTHY",
            Self::Mellow => "MELLOW",
            Self::Fresh => "FRESH",
            Self::Rich => "RICH",
        }
    }

    /// Held stat raised one stage, if any.
    pub fn stat(self) -> Option<Stat> {
        match self {
            Self::Bold => Some(Stat::Attack),
            Self::Bright => Some(Stat::SpecialAttack),
            Self::Tart => Some(Stat::Speed),
            Self::Earthy => Some(Stat::Defense),
            Self::Mellow => Some(Stat::SpecialDefense),
            _ => None,
        }
    }

    /// Held effect in the Pack.
    pub fn effect(self) -> &'static str {
        match self {
            Self::Sweet => "3/8 HP",
            Self::Bold => "ATK+1",
            Self::Bright => "SPA+1",
            Self::Tart => "SPD+1",
            Self::Earthy => "DEF+1",
            Self::Mellow => "SDF+1",
            Self::Fresh => "CURE",
            Self::Rich => "5 PP",
        }
    }
}

impl Berry {
    /// Baking flavor, independent of the raw berry's effect.
    pub fn flavor(self) -> Flavor {
        Flavor::ALL.into_iter().find(|f| f.fruit().contains(&self))
            .expect("every route berry has a filling")
    }
}

/// Specialties each have an independent trigger.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Filling {
    Pair(Flavor, Flavor),
    SplitRock, Driftless, RedRiver, MillCity, TwinPorts, Itasca, Gunflint, NorthernLights,
}

/// An inventory identity and its held effect.
#[derive(Clone, Copy, Debug)]
pub struct Pie {
    pub id: &'static str,
    pub name: &'static str,
    pub filling: Filling,
}

impl Pie {
    /// All stackable two-fruit products.
    pub const STANDARD: [Self; 36] = [
        Self { id: "MN_PIE_SWEET", name: "SWEET PIE", filling: Filling::Pair(Flavor::Sweet, Flavor::Sweet) },
        Self { id: "MN_PIE_HAYRIDE", name: "HAYRIDE PIE", filling: Filling::Pair(Flavor::Sweet, Flavor::Bold) },
        Self { id: "MN_PIE_SUNRISE", name: "SUNRISE PIE", filling: Filling::Pair(Flavor::Sweet, Flavor::Bright) },
        Self { id: "MN_PIE_TAILWIND", name: "TAILWIND PIE", filling: Filling::Pair(Flavor::Sweet, Flavor::Tart) },
        Self { id: "MN_PIE_STONE_ARCH", name: "STONE ARCH PIE", filling: Filling::Pair(Flavor::Sweet, Flavor::Earthy) },
        Self { id: "MN_PIE_STILLWATER", name: "STILLWATER PIE", filling: Filling::Pair(Flavor::Sweet, Flavor::Mellow) },
        Self { id: "MN_PIE_SPRINGWATER", name: "SPRINGWATER PIE", filling: Filling::Pair(Flavor::Sweet, Flavor::Fresh) },
        Self { id: "MN_PIE_LUNCHBOX", name: "LUNCHBOX PIE", filling: Filling::Pair(Flavor::Sweet, Flavor::Rich) },
        Self { id: "MN_PIE_BOLD", name: "BOLD PIE", filling: Filling::Pair(Flavor::Bold, Flavor::Bold) },
        Self { id: "MN_PIE_TWIN_MILL", name: "TWIN MILL PIE", filling: Filling::Pair(Flavor::Bold, Flavor::Bright) },
        Self { id: "MN_PIE_BREAKAWAY", name: "BREAKAWAY PIE", filling: Filling::Pair(Flavor::Bold, Flavor::Tart) },
        Self { id: "MN_PIE_IRON_RANGE", name: "IRON RANGE PIE", filling: Filling::Pair(Flavor::Bold, Flavor::Earthy) },
        Self { id: "MN_PIE_BISON", name: "BISON PIE", filling: Filling::Pair(Flavor::Bold, Flavor::Mellow) },
        Self { id: "MN_PIE_CAMPFIRE", name: "CAMPFIRE PIE", filling: Filling::Pair(Flavor::Bold, Flavor::Fresh) },
        Self { id: "MN_PIE_LOG_DRIVE", name: "LOG DRIVE PIE", filling: Filling::Pair(Flavor::Bold, Flavor::Rich) },
        Self { id: "MN_PIE_BRIGHT", name: "BRIGHT PIE", filling: Filling::Pair(Flavor::Bright, Flavor::Bright) },
        Self { id: "MN_PIE_FIREFLY", name: "FIREFLY PIE", filling: Filling::Pair(Flavor::Bright, Flavor::Tart) },
        Self { id: "MN_PIE_FLINT", name: "FLINT PIE", filling: Filling::Pair(Flavor::Bright, Flavor::Earthy) },
        Self { id: "MN_PIE_MOONRISE", name: "MOONRISE PIE", filling: Filling::Pair(Flavor::Bright, Flavor::Mellow) },
        Self { id: "MN_PIE_SKYLIGHT", name: "SKYLIGHT PIE", filling: Filling::Pair(Flavor::Bright, Flavor::Fresh) },
        Self { id: "MN_PIE_LANTERN", name: "LANTERN PIE", filling: Filling::Pair(Flavor::Bright, Flavor::Rich) },
        Self { id: "MN_PIE_TART", name: "TART PIE", filling: Filling::Pair(Flavor::Tart, Flavor::Tart) },
        Self { id: "MN_PIE_SWITCHBACK", name: "SWITCHBACK PIE", filling: Filling::Pair(Flavor::Tart, Flavor::Earthy) },
        Self { id: "MN_PIE_KITE", name: "KITE PIE", filling: Filling::Pair(Flavor::Tart, Flavor::Mellow) },
        Self { id: "MN_PIE_RAPIDS", name: "RAPIDS PIE", filling: Filling::Pair(Flavor::Tart, Flavor::Fresh) },
        Self { id: "MN_PIE_PORTAGE", name: "PORTAGE PIE", filling: Filling::Pair(Flavor::Tart, Flavor::Rich) },
        Self { id: "MN_PIE_EARTHY", name: "EARTHY PIE", filling: Filling::Pair(Flavor::Earthy, Flavor::Earthy) },
        Self { id: "MN_PIE_BEDROCK", name: "BEDROCK PIE", filling: Filling::Pair(Flavor::Earthy, Flavor::Mellow) },
        Self { id: "MN_PIE_CEDAR", name: "CEDAR PIE", filling: Filling::Pair(Flavor::Earthy, Flavor::Fresh) },
        Self { id: "MN_PIE_TIN_PAIL", name: "TIN PAIL PIE", filling: Filling::Pair(Flavor::Earthy, Flavor::Rich) },
        Self { id: "MN_PIE_MELLOW", name: "MELLOW PIE", filling: Filling::Pair(Flavor::Mellow, Flavor::Mellow) },
        Self { id: "MN_PIE_CLEAR_LAKE", name: "CLEAR LAKE PIE", filling: Filling::Pair(Flavor::Mellow, Flavor::Fresh) },
        Self { id: "MN_PIE_CABIN", name: "CABIN PIE", filling: Filling::Pair(Flavor::Mellow, Flavor::Rich) },
        Self { id: "MN_PIE_FRESH", name: "FRESH PIE", filling: Filling::Pair(Flavor::Fresh, Flavor::Fresh) },
        Self { id: "MN_PIE_SNOWMELT", name: "SNOWMELT PIE", filling: Filling::Pair(Flavor::Fresh, Flavor::Rich) },
        Self { id: "MN_PIE_RICH", name: "RICH PIE", filling: Filling::Pair(Flavor::Rich, Flavor::Rich) },
    ];

    /// House recipes in menu order, with one of each required ingredient.
    pub const HOUSE: [(Self, [Berry; 3]); 8] = [
        (Self { id: "MN_PIE_SPLIT_ROCK", name: "SPLIT ROCK PIE", filling: Filling::SplitRock },
            [Berry::Blueberry, Berry::Thimbleberry, Berry::Lingonberry]),
        (Self { id: "MN_PIE_DRIFTLESS", name: "DRIFTLESS PIE", filling: Filling::Driftless },
            [Berry::WildStrawberry, Berry::BlackRaspberry, Berry::Dewberry]),
        (Self { id: "MN_PIE_RED_RIVER", name: "RED RIVER PIE", filling: Filling::RedRiver },
            [Berry::Buffaloberry, Berry::Chokeberry, Berry::Gooseberry]),
        (Self { id: "MN_PIE_MILL_CITY", name: "MILL CITY PIE", filling: Filling::MillCity },
            [Berry::Raspberry, Berry::Hackberry, Berry::Blackberry]),
        (Self { id: "MN_PIE_TWIN_PORTS", name: "TWIN PORTS PIE", filling: Filling::TwinPorts },
            [Berry::Haskap, Berry::Juneberry, Berry::Nannyberry]),
        (Self { id: "MN_PIE_ITASCA", name: "ITASCA PIE", filling: Filling::Itasca },
            [Berry::Cloudberry, Berry::Cranberry, Berry::RedCurrant]),
        (Self { id: "MN_PIE_GUNFLINT", name: "GUNFLINT PIE", filling: Filling::Gunflint },
            [Berry::Wintergreen, Berry::Bunchberry, Berry::Partridgeberry]),
        (Self { id: "MN_PIE_NORTHERN_LIGHTS", name: "NORTHERN LIGHTS PIE", filling: Filling::NorthernLights },
            [Berry::ArcticRaspberry, Berry::Bearberry, Berry::BlackCurrant]),
    ];

    /// All valid products, including the eight house recipes.
    pub fn all() -> impl Iterator<Item = Self> {
        Self::STANDARD.into_iter().chain(Self::HOUSE.into_iter().map(|(p, _)| p))
    }

    /// Resolve an exact inventory ID. The existing blueberry slice stays separate.
    pub fn from_item(id: &str) -> Option<Self> {
        if !id.starts_with("MN_PIE_") {
            return None;
        }
        Self::all().find(|p| p.id == id)
    }

    /// Choose the same product whichever berry goes in first.
    pub fn mix(first: Berry, second: Berry) -> Self {
        let (a, b) = (first.flavor(), second.flavor());
        Self::STANDARD.into_iter().find(|p| p.filling == Filling::Pair(a.min(b), a.max(b)))
            .expect("the recipe book covers all flavor pairs")
    }

    /// Fee for one portable serving.
    pub fn fee(self) -> u32 {
        match self.filling {
            Filling::Pair(a, b) if a == b => 100,
            Filling::Pair(..) => 150,
            _ => 250,
        }
    }

    /// Whether the pie includes this flavor's regular bonus.
    pub fn has(self, flavor: Flavor) -> bool {
        matches!(self.filling, Filling::Pair(a, b) if a == flavor || b == flavor)
    }

    /// HP returned by a manual serving.
    pub fn recovery(self, max_hp: u16) -> u16 {
        if self.has(Flavor::Sweet) {
            (u32::from(max_hp) * 3 / 8).max(1) as u16
        } else {
            (max_hp / 4).max(1)
        }
    }

    /// Two native lines describing the held effect.
    pub fn description(self) -> String {
        match self.filling {
            Filling::Pair(a, b) => {
                let hp = if self.has(Flavor::Sweet) { "3/8" } else { "1/4" };
                let at = if a == b { "2/3" } else { "1/2" };
                let perks = match (a, b) {
                    (Flavor::Sweet, Flavor::Sweet) => "Sweet filling.".into(),
                    (Flavor::Sweet, _) => b.effect().into(),
                    _ if a == b => a.effect().into(),
                    _ => format!("{} {}", a.effect(), b.effect()),
                };
                format!("Below {at}: {hp} HP\n{perks}")
            }
            Filling::SplitRock => "At 1/4: half HP,\nclear stat drops.".into(),
            Filling::Driftless => "Super hit: 1/4 HP\nand Speed +1.".into(),
            Filling::RedRiver => "Foe drop: reset,\n1/8 HP, Atk +1.".into(),
            Filling::MillCity => "On KO: 1/3 HP,\nclear stat drops.".into(),
            Filling::TwinPorts => "Low: 1/4 to pair,\n3/8 if alone.".into(),
            Filling::Itasca => "Foe status: cure\nand heal 1/4 HP.".into(),
            Filling::Gunflint => "At 0 PP: +5 all,\nheal 1/4 HP.".into(),
            Filling::NorthernLights => "At 1/4: 1/8 HP,\nAtk, SpA, Spe +1.".into(),
        }
    }
}

/// Reserve a Pack slot only for an actual catalog entry.
pub fn pail_item(id: &str) -> bool {
    id.starts_with("MN_") && (Berry::from_item(id).is_some() || Pie::from_item(id).is_some())
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, HashSet};

    use super::{Berry, Flavor, Pie, pail_item};

    #[test]
    fn every_fruit_belongs_to_one_flavor_and_one_house_recipe() {
        let catalog = Berry::ALL.into_iter().collect::<HashSet<_>>();
        assert_eq!(catalog.len(), 24);
        assert_eq!(Flavor::ALL.into_iter().flat_map(Flavor::fruit).collect::<HashSet<_>>(), catalog);
        assert_eq!(Pie::HOUSE.into_iter().flat_map(|(_, fruits)| fruits).collect::<HashSet<_>>(), catalog);
        let ids = Pie::all().map(|pie| pie.id).collect::<HashSet<_>>();
        assert_eq!(ids.len(), 44);
        assert!(ids.into_iter().all(pail_item));
        assert!(!pail_item("MN_BLUEBERRY_SLICE"));
    }

    #[test]
    fn all_three_hundred_pairs_stack_by_flavor_in_either_order() {
        let mut results = BTreeMap::new();
        for (i, a) in Berry::ALL.into_iter().enumerate() {
            for &b in &Berry::ALL[i..] {
                let pie = Pie::mix(a, b);
                assert_eq!(pie.id, Pie::mix(b, a).id);
                assert_eq!(pie.fee(), if a.flavor() == b.flavor() { 100 } else { 150 });
                *results.entry(pie.id).or_insert(0usize) += 1;
            }
        }
        assert_eq!(results.len(), 36);
        assert_eq!(results.values().sum::<usize>(), 300);
        for pie in Pie::STANDARD {
            assert_eq!(results[pie.id], if pie.fee() == 100 { 6 } else { 9 });
        }
    }
}
