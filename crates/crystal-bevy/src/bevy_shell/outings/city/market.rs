//! Prices, availability and party benefits are sampled from the same
//! inventory and clock in the plaza, the planner and at the counter.
use crystal_core::models::pokemon::Pokemon;
use crystal_core::northstar::day;
use crystal_core::state::GameState;

use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SKY};
use super::super::{Action, BevyRuntimeShell, notice};
use super::districts::{HOURS, PLACES, STOCK, shift};
use super::street;

pub(super) fn open(state: &GameState) -> bool {
    (5..22).contains(&state.time.registers.hours)
}

fn price(state: &GameState) -> u32 {
    if shift(state.time.registers.hours) == 2 {
        80
    } else {
        120
    }
}

fn first_meal(state: &GameState, town: usize) -> bool {
    state.northstar.patronage[town] != day(&state.time)
}

pub(super) fn meal_offer(state: &GameState, town: usize) -> String {
    let (hp, bond) = benefits(state, town);
    if (hp, bond) == (0, 0) {
        return "NOBODY IS HUNGRY".into();
    }
    let benefit = match (hp, bond) {
        (0, _) => "BOND",
        (_, 0) => "HP",
        _ => "HP + BOND",
    };
    format!(
        "{}  ¥{}  {benefit}",
        HOURS[shift(state.time.registers.hours)],
        price(state)
    )
}

fn serving(mon: &Pokemon, first: bool) -> (u16, u8) {
    if mon.is_egg || mon.hp == 0 {
        return (0, 0);
    }
    let hp = (mon.max_hp / 3 + 1).min(mon.max_hp.saturating_sub(mon.hp));
    let bond = if first { 2.min(255 - mon.happiness) } else { 0 };
    (hp, bond)
}

fn benefits(state: &GameState, town: usize) -> (u32, u32) {
    let first = first_meal(state, town);
    let mut totals = (0, 0);
    for mon in state.storage.party.pokemon.iter().flatten() {
        let (hp, bond) = serving(mon, first);
        totals.0 += u32::from(hp);
        totals.1 += u32::from(bond);
    }
    totals
}

pub(super) fn eat(state: &mut GameState, town: usize) -> Action {
    let cost = price(state);
    if !open(state) {
        return notice("CAFE OPENS AT 05:00", "NO CHARGE");
    }
    let (healed, gained) = benefits(state, town);
    if (healed, gained) == (0, 0) {
        return notice("NOBODY IS HUNGRY", "NO CHARGE");
    }
    if state.money < cost {
        return notice("SHORT ON CASH", "NO CHARGE");
    }
    let first = first_meal(state, town);
    for mon in state.storage.party.pokemon.iter_mut().flatten() {
        let (hp, bond) = serving(mon, first);
        mon.hp += hp;
        mon.happiness += bond;
    }
    state.money -= cost;
    state.northstar.patronage[town] = day(&state.time);
    notice(
        format!("{}  -¥{cost}", PLACES[town].dish),
        format!("TEAM +{healed} HP  +{gained} BOND"),
    )
}

pub(super) fn menu(c: &mut Canvas, state: &GameState, town: usize, time: i32) {
    c.frame(3, 49, 154, 80, GOLD, NAVY);
    c.center(54, PLACES[town].dish, GOLD);
    street::plate(c, town, time);
    let (hp, bond) = benefits(state, town);
    let cost = price(state);
    c.center(96, &format!("TEAM +{hp} HP  +{bond} BOND"), PAPER);
    c.center(107, &format!("PRICE ¥{cost}  HAVE ¥{}", state.money), MINT);
    let detail = if !open(state) {
        "CLOSED UNTIL 05:00"
    } else if (hp, bond) == (0, 0) {
        "NOBODY IS HUNGRY"
    } else if state.money < cost {
        "SHORT ON CASH"
    } else if first_meal(state, town) {
        "FIRST MEAL OF THE DAY"
    } else {
        "BOND AGAIN TOMORROW"
    };
    c.center(118, detail, SKY);
    c.footer(
        if open(state) && (hp, bond) != (0, 0) && state.money >= cost {
            "A ORDER   B BACK"
        } else {
            "B BACK"
        },
    );
}

fn stock(state: &GameState, town: usize, index: usize) -> (&'static str, &'static str, u32) {
    let n = day(&state.time) as usize + town + shift(state.time.registers.hours);
    STOCK[match index {
        0 => n % 2,
        1 => 2 + n % 2,
        2 => 4 + n % 2,
        _ => 6 + n % 4,
    }]
}

pub(super) fn sold(state: &GameState, town: usize) -> bool {
    state.northstar.orders[town] == day(&state.time)
}

pub(super) fn special(state: &GameState, town: usize) -> String {
    let (_, item, price) = stock(state, town, 3);
    format!("{item}  ¥{price}")
}

pub(super) fn buy(shell: &mut BevyRuntimeShell, town: usize, index: usize) -> Action {
    let state = shell.shell.session_mut().state_mut();
    if sold(state, town) {
        return notice("SOLD OUT", "NEW STOCK TOMORROW");
    }
    let (id, label, price) = stock(state, town, index);
    let Ok(item) = shell.runtime.data().item(id) else {
        return notice("NOT IN STOCK", "TRY ANOTHER STALL");
    };
    if state.money < price {
        return notice("SHORT ON CASH", "NO CHARGE");
    }
    if !matches!(state.bag.add_item(item, 1), Ok(true)) {
        return notice("PACK FULL", "NO CHARGE");
    }
    state.northstar.orders[town] = day(&state.time);
    state.money -= price;
    notice(
        format!("{label} IN PACK"),
        format!("-¥{price}   LEFT ¥{}", state.money),
    )
}

fn prices(c: &mut Canvas, state: &GameState, town: usize, selection: Option<usize>, y: i32) {
    for j in 0..4 {
        let (_, label, price) = stock(state, town, j);
        let y = y + j as i32 * 11;
        let chosen = selection == Some(j);
        let ink = if chosen {
            c.rect(10, y - 1, 140, 10, GOLD);
            NIGHT
        } else if sold(state, town) || state.money < price {
            SKY
        } else {
            PAPER
        };
        let cursor = if chosen { ">" } else { " " };
        c.text(15, y, &format!("{cursor} {label:13} ¥{price:3}"), ink);
    }
}

pub(super) fn stall(c: &mut Canvas, shell: &BevyRuntimeShell, town: usize, selection: usize) {
    let state = shell.shell.session().state();
    c.frame(4, 48, 152, 81, SKY, NAVY);
    c.center(54, &format!("ONE PER DAY  ¥{}", state.money), MINT);
    prices(c, state, town, Some(selection), 66);
    let (id, _, price) = stock(state, town, selection);
    let item = shell.runtime.data().item(id).ok();
    let detail = if sold(state, town) {
        "SOLD OUT TODAY".into()
    } else if let Some(item) = item {
        let count = state.bag.quantity(item);
        if state.money < price {
            format!("PACK {count}  NEED ¥{}", price - state.money)
        } else {
            format!("PACK {count}  LEFT ¥{}", state.money - price)
        }
    } else {
        "NOT IN STOCK".into()
    };
    let can_buy = !sold(state, town) && item.is_some() && state.money >= price;
    c.center(115, &detail, if can_buy { MINT } else { RED });
    c.footer(if can_buy {
        "U/D PICK   A BUY   B BACK"
    } else {
        "U/D PICK   B BACK"
    });
}

pub(super) fn schedule(c: &mut Canvas, state: &GameState, town: usize) {
    if sold(state, town) {
        c.center(38, "SOLD OUT UNTIL TOMORROW", RED);
    } else {
        let period = shift(state.time.registers.hours);
        let change = [
            8,
            12,
            14,
            17,
            22,
            if state.time.registers.hours < 5 { 5 } else { 0 },
        ][period];
        c.center(38, &format!("{} TO {change:02}:00", HOURS[period]), GOLD);
    }
    prices(c, state, town, None, 49);
    if open(state) {
        c.center(
            92,
            &format!("{}  ¥{}", PLACES[town].dish, price(state)),
            MINT,
        );
        c.center(102, "CAFE 05-22  LUNCH 12-14", SKY);
    } else {
        c.center(92, "CAFE OPENS AT 05:00", MINT);
        c.center(102, "LUNCH DEAL 12-14   ¥80", SKY);
    }
}
