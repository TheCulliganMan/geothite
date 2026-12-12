//! Short cross-line listening sequences, without changing any cry's gain or PCM.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Result;
use crystal_audio::original_cry::CryDesignBook;
use crystal_audio::synth::{self, Program, SynthContext};
use crystal_audio::wav;

use super::escape;

pub(super) struct ListeningReels {
    pub comparison: String,
    pub selections: String,
}

pub(super) fn render(
    book: &CryDesignBook,
    programs: &BTreeMap<String, Program>,
    before: Option<&BTreeMap<String, Program>>,
    directory: &Path,
) -> Result<ListeningReels> {
    // These are listening selections from the original book, not another source
    // catalog. Other design books can omit them without affecting normal export.
    let selections: &[(&str, &str, &[&str])] = &[
        (
            "water",
            "Under the ice and on the bank",
            &["MN_262", "MN_292", "MN_265", "MN_212"],
        ),
        (
            "forest",
            "Whistles, echoes and a howl",
            &["MN_313", "MN_327", "MN_332", "MN_319"],
        ),
        (
            "felines",
            "The kitten’s mew grows into a yowl",
            &["MN_274", "MN_275", "MN_276"],
        ),
        (
            "starters",
            "Three starter voices",
            &["MN_001", "MN_274", "MN_010"],
        ),
        (
            "grown",
            "The same three, fully grown",
            &["MN_003", "MN_276", "MN_012"],
        ),
        (
            "loons",
            "From coo to yodel to tremolo",
            &["MN_040", "MN_041", "MN_042"],
        ),
        (
            "pseudo-legendary",
            "A mosquito takes flight",
            &["MN_151", "MN_152", "MN_153"],
        ),
        (
            "velcro",
            "Velcro peels beside voiced calls",
            &["MN_298", "MN_299", "MN_312", "MN_313"],
        ),
        ("iron", "The heat builds", &["MN_004", "MN_005", "MN_006"]),
        (
            "small",
            "Four small voices",
            &["MN_001", "MN_063", "MN_067", "MN_198"],
        ),
        (
            "legendary",
            "Five legends",
            &["MN_095", "MN_096", "MN_098", "MN_099", "MN_319"],
        ),
        (
            "newcomers",
            "Under the winter sky",
            &["MN_324", "MN_327", "MN_335", "MN_341"],
        ),
    ];
    let context = SynthContext::cartridge()?;
    let mut sampler = String::new();
    if let Some(previous) = before {
        let mut pairs = Vec::new();
        let mut names = Vec::new();
        for id in [
            "MN_274", "MN_276", "MN_262", "MN_292", "MN_197", "MN_212", "MN_015", "MN_006",
            "MN_096", "MN_319",
        ] {
            let (Some(old), Some(new)) = (previous.get(id), programs.get(id)) else {
                continue;
            };
            let old = synth::render(old, context.clone())?.downsample();
            let new = synth::render(new, context.clone())?.downsample();
            if old == new {
                continue;
            }
            if !pairs.is_empty() {
                pairs.extend(std::iter::repeat_n(0, 33076));
            }
            pairs.extend(old);
            pairs.extend(std::iter::repeat_n(0, 13230));
            pairs.extend(new);
            names.push(name(book, id));
        }
        if !pairs.is_empty() {
            wav::write_canonical_wav(&directory.join("before-and-after.wav"), &pairs)?;
            sampler = format!(
                r#"<aside><h2>Previous revision and new cries</h2><p>Each Pokémon calls twice, first in the previous version and then in the new one.</p>
                <p>{}</p><audio controls preload="none" src="before-and-after.wav"></audio></aside>"#,
                escape(&names.join(" → "))
            );
        }
    }
    let mut html = String::new();
    for &(slug, title, ids) in selections {
        if !ids.iter().all(|id| programs.contains_key(*id)) {
            continue;
        }
        let mut pcm = Vec::new();
        let mut names = Vec::new();
        for &id in ids {
            if !pcm.is_empty() {
                pcm.extend(std::iter::repeat_n(0, 22050));
            }
            pcm.extend(synth::render(&programs[id], context.clone())?.downsample());
            names.push(name(book, id));
        }
        let filename = format!("contrast-{slug}.wav");
        wav::write_canonical_wav(&directory.join(&filename), &pcm)?;
        html.push_str(&format!(
            "<article><h3>{}</h3><p>{}</p><audio controls preload=\"none\" src=\"{}\"></audio></article>",
            escape(title), escape(&names.join(" → ")), filename
        ));
    }
    if !html.is_empty() {
        html = format!(
            "<aside><h2>Compare different lines</h2><p>Calls play in the order shown, separated by half a second. Each retains its exported sound and level.</p><div class=\"grid\">{html}</div></aside>"
        );
    }
    Ok(ListeningReels {
        comparison: sampler,
        selections: html,
    })
}

fn name<'a>(book: &'a CryDesignBook, id: &'a str) -> &'a str {
    book.families
        .values()
        .find_map(|family| family.species.get(id))
        .and_then(|variant| variant.character.split(':').next())
        .unwrap_or(id)
}
