use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::runtime_script_authoring::{choice, command as c, refresh_event_section};
use crate::{GameDataSet, MapModule, TilesetDefinition, TrainerPortraitOverrides};
use anyhow::{Context, Result, ensure};
use crystal_core::{
    map::{BackgroundEvent, CoordEvent},
    models::trainer::TrainerPartyPokemon,
    world::map::RuntimeMapMetadata,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
const LOBBY: &str = "MnLeagueLobby";
const CHAMP: &str = "EVENT_MN_LEAGUE_CHAMPION";
const BANK: &str = "mn_champion_cup";
const ANNEX: &str = "MN_CHAMPION_ANNEX";
const TRIALS: &str = "MN_CHAMPION_TRIALS";
const FINAL: &str = "MN_CHAMPION_FINAL";
const SURVEY: &str = "MN_CHAMPION_SURVEY";
const WINS: [&str; 4] = [
    "EVENT_MN_CUP_VAREL",
    "EVENT_MN_CUP_BRANNIC",
    "EVENT_MN_CUP_NOREK",
    "EVENT_MN_CUP_REED",
];
const GIFT: &str = "EVENT_MN_CUP_PRIZE";
const GROVE: &str = "EVENT_MN_SURVEY_GROVE";
const TALE: &str = "EVENT_MN_SURVEY_TALE";
const REPORT: &str = "EVENT_MN_SURVEY_PRIZE";
const CAUGHT: &str = "EVENT_MN_ANCIENT_MIRE_VERGLOOM_CAUGHT";
const BABE: &str = "EVENT_MN_TALL_TALE_BABEHEMOTH_CAUGHT";
const BUN: &str = "EVENT_MN_TALL_TALE_BUNJANT_CAUGHT";
fn say(r: &mut MapModule, l: &str, p: &[&[&str]]) -> Result<()> {
    let p: Vec<_> = p
        .iter()
        .map(|v| AuthoredDialoguePage {
            lines: v.iter().map(|s| (*s).into()).collect(),
        })
        .collect();
    r.scripts.insert(l.into(), authored_dialogue::compile(&p)?);
    Ok(())
}
fn body(r: &mut MapModule, l: &str, v: Vec<Value>) {
    r.scripts.insert(l.into(), Value::Array(v));
}
fn talk(r: &mut MapModule, l: &str, p: &[&[&str]]) -> Result<()> {
    let t = format!("{l}Text");
    say(r, &t, p)?;
    body(r, l, vec![c("jumptext", &[&t])]);
    Ok(())
}
fn close() -> Vec<Value> {
    vec![c("closetext", &[]), c("end", &[])]
}
fn read_close(t: &str) -> Vec<Value> {
    vec![
        c("writetext", &[t]),
        c("waitbutton", &[]),
        c("closetext", &[]),
        c("end", &[]),
    ]
}
fn warp_to(m: &str, x: u16, y: u16) -> Vec<Value> {
    vec![
        c("warp", &[m, &x.to_string(), &y.to_string()]),
        c("end", &[]),
    ]
}
fn actor(r: &mut MapModule, l: &str, s: &str, x: u16, y: u16) {
    let (a, _) = crate::minnesota_talk::street_homes::resident(l, s, (x, y), "DOWN");
    r.objects.push(a);
}
fn door(r: &mut MapModule, l: &str, x: u16, y: u16) {
    for xx in x..x + 2 {
        r.events.coord_events.push(CoordEvent {
            x: xx,
            y,
            scene_id: String::new(),
            script_name: l.into(),
        });
    }
}
fn sign(r: &mut MapModule, l: &str, x: u16, y: u16) {
    r.events.bg_events.push(BackgroundEvent {
        x,
        y,
        event_type: "BGEVENT_READ".into(),
        script: l.into(),
    });
}
fn flags(data: &mut GameDataSet) -> Result<()> {
    let m = &mut data.story_event_script_constants;
    let mut n = m
        .global
        .iter()
        .chain(m.maps.values().flatten())
        .filter(|(k, _)| k.starts_with("EVENT_"))
        .filter_map(|(_, v)| u16::try_from(*v).ok())
        .max()
        .context("event floor")?;
    for f in WINS.into_iter().chain([GIFT, GROVE, TALE, REPORT]) {
        n = n.checked_add(1).context("Cup flag capacity")?;
        ensure!(
            m.global.insert(f.into(), i64::from(n)).is_none(),
            "occupied {f}"
        );
    }
    Ok(())
}
struct Art {
    def: TilesetDefinition,
    layout: Vec<u8>,
}
impl Art {
    fn new(data: &GameDataSet, f: &BTreeMap<String, Vec<u8>>) -> Result<Self> {
        let bank = &data.maps[LOBBY].attributes.tileset_name;
        Ok(Self {
            def: data.tilesets.get(bank).context("League donor")?.clone(),
            layout: f
                .get(&format!("data/tilesets/{bank}_metatiles.bin"))
                .context("League layout")?
                .clone(),
        })
    }
    fn block(&mut self, cells: [u8; 4]) -> Result<u8> {
        let mut tiles = [0u8; 16];
        let mut col = Vec::new();
        for (q, ch) in cells.into_iter().enumerate() {
            let (start, foot) = match ch {
                b'.' => (96, "FLOOR"),
                b'i' => (100, "FLOOR"),
                b'd' => (104, "FLOOR"),
                b'x' => (108, "FLOOR"),
                b'L' => (112, "FLOOR"),
                b'R' => (116, "FLOOR"),
                b'l' => (120, "FLOOR"),
                b'r' => (124, "FLOOR"),
                b'b' => (160, "COUNTER"),
                b'D' => (164, "COUNTER"),
                b'f' => (168, "COUNTER"),
                b'F' => (172, "COUNTER"),
                b'M' => (176, "COUNTER"),
                b'V' => (180, "COUNTER"),
                b'g' => (188, "WALL"),
                b'A' => (224, "WALL"),
                b's' => (228, "WALL"),
                _ => anyhow::bail!("Cup cell"),
            };
            let off = (q / 2) * 8 + (q % 2) * 2;
            for (i, j) in [0, 1, 4, 5].into_iter().enumerate() {
                tiles[off + j] = start + i as u8;
            }
            col.push(foot.to_owned());
        }
        if let Some(i) = self.layout.chunks_exact(16).enumerate().find_map(|(i, t)| {
            (t == tiles && self.def.collision.get(&format!("{i:02x}")) == Some(&col)).then_some(i)
        }) {
            return Ok(u8::try_from(i)?);
        }
        let i = u8::try_from(self.layout.len() / 16).context("Cup bank full")?;
        self.layout.extend(tiles);
        self.def.collision.insert(format!("{i:02x}"), col);
        Ok(i)
    }
    fn map(&mut self, kind: usize) -> Result<Vec<u8>> {
        // 28x20 collision cells: actual wide halls, walls on all sides and a two-tile entrance.
        let (w, h) = (28, 20);
        let mut grid = vec![vec![b'.'; w]; h];
        for x in 0..w {
            grid[0][x] = if x % 6 < 2 { b'A' } else { b'g' };
            grid[1][x] = if x % 6 < 2 { b'A' } else { b's' };
            grid[h - 1][x] = b'A';
        }
        for row in &mut grid {
            row[0] = b'A';
            row[w - 1] = b'A';
        }
        let mut rect = |x: usize, y: usize, a: usize, b: usize, ch: u8| {
            for row in grid.iter_mut().skip(y).take(b) {
                for cell in row.iter_mut().skip(x).take(a) {
                    *cell = ch;
                }
            }
        };
        rect(13, 17, 2, 3, b'd');
        match kind {
            0 => {
                rect(3, 4, 5, 1, b'b');
                rect(20, 4, 5, 1, b'D');
                rect(9, 4, 10, 12, b'i');
                rect(12, 5, 4, 10, b'd');
                rect(3, 10, 5, 1, b'f');
                rect(20, 10, 5, 1, b'f');
            }
            1 => {
                rect(4, 4, 20, 12, b'i');
                rect(6, 5, 16, 10, b'x');
                rect(7, 6, 14, 8, b'd');
                rect(3, 3, 4, 1, b'D');
                rect(21, 3, 4, 1, b'D');
            }
            2 => {
                rect(6, 4, 16, 11, b'i');
                rect(7, 5, 14, 9, b'x');
                rect(8, 6, 12, 7, b'd');
                rect(12, 2, 4, 1, b'M');
                rect(3, 12, 3, 1, b'D');
                rect(22, 12, 3, 1, b'D');
            }
            _ => {
                rect(3, 3, 7, 2, b'D');
                rect(18, 3, 7, 2, b'D');
                rect(5, 8, 18, 7, b'i');
                rect(6, 9, 16, 5, b'x');
                rect(7, 10, 14, 3, b'd');
                rect(3, 14, 2, 1, b'F');
                rect(23, 14, 2, 1, b'F');
            }
        }
        drop(rect);
        if kind == 0 || kind == 1 {
            grid[0][13] = b'd';
            grid[0][14] = b'd';
            grid[1][13] = b'd';
            grid[1][14] = b'd';
        }

        grid[10][13] = b'L';
        grid[10][14] = b'R';
        grid[11][13] = b'l';
        grid[11][14] = b'r';
        let mut out = Vec::new();
        for y in (0..h).step_by(2) {
            for x in (0..w).step_by(2) {
                out.push(self.block([
                    grid[y][x],
                    grid[y][x + 1],
                    grid[y + 1][x],
                    grid[y + 1][x + 1],
                ])?);
            }
        }
        Ok(out)
    }
    fn install(self, data: &mut GameDataSet, f: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
        let source = data.maps[LOBBY].attributes.tileset_name.clone();
        let g = format!("gfx/tilesets/{source}.");
        let d = format!("data/tilesets/{source}_");
        let copy: Vec<_> = f
            .iter()
            .filter_map(|(p, v)| {
                if let Some(s) = p.strip_prefix(&g) {
                    Some((format!("gfx/tilesets/{BANK}.{s}"), v.clone()))
                } else if let Some(s) = p.strip_prefix(&d) {
                    Some((format!("data/tilesets/{BANK}_{s}"), v.clone()))
                } else {
                    None
                }
            })
            .collect();
        for (p, v) in copy {
            f.insert(p, v);
        }
        // Original pixel motifs on this private bank only. Four 8x8 glyphs form a
        // 16px trophy/display; source gold and field palettes stay consistent.
        let key = format!("gfx/tilesets/{BANK}.2bpp");
        let sheet = f.get_mut(&key).context("Cup pixel sheet")?;
        for (start, rows) in [
            (
                176u8,
                [
                    "0000000000000000",
                    "0003333333333000",
                    "0003222222223000",
                    "0333211111123330",
                    "0323211111123230",
                    "0323211111123230",
                    "0333211111123330",
                    "0000321112300000",
                    "0000032223000000",
                    "0000003130000000",
                    "0000003130000000",
                    "0000032223000000",
                    "0000333333300000",
                    "0003222222230000",
                    "0003333333330000",
                    "0000000000000000",
                ],
            ),
            (
                172u8,
                [
                    "3333333333333333",
                    "3222222222222223",
                    "3211111111111123",
                    "3211000011111123",
                    "3211011011101123",
                    "3211011011001123",
                    "3211000011011123",
                    "3211111110111123",
                    "3211101101101123",
                    "3211000111011123",
                    "3211110111111123",
                    "3211111111111123",
                    "3222222222222223",
                    "3333333333333333",
                    "3000000000000003",
                    "3333333333333333",
                ],
            ),
        ] {
            for q in 0..4 {
                for y in 0..8 {
                    let mut lo = 0;
                    let mut hi = 0;
                    for x in 0..8 {
                        let v = rows[(q / 2) * 8 + y].as_bytes()[(q % 2) * 8 + x] - b'0';
                        lo |= (v & 1) << (7 - x);
                        hi |= ((v >> 1) & 1) << (7 - x);
                    }
                    let offset = (usize::from(start) + q) * 16 + y * 2;
                    ensure!(offset + 1 < sheet.len(), "Cup graphic size");
                    sheet[offset] = lo;
                    sheet[offset + 1] = hi;
                }
            }
        }
        let png = crate::native_tile_png::from_2bpp(sheet)?;
        f.insert(format!("gfx/tilesets/{BANK}.png"), png);
        f.insert(format!("data/tilesets/{BANK}_metatiles.bin"), self.layout);
        f.insert(
            format!("data/tilesets/{BANK}.json"),
            serde_json::to_vec(&self.def.collision)?,
        );
        f.insert(
            format!("data/tilesets/{BANK}_palette_map.json"),
            serde_json::to_vec(&self.def.palette_map)?,
        );
        data.tilesets.insert(BANK.into(), self.def);
        Ok(())
    }
}
fn shell(
    data: &mut GameDataSet,
    name: &str,
    constant: &str,
    art: &mut Art,
    kind: usize,
) -> Result<MapModule> {
    let mut r = data.maps[LOBBY].clone();
    r.id = name.into();
    r.scripts.clear();
    r.objects.clear();
    r.events.warps.clear();
    r.events.coord_events.clear();
    r.events.bg_events.clear();
    r.scenes.scenes.clear();
    r.map_script_section_commands.clear();
    let old = r.attributes.map_constant.clone().context("Cup group")?;
    let a = &mut r.attributes;
    a.tileset_name = BANK.into();
    a.connections.clear();
    a.connection_flags = None;
    a.fishing_group = None;
    a.width = 14;
    a.height = 10;
    a.map_constant = Some(constant.into());
    a.blocks_label = Some(format!("{name}_Blocks"));
    a.map_scripts_label = Some(format!("{name}_MapScripts"));
    a.map_events_label = Some(format!("{name}_MapEvents"));
    a.border_block = art.block([b'A'; 4])?;
    let bytes = art.map(kind)?;
    r.blocks = bytes.iter().map(|b| u16::from(*b)).collect();
    let meta = data
        .runtime_map_metadata
        .get(&old)
        .context("Cup group")?
        .clone();
    let map_id = data
        .runtime_map_metadata
        .values()
        .filter(|m| m.group_id == meta.group_id)
        .map(|m| m.map_id)
        .max()
        .and_then(|n| n.checked_add(1))
        .context("Cup map ids")?;
    data.runtime_map_metadata.insert(
        constant.into(),
        RuntimeMapMetadata {
            name: name.into(),
            constant: constant.into(),
            map_id,
            width: a.width,
            height: a.height,
            environment: "INDOOR".into(),
            phone_service: a.phone_service,
            ..meta
        },
    );
    data.map_dimensions
        .insert(constant.into(), json!({"width":a.width,"height":a.height}));
    data.map_attributes.insert(name.into(), a.clone());
    data.map_blocks.insert(
        a.blocks_label.clone().unwrap(),
        crate::encode_base64_bytes(&bytes),
    );
    if let Some(l) = data.pokegear_landmarks.map_to_landmark.get(LOBBY).cloned() {
        data.pokegear_landmarks
            .map_to_landmark
            .insert(name.into(), l);
    }
    Ok(r)
}
fn publish(data: &mut GameDataSet, mut r: MapModule, new: bool) -> Result<()> {
    let name = r.id.clone();
    let scripts = r
        .attributes
        .map_scripts_label
        .clone()
        .context("Cup scripts")?;
    let events = r
        .attributes
        .map_events_label
        .clone()
        .context("Cup events")?;
    refresh_event_section(&mut r);
    if !new {
        crate::insert_compiled_map_split_payloads(
            &mut data.map_scripts,
            &mut data.npcs,
            &name,
            &scripts,
            &events,
            &r,
        )?;
    } else {
        for (l, v) in &r.scripts {
            data.map_scripts.insert(l.clone(), v.clone());
        }
        data.map_scripts.insert(
            scripts,
            json!([c("def_scene_scripts", &[]), c("def_callbacks", &[])]),
        );
        data.map_scripts.insert(
            events,
            Value::Array(
                r.map_event_section_commands
                    .iter()
                    .map(|e| json!({"command":e.command,"args":e.args}))
                    .collect(),
            ),
        );
        data.npcs.insert(name.clone(), json!(r.objects));
    }
    data.maps.remove(&name);
    let built = data.assemble_map_module_from_compiled_payloads(&name)?;
    data.maps.insert(name, built);
    Ok(())
}
fn register(
    data: &mut GameDataSet,
    portraits: &mut TrainerPortraitOverrides,
    base: &str,
    id: &str,
    party: &[(&str, u8)],
) -> Result<String> {
    let mut t = data
        .trainers
        .get(base)
        .with_context(|| format!("Cup template {base}"))?
        .clone();
    let dvs = t.party.first().context("Cup DVs")?.dvs;
    let class = t.trainer_class.clone();
    let next = data
        .trainers
        .trainers
        .values()
        .filter(|t| t.trainer_class == class)
        .filter_map(|t| data.story_event_script_constants.global.get(&t.trainer_id))
        .copied()
        .max()
        .unwrap_or(0)
        .checked_add(1)
        .context("Cup trainer id")?;
    t.trainer_id = id.into();
    t.win_quote.clear();
    t.lose_quote.clear();
    t.items.clear();
    t.party = party
        .iter()
        .enumerate()
        .map(|(i, (s, level))| {
            let p = data.create_pokemon(s, *level, dvs)?;
            let item = if i + 1 == party.len() && data.items.contains_key("LEFTOVERS") {
                Some("LEFTOVERS".into())
            } else {
                None
            };
            Ok(TrainerPartyPokemon {
                species: (*s).into(),
                level: *level,
                item,
                moves: p.moves,
                dvs,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    data.trainers.insert(t)?;
    data.story_event_script_constants
        .global
        .insert(id.into(), next);
    portraits.inherit(&data.trainers, id, base);
    Ok(class)
}
fn fight(
    r: &mut MapModule,
    l: &str,
    class: &str,
    tid: &str,
    flag: &str,
    previous: Option<&str>,
    intro: &[&[&str]],
    after: &[&[&str]],
) -> Result<()> {
    let (offer, no, won, again, ready, locked, loss) = (
        format!("{l}Offer"),
        format!("{l}No"),
        format!("{l}Win"),
        format!("{l}Again"),
        format!("{l}Ready"),
        format!("{l}Locked"),
        format!("{l}Loss"),
    );
    say(r, &offer, intro)?;
    say(r, &won, after)?;
    say(r, &loss, &[&["Good match!"]])?;
    say(r, &again, &[&["I want another", "round. Ready?"]])?;
    say(
        r,
        &locked,
        &[
            &["Win the earlier", "round first."],
            &["Ask the attendant", "if you're lost."],
        ],
    )?;
    let mut initial = vec![c("faceplayer", &[])];
    if let Some(p) = previous {
        initial.extend([c("checkevent", &[p]), c("iffalse", &[&format!("{l}Block")])]);
    }
    initial.extend([
        c("opentext", &[]),
        c("checkevent", &[flag]),
        c("iftrue", &[&format!("{l}Rematch")]),
        c("writetext", &[&offer]),
        c("sjump", &[&ready]),
    ]);
    body(r, l, initial);
    body(r, &format!("{l}Block"), vec![c("jumptext", &[&locked])]);
    body(
        r,
        &format!("{l}Rematch"),
        vec![c("writetext", &[&again]), c("sjump", &[&ready])],
    );
    body(r, &no, close());
    body(
        r,
        &ready,
        vec![
            c("yesorno", &[]),
            c("iffalse", &[&no]),
            c("closetext", &[]),
            c("winlosstext", &[&won, &loss]),
            c("loadtrainer", &[class, tid]),
            c("startbattle", &[]),
            c("reloadmapafterbattle", &[]),
            c("setevent", &[flag]),
            c("jumptext", &[&won]),
        ],
    );
    Ok(())
}
fn guard_door(
    r: &mut MapModule,
    l: &str,
    flag: &str,
    blocked: &str,
    to: &str,
    x: u16,
    y: u16,
) -> Result<()> {
    let open = format!("{l}Open");
    body(
        r,
        l,
        vec![
            c("checkevent", &[flag]),
            c("iftrue", &[&open]),
            c("jumptext", &[blocked]),
        ],
    );
    body(r, &open, warp_to(to, x, y));
    Ok(())
}
fn prize(
    r: &mut MapModule,
    label: &str,
    cond: &str,
    claimed: &str,
    item: &str,
    qty: &str,
) -> Result<()> {
    let p = format!("{label}Prize");
    let done = format!("{label}Done");
    let full = format!("{label}Full");
    let wait = format!("{label}Wait");
    talk(r, &done, &[&["Well earned!", "Enjoy your prize."]])?;
    talk(r, &full, &[&["Your BAG is full.", "Come back anytime."]])?;
    talk(r, &wait, &[&["Finish the trial", "to claim this."]])?;
    body(
        r,
        label,
        vec![
            c("checkevent", &[cond]),
            c("iffalse", &[&wait]),
            c("checkevent", &[claimed]),
            c("iftrue", &[&done]),
            c("sjump", &[&p]),
        ],
    );
    body(
        r,
        &p,
        vec![
            c("verbosegiveitem", &[item, qty]),
            c("iffalse", &[&full]),
            c("setevent", &[claimed]),
            c("sjump", &[&done]),
        ],
    );
    Ok(())
}
fn survey(r: &mut MapModule) -> Result<()> {
    actor(r, "MnCupSurveyCurator", "SPRITE_FISHER", 14, 6);
    actor(r, "MnCupSurveyPrize", "SPRITE_CLERK", 22, 6);
    say(
        r,
        "MnCupSurveyIntro",
        &[
            &["The old trail", "records disagree."],
            &["Find VERGLOOM at", "Stillroot Grove."],
            &["Take Route 8.", "Read all 3 clues."],
            &["Then come back", "with your notes."],
        ],
    )?;
    say(
        r,
        "MnCupSurveyQuiz",
        &[&["In the grove,", "what left the"], &["five-toed tracks?"]],
    )?;
    say(
        r,
        "MnCupSurveyWrong",
        &[
            &["Read the prints.", "Also the birch"],
            &["and the moving", "moss by the pool."],
        ],
    )?;
    say(
        r,
        "MnCupSurveyTaleIntro",
        &[
            &["Next: BEMIDJI.", "Tall Tale Trail."],
            &["Follow the dry", "culvert upstream."],
            &["Help the worker", "and meet both"],
            &["old guardians.", "Bring your notes."],
        ],
    )?;
    say(
        r,
        "MnCupSurveyTaleQuiz",
        &[
            &["The log has three", "cuts and a curve."],
            &["Who fits the cuts?"],
        ],
    )?;
    say(
        r,
        "MnCupSurveyTaleWrong",
        &[
            &["Check the camp", "record again."],
            &["The blue clay", "from the hoof is"],
            &["not the same clue", "as three fingers."],
        ],
    )?;
    say(
        r,
        "MnCupSurveyDone",
        &[
            &["Now both trails", "can be mapped."],
            &["No more rumors!", "See our clerk."],
        ],
    )?;
    body(
        r,
        "MnCupSurveyCurator",
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[GROVE]),
            c("iftrue", &["MnCupSurveySecond"]),
            c("checkevent", &[CAUGHT]),
            c("iffalse", &["MnCupSurveyGoGrove"]),
            c("opentext", &[]),
            c("sjump", &["MnCupSurveyGroveMenu"]),
        ],
    );
    body(
        r,
        "MnCupSurveyGoGrove",
        vec![c("jumptext", &["MnCupSurveyIntro"])],
    );
    choice(
        r,
        "MnCupSurveyGroveMenu",
        "MnCupSurveyQuiz",
        &[
            ("A BIRCH SPIRIT", "MnCupSurveyGroveRight"),
            ("AN OLD MOOSE", "MnCupSurveyGroveMiss"),
            ("A CAMPER", "MnCupSurveyGroveMiss"),
        ],
        "MnCupSurveyCancel",
    )?;
    body(r, "MnCupSurveyCancel", close());
    body(r, "MnCupSurveyGroveMiss", read_close("MnCupSurveyWrong"));
    body(
        r,
        "MnCupSurveyGroveRight",
        vec![
            c("setevent", &[GROVE]),
            c("writetext", &["MnCupSurveyTaleIntro"]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    );
    body(
        r,
        "MnCupSurveySecond",
        vec![
            c("checkevent", &[TALE]),
            c("iftrue", &["MnCupSurveyComplete"]),
            c("checkevent", &[BABE]),
            c("iffalse", &["MnCupSurveyGoTale"]),
            c("checkevent", &[BUN]),
            c("iffalse", &["MnCupSurveyGoTale"]),
            c("opentext", &[]),
            c("sjump", &["MnCupSurveyTaleMenu"]),
        ],
    );
    body(
        r,
        "MnCupSurveyGoTale",
        vec![c("jumptext", &["MnCupSurveyTaleIntro"])],
    );
    choice(
        r,
        "MnCupSurveyTaleMenu",
        "MnCupSurveyTaleQuiz",
        &[
            ("BABEHEMOTH", "MnCupSurveyTaleMiss"),
            ("BUNJANT", "MnCupSurveyTaleRight"),
            ("THE WORKER", "MnCupSurveyTaleMiss"),
        ],
        "MnCupSurveyCancel",
    )?;
    body(r, "MnCupSurveyTaleMiss", read_close("MnCupSurveyTaleWrong"));
    body(
        r,
        "MnCupSurveyTaleRight",
        vec![
            c("setevent", &[TALE]),
            c("writetext", &["MnCupSurveyDone"]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    );
    body(
        r,
        "MnCupSurveyComplete",
        vec![c("jumptext", &["MnCupSurveyDone"])],
    );
    prize(r, "MnCupSurveyPrize", TALE, REPORT, "PP_UP", "3")?;
    talk(
        r,
        "MnCupSurveyBoard",
        &[
            &["FIELD NOTES", "1. STILLROOT"],
            &["2. TALL TALE", "Read every clue."],
        ],
    )?;
    sign(r, "MnCupSurveyBoard", 6, 4);
    Ok(())
}
fn stillroot(data: &mut GameDataSet) -> Result<()> {
    let mut r = data.maps["MnStillrootGrove"].clone();
    let ready = "EVENT_MN_ANCIENT_MIRE_TRACKS_READ";
    let mut code = vec![
        c("checkevent", &[CHAMP]),
        c("iffalse", &["MnAncientEnd"]),
        c("checkevent", &[CAUGHT]),
        c("iftrue", &["MnAncientEnd"]),
        c("checkevent", &[ready]),
        c("iftrue", &["MnAncientEnd"]),
    ];
    for (f, hint) in [
        ("EVENT_MN_ANCIENT_MIRE_TIMBER", "MnCupGroveTimber"),
        ("EVENT_MN_ANCIENT_MIRE_FOOTPRINT", "MnCupGrovePrint"),
        ("EVENT_MN_ANCIENT_MIRE_MOSS", "MnCupGroveMoss"),
    ] {
        code.extend([c("checkevent", &[f]), c("iffalse", &[hint])]);
    }
    code.extend([c("opentext", &[]), c("sjump", &["MnCupGroveGuess"])]);
    body(&mut r, "MnAncientCheckTracks", code);
    talk(
        &mut r,
        "MnCupGroveTimber",
        &[&["Look for a fallen", "birch near the"], &["west path."]],
    )?;
    talk(
        &mut r,
        "MnCupGrovePrint",
        &[&["Check the snow", "at the center"], &["of the grove."]],
    )?;
    talk(
        &mut r,
        "MnCupGroveMoss",
        &[
            &["Look for hanging", "moss on the east"],
            &["bank of the pool."],
        ],
    )?;
    say(
        &mut r,
        "MnCupGrovePrompt",
        &[
            &["The prints lead", "to the pool."],
            &["What should you", "follow?"],
        ],
    )?;
    choice(
        &mut r,
        "MnCupGroveGuess",
        "MnCupGrovePrompt",
        &[
            ("DRIFTED SNOW", "MnCupGroveWrong"),
            ("MOVING MOSS", "MnCupGroveRight"),
            ("THE FOOTPATH", "MnCupGroveWrong"),
        ],
        "MnCupGroveCancel",
    )?;
    say(
        &mut r,
        "MnCupGroveTry",
        &[
            &["Something moved", "against the wind."],
            &["Inspect any clue", "to try again."],
        ],
    )?;
    body(&mut r, "MnCupGroveWrong", read_close("MnCupGroveTry"));
    body(&mut r, "MnCupGroveCancel", close());
    body(
        &mut r,
        "MnCupGroveRight",
        vec![
            c("closetext", &[]),
            c("cry", &["VERGLOOM"]),
            c("appear", &["MN_ANCIENT_MIRE_VERGLOOM"]),
            c("setevent", &[ready]),
            c("jumptext", &["MnAncientRevealedText"]),
        ],
    );
    publish(data, r, false)
}
impl GameDataSet {
    pub fn materialize_champion_second_act(
        &mut self,
        files: &mut BTreeMap<String, Vec<u8>>,
        portraits: &mut TrainerPortraitOverrides,
    ) -> Result<()> {
        if !self.maps.contains_key(LOBBY)
            || !self.story_event_script_constants.global.contains_key(CHAMP)
            || self.maps.contains_key("MnChampionAnnex")
        {
            return Ok(());
        }
        flags(self)?;
        let mut art = Art::new(self, files)?;
        let mut a = shell(self, "MnChampionAnnex", ANNEX, &mut art, 0)?;
        let mut t = shell(self, "MnChampionTrials", TRIALS, &mut art, 1)?;
        let mut f = shell(self, "MnChampionFinal", FINAL, &mut art, 2)?;
        let mut s = shell(self, "MnChampionSurvey", SURVEY, &mut art, 3)?;
        art.install(self, files)?;
        let ids = [
            "MN_CUP_VAREL",
            "MN_CUP_BRANNIC",
            "MN_CUP_NOREK",
            "MN_CUP_REED",
        ];
        let classes = [
            register(
                self,
                portraits,
                "MN_GYM_1_REMATCH",
                ids[0],
                &[
                    ("FURROWBANK", 63),
                    ("CASSEROGRE", 64),
                    ("GREYTAG", 64),
                    ("LATCHQUILL", 65),
                    ("CROOKVEIL", 66),
                    ("FORTIGARD", 66),
                ],
            )?,
            register(
                self,
                portraits,
                "MN_GYM_4_REMATCH",
                ids[1],
                &[
                    ("HAULGEIST", 66),
                    ("TRAPNACK", 67),
                    ("MESABLAST", 67),
                    ("PLOWZER", 68),
                    ("LATCHQUILL", 68),
                    ("THUNDRAZE", 69),
                ],
            )?,
            register(
                self,
                portraits,
                "MN_GYM_8_REMATCH",
                ids[2],
                &[
                    ("LUTEBRISK", 69),
                    ("RIMEGUARD", 70),
                    ("VERNACAPE", 70),
                    ("CROOKVEIL", 71),
                    ("PLOWZER", 71),
                    ("CYPRIELLE", 72),
                ],
            )?,
            register(
                self,
                portraits,
                "MN_REED_REFINEMENT",
                ids[3],
                &[
                    ("DAKOTASKIP", 72),
                    ("WINDHOPPER", 72),
                    ("BEETYNAMO", 73),
                    ("MUSKETUNGE", 73),
                    ("GLOAMOWL", 74),
                    ("PRAIRONDO", 76),
                ],
            )?,
        ];
        // New hall: free access to the field survey, upper tournament gates only.
        actor(&mut a, "MnCupAttendant", "SPRITE_RECEPTIONIST", 5, 6);
        actor(&mut a, "MnCupFieldDesk", "SPRITE_FISHER", 22, 6);
        actor(&mut a, "MnCupPrize", "SPRITE_CLERK", 20, 12);
        talk(
            &mut a,
            "MnCupAttendant",
            &[
                &["CHAMPION CUP", "Four rounds."],
                &["VAREL, BRANNIC,", "then NOREK."],
                &["Then REED waits.", "Heal between them."],
                &["Each win stays."],
                &["North door:", "the trial hall."],
            ],
        )?;
        say(
            &mut a,
            "MnCupFieldOffer",
            &[
                &["The trail survey", "needs a veteran."],
                &["Visit our field", "station?"],
            ],
        )?;
        body(
            &mut a,
            "MnCupFieldDesk",
            vec![
                c("faceplayer", &[]),
                c("opentext", &[]),
                c("writetext", &["MnCupFieldOffer"]),
                c("yesorno", &[]),
                c("iffalse", &["MnCupFieldNo"]),
                c("closetext", &[]),
                c("sjump", &["MnCupFieldEnter"]),
            ],
        );
        body(&mut a, "MnCupFieldNo", close());
        body(&mut a, "MnCupFieldEnter", warp_to(SURVEY, 13, 18));
        prize(&mut a, "MnCupPrize", WINS[3], GIFT, "SCOPE_LENS", "1")?;
        door(&mut a, "MnCupBackLobby", 13, 19);
        body(&mut a, "MnCupBackLobby", warp_to("MN_LEAGUE_LOBBY", 20, 14));
        door(&mut a, "MnCupEnterTrials", 13, 0);
        body(&mut a, "MnCupEnterTrials", warp_to(TRIALS, 13, 18));
        // Open arena, each opponent approached voluntarily, no unwanted auto battles.
        actor(&mut t, "MnCupVarel", "SPRITE_MN_LEADER_VAREL", 7, 8);
        actor(&mut t, "MnCupBrannic", "SPRITE_MN_LEADER_BRANNIC", 14, 8);
        actor(&mut t, "MnCupNorek", "SPRITE_MN_LEADER_NOREK", 21, 8);
        fight(
            &mut t,
            "MnCupVarel",
            &classes[0],
            ids[0],
            WINS[0],
            None,
            &[
                &["Back for more?", "Six partners."],
                &["LV 63-66.", "Let's go!"],
            ],
            &[&["That's one round.", "BRANNIC is next."]],
        )?;
        fight(
            &mut t,
            "MnCupBrannic",
            &classes[1],
            ids[1],
            WINS[1],
            Some(WINS[0]),
            &[
                &["I heard you won.", "Six partners."],
                &["LV 66-69.", "Ready?"],
            ],
            &[&["Great work.", "NOREK is next."]],
        )?;
        fight(
            &mut t,
            "MnCupNorek",
            &classes[2],
            ids[2],
            WINS[2],
            Some(WINS[1]),
            &[
                &["Ice is nothing", "without balance."],
                &["Six partners.", "LV 69-72."],
            ],
            &[&["The final awaits", "through the door."]],
        )?;
        door(&mut t, "MnCupBackAnnex", 13, 19);
        body(&mut t, "MnCupBackAnnex", warp_to(ANNEX, 13, 2));
        door(&mut t, "MnCupEnterFinal", 13, 0);
        say(
            &mut t,
            "MnCupFinalBlocked",
            &[&["Win all 3 rounds", "to open the final."]],
        )?;
        guard_door(
            &mut t,
            "MnCupEnterFinal",
            WINS[2],
            "MnCupFinalBlocked",
            FINAL,
            13,
            18,
        )?;
        actor(&mut f, "MnCupReed", "SPRITE_MN_RIVAL_REED", 14, 6);
        actor(&mut f, "MnCupFinalReferee", "SPRITE_GYM_GUIDE", 22, 8);
        talk(
            &mut f,
            "MnCupFinalReferee",
            &[
                &["REED won his side", "of the bracket."],
                &["Both of you", "earned this."],
            ],
        )?;
        fight(
            &mut f,
            "MnCupReed",
            &classes[3],
            ids[3],
            WINS[3],
            Some(WINS[2]),
            &[
                &["You again!", "I trained hard."],
                &["Six partners.", "LV 72-76."],
                &["No excuses.", "Let's finish it."],
            ],
            &[
                &["You got me!", "Next time, though."],
                &["Your Cup prize", "is at the annex."],
            ],
        )?;
        door(&mut f, "MnCupFinalBack", 13, 19);
        body(&mut f, "MnCupFinalBack", warp_to(TRIALS, 13, 2));
        survey(&mut s)?;
        door(&mut s, "MnCupSurveyBack", 13, 19);
        body(&mut s, "MnCupSurveyBack", warp_to(ANNEX, 21, 7));
        for r in [a, t, f, s] {
            publish(self, r, true)?;
        }
        let mut lobby = self.maps[LOBBY].clone();
        let old = lobby
            .scripts
            .get("MnLeagueChallenger")
            .context("Lobby challenger")?
            .clone();
        lobby.scripts.insert("MnCupLobbyOriginal".into(), old);
        say(
            &mut lobby,
            "MnCupLobbyOffer",
            &[
                &["CHAMPION!", "The Cup is open."],
                &["Four strong foes", "and a field survey"],
                &["Go to the annex?"],
            ],
        )?;
        body(
            &mut lobby,
            "MnLeagueChallenger",
            vec![
                c("checkevent", &[CHAMP]),
                c("iffalse", &["MnCupLobbyOriginal"]),
                c("faceplayer", &[]),
                c("opentext", &[]),
                c("writetext", &["MnCupLobbyOffer"]),
                c("yesorno", &[]),
                c("iffalse", &["MnCupLobbyNo"]),
                c("closetext", &[]),
                c("sjump", &["MnCupLobbyEnter"]),
            ],
        );
        body(&mut lobby, "MnCupLobbyNo", close());
        body(&mut lobby, "MnCupLobbyEnter", warp_to(ANNEX, 13, 18));
        publish(self, lobby, false)?;
        stillroot(self)?;
        Ok(())
    }
}
