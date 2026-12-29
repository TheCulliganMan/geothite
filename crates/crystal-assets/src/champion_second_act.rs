use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::runtime_script_authoring::{
    choice, command as c, refresh_event_section, scene_dialogue, scene_pages, scene_text,
};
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
fn body(r: &mut MapModule, l: &str, v: Vec<Value>) {
    r.scripts.insert(l.into(), Value::Array(v));
}
fn scene_talk(room: &mut MapModule, label: &str) -> Result<()> {
    let text = format!("{label}Text");
    scene_text(room, &text)?;
    body(room, label, vec![c("jumptext", &[&text])]);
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
    for label in [&offer, &won, &loss, &again, &locked] {
        scene_text(r, label)?;
    }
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
    // The receipt follows the actual item and count. The clerk's other
    // responses depend on which prize the player has come to collect.
    let receipt_label = format!("{given}Text");
    let page = AuthoredDialoguePage { lines: vec!["You received".into(), receipt.into()] };
    r.scripts.insert(receipt_label.clone(), authored_dialogue::compile(&[page])?);
    body(r, &given, vec![c("jumptext", &[&receipt_label])]);
    for label in [&done, &full, &wait] {
        scene_talk(r, label)?;
    }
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
fn catch_survey_label(label: &str) -> &str {
    match label {
        "MnCupSurveyIntro" => "MnCupCatchSurveyIntro",
        "MnCupSurveyTaleIntro" => "MnCupCatchSurveyTaleIntro",
        "MnCupSurveyDone" => "MnCupCatchSurveyDone",
        "MnCupSurveyBoardText" => "MnCupCatchSurveyBoardText",
        "MnCupFieldOffer" => "MnCupCatchFieldOffer",
        "MnCupLobbyOffer" => "MnCupCatchLobbyOffer",
        _ => label,
    }
}

fn catch_survey_text(room: &mut MapModule, label: &str) -> Result<()> {
    room.scripts.insert(label.into(), scene_pages(catch_survey_label(label))?);
    Ok(())
}

fn survey(r: &mut MapModule) -> Result<()> {
    actor(r, "MnCupSurveyCurator", "SPRITE_FISHER", 14, 6);
    actor(r, "MnCupSurveyPrize", "SPRITE_CLERK", 22, 6);
    // Earlier regional packs use the catch-based survey. The Basin
    // expedition replaces its prompts along with the sighting predicates.
    for label in ["MnCupSurveyIntro", "MnCupSurveyTaleIntro", "MnCupSurveyDone"] {
        catch_survey_text(r, label)?;
    }
    for label in [
        "MnCupSurveyQuiz",
        "MnCupSurveyWrong",
        "MnCupSurveyTaleQuiz",
        "MnCupSurveyTaleWrong",
    ] {
        scene_text(r, label)?;
    }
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
    catch_survey_text(r, "MnCupSurveyBoardText")?;
    body(r, "MnCupSurveyBoard", vec![c("jumptext", &["MnCupSurveyBoardText"])]);
    sign(r, "MnCupSurveyBoard", 6, 4);
    Ok(())
}
const GROVE_CLUES: &[&str] = &["MnAncientMossText", "MnAncientRevealedText", "MnCupGrovePrompt"];

/// A baked Cup already owns all three labels. Check every original before
/// replacing only dialogue, never create a missing cue or change a receipt.
fn refresh_baked_grove_clues(scripts: &mut crate::MapScripts) -> Result<bool> {
    for &label in GROVE_CLUES {
        let old = scripts.get(label).with_context(|| format!("missing baked grove clue {label}"))?;
        ensure!(old.as_array().is_some_and(|rows| {
            !rows.is_empty() && rows.iter().all(|row| {
                matches!(row.get("command").and_then(Value::as_str),
                    Some("text" | "line" | "para" | "cont" | "done"))
            })
        }), "baked grove clue is not dialogue {label}");
    }
    let mut replacements = Vec::new();
    for &label in GROVE_CLUES {
        let revised = scene_pages(label)?;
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

// A preinstalled Cup may predate the optional sighting-based expedition.
// Its earlier survey still asks for catches until that branch is installed.
fn refresh_baked_cup(data: &mut GameDataSet) -> Result<()> {
    refresh_baked_stillroot(data)?;
    let expedition = data.saved_story_event_constant_declares_flag(SURVEY_WON);
    for map in [
        LOBBY,
        "MnChampionAnnex",
        "MnChampionTrials",
        "MnChampionFinal",
        "MnChampionSurvey",
        "MnStillrootGrove",
    ] {
        let Some(room) = data.maps.get(map) else { continue };
        let mut updates = BTreeMap::new();
        for label in room.script_text_bodies.keys() {
            if !label.starts_with("MnCup") && !label.starts_with("MnField") {
                continue;
            }
            let source = if expedition { label.as_str() } else { catch_survey_label(label) };
            if let Some(pages) = scene_dialogue().get(source)
                && room.scripts.get(label).is_some_and(|old| old != pages)
            {
                updates.insert(label.clone(), pages.clone());
            }
        }
        if !updates.is_empty() {
            crate::world_quests_north::edit(data, map, |room| {
                room.scripts.extend(updates);
                Ok(())
            })?;
        }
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
    for label in ["MnCupGroveTimber", "MnCupGrovePrint", "MnCupGroveMoss"] {
        scene_talk(&mut r, label)?;
    }
    // The three native clue receipts and existing deduction are unchanged.
    // Give the natural trace that makes the correct answer inferable even
    // without knowing the old script or selecting every menu item.
    for label in ["MnAncientMossText","MnAncientRevealedText"] {
        ensure!(r.scripts.contains_key(label),"missing original grove clue {label}");
    }
    for &label in GROVE_CLUES {
        scene_text(&mut r, label)?;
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
    scene_text(&mut r, "MnCupGroveTry")?;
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
            return refresh_baked_cup(self);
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
        scene_talk(&mut a, "MnCupAttendant")?;
        catch_survey_text(&mut a, "MnCupFieldOffer")?;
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
        )?;
        fight(
            &mut t,
            "MnCupBrannic",
            &classes[1],
            ids[1],
            WINS[1],
            Some(WINS[0]),
        )?;
        fight(
            &mut t,
            "MnCupNorek",
            &classes[2],
            ids[2],
            WINS[2],
            Some(WINS[1]),
        )?;
        door(&mut t, "MnCupBackAnnex", 13, 19);
        body(&mut t, "MnCupBackAnnex", warp_to(ANNEX, 13, 2));
        door(&mut t, "MnCupEnterFinal", 13, 0);
        scene_text(&mut t, "MnCupFinalBlocked")?;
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
        scene_talk(&mut f, "MnCupFinalReferee")?;
        fight(
            &mut f,
            "MnCupReed",
            &classes[3],
            ids[3],
            WINS[3],
            Some(WINS[2]),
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
        catch_survey_text(&mut lobby, "MnCupLobbyOffer")?;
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
        scene_text(&mut r, "MnCupSurveyIntro")?;
        scene_text(&mut r, "MnCupSurveyTaleIntro")?;
        scene_text(&mut r, "MnCupSurveyDone")?;
        scene_talk(&mut r, "MnCupSurveyBoard")?;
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
        scene_talk(&mut r, "MnFieldBeforeTitle")?;
        body(&mut r, "MnCupSurveyComplete", vec![
            c("checkevent", &[SURVEY_WON]), c("iftrue", &["MnFieldRowePrize"]),
            c("sjump", &["MnFieldRowe"]),
        ]);
        fight(&mut r, "MnFieldRowe", &class, SURVEY_TRAINER, SURVEY_WON, Some(TALE))?;
        // The existing clerk PP UP prize remains unchanged. The new reward
        // has its own saved claim with the standard full-Bag retry.
        prize(&mut r, "MnFieldRowePrize", SURVEY_WON, SURVEY_GIFT, "LEFTOVERS", "1")?;
        crate::world_quests_north::edit(self, "MnChampionSurvey", |room| {
            room.scripts = r.scripts;
            Ok(())
        })?;
        crate::world_quests_north::edit(self, "MnChampionAnnex", |a| {
            scene_text(a, "MnCupFieldOffer")
        })?;
        crate::world_quests_north::edit(self, LOBBY, |lobby| scene_text(lobby, "MnCupLobbyOffer"))?;
        Ok(())
    }
}

#[cfg(test)]
mod field_story_tests {
    use super::*;
    #[test]
    fn baked_grove_refresh_preserves_actions_and_is_idempotent() -> Result<()> {
        let mut scripts = crate::MapScripts::default();
        for &label in GROVE_CLUES {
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
        for &label in GROVE_CLUES {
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
    fn champion_catalog_covers_all_expanded_native_talk_fight_prize_and_survey_bodies() -> Result<()> {
        use crate::runtime_script_authoring::scene_words as words;
        let mut labels = std::collections::BTreeSet::new();
        for prefix in ["MnCupVarel", "MnCupBrannic", "MnCupNorek", "MnCupReed", "MnFieldRowe"] {
            for suffix in ["Offer", "Win", "Loss", "Again", "Locked"] {
                labels.insert(format!("{prefix}{suffix}"));
            }
        }
        // prize() generates three canonical terminal bodies; the successful
        // item receipt is correctly compiled from the actual item and count.
        for prefix in ["MnCupPrize", "MnCupSurveyPrize", "MnFieldRowePrize"] {
            for suffix in ["Done", "Full", "Wait"] {
                labels.insert(format!("{prefix}{suffix}Text"));
            }
        }
        for label in ["MnCupGroveTimber", "MnCupGrovePrint", "MnCupGroveMoss",
            "MnCupAttendant", "MnCupFinalReferee", "MnCupSurveyBoard", "MnFieldBeforeTitle"] {
            labels.insert(format!("{label}Text"));
        }
        for label in ["MnCupSurveyQuiz", "MnCupSurveyWrong", "MnCupSurveyTaleQuiz",
            "MnCupSurveyTaleWrong", "MnCupFinalBlocked", "MnCupGroveTry"] {
            labels.insert(label.into());
        }
        labels.extend(GROVE_CLUES.iter().map(|label| (*label).to_owned()));
        for label in ["MnCupSurveyIntro", "MnCupSurveyTaleIntro", "MnCupSurveyDone",
            "MnCupSurveyBoardText", "MnCupFieldOffer", "MnCupLobbyOffer"] {
            labels.insert(label.into());
            labels.insert(catch_survey_label(label).into());
        }
        assert_eq!(labels.len(), 61);
        for label in labels {
            assert!(!words(&label)?.is_empty(), "{label}");
        }
        assert!(words("MnFieldBeforeTitleText")?.contains("needs a CHAMPION"));
        assert!(!scene_dialogue().contains_key("MnFieldBeforeTitle"));
        Ok(())
    }

    #[test]
    fn post_title_field_story_compiles_exact_pages_and_names_optional_landmarks() -> Result<()> {
        use crate::runtime_script_authoring::scene_words as words;
        for label in ["MnFieldRoweWin", "MnFieldRowePrizeDoneText", "MnCupFieldOffer"] {
            assert!(!words(label)?.is_empty());
        }
        let grove = words("MnCupSurveyIntro")?;
        for cue in ["Route 8", "STILLROOT GROVE", "west path", "prints in snow",
            "moss by east pool", "VERGLOOM", "No catch needed", "LEAGUE lobby", "southeast challenger", "ANNEX", "east desk", "FIELD STATION"] {
            assert!(grove.contains(cue), "missing first field cue {cue}");
        }
        let tale = words("MnCupSurveyTaleIntro")?;
        for cue in ["BEMIDJI", "TALL TALE TRAIL", "culvert", "tracks", "timber stack",
            "worker", "blue ox", "camp keeper", "No catch needed", "ELY", "LEAGUE lobby", "ANNEX", "east desk", "FIELD STATION"] {
            assert!(tale.contains(cue), "missing second field cue {cue}");
        }
        assert!(words("MnCupSurveyDone")?.contains("Three rare POKEMON are seen on two trails"));
        assert!(words("MnFieldRoweOffer")?.contains("It's your choice."));
        assert!(words("MnCupLobbyOffer")?.contains("Your choice."));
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
