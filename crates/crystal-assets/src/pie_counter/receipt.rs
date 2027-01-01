//! Resolve live stock, price and battle effects as native two-line text pages.
use crystal_core::northstar::berries::Berry;
use crystal_core::northstar::pies::{Flavor, Pie};
use crystal_core::state::GameState;
use crystal_core::systems::script_text::{ScriptTextBody, ScriptTextBodyCommand};

use crate::GameDataSet;

use super::{ORDER, RESULT, fruit_list, house_count, known, maximum, purchase, recipe, size, unlock, value};

impl GameDataSet {
    /// Exact serving, batch size, and any reason the baker cannot fill this order.
    pub fn bakery_order(&self, state: &GameState) -> Option<(Pie, u16, Option<&'static str>)> {
        let (pie, _) = recipe(state)?;
        let n = size(state);
        Some((pie, n, purchase(self, state, n, false).err()))
    }

    /// Names on the three recipe cards, in slot order.
    pub fn bakery_favorites(&self, state: &GameState) -> [Option<Pie>; 3] {
        std::array::from_fn(|i| {
            let ingredients = fruit_list(value(state, &format!("wMnPieFav{i}")))?;
            match ingredients.as_slice() {
                [a, b] => Some(Pie::mix(*a, *b)),
                _ => Pie::HOUSE.into_iter().find(|(_, row)| row.as_slice() == ingredients.as_slice()).map(|p| p.0),
            }
        })
    }

    /// Maximum payable batch for the current filling, accounting for the Pack.
    pub fn bakery_maximum(&self, state: &GameState) -> u16 {
        maximum(self, state)
    }

    /// Return the current bakery prompt, or use the ordinary compiled text.
    pub fn pie_counter_text(&self, state: &GameState, label: &str) -> Option<ScriptTextBody> {
        let key = label.strip_prefix("MnBake")?.strip_suffix("Text")?;
        let stock = |berry: Berry| self.items.get(berry.item()).map_or(0, |item| state.bag.quantity(item));
        let lines = match key {
            "Result" => value(state, RESULT).lines().map(String::from).collect(),
            "Book" => vec![
                "PIE IRON".into(),
                format!("House pies {}/8", house_count(state)),
            ],
            "House0" | "House1" | "House2" => {
                let page = key.strip_prefix("House")?.parse::<usize>().ok()?;
                let progress = Pie::HOUSE.iter().skip(page * 3).take(3)
                    .map(|(pie, _)| {
                        if value(state, &format!("wBaked_{}", pie.id)) == "1" { "YES" } else { "-" }
                    }).collect::<Vec<_>>().join("/");
                vec![format!("HOUSE PIES {}/3", page + 1), format!("Baked {progress}")]
            }
            "Preview" | "Receipt" | "Batch" => {
                let Some((pie, fruits)) = recipe(state) else {
                    return Some(body(label, vec!["Empty slot.".into(), "B to go back.".into()]));
                };
                let n = size(state);
                let price = pie.fee() * u32::from(n);
                let mut rows = Vec::new();
                if key == "Preview" {
                    rows.push(pie.name.to_owned());
                    rows.push(if value(state, "wMnPieLoon") == "1" { "LOON STAMP" } else { "HOLD EFFECT" }.into());
                    rows.extend(pie.description().lines().map(String::from));
                    if fruits.len() == 3 {
                        for &berry in &fruits {
                            rows.push(format!("{} x{}", berry.name(), stock(berry)));
                        }
                    }
                    rows.push(format!("Fee {} each", pie.fee()));
                    if let Some(lock) = unlock(state, pie) {
                        rows.push(lock.into());
                    } else if let Err(reason) = purchase(self, state, 1, false) {
                        rows.push(reason.into());
                    }
                } else if key == "Receipt" {
                    rows.push(pie.name.into());
                    rows.push(format!("Bake {n} for {price}"));
                    for (i, &fruit) in fruits.iter().enumerate() {
                        if fruits[..i].contains(&fruit) { continue; }
                        let amount = fruits.iter().filter(|&&b| b == fruit).count() * usize::from(n);
                        rows.push(format!("{} x{amount}", fruit.name()));
                        rows.push(format!("Have {}", stock(fruit)));
                    }
                    rows.push(format!("Cash {}", state.money));
                    rows.push(match purchase(self, state, n, false) {
                        Ok(_) => format!("Left {}", state.money - price),
                        Err(reason) => reason.to_owned(),
                    });
                } else {
                    rows.push(format!("Qty {n}  Fee {price}"));
                    rows.push(format!("Max {}  B back", maximum(self, state)));
                }
                rows
            }
            "Card" => {
                let berry = Berry::from_item(value(state, ORDER))?;
                let mut rows = vec![berry.field_name().to_owned(),
                    format!("{}  x{}", berry.flavor().label(), stock(berry))];
                rows.extend(self.items.get(berry.item())?.description.lines().map(String::from));
                rows.push("Also try".into());
                for other in berry.flavor().fruit() {
                    if other != berry { rows.push(other.name().to_owned()); }
                }
                let (pie, fruits) = Pie::HOUSE.into_iter().find(|(_, row)| row.contains(&berry))?;
                rows.push(pie.name.to_owned());
                for b in fruits { if b != berry { rows.push(format!("+ {}", b.name())); } }
                let mut routes = std::collections::BTreeSet::new();
                for (tree, id) in &self.fruit_trees.0 {
                    if id == berry.item()
                        && let Some(route) = tree.strip_prefix("FRUITTREE_MN_R").and_then(|s| s.get(..2))
                    {
                        routes.insert(route);
                    }
                }
                if !routes.is_empty() {
                    rows.push(format!("Routes {}", routes.into_iter().collect::<Vec<_>>().join(" ")));
                }
                rows
            }
            "Exchange" => {
                let list = fruit_list(value(state, ORDER))?;
                let (&fruit, offered) = list.split_first()?;
                let mut rows = vec![format!("+ {}", fruit.name()), format!("Offer {}/{}",
                    offered.len(), if fruit.yield_count() == 1 { 6 } else { 3 })];
                rows.extend(offered.iter().map(|b| format!("- {}", b.name())));
                if state.hall_of_fame.count == 0 { rows.push("Champions only.".into()); }
                else if !known(state, fruit) { rows.push("Find it first.".into()); }
                rows
            }
            "Saved" => vec![if recipe(state).is_some() { "Recipe saved!" } else { "Empty recipe." }.into()],
            "Favorites" | "Save" => {
                let slots = self.bakery_favorites(state).into_iter().enumerate().map(|(i, pie)| {
                    let name = pie.map_or("-", |pie| pie.name.trim_end_matches(" PIE"));
                    format!("{} {name}", i + 1)
                });
                slots.collect()
            }
            _ => {
                if let Some((step, number)) = key.split_at_checked(key.len().saturating_sub(1))
                    && let Ok(page @ 0..=2) = number.parse::<usize>()
                {
                    let prompt = match step {
                        "First" => Some("FIRST BERRY"),
                        "Second" => Some("SECOND BERRY"),
                        "In" => Some("OFFER ONE"),
                        "Guide" => Some("FIELD GUIDE"),
                        _ => None,
                    };
                    if let Some(title) = prompt {
                        let counts = Flavor::ALL.iter().skip(page * 3).take(3)
                            .map(|f| f.fruit().into_iter().map(&stock).sum::<u16>().to_string())
                            .collect::<Vec<_>>().join("/");
                        return Some(body(label, vec![
                            format!("{title}  {}/3", page + 1), format!("Have {counts}"),
                        ]));
                    }
                }
                let (phase, index) = key.split_once("Fruit")?;
                let f = *Flavor::ALL.get(index.parse::<usize>().ok()?)?;
                let count = f.fruit().map(stock);
                let title = if phase == "Second" {
                    Berry::from_item(value(state, ORDER).split_whitespace().next()?)
                        .map_or_else(|| f.label().to_owned(), |first| Pie::mix(first, f.fruit()[0]).name.to_owned())
                } else { format!("{} {}", f.label(), f.effect()) };
                vec![title, format!("Have {}/{}/{}", count[0], count[1], count[2])]
            }
        };
        Some(body(label, lines))
    }
}

fn body(label: &str, lines: Vec<String>) -> ScriptTextBody {
    let mut commands = Vec::new();
    for line in lines {
        let mut words = line.split_whitespace().peekable();
        while words.peek().is_some() {
            let mut row = String::new();
            while let Some(word) = words.peek() {
                if !row.is_empty() {
                    if row.len() + 1 + word.len() > 18 { break; }
                    row.push(' ');
                }
                row.push_str(word);
                words.next();
            }
            let index = commands.len();
            let op = if index == 0 { "text" } else if index % 2 == 0 { "para" } else { "line" };
            commands.push(ScriptTextBodyCommand {
                command: op.into(), args: vec![format!("\"{row}\"")], command_index: index,
            });
        }
    }
    commands.push(ScriptTextBodyCommand {
        command: "done".into(), args: Vec::new(), command_index: commands.len(),
    });
    ScriptTextBody { label: label.into(), commands }
}
