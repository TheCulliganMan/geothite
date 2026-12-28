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

#[derive(serde::Deserialize)]
struct CupTile {
    palette: u8,
    footing: String,
    rows: Vec<String>,
}
#[derive(serde::Deserialize)]
struct CupRoomArt {
    tiles: Vec<CupTile>,
    grid: Vec<Vec<usize>>,
    border: usize,
}
#[derive(serde::Deserialize)]
struct CupArtSource {
    palettes: Vec<String>,
    rooms: Vec<CupRoomArt>,
}
struct Art {
    name: String,
    def: TilesetDefinition,
    layout: Vec<u8>,
    sheet: Vec<u8>,
    cells: Vec<([u8; 4], String)>,
    grid: Vec<Vec<usize>>,
    border: usize,
    palettes: Vec<String>,
}
impl Art {
    fn new(kind: usize) -> Result<Self> {
        // Each hall receives its own native bank: complete architectural
        // compositions fit without painting arbitrary offsets in old tiles.
        let source: CupArtSource = serde_json::from_str(include_str!(
            "../../../planning/minnesota/revisions/champion-cup-v01/architecture.json"
        ))?;
        ensure!(
            source.palettes.len() == 8 && source.rooms.len() == 4,
            "Cup art plan"
        );
        let room = source.rooms.into_iter().nth(kind).context("Cup hall art")?;
        let mut def = TilesetDefinition {
            collision: BTreeMap::new(),
            palette_map: vec![0; 256],
        };
        let mut sheet = vec![0; 4096];
        let mut cells = Vec::new();
        let mut glyphs = BTreeMap::<(u8, [u8; 16]), u8>::new();
        for tile in room.tiles {
            ensure!(
                tile.palette < 8
                    && matches!(tile.footing.as_str(), "FLOOR" | "WALL" | "COUNTER")
                    && tile.rows.len() == 16
                    && tile
                        .rows
                        .iter()
                        .all(|r| r.len() == 16 && r.bytes().all(|v| matches!(v, b'0'..=b'3'))),
                "Cup native tile"
            );
            let mut ids = [0; 4];
            for (q, id) in ids.iter_mut().enumerate() {
                let mut pixels = [0; 16];
                for y in 0..8 {
                    let mut lo = 0;
                    let mut hi = 0;
                    for x in 0..8 {
                        let v = tile.rows[(q / 2) * 8 + y].as_bytes()[(q % 2) * 8 + x] - b'0';
                        lo |= (v & 1) << (7 - x);
                        hi |= ((v >> 1) & 1) << (7 - x);
                    }
                    pixels[y * 2] = lo;
                    pixels[y * 2 + 1] = hi;
                }
                let key = (tile.palette, pixels);
                *id = if let Some(&existing) = glyphs.get(&key) {
                    existing
                } else {
                    let next = u8::try_from(glyphs.len()).context("Cup hall glyph budget")?;
                    let at = usize::from(next);
                    sheet[at * 16..at * 16 + 16].copy_from_slice(&pixels);
                    def.palette_map[at] = tile.palette | if next >= 128 { 8 } else { 0 };
                    glyphs.insert(key, next);
                    next
                };
            }
            cells.push((ids, tile.footing));
        }
        ensure!(
            room.border < cells.len()
                && room.grid.len() == 20
                && room
                    .grid
                    .iter()
                    .all(|r| r.len() == 28 && r.iter().all(|i| *i < cells.len())),
            "Cup hall dimensions"
        );
        Ok(Self {
            name: format!("{BANK}_{kind}"),
            def,
            layout: Vec::new(),
            sheet,
            cells,
            grid: room.grid,
            border: room.border,
            palettes: source.palettes,
        })
    }
    fn block(&mut self, cells: [usize; 4]) -> Result<u8> {
        let mut tiles = [0; 16];
        let mut col = Vec::new();
        for (q, i) in cells.into_iter().enumerate() {
            let (ids, foot) = self.cells.get(i).context("Cup tile")?;
            let off = (q / 2) * 8 + (q % 2) * 2;
            for (j, part) in [0, 1, 4, 5].into_iter().enumerate() {
                tiles[off + part] = ids[j];
            }
            col.push(foot.clone());
        }
        if let Some(i) = self.layout.chunks_exact(16).enumerate().find_map(|(i, t)| {
            (t == tiles && self.def.collision.get(&format!("{i:02x}")) == Some(&col)).then_some(i)
        }) {
            return Ok(u8::try_from(i)?);
        }
        let i = u8::try_from(self.layout.len() / 16).context("Cup hall metatile budget")?;
        self.layout.extend(tiles);
        self.def.collision.insert(format!("{i:02x}"), col);
        Ok(i)
    }
    fn map(&mut self) -> Result<Vec<u8>> {
        let grid = self.grid.clone();
        let mut out = Vec::new();
        for y in (0..20).step_by(2) {
            for x in (0..28).step_by(2) {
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
    fn install(self, data: &mut GameDataSet, files: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
        let bank = &self.name;
        let mut pal = String::new();
        for row in &self.palettes {
            let mut channels = Vec::new();
            for color in row.split_ascii_whitespace() {
                ensure!(color.len() == 6 && color.is_ascii(), "Cup RGB");
                for i in [0, 2, 4] {
                    channels.push((u8::from_str_radix(&color[i..i + 2], 16)? >> 3).to_string());
                }
            }
            ensure!(channels.len() == 12, "Cup palette");
            pal.push_str(&format!(
                "RGB {}
",
                channels.join(",")
            ));
        }
        files.insert(format!("gfx/tilesets/{bank}.pal"), pal.into_bytes());
        files.insert(
            format!("gfx/tilesets/{bank}.png"),
            crate::native_tile_png::from_2bpp(&self.sheet)?,
        );
        files.insert(format!("gfx/tilesets/{bank}.2bpp"), self.sheet);
        files.insert(format!("data/tilesets/{bank}_metatiles.bin"), self.layout);
        files.insert(
            format!("data/tilesets/{bank}.json"),
            serde_json::to_vec(&self.def.collision)?,
        );
        files.insert(
            format!("data/tilesets/{bank}_palette_map.json"),
            serde_json::to_vec(&self.def.palette_map)?,
        );
        data.tilesets.insert(self.name, self.def);
        Ok(())
    }
}
fn shell(data: &mut GameDataSet, name: &str, constant: &str, art: &mut Art) -> Result<MapModule> {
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
    a.tileset_name = art.name.clone();
    a.connections.clear();
    a.connection_flags = None;
    a.fishing_group = None;
    a.width = 14;
    a.height = 10;
    a.map_constant = Some(constant.into());
    a.blocks_label = Some(format!("{name}_Blocks"));
    a.map_scripts_label = Some(format!("{name}_MapScripts"));
    a.map_events_label = Some(format!("{name}_MapEvents"));
    a.border_block = art.block([art.border; 4])?;
    let bytes = art.map()?;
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
    let given = format!("{label}Given");
    let full = format!("{label}Full");
    let wait = format!("{label}Wait");
    let receipt = match (item, qty) {
        ("SCOPE_LENS", "1") => "SCOPE LENS!",
        ("PP_UP", "3") => "3 PP UP!",
        ("LEFTOVERS", "1") => "LEFTOVERS!",
        _ => anyhow::bail!("unknown Champion prize {item} x{qty}"),
    };
    talk(r, &given, &[&["You received", receipt]])?;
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
            // A nonverbose grant and receipt execute in the same run.
            // Keep all four old command offsets for pending legacy saves.
            c("giveitem", &[item, qty]),
            c("iffalse", &[&full]),
            c("setevent", &[claimed]),
            c("sjump", &[&given]),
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
const GROVE_CLUES: &[(&str, &[&[&str]])] = &[
    ("MnAncientMossText", &[
        &["A long braid of", "moss hangs loose."],
        &["The birches sway", "away from the"],
        &["pool, but the moss", "draws toward it."],
        &["It pulls back as", "you reach for it."],
    ]),
    ("MnAncientRevealedText", &[
        &["Crunch. A birch", "steps out by the"],
        &["pool. VERGLOOM", "shakes off snow."],
        &["Follow the raised", "middle trail north"],
        &["and approach it", "from the south."],
    ]),
    ("MnCupGrovePrompt", &[
        &["The prints lead", "to the pool."],
        &["What moved against", "the wind?"],
    ]),
];

/// A baked Cup already owns all three labels. Check every original before
/// replacing only dialogue, never create a missing cue or change a receipt.
fn refresh_baked_grove_clues(scripts: &mut crate::MapScripts) -> Result<bool> {
    for (label, _) in GROVE_CLUES {
        let old = scripts.get(*label).with_context(|| format!("missing baked grove clue {label}"))?;
        ensure!(old.as_array().is_some_and(|rows| {
            !rows.is_empty() && rows.iter().all(|row| {
                matches!(row.get("command").and_then(Value::as_str),
                    Some("text" | "line" | "para" | "cont" | "done"))
            })
        }), "baked grove clue is not dialogue {label}");
    }
    let mut replacements = Vec::new();
    for &(label, pages) in GROVE_CLUES {
        let native = pages.iter().map(|lines| AuthoredDialoguePage {
            lines: lines.iter().map(|line| (*line).to_owned()).collect(),
        }).collect::<Vec<_>>();
        let revised = authored_dialogue::compile(&native)?;
        if scripts.get(label) != Some(&revised) {
            replacements.push((label, revised));
        }
    }
    let changed = !replacements.is_empty();
    for (label, revised) in replacements {
        scripts.insert(label.into(), revised);
    }
    Ok(changed)
}

fn refresh_baked_stillroot(data: &mut GameDataSet) -> Result<()> {
    const MAP: &str = "MnStillrootGrove";
    let room = data.maps.get(MAP).context("baked Champion grove")?;
    let mut scripts = room.scripts.clone();
    if refresh_baked_grove_clues(&mut scripts)? {
        // Split publication touches only the changed dialogue bodies and
        // retains runtime geometry, actors, actions, gates and flags.
        crate::world_quests_north::edit(data, MAP, |room| {
            room.scripts = scripts;
            Ok(())
        })?;
    }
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
    // The three native clue receipts and existing deduction are unchanged.
    // Give the natural trace that makes the correct answer inferable even
    // without knowing the old script or selecting every menu item.
    for label in ["MnAncientMossText","MnAncientRevealedText"] {
        ensure!(r.scripts.contains_key(label),"missing original grove clue {label}");
    }
    for &(label, pages) in GROVE_CLUES {
        say(&mut r, label, pages)?;
    }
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
        {
            return Ok(());
        }
        if self.maps.contains_key("MnChampionAnnex") {
            return refresh_baked_stillroot(self);
        }
        flags(self)?;
        let mut art = Art::new(0)?;
        let mut a = shell(self, "MnChampionAnnex", ANNEX, &mut art)?;
        art.install(self, files)?;
        let mut art = Art::new(1)?;
        let mut t = shell(self, "MnChampionTrials", TRIALS, &mut art)?;
        art.install(self, files)?;
        let mut art = Art::new(2)?;
        let mut f = shell(self, "MnChampionFinal", FINAL, &mut art)?;
        art.install(self, files)?;
        let mut art = Art::new(3)?;
        let mut s = shell(self, "MnChampionSurvey", SURVEY, &mut art)?;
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

// A veteran completes the expedition by observation, not ownership. The
// previous saved survey receipts and reward keep their exact identities;
// this refinement is applied after all previously shipped event allocations.
const SURVEY_WON: &str = "EVENT_MN_CUP_FIELD_ROWE_WON";
const SURVEY_GIFT: &str = "EVENT_MN_CUP_FIELD_ROWE_GIFT";
const SURVEY_TRAINER: &str = "MN_CUP_FIELD_ROWE";
const BIRCH_SEEN: &str = "EVENT_MN_ANCIENT_MIRE_TRACKS_READ";
const OX_SEEN: &str = "EVENT_MN_TALL_TALE_OX_REVEALED";
const KEEPER_SEEN: &str = "EVENT_MN_TALL_TALE_CAMP_KEEPER_REVEALED";

const FIELD_GROVE: &[&[&str]] = &[
    &["ROWE: The water", "is back. So are"],
    &["the old stories.", "People want proof."],
    &["Help mark safe", "paths to keep"],
    &["visitors away", "from the nests."],
    &["Take Route 8 to", "STILLROOT GROVE."],
    &["Read the birch on", "the west path,"],
    &["prints in snow,", "moss by east pool."],
    &["Reveal VERGLOOM.", "No catch needed."],
    &["Return via ELY's", "LEAGUE lobby."],
    &["Ask the southeast", "challenger for"],
    &["the ANNEX. Ask", "the east desk for"],
    &["the FIELD STATION.", "I'll be there."],
];

const FIELD_TALE: &[&[&str]] = &[
    &["ROWE: You found", "the birch spirit!"],
    &["Now for BEMIDJI.", "TALL TALE TRAIL."],
    &["Read the culvert,", "the tracks and"],
    &["the timber stack.", "Help the worker."],
    &["Find the blue ox", "and camp keeper."],
    &["No catch needed.", "Return via ELY's"],
    &["LEAGUE lobby. Ask", "the challenger"],
    &["for the ANNEX.", "Ask its east desk"],
    &["for the FIELD", "STATION. See you!"],
];

const FIELD_RECONCILED: &[&[&str]] = &[
    &["ROWE: Three rare", "POKEMON are seen"],
    &["on two trails.", "Good evidence!"],
    &["Now I can mark", "the paths away"],
    &["from their homes.", "Thanks, CHAMPION."],
    &["Ask the clerk", "for your PP UP."],
    &["If you want one", "more challenge,"],
    &["talk to me again."],
];

const FIELD_TRIAL_OFFER: &[&[&str]] = &[
    &["ROWE: Keepers", "guard these paths."],
    &["My four partners", "patrol the lakes"],
    &["and the woods.", "Their LV is 58-61."],
    &["A keeper's match?", "It's your choice."],
];

const FIELD_TRIAL_WIN: &[&[&str]] = &[
    &["ROWE: Well done.", "I'd trust your"],
    &["team on my trail.", "Take a field prize"],
    &["from me whenever", "you're ready."],
];

const FIELD_RESTORED: &[&[&str]] = &[
    &["ROWE: The safe", "paths are marked."],
    &["Kids can explore", "without chasing"],
    &["rare POKEMON.", "Let them roam."],
    &["Thank you for", "knowing their ways"],
];

const FIELD_DESK_OFFER: &[&[&str]] = &[
    &["ROWE is planning", "safe trails."],
    &["Find 3 legends.", "Sightings count."],
    &["No catch needed.", "Then, if you want,"],
    &["battle ROWE at", "the station."],
    &["Visit our station?"],
];

const FIELD_LOBBY_OFFER: &[&[&str]] = &[
    &["CHAMPION!", "The Cup is open."],
    &["Four strong foes", "or help ROWE map"],
    &["the restored land.", "Your choice."],
    &["Go to the annex?"],
];

impl GameDataSet {
    /// Extend the existing optional Champion field survey with a genuine
    /// end-of-expedition trainer challenge. No title or legendary gate moves.
    pub fn materialize_champion_field_expedition(
        &mut self,
        portraits: &mut TrainerPortraitOverrides,
    ) -> Result<()> {
        if !self.maps.contains_key("MnChampionSurvey")
            || self.saved_story_event_constant_declares_flag(SURVEY_WON)
        {
            return Ok(());
        }
        for f in [CHAMP, GROVE, TALE, REPORT, CAUGHT, BABE, BUN, BIRCH_SEEN, OX_SEEN, KEEPER_SEEN] {
            ensure!(self.saved_story_event_constant_declares_flag(f), "field survey receipt {f}");
        }
        ensure!(self.items.contains_key("LEFTOVERS"), "field expedition prize");
        let constants = &mut self.story_event_script_constants;
        let mut last = constants.global.iter().chain(constants.maps.values().flatten())
            .filter(|(k, _)| k.starts_with("EVENT_")).map(|(_, v)| *v)
            .max().context("field expedition event floor")?;
        for flag in [SURVEY_WON, SURVEY_GIFT] {
            last += 1;
            ensure!(last <= i64::from(u16::MAX), "field expedition event capacity");
            ensure!(constants.global.insert(flag.into(), last).is_none(), "duplicate field expedition receipt");
        }
        let class = register(self, portraits, "MN_RIVER_CONFLUENCE_FISHER", SURVEY_TRAINER, &[
            ("BARBELISK", 58), ("SHEDSTAG", 59), ("GLOAMOWL", 60), ("RIMEGUARD", 61),
        ])?;
        self.trainers.trainers.get_mut(SURVEY_TRAINER).context("field curator battle")?.name = "ROWE".into();
        let mut r = self.maps["MnChampionSurvey"].clone();
        // Every prior text label and menu destination remains present, even
        // on an existing save with either completed report or caught rare.
        say(&mut r, "MnCupSurveyIntro", FIELD_GROVE)?;
        say(&mut r, "MnCupSurveyTaleIntro", FIELD_TALE)?;
        say(&mut r, "MnCupSurveyDone", FIELD_RECONCILED)?;
        talk(&mut r, "MnCupSurveyBoard", &[
            &["FIELD EXPEDITION", "1. STILLROOT"],
            &["2. TALL TALE", "Just observe."],
            &["3. ROWE's trial", "LV 58-61."],
        ])?;
        body(&mut r, "MnCupSurveyCurator", vec![
            c("faceplayer", &[]), c("checkevent", &[CHAMP]),
            c("iffalse", &["MnFieldBeforeTitle"]),
            c("checkevent", &[GROVE]), c("iftrue", &["MnCupSurveySecond"]),
            c("checkevent", &[CAUGHT]), c("iftrue", &["MnFieldGroveReport"]),
            c("checkevent", &[BIRCH_SEEN]), c("iffalse", &["MnCupSurveyGoGrove"]),
            c("sjump", &["MnFieldGroveReport"]),
        ]);
        body(&mut r, "MnFieldGroveReport", vec![c("opentext", &[]), c("sjump", &["MnCupSurveyGroveMenu"])]);
        body(&mut r, "MnCupSurveySecond", vec![
            c("checkevent", &[TALE]), c("iftrue", &["MnCupSurveyComplete"]),
            c("checkevent", &[BABE]), c("iftrue", &["MnFieldKeeperCheck"]),
            c("checkevent", &[OX_SEEN]), c("iffalse", &["MnCupSurveyGoTale"]),
            c("sjump", &["MnFieldKeeperCheck"]),
        ]);
        body(&mut r, "MnFieldKeeperCheck", vec![
            c("checkevent", &[BUN]), c("iftrue", &["MnFieldTaleReport"]),
            c("checkevent", &[KEEPER_SEEN]), c("iffalse", &["MnCupSurveyGoTale"]),
            c("sjump", &["MnFieldTaleReport"]),
        ]);
        body(&mut r, "MnFieldTaleReport", vec![c("opentext", &[]), c("sjump", &["MnCupSurveyTaleMenu"])]);
        talk(&mut r, "MnFieldBeforeTitle", &[&["Field expedition", "for CHAMPIONS."]])?;
        body(&mut r, "MnCupSurveyComplete", vec![
            c("checkevent", &[SURVEY_WON]), c("iftrue", &["MnFieldRowePrize"]),
            c("sjump", &["MnFieldRowe"]),
        ]);
        fight(&mut r, "MnFieldRowe", &class, SURVEY_TRAINER, SURVEY_WON, Some(TALE),
            FIELD_TRIAL_OFFER,
            FIELD_TRIAL_WIN,
        )?;
        // The existing clerk PP UP prize remains unchanged. The new reward
        // has its own saved claim with the standard full-Bag retry.
        prize(&mut r, "MnFieldRowePrize", SURVEY_WON, SURVEY_GIFT, "LEFTOVERS", "1")?;
        talk(&mut r, "MnFieldRowePrizeDone", FIELD_RESTORED)?;
        crate::world_quests_north::edit(self, "MnChampionSurvey", |room| {
            room.scripts = r.scripts;
            Ok(())
        })?;
        crate::world_quests_north::edit(self, "MnChampionAnnex", |a| say(a, "MnCupFieldOffer", FIELD_DESK_OFFER))?;
        crate::world_quests_north::edit(self, LOBBY, |lobby| say(lobby, "MnCupLobbyOffer", FIELD_LOBBY_OFFER))?;
        Ok(())
    }
}

#[cfg(test)]
mod field_story_tests {
    use super::*;
    #[test]
    fn baked_grove_refresh_preserves_actions_and_is_idempotent() -> Result<()> {
        let mut scripts = crate::MapScripts::default();
        for &(label, _) in GROVE_CLUES {
            scripts.insert(label.into(), Value::Array(vec![c("text", &["\"Old clue.\""]), c("done", &[])]));
        }
        scripts.insert("MnCupGroveRight".into(), Value::Array(vec![
            c("appear", &["MN_ANCIENT_MIRE_VERGLOOM"]),
            c("setevent", &["EVENT_MN_ANCIENT_MIRE_TRACKS_READ"]),
            c("jumptext", &["MnAncientRevealedText"]),
        ]));
        let old = scripts.clone();
        assert!(refresh_baked_grove_clues(&mut scripts)?);
        assert_eq!(scripts.len(), old.len());
        assert_eq!(scripts["MnCupGroveRight"], old["MnCupGroveRight"]);
        for &(label, _) in GROVE_CLUES {
            assert_ne!(scripts[label], old[label]);
        }
        let once = scripts.clone();
        assert!(!refresh_baked_grove_clues(&mut scripts)?);
        assert_eq!(scripts, once);
        scripts.remove("MnCupGrovePrompt");
        let missing = scripts.clone();
        assert!(refresh_baked_grove_clues(&mut scripts).is_err());
        assert_eq!(scripts, missing);
        scripts.insert("MnCupGrovePrompt".into(), Value::Array(vec![c("end", &[])]));
        let wrong = scripts.clone();
        assert!(refresh_baked_grove_clues(&mut scripts).is_err());
        assert_eq!(scripts, wrong);
        Ok(())
    }

    #[test]
    fn post_title_field_story_compiles_exact_pages_and_names_optional_landmarks() -> Result<()> {
        for pages in [
            FIELD_GROVE, FIELD_TALE, FIELD_RECONCILED, FIELD_TRIAL_OFFER,
            FIELD_TRIAL_WIN, FIELD_RESTORED, FIELD_DESK_OFFER, FIELD_LOBBY_OFFER,
        ] {
            let native = pages.iter().map(|p| AuthoredDialoguePage {
                lines: p.iter().map(|l| (*l).to_owned()).collect()
            }).collect::<Vec<_>>();
            authored_dialogue::compile(&native)?;
        }
        let words = |pages: &[&[&str]]| pages.iter()
            .flat_map(|p| p.iter().copied()).collect::<Vec<_>>().join(" ");
        let grove = words(FIELD_GROVE);
        for cue in ["Route 8", "STILLROOT GROVE", "west path", "prints in snow",
            "moss by east pool", "VERGLOOM", "No catch needed", "LEAGUE lobby", "southeast challenger", "ANNEX", "east desk", "FIELD STATION"] {
            assert!(grove.contains(cue), "missing first field cue {cue}");
        }
        let tale = words(FIELD_TALE);
        for cue in ["BEMIDJI", "TALL TALE TRAIL", "culvert", "tracks", "timber stack",
            "worker", "blue ox", "camp keeper", "No catch needed", "ELY", "LEAGUE lobby", "ANNEX", "east desk", "FIELD STATION"] {
            assert!(tale.contains(cue), "missing second field cue {cue}");
        }
        assert!(words(FIELD_RECONCILED).contains("Three rare POKEMON are seen on two trails"));
        assert!(words(FIELD_TRIAL_OFFER).contains("It's your choice."));
        assert!(words(FIELD_LOBBY_OFFER).contains("Your choice."));
        Ok(())
    }
}

/// Source-only test receipt from the exact production Cup bank authoring.
#[cfg(test)]
pub(crate) fn court_native_preimage(kind:usize) -> Result<(Vec<u16>,Vec<u8>,TilesetDefinition)> {
    let mut art=Art::new(kind)?;
    let border=art.border;
    art.block([border;4])?;
    let blocks=art.map()?.into_iter().map(u16::from).collect();
    Ok((blocks,art.layout,art.def))
}
