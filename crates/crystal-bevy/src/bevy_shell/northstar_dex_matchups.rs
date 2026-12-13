//! Incoming damage by attack type, before battle-specific modifiers.
use anyhow::{Context, Result, anyhow};
use crystal_core::battle::damage::{self, TypeEffectivenessTable};
use crystal_runtime::RuntimePokemonCatalogSnapshot;

use super::northstar_lcd::{CREAM, GOLD, LAKE, MINT, NIGHT, Screen};
use super::{BevyRuntimeShell, POKEDEX_SEARCH_TYPES, northstar_dex_art};

pub(super) fn draw(
    lcd: &mut Screen,
    shell: &BevyRuntimeShell,
    mon: &RuntimePokemonCatalogSnapshot,
) -> Result<()> {
    let table = &shell.shell.runtime().data().type_effectiveness;
    chart(lcd, table, &mon.type1, &mon.type2)
}

fn chart(
    lcd: &mut Screen,
    table: &TypeEffectivenessTable,
    first: &str,
    second: &str,
) -> Result<()> {
    // Single-type species carry the same token in both catalog fields.
    let mut defenders = vec![first.to_owned()];
    if first != second {
        defenders.push(second.to_owned());
    }
    let bands = [
        ((4, 1), "WEAK", "4X", Some(GOLD)),
        ((2, 1), "WEAK", "2X", Some(GOLD)),
        ((1, 2), "RESISTS", "1/2", Some(MINT)),
        ((1, 4), "RESISTS", "1/4", Some(MINT)),
        ((0, 1), "IMMUNE", "0X", Some(CREAM)),
        ((1, 1), "NEUTRAL", "1X", None),
    ];
    let mut groups = bands.map(|_| Vec::new());
    lcd.rect(0, 15, 160, 15, LAKE);
    lcd.text(4, 19, "DAMAGE TAKEN", CREAM)?;
    if !lcd.pixels.is_empty() {
        lcd.rect(81, 18, 29, 9, GOLD);
        lcd.text(84, 19, "WEAK", NIGHT)?;
        lcd.rect(114, 18, 42, 9, MINT);
        lcd.text(117, 19, "RESIST", NIGHT)?;
    }

    // Fixed positions in search order make two species easy to compare.
    // Each column fits the longest name (ELECTRIC) plus a three-glyph badge.
    for (i, &name) in POKEDEX_SEARCH_TYPES[1..].iter().enumerate() {
        let attack = if name == "PSYCHIC" {
            "PSYCHIC_TYPE"
        } else {
            name
        };
        let rate = damage::calculate_type_effectiveness_multiplier(table, attack, &defenders)
            .map_err(|error| anyhow!("Dex matchup for {name} vs {defenders:?}: {error:?}"))?;
        let (index, &(_, _, mark, fill)) = bands
            .iter()
            .enumerate()
            .find(|(_, band)| band.0 == (rate.numerator, rate.denominator))
            .with_context(|| format!("unsupported Dex multiplier {rate:?}"))?;
        if lcd.pixels.is_empty() {
            groups[index].push(name);
            continue;
        }
        let x = i / 9 * 80;
        let row = i % 9;
        let y = 30 + row * 11;
        let background = if row.is_multiple_of(2) { NIGHT } else { LAKE };
        lcd.rect(x, y, 80, 11, background);
        northstar_dex_art::kind(lcd, x + 2, y + 2, name)?;
        if let Some(color) = fill {
            lcd.rect(x + 60, y + 1, 19, 9, color);
        }
        let ink = if fill.is_some() { NIGHT } else { CREAM };
        lcd.text(x + 61 + (3 - mark.len()) * 3, y + 2, mark, ink)?;
    }
    for ((_, description, mark, _), names) in bands.into_iter().zip(groups) {
        for line in names.chunks(3) {
            lcd.labels
                .push(format!("{description} {mark} {}", line.join(", ")));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use crystal_core::battle::damage::{
        TypeEffectivenessEntry, TypeEffectivenessTable, TypeMultiplier,
    };

    use super::{Screen, chart};

    #[test]
    fn northstar_dex_matchups_combine_distinct_types_and_preserve_immunities() -> Result<()> {
        let entry = |attack: &str, defense: &str, n, d| TypeEffectivenessEntry {
            attacker: attack.into(),
            defender: defense.into(),
            multiplier: TypeMultiplier {
                numerator: n,
                denominator: d,
            },
        };
        let table = TypeEffectivenessTable {
            matchups: vec![
                entry("PSYCHIC_TYPE", "POISON", 2, 1),
                entry("PSYCHIC_TYPE", "FIGHTING", 2, 1),
                entry("BUG", "POISON", 1, 2),
                entry("BUG", "FIGHTING", 1, 2),
                entry("ROCK", "FIGHTING", 1, 2),
                entry("ROCK", "POISON", 2, 1),
            ],
            foresight_matchups: vec![entry("NORMAL", "GHOST", 0, 1)],
        };
        for (first, second, expected) in [
            (
                "POISON",
                "POISON",
                ["WEAK 2X PSYCHIC, ROCK", "RESISTS 1/2 BUG"],
            ),
            ("POISON", "FIGHTING", ["WEAK 4X PSYCHIC", "RESISTS 1/4 BUG"]),
            (
                "FIGHTING",
                "GHOST",
                ["IMMUNE 0X NORMAL", "RESISTS 1/2 BUG, ROCK"],
            ),
        ] {
            let mut lcd = Screen::new(false);
            chart(&mut lcd, &table, first, second)?;
            for row in expected {
                assert!(
                    lcd.labels.iter().any(|label| label == row),
                    "{:?}",
                    lcd.labels
                );
            }
        }
        let mut lcd = Screen::new(true);
        chart(&mut lcd, &table, "POISON", "FIGHTING")?;
        for (index, pixel) in lcd.pixels.as_chunks::<4>().0.iter().enumerate() {
            let row = index / 160;
            assert_eq!(pixel[3] == 255, (15..129).contains(&row), "row {row}");
        }
        Ok(())
    }
}
