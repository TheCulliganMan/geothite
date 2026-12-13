//! Regional Mart stock for verified Minnesota packs, before snapshot caching.

use crystal_assets::GameDataSet;
use crystal_core::battle::capture::{CaptureBallRule, NORTHSTAR_BALLS};
use crystal_core::models::Item;

const PRICE: u16 = 1_000;
const MULTIPLIER: u16 = 3;
const MART_CAPACITY: usize = 16;

pub(super) fn apply(data: &mut GameDataSet) {
    if data.minnesota_dex_members().next().is_none() {
        return;
    }
    for (id, types) in NORTHSTAR_BALLS {
        // Leave pack-authored items, rules and their distribution intact.
        if data.items.contains_key(id)
            || data.capture_rules.ball_rules.contains_key(id)
            || data.capture_rules.guaranteed_capture_balls.contains(id)
        {
            continue;
        }
        let (Some(ball), Some(rule)) = (
            data.items.get("POKE_BALL"),
            data.capture_rules.ball_rules.get("POKE_BALL"),
        ) else {
            return;
        };
        let item = Item {
            script_name: id.into(),
            name: id.replace('_', " "),
            description: format!("{MULTIPLIER}x catch rate for\n{}", types.join(" or ")),
            price: PRICE,
            ..ball.clone()
        };
        let rule = CaptureBallRule {
            multiplier_numerator: MULTIPLIER,
            multiplier_denominator: 1,
            ..rule.clone()
        };
        data.items.insert(id.into(), item);
        data.capture_rules.ball_rules.insert(id.into(), rule);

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
