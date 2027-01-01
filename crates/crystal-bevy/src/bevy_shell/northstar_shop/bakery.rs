//! Map native counter choices onto the Mart counter, inventory and receipt.
//! The map script still owns the cursor and all ingredient and money changes.
use anyhow::{Context, Result};
use crystal_core::northstar::berries::Berry;
use crystal_core::northstar::pies::{Flavor, Pie};
use crystal_runtime::RuntimeShellSnapshot;

use super::{
    BevyRuntimeShell, CORAL, GOLD, MINT, Panel, SKY, VisibleShopQuantity, actions, bill,
    catalog, counter, details, footer, header, in_pack, receipt, right, stock_details, stock_row,
};

pub(in crate::bevy_shell) fn active(shell: &BevyRuntimeShell) -> bool {
    shell.menu_cursor.as_ref().is_some_and(|cursor| cursor.surface_id.starts_with("MnBake"))
        && shell.shell.current_map_name() == "MnNorthShorePieShop"
}

pub(in crate::bevy_shell) fn render(
    snapshot: &RuntimeShellSnapshot, shell: &BevyRuntimeShell, step: &str,
    options: &[String], selected: usize,
) -> Result<Panel> {
    let state = shell.shell.session().state();
    let data = shell.runtime.data();
    let mut panel = header(snapshot, match step {
        "Home" => "BAKERY",
        "Book" | "Save" | "Favorites" => "RECIPES",
        "Trade" => "SWAP",
        _ if step.starts_with("House") => "HOUSE",
        _ if step.starts_with("Guide") => "GUIDE",
        _ if step.starts_with("First") => "PICK 1",
        _ if step.starts_with("Second") => "PICK 2",
        _ if step.starts_with("Out") => "GET",
        _ if step.starts_with("In") => "OFFER",
        _ => "BAKE",
    }, MINT);
    let mut services = |choices: &[(&str, &str)]| {
        let stock = [
            "MN_BLUEBERRY", "MN_PIE_SPLIT_ROCK", "MN_RASPBERRY",
            "MN_PIE_ITASCA", "MN_CLOUDBERRY", "MN_PIE_BREAKAWAY",
            "MN_JUNEBERRY", "MN_BLUEBERRY_SLICE", "MN_THIMBLEBERRY",
        ].map(str::to_owned);
        counter(&mut panel, snapshot, &stock, "MN_SHORE_BAKER", 78);
        actions(&mut panel, selected, choices, if step == "Home" { "B QUIT" } else { "B BACK" });
    };
    let claimed = state.script_runtime.memory.get("wMnPieLesson").is_some_and(|v| v == "1");
    match step {
        "Home" => services(&[
            ("SLICE", "BLUEBERRY ¥350"), ("BAKE", "USE BERRIES"),
            ("BOOK", "SEE RECIPES"),
            ("LESSON", if claimed { "PIE MAKING" } else { "FREE SWEET PIE" }),
        ]),
        "Menu" => services(&[
            ("MIX", "TWO BERRIES"), ("HOUSE", "THREE BERRIES"),
            ("SAVED", "FAVORITES"), ("SWAP", "TRADE BERRIES"),
        ]),
        "Book" => {
            let count = Pie::HOUSE.iter().filter(|(pie, _)| {
                state.script_runtime.memory.contains_key(&format!("wBaked_{}", pie.id))
            }).count();
            services(&[
                ("GUIDE", "BERRY GUIDE"), ("HOUSE", &format!("BAKED {count}/8")),
                ("TIPS", "HOW TO BAKE"), ("BACK", "TO THE COUNTER"),
            ]);
        }
        "Trade" => services(&[
            ("ADD", "OFFER A BERRY"), ("TRADE", "MAKE EXCHANGE"),
            ("RESET", "START OVER"), ("BACK", "TO THE COUNTER"),
        ]),
        "Sample" => services(&[
            ("TAKE", if claimed { "ALREADY TAKEN" } else { "FREE SWEET PIE" }),
            ("BACK", "TO THE COUNTER"),
        ]),
        "Favorites" | "Save" => {
            let favorites = data.bakery_favorites(state).map(|p| p.map_or("EMPTY", |p| p.name.trim_end_matches(" PIE")));
            let slots = if step == "Save" { ["SAVE 1", "SAVE 2", "SAVE 3"] } else { ["SLOT 1", "SLOT 2", "SLOT 3"] };
            services(&[(slots[0], favorites[0]), (slots[1], favorites[1]), (slots[2], favorites[2])]);
        }
        "Batch" | "Confirm" => {
            if let Some((pie, n, problem)) = data.bakery_order(state) {
                let max = data.bakery_maximum(state);
                let q = VisibleShopQuantity {
                    item_id: pie.id.into(), selling: false, quantity: n, max_quantity: max.max(n),
                    unit_price: pie.fee() as u16, confirmation: Some(selected == 0),
                };
                if step == "Confirm" {
                    receipt(&mut panel, snapshot, shell, &q, MINT)?;
                    if let Some(reason) = problem {
                        panel.rect(0, 79, 160, 13, super::NIGHT);
                        panel.label(7, 82, &reason.to_uppercase(), CORAL);
                    }
                } else {
                    bill(&mut panel, snapshot, shell, &q)?;
                    let msg = problem.unwrap_or("CHECK ORDER")
                        .trim_end_matches('.').trim_end_matches(" BADGE").to_uppercase();
                    actions(&mut panel, selected, &[
                        ("REVIEW", &msg), ("ADD", "ONE MORE"),
                        ("MAX", &format!("UP TO {max} / ONE")), ("SAVE", "ADD FAVORITE"),
                    ], "B BACK");
                }
            } else {
                services(if step == "Confirm" {
                    &[("BAKE", "EMPTY RECIPE"), ("BACK", "GO BACK")]
                } else {
                    &[("REVIEW", "EMPTY RECIPE"), ("ADD", "ONE MORE"), ("MAX", "NO RECIPE"), ("SAVE", "NO RECIPE")]
                });
            }
        }
        _ => stock(&mut panel, snapshot, shell, step, options, selected)?,
    }
    Ok(panel)
}

fn stock(
    panel: &mut Panel, snapshot: &RuntimeShellSnapshot, shell: &BevyRuntimeShell,
    step: &str, options: &[String], selected: usize,
) -> Result<()> {
    let (kind, number) = step.split_at_checked(step.len().saturating_sub(1)).context("recipe page")?;
    let page = number.parse::<usize>()?;
    let group = kind.ends_with("Fruit");
    let house = kind == "House";
    let state = shell.shell.session().state();
    let first = state.script_runtime.memory.get("wMnPieOrder")
        .and_then(|ids| ids.split_whitespace().next()).and_then(Berry::from_item);
    let label = if house { "PIE" } else if group { "BERRY" } else { "FLAVOR" };
    panel.label(6, 19, label, SKY);
    right(panel, 116, 19, "PACK", SKY);
    let priced = house || kind == "SecondFruit" || kind == "Second";
    if priced { right(panel, 153, 19, "FEE", SKY); }
    let mut title = String::from("MORE");
    let mut description = String::from("TURN TO THE NEXT PAGE.");
    for (i, option) in options.iter().enumerate() {
        let y = 29 + i * 13;
        let picked = i == selected;
        if option == "MORE" {
            stock_row(panel, y, picked, MINT, None, "MORE", None, &format!("{}/3", page + 1), SKY);
            continue;
        }
        let (id, qty, price, heading, note) = if house {
            let (pie, _) = Pie::HOUSE[page * 3 + i];
            (pie.id, in_pack(shell, pie.id)?, Some(pie.fee()), pie.name.to_string(), pie.description().replace('\n', " "))
        } else {
            let flavor = Flavor::ALL[if group { page } else { page * 3 + i }];
            let berries = flavor.fruit();
            let fruit = berries[if group { i } else { 0 }];
            let (qty, heading, note) = if group {
                (in_pack(shell, fruit.item())?, format!("{} / {}", fruit.name(), flavor.label()),
                    details(snapshot, catalog(snapshot, fruit.item())?)?)
            } else {
                let mut total = 0;
                for berry in berries { total += in_pack(shell, berry.item())?; }
                (total, format!("{}   {}", flavor.label(), flavor.effect()), berries.map(Berry::name).join(", "))
            };
            if priced && let Some(first) = first {
                let pie = Pie::mix(first, fruit);
                (fruit.item(), qty, Some(pie.fee()), pie.name.to_string(), pie.description().replace('\n', " "))
            } else {
                (fruit.item(), qty, None, heading, note)
            }
        };
        let fee = price.map_or_else(String::new, |amount| format!("¥{amount}"));
        let color = if price.is_some_and(|fee| fee > snapshot.trainer.money) { CORAL } else { GOLD };
        stock_row(panel, y, picked, MINT, Some(catalog(snapshot, id)?), option, Some(qty), &fee, color);
        if picked {
            title = heading;
            description = if price.is_some() {
                format!("HELD {}", note.to_uppercase())
            } else {
                note.to_uppercase()
            };
        }
    }
    let gap = (super::ROWS - options.len()) * 13;
    let lake = super::northstar_portrait::backdrop().as_raw();
    panel.pixels[(94 - gap) * 640..94 * 640].copy_from_slice(&lake[(76 - gap) * 640..76 * 640]);
    stock_details(panel, 94, 9, MINT, &title, &description);
    footer(panel, &format!("A PICK   {}/{}", selected + 1, options.len()), "B BACK");
    Ok(())
}
