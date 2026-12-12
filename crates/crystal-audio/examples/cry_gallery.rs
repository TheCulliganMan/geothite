//! Render an original design book to an external, ordinary HTML/WAV gallery.
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use crystal_audio::original_cry::CryDesignBook;
use crystal_audio::synth::{self, SynthContext};
use crystal_audio::wav;

#[path = "cry_gallery/contrasts.rs"]
mod contrasts;
#[path = "cry_gallery/similarity.rs"]
mod similarity;

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let usage = "usage: cry_gallery DESIGNS_JSON EXTERNAL_OUTPUT_DIRECTORY [ROSTER_JSON [BEFORE_DESIGNS_JSON [REVISION_LABEL]]]";
    let designs = args.next().context(usage)?;
    let directory = PathBuf::from(args.next().context(usage)?);
    let roster = args.next();
    let before = args.next();
    let revision = args.next().unwrap_or_else(|| "Current revision".into());
    ensure!(args.next().is_none(), "{usage}");
    fs::create_dir_all(&directory)?;
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    ensure!(
        !directory.canonicalize()?.starts_with(repository),
        "WAV exports must stay outside the repository"
    );
    let book: CryDesignBook = serde_json::from_slice(&fs::read(designs)?)?;
    let mut order = std::collections::BTreeMap::new();
    if let Some(path) = roster {
        let roster: serde_json::Value = serde_json::from_slice(&fs::read(path)?)?;
        for (family_index, family) in roster["families"]
            .as_array()
            .context("roster families")?
            .iter()
            .enumerate()
        {
            for (stage, member) in family["members"]
                .as_array()
                .context("family members")?
                .iter()
                .enumerate()
            {
                order.insert(
                    member["id"].as_str().context("species id")?.to_owned(),
                    (family_index, stage),
                );
            }
        }
    }
    let programs = book.programs()?;
    let before = before
        .map(|path| -> Result<_> {
            let book: CryDesignBook = serde_json::from_slice(&fs::read(path)?)?;
            book.programs()
        })
        .transpose()?;
    if before.is_some() {
        fs::create_dir_all(directory.join("before"))?;
    }
    let context = SynthContext::cartridge()?;
    let mut hashes = BTreeSet::new();
    let mut voices = Vec::new();
    let mut before_voices = Vec::new();
    let mut html = String::from(include_str!("cry_gallery/header.html"));
    html.push_str(&format!(
        "<p><strong>{}</strong> · {} voices in {} evolution lines.</p>",
        escape(&revision),
        programs.len(),
        book.families.len()
    ));
    if before.is_some() {
        html.push_str(
            "<p>Open Previous version under any revised cry to compare the two recordings.</p>",
        );
    }
    let mut index = Vec::new();
    for design in book.families.values() {
        for (id, variant) in &design.species {
            index.push((variant.character.split(':').next().unwrap_or(id), id));
        }
    }
    index.sort_unstable();
    html.push_str(r##"<nav><a href="#top">Top</a><select aria-label="Find a Pokémon" onchange="if(this.value)location.hash=this.value"><option value="">Find a Pokémon…</option>"##);
    for (name, id) in index {
        html.push_str(&format!(
            r#"<option value="{}">{}</option>"#,
            escape(id),
            escape(name)
        ));
    }
    html.push_str("</select></nav>");
    if directory.join("one-day-in-minnesota.wav").is_file() {
        html.push_str(r#"<aside><h2>One Day in Minnesota</h2>
            <p>Hear twelve calls woven into seven new themes, from the first morning in Winona to the Champion’s room. This mix is exclusive to the listening room.</p>
            <audio controls preload="none" src="one-day-in-minnesota.wav"></audio>
            <details><summary>Who’s calling?</summary>
            <p>Pouchid, Birchit, Kindlit → Silohawk → Velvawn, Shedstag → Pailbaron → Mesablast → Latchusk, Paddarray → Borealynx, Verdigrim</p></details></aside>"#);
    }
    if directory.join("wildrice-preview.wav").is_file() {
        html.push_str(r#"<aside><h2>Seven new places to hear</h2>
            <p>Winona → Route 1 → Rochester → St. Paul → Iron Haulage → Grand Marais → Champion’s room</p>
            <div class="grid"><article><h3>Wild Rice · soundtrack sampler</h3>
            <p>Six seconds from each new theme, starting at the loop.</p>
            <audio controls preload="none" src="wildrice-preview.wav"></audio></article>"#);
        if directory.join("seven-places.wav").is_file() {
            html.push_str(
                r#"<article><h3>Original and new map music</h3>
                <p>Each pair plays the original first and the new theme second.</p>
                <audio controls preload="none" src="seven-places.wav"></audio></article>"#,
            );
        }
        html.push_str("</div></aside>");
    }
    let contrasts = contrasts::render(&book, &programs, before.as_ref(), &directory)?;
    html.push_str(&contrasts.comparison);
    if directory.join("original-cries.wav").is_file()
        && directory.join("original-themes.wav").is_file()
    {
        html.push_str(r#"<aside><h2>Original Minnesota pack and new recordings</h2>
            <p>Each pair plays the original first, then the new version. The music samples start where each loop begins.</p>
            <div class="grid"><article><h3>Six voices</h3>
            <p>Pouchid → Birchit → Kindlit → Mesablast → Borealynx → Mosquitan</p>
            <audio controls preload="none" src="original-cries.wav"></audio></article>
            <article><h3>Five places</h3>
            <p>State Fairgrounds → Lake Itasca → Duluth → Boundary Waters → Minneapolis</p>
            <audio controls preload="none" src="original-themes.wav"></audio></article></div></aside>"#);
    }
    html.push_str(&map_themes(&directory));
    html.push_str(&contrasts.selections);
    let references = [
        (
            "LUGIA",
            "Lugia",
            "Listen for the sustained upper voice behind the broken call. Compare the copper ring above Verdigrim’s howl.",
        ),
        (
            "HO_OH",
            "Ho-Oh",
            "The bright replies come at uneven intervals. Listen to how the sound changes even on a held note.",
        ),
        (
            "TYRANITAR",
            "Tyranitar",
            "The low roar swells while the top voice breaks up. Listen for that split in Mesablast’s pressure whistle.",
        ),
        (
            "SUICUNE",
            "Suicune",
            "The upper voice barely moves as the other one bends underneath it.",
        ),
        (
            "PARASECT",
            "Parasect",
            "Unequal pulse attacks and moving noise develop across an extended call.",
        ),
        (
            "NOCTOWL",
            "Noctowl",
            "Alternating pulses make a single call flutter. Compare the wobble beneath Reverloon’s yodel.",
        ),
        (
            "RAICHU",
            "Raichu",
            "Widely separated pulse registers give the two voices different jobs.",
        ),
        (
            "SLUGMA",
            "Slugma",
            "A two-channel pulse-and-noise voice with abrupt register changes.",
        ),
        (
            "TOGEPI",
            "Togepi",
            "Notice how much the brief silence matters in such a short phrase.",
        ),
    ];
    let mut reference_html = String::new();
    for (id, name, description) in references {
        if directory.join(format!("references/{id}.wav")).is_file() {
            reference_html.push_str(&format!(
                "<article><h3>{name}</h3><p>{description}</p><audio controls preload=\"none\" src=\"references/{id}.wav\"></audio></article>"
            ));
        }
    }
    if !reference_html.is_empty() {
        html.push_str(&format!(
            "<aside><h2>Original Crystal reference study</h2><p>Effective species renders from the supplied local pack, using Geothite's renderer. These recordings illustrate techniques used in the new compositions.</p><div class=\"grid\">{reference_html}</div></aside>"
        ));
    }
    let mut families = book.families.iter().collect::<Vec<_>>();
    families.sort_by_key(|(_, family)| {
        family
            .species
            .keys()
            .filter_map(|id| order.get(id))
            .min()
            .copied()
    });
    for (family_id, family) in families {
        let mut evolution_pcm = Vec::new();
        let mut species = family.species.iter().collect::<Vec<_>>();
        species.sort_by_key(|(id, _)| order.get(*id).copied());
        let names = species
            .iter()
            .map(|(_, variant)| variant.character.split(':').next().unwrap_or("Creature"))
            .collect::<Vec<_>>()
            .join(" / ");
        html.push_str(&format!(
            "<section id=\"{family_id}\"><h2>{}</h2><small>{family_id}</small><p>{}</p><div class=\"grid\">",
            escape(&names),
            escape(&family.intent)
        ));
        for (id, variant) in species {
            ensure!(
                id.bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_'),
                "unsafe species filename"
            );
            let rendered = synth::render(&programs[id], context.clone())?;
            ensure!(rendered.loop_samples.is_empty(), "cry {id} loops");
            let pcm = rendered.downsample();
            if !evolution_pcm.is_empty() {
                evolution_pcm.extend(std::iter::repeat_n(0, 8820));
            }
            evolution_pcm.extend_from_slice(&pcm);
            voices.push(similarity::Voice::measure(id, family_id, &pcm));
            let frames = pcm.len() / 2;
            ensure!(
                (3307..=99225).contains(&frames),
                "cry {id} duration outside 0.15..=4.5s"
            );
            let hash = pcm
                .iter()
                .flat_map(|sample| sample.to_le_bytes())
                .fold(2166136261u32, |hash, byte| {
                    (hash ^ u32::from(byte)).wrapping_mul(16777619)
                });
            ensure!(hashes.insert(hash), "duplicate PCM {id}");
            let peak = pcm
                .iter()
                .map(|sample| i32::from(*sample).abs())
                .max()
                .context("empty PCM")?;
            let tail = pcm[pcm.len() - 100..]
                .iter()
                .map(|sample| i32::from(*sample).abs())
                .max()
                .context("empty tail")?;
            let rms = (pcm
                .iter()
                .map(|sample| f64::from(*sample).powi(2))
                .sum::<f64>()
                / pcm.len() as f64)
                .sqrt();
            let onset = pcm
                .as_chunks::<2>()
                .0
                .iter()
                .position(|frame| frame.iter().any(|v| i32::from(*v).abs() >= 512))
                .context("cry never reaches audible attack threshold")?;
            let onset_ms = onset as f64 / 22.05;
            wav::write_canonical_wav(&directory.join(format!("{id}.wav")), &pcm)?;
            let (name, description) = variant
                .character
                .split_once(": ")
                .unwrap_or((id, &variant.character));
            println!(
                "{id}: {frames} frames, onset {onset_ms:.2}ms, peak {peak}, rms {rms:.0}, tail {tail}, hash {hash:08x}"
            );
            let mut comparison = String::new();
            if let Some(program) = before.as_ref().and_then(|book| book.get(id)) {
                let old = synth::render(program, context.clone())?.downsample();
                before_voices.push(similarity::Voice::measure(id, family_id, &old));
                if old != pcm {
                    wav::write_canonical_wav(
                        &directory.join("before").join(format!("{id}.wav")),
                        &old,
                    )?;
                    comparison = format!(
                        r#"<details><summary>Previous version · {:.3}s</summary><audio controls preload="none" src="before/{id}.wav"></audio></details>"#,
                        old.len() as f64 / 44100.0
                    );
                }
            }
            let badge = if comparison.is_empty() {
                ""
            } else {
                "<small>REVISED</small>"
            };
            html.push_str(&format!(
                r#"<article id="{id}">{badge}<h3>{}</h3><p>{}</p><audio controls preload="none" src="{id}.wav"></audio>
                <p><small>{id} · {:.3}s · <a href="{id}.wav" download>WAV</a></small></p>{comparison}</article>"#,
                escape(name), escape(description), frames as f64 / 22050.0
            ));
        }
        wav::write_canonical_wav(
            &directory.join(format!("evolution-{family_id}.wav")),
            &evolution_pcm,
        )?;
        html.push_str(&format!(
            "</div><p>Full evolution line</p><audio controls preload=\"none\" src=\"evolution-{family_id}.wav\"></audio></section>"
        ));
    }
    html.push_str("<script>document.addEventListener('play',e=>{if(e.target.tagName==='AUDIO')document.querySelectorAll('audio').forEach(a=>{if(a!==e.target)a.pause()})},true)</script></body></html>");
    fs::write(directory.join("index.html"), html)?;
    if before.is_some() {
        similarity::report(&before_voices, "Before");
    }
    similarity::report(&voices, "Revised");
    println!(
        "rendered {} unique original cries; gallery {}",
        programs.len(),
        directory.join("index.html").display()
    );
    Ok(())
}

fn map_themes(directory: &Path) -> String {
    let tracks = [
        (
            "SCREEN_DOOR",
            "Winona",
            "Screen Door Morning",
            "Two knocks at the door and the three-note call from Lake Itasca. Listen for the two parts swapping places.",
        ),
        (
            "GRASS_STAINS",
            "Route 1",
            "Grass Stains",
            "The first run through the grass. The drums drop to half time while the low voice races ahead.",
        ),
        (
            "WINDOWS_AT_DAWN",
            "Rochester",
            "Windows at Dawn",
            "A waltz for the early shift. Two brush strokes keep time as the tune slips from F to A-flat.",
        ),
        (
            "CAPITOL_STEPS",
            "St. Paul",
            "Capitol Steps",
            "A parade turns a corner. One voice follows the other in a minor-key canon.",
        ),
        (
            "THIRD_SHIFT",
            "Iron Haulage",
            "Third Shift",
            "Three signals from the mine cage. Two long beats and three short ones take over.",
        ),
        (
            "FIVE_SKIPS",
            "Grand Marais",
            "Five Skips",
            "A stone skipping across the lake in five beats. The middle section crosses into E-flat and back.",
        ),
        (
            "CROWN_OF_WINTER",
            "Champion’s room",
            "Crown of Winter",
            "Bell tolls over running arpeggios. A brief warm interlude leads into a chromatic climb.",
        ),
        (
            "MIDWAY",
            "State Fairgrounds",
            "One More Ride",
            "The fiddle steps down three notes while the reed climbs behind it.",
        ),
        (
            "FIRST_MILE",
            "Lake Itasca",
            "The First Mile",
            "The same three notes drift into a slow waltz.",
        ),
        (
            "LIFT_BRIDGE",
            "Duluth",
            "Lift Bridge Shuffle",
            "Listen for a long blast and two short ones. The bridge answers the boat.",
        ),
        (
            "NORTHWIND",
            "Boundary Waters",
            "Lights Beyond the Pines",
            "The echo reaches the near shore first on the last pass.",
        ),
        (
            "GREEN_LINE",
            "Minneapolis",
            "Green Line Express",
            "The train doors chime twice. Try picking those notes out of the running bass and melody.",
        ),
    ];
    let mut cards = String::new();
    for (index, (id, place, title, note)) in tracks.iter().enumerate() {
        let filename = format!("MUSIC_MN_{id}.wav");
        if directory.join(&filename).is_file() {
            cards.push_str(&format!(
                r#"<article><small>{:02} · {place}</small><h3>{title}</h3><p>{note}</p>
                <audio controls preload="none" src="{filename}"></audio></article>"#,
                index + 1
            ));
        }
    }
    if cards.is_empty() {
        return String::new();
    }
    let album = if directory.join("wildrice-suite.wav").is_file() {
        r#"<p>Play all twelve themes in order or <a href="wildrice-suite.wav" download>download the album</a>.</p>
        <audio controls preload="none" src="wildrice-suite.wav"></audio>"#
    } else if directory.join("headwaters-suite.wav").is_file() {
        r#"<p>Play all five themes in order or <a href="headwaters-suite.wav" download>download the recording</a>.</p>
        <audio controls preload="none" src="headwaters-suite.wav"></audio>"#
    } else {
        ""
    };
    format!(
        r#"<aside><h2>Map themes</h2>{album}<p>Each track includes the opening and one full loop.</p><div class="grid">{cards}</div></aside>"#
    )
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
