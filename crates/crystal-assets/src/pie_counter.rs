//! The bakery owns the pie iron. All charges happen at the final menu choice.
mod receipt;
mod scripts;

use anyhow::{Result, ensure};
use crystal_core::models::Bag;
use crystal_core::northstar::berries::Berry;
use crystal_core::northstar::pies::{Filling, Flavor, Pie};
use crystal_core::state::GameState;

use crate::GameDataSet;

pub(crate) const ROOM: &str = "MnNorthShorePieShop";
const ORDER: &str = "wMnPieOrder";
const COUNT: &str = "wMnPieCount";
const RESULT: &str = "wMnPieResult";
const SAMPLE: &str = "wMnPieLesson";

pub(crate) fn install(data: &mut GameDataSet) -> Result<()> {
    scripts::install(data)
}

fn value<'a>(state: &'a GameState, key: &str) -> &'a str {
    state.script_runtime.memory.get(key).map_or("", String::as_str)
}

fn remember(state: &mut GameState, key: &str, value: &str) {
    state.script_runtime.memory.insert(key.into(), value.into());
}

fn recipe(state: &GameState) -> Option<(Pie, Vec<Berry>)> {
    let ingredients = fruit_list(value(state, ORDER))?;
    let pie = match ingredients.as_slice() {
        [a, b] => Pie::mix(*a, *b),
        [_, _, _] => Pie::HOUSE.into_iter().find(|(_, fruit)| fruit.as_slice() == ingredients.as_slice())?.0,
        _ => return None,
    };
    Some((pie, ingredients))
}

fn fruit_list(ids: &str) -> Option<Vec<Berry>> {
    ids.split_whitespace().map(Berry::from_item).collect()
}

fn size(state: &GameState) -> u16 {
    value(state, COUNT).parse::<u16>().unwrap_or(1).clamp(1, 10)
}

fn known(state: &GameState, berry: Berry) -> bool {
    value(state, &format!("wPicked_{}", berry.item())) == "1"
        || state.bag.items.get(berry.item()).is_some()
        || state.bag.pc_items.get(berry.item()).is_some()
        || state.storage.party.pokemon.iter()
            .chain(state.storage.pc_boxes.iter().flat_map(|pc| &pc.pokemon))
            .flatten()
            .any(|mon| mon.item.as_deref() == Some(berry.item()))
}

fn unlock(state: &GameState, pie: Pie) -> Option<&'static str> {
    let badge = |id: &str| state.flags.event_flags.get(id) == Some(&true);
    if state.hall_of_fame.count > 0 || badge("EVENT_MN_GYM_8_DEFEATED") {
        return None;
    }
    match pie.filling {
        Filling::Pair(a, b) if a == b || badge("EVENT_MN_GYM_6_DEFEATED") => None,
        Filling::Pair(..) => Some("Need LAKE BADGE"),
        _ => Some("Need HARBOR BADGE"),
    }
}

struct Purchase {
    bag: Bag,
    fee: u32,
    pie: Pie,
}

fn purchase(data: &GameDataSet, state: &GameState, count: u16, sample: bool)
    -> Result<Purchase, &'static str>
{
    let (pie, ingredients) = if sample {
        if value(state, SAMPLE) == "1" {
            return Err("Sample claimed.");
        }
        (Pie::mix(Berry::Blueberry, Berry::Thimbleberry), Vec::new())
    } else {
        recipe(state).ok_or("No recipe saved.")?
    };
    if let Some(lock) = unlock(state, pie) {
        return Err(lock);
    }
    let fee = if sample { 0 } else { pie.fee() * u32::from(count) };
    if state.money < fee {
        return Err("Short on cash.");
    }
    // Simulate the whole batch, including duplicate ingredients, on one copy.
    let mut bag = state.bag.clone();
    for ingredient in ingredients {
        let item = data.items.get(ingredient.item()).ok_or("No such fruit.")?;
        // Old saves can hold several partial stacks of the same fruit.
        for _ in 0..count {
            if !bag.remove_item(item, 1).unwrap_or(false) {
                return Err("Need more fruit.");
            }
        }
    }
    let item = data.items.get(pie.id).ok_or("Unknown pie.")?;
    if !bag.add_item(item, count).unwrap_or(false) {
        return Err("Pie stack full.");
    }
    Ok(Purchase { bag, fee, pie })
}

fn maximum(data: &GameDataSet, state: &GameState) -> u16 {
    (1..=10).rev().find(|&n| purchase(data, state, n, false).is_ok()).unwrap_or(0)
}

fn house_count(state: &GameState) -> usize {
    Pie::HOUSE.iter()
        .filter(|(pie, _)| value(state, &format!("wBaked_{}", pie.id)) == "1")
        .count()
}

fn bake(data: &GameDataSet, state: &mut GameState, sample: bool) -> String {
    let n = if sample { 1 } else { size(state) };
    match purchase(data, state, n, sample) {
        Err(reason) => format!("{reason}\nNothing spent."),
        Ok(order) => {
            state.bag = order.bag;
            state.money -= order.fee;
            if sample {
                remember(state, SAMPLE, "1");
            }
            if !matches!(order.pie.filling, Filling::Pair(..)) {
                remember(state, &format!("wBaked_{}", order.pie.id), "1");
            }
            let stamp = value(state, "wMnPieLoon") != "1" && house_count(state) == Pie::HOUSE.len();
            if stamp {
                remember(state, "wMnPieLoon", "1");
            }
            format!("{}\nGot {n} for {}!{}", order.pie.name, order.fee,
                if stamp { "\nLoon stamp!" } else { "" })
        }
    }
}

fn swap(data: &GameDataSet, state: &mut GameState) -> Result<&'static str, &'static str> {
    if state.hall_of_fame.count == 0 { return Err("Champions only."); }
    let list = fruit_list(value(state, ORDER)).ok_or("Choose fruit.")?;
    let (fruit, offered) = list.split_first().ok_or("Choose fruit.")?;
    let price = if fruit.yield_count() == 1 { 6 } else { 3 };
    if !known(state, *fruit) { return Err("Find it first."); }
    if offered.len() != price || offered.contains(fruit) { return Err("Check the offer."); }
    let mut bag = state.bag.clone();
    for ingredient in offered {
        let item = data.items.get(ingredient.item()).ok_or("No such fruit.")?;
        if !bag.remove_item(item, 1).unwrap_or(false) { return Err("Need more fruit."); }
    }
    let item = data.items.get(fruit.item()).ok_or("No such fruit.")?;
    if !bag.add_item(item, 1).unwrap_or(false) { return Err("Fruit stack full."); }
    state.bag = bag;
    Ok(fruit.name())
}

pub(crate) fn choose(data: &GameDataSet, state: &mut GameState, label: &str, index: usize) -> Result<()> {
    ensure!(state.overworld.snapshot_identity().is_some_and(|(name, ..)| name == ROOM),
        "pie counter outside the North Shore bakery");
    let key = label.trim_start_matches("MnBake");
    if let Some((stage, group)) = key.split_once("Fruit") {
        let Some(fruit) = group.parse::<usize>().ok().and_then(|i| Flavor::ALL.get(i).copied())
            .and_then(|flavor| flavor.fruit().get(index).copied()) else { return Ok(()) };
        let mut order = match stage {
            "Second" => value(state, ORDER).split_whitespace().take(1).collect::<Vec<_>>(),
            "In" => value(state, ORDER).split_whitespace().take(7).collect(),
            _ => Vec::new(),
        };
        if order.len() < 7 { order.push(fruit.item()); }
        let order = order.join(" ");
        remember(state, ORDER, &order);
        remember(state, COUNT, "1");
    } else if let Some(page) = key.strip_prefix("House").and_then(|n| n.parse::<usize>().ok()) {
        if index < 3 && let Some((_, fruits)) = Pie::HOUSE.get(page * 3 + index) {
            remember(state, ORDER, &fruits.map(Berry::item).join(" "));
            remember(state, COUNT, "1");
        }
    } else {
        match (key, index) {
            ("Home", _) => {
                // Credit fruit gathered before the baker kept a field guide,
                // including the last of a kind about to go into a pie.
                for berry in Berry::ALL {
                    if known(state, berry) {
                        remember(state, &format!("wPicked_{}", berry.item()), "1");
                    }
                }
            }
            ("Batch", 1 | 2) => {
                let max = maximum(data, state).max(1);
                let n = if size(state) >= max { 1 } else if index == 2 { max } else { size(state) + 1 };
                remember(state, COUNT, &n.to_string());
            }
            ("Save", _) => {
                let order = value(state, ORDER).to_owned();
                if recipe(state).is_some() {
                    remember(state, &format!("wMnPieFav{index}"), &order);
                }
            }
            ("Favorites", _) => {
                let order = value(state, &format!("wMnPieFav{index}")).to_owned();
                remember(state, ORDER, &order);
                remember(state, COUNT, "1");
            }
            ("Sample" | "Confirm", 0) => {
                let result = bake(data, state, key == "Sample");
                remember(state, RESULT, &result);
            }
            ("Trade", 1) => {
                let message = match swap(data, state) {
                    Ok(name) => format!("Got {name}!"),
                    Err(reason) => format!("{reason}\nNothing spent."),
                };
                remember(state, RESULT, &message);
            }
            _ => {}
        }
    }
    Ok(())
}
