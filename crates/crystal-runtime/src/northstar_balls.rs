//! Regional Mart stock for verified Minnesota packs, before snapshot caching.

use crystal_assets::GameDataSet;
use crystal_core::battle::capture::{CaptureBallRule, NORTHSTAR_BALLS, SPECIALTY_BALLS};
use crystal_core::models::Item;

const PRICE: u16 = 1_000;
const MULTIPLIER: u16 = 3;
const MART_CAPACITY: usize = 16;

fn register(data: &mut GameDataSet, id: &str, description: String, bonus: (u16, u16)) -> bool {
    // A pack can own its own balls, including their price and battle rules.
    if data.items.contains_key(id)
        || data.capture_rules.ball_rules.contains_key(id)
        || data.capture_rules.guaranteed_capture_balls.contains(id)
    {
        return false;
    }
    let (Some(ball), Some(rule)) = (
        data.items.get("POKE_BALL"),
        data.capture_rules.ball_rules.get("POKE_BALL"),
    ) else {
        return false;
    };
    let item = Item {
        script_name: id.into(),
        name: id.replace('_', " "),
        description,
        price: PRICE,
        ..ball.clone()
    };
    let rule = CaptureBallRule {
        multiplier_numerator: bonus.0,
        multiplier_denominator: bonus.1,
        ..rule.clone()
    };
    data.items.insert(id.into(), item);
    data.capture_rules.ball_rules.insert(id.into(), rule);
    true
}

pub(super) fn apply(data: &mut GameDataSet) {
    if data.minnesota_dex_members().next().is_none() {
        return;
    }
    for (id, types) in NORTHSTAR_BALLS {
        let description = format!("{MULTIPLIER}x catch rate for\n{}", types.join(" or "));
        if !register(data, id, description, (MULTIPLIER, 1)) {
            continue;
        }

        // Append so existing purchase cursors still address the original stock.
        for (mart, stock) in &mut data.marts.0 {
            if mart.starts_with("MART_MN_")
                && stock.len() < MART_CAPACITY
                && stock
                    .iter()
                    .any(|item| matches!(item.as_str(), "POKE_BALL" | "GREAT_BALL" | "ULTRA_BALL"))
            {
                stock.push(id.into());
            }
        }
    }
}

// Make the first fishing ball easy to find. Later stops sell a couple of
// alternatives for the kinds of trips that start in that town.
const COUNTERS: &[(&str, &[&str])] = &[
    ("MART_MN_WINONA", &["LURE_BALL", "NET_BALL"]),
    ("MART_MN_ROCHESTER", &["QUICK_BALL", "REPEAT_BALL"]),
    ("MART_MN_MANKATO", &["DUSK_BALL", "TIMER_BALL"]),
    ("MART_MN_MINNEAPOLIS", &["QUICK_BALL", "DREAM_BALL"]),
    ("MART_MN_ST_PAUL", &["REPEAT_BALL", "TIMER_BALL"]),
    ("MART_MN_ST_CLOUD", &["DREAM_BALL", "NET_BALL"]),
    ("MART_MN_BRAINERD", &["LURE_BALL", "DIVE_BALL"]),
    ("MART_MN_MOORHEAD", &["QUICK_BALL", "REPEAT_BALL"]),
    ("MART_MN_DETROIT_LAKES", &["LURE_BALL", "NET_BALL"]),
    ("MART_MN_BEMIDJI", &["DIVE_BALL", "DUSK_BALL"]),
    ("MART_MN_GRAND_RAPIDS", &["TIMER_BALL", "DREAM_BALL"]),
    ("MART_MN_DULUTH", &["DIVE_BALL", "QUICK_BALL"]),
    ("MART_MN_ELY", &["DUSK_BALL", "TIMER_BALL"]),
    ("MART_MN_GRAND_MARAIS", &["NET_BALL", "DIVE_BALL"]),
    ("MART_MN_INTERNATIONAL_FALLS", &["DUSK_BALL", "REPEAT_BALL"]),
    ("MART_MN_LEAGUE", &["TIMER_BALL", "QUICK_BALL"]),
    // Tackle, canoe and dock supplies. Several already sell Lure Balls.
    (
        "MART_MN_CEDAR_TACKLE",
        &["LURE_BALL", "NET_BALL", "DIVE_BALL"],
    ),
    (
        "MART_MN_FALLS_TACKLE",
        &["LURE_BALL", "NET_BALL", "DIVE_BALL"],
    ),
    ("MART_MN_QT_LEECH", &["NET_BALL", "DUSK_BALL"]),
    ("MART_MN_QT_CANOE", &["DIVE_BALL", "NET_BALL"]),
    (
        "MART_MN_DULUTH_X_DOCKSUPPLIES_F1_HOST",
        &["LURE_BALL", "DIVE_BALL"],
    ),
    ("MART_WCN_LEECH", &["DIVE_BALL", "NET_BALL"]),
    ("MART_WCN_MILLE", &["DUSK_BALL", "DIVE_BALL"]),
    // Existing field suppliers, including the park birder and cave counters.
    ("MART_MN_QT_BIRDER", &["QUICK_BALL", "REPEAT_BALL"]),
    ("MART_MN_QT_COLD_GEAR", &["DUSK_BALL", "TIMER_BALL"]),
    ("MART_MN_QT_PRAIRIE", &["NET_BALL", "DREAM_BALL"]),
    (
        "MART_MN_RED_RIVER_FIELD_SUPPLIES",
        &["LURE_BALL", "NET_BALL"],
    ),
    ("MART_WCN_MARAIS", &["REPEAT_BALL", "TIMER_BALL"]),
    ("MART_WCN_DETROIT", &["DUSK_BALL", "DREAM_BALL"]),
    ("MART_WCN_ELY", &["DUSK_BALL", "QUICK_BALL"]),
];

/// Run after the regional interiors have installed their actual shop IDs.
/// Never manufacture a counter or replace the merchant's original goods.
pub(super) fn stock_outfitters(data: &mut GameDataSet) {
    if data.minnesota_dex_members().next().is_none() {
        return;
    }
    for ball in SPECIALTY_BALLS {
        register(data, ball.id, ball.description.into(), ball.max_bonus);
    }
    // Some base packs list the fishing reward with no retail value.
    if let Some(lure) = data.items.get_mut("LURE_BALL")
        && lure.price == 0
    {
        lure.price = 600;
    }
    for &(mart, additions) in COUNTERS {
        let Some(stock) = data.marts.0.get_mut(mart) else {
            continue;
        };
        for &id in additions {
            if stock.len() < MART_CAPACITY
                && !stock.iter().any(|entry| entry == id)
                && data
                    .items
                    .get(id)
                    .is_some_and(|item| item.price > 0 && item.battle_capture_ball == Some(true))
                && data.capture_rules.ball_rules.contains_key(id)
            {
                stock.push(id.into());
            }
        }
    }
}
