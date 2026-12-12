//! The same three wall fixtures run the room before a badge and the independent
//! Master Trial afterwards. Permanent switches and changed blocks share the
//! room's original battle, map entry and save-resume refresh path.

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::grand_marais_modpack::authoring::command as c;
use crate::{CompiledGamePack, MapModule, northstar_gym_floors};

const FIRST: &str = "TRAINER_1_DEFEATED";
const SECOND: &str = "TRAINER_2_DEFEATED";
const EAST: &str = "V2_RELAY_EAST";

struct Course<'a> {
    room: &'a mut MapModule,
    slot: usize,
}

impl Course<'_> {
    fn event(&self, key: &str) -> String {
        format!("EVENT_MN_GYM_{}_{key}", self.slot)
    }

    fn label(&self, name: &str) -> String {
        format!("{}Puzzle{name}", self.room.id)
    }

    fn put(&mut self, suffix: &str, rows: Vec<Value>) -> Result<()> {
        let label = self.label(suffix);
        ensure!(
            self.room
                .scripts
                .insert(label.clone(), Value::Array(rows))
                .is_none(),
            "occupied {label}"
        );
        Ok(())
    }

    fn rows(&mut self, suffix: &str) -> Result<&mut Vec<Value>> {
        let label = format!("{}{suffix}", self.room.id);
        self.room
            .scripts
            .get_mut(&label)
            .and_then(Value::as_array_mut)
            .with_context(|| format!("missing course program {label}"))
    }

    fn check(&self, key: &str) -> Value {
        c("checkevent", &[&self.event(key)])
    }

    fn set(&self, key: &str) -> Value {
        c("setevent", &[&self.event(key)])
    }

    fn branch(&self, op: &str, name: &str) -> Value {
        c(op, &[&self.label(name)])
    }

    fn say(&self, text: &str) -> Value {
        self.branch("jumptext", &format!("{text}Text"))
    }

    fn finish(&self, text: &str) -> [Value; 2] {
        [
            c("scall", &[&format!("{}RefreshGates", self.room.id)]),
            self.say(text),
        ]
    }

    // Keep the post-badge question and reward path intact. Read both the
    // approach and the lamp from the installed wall, never from screen space.
    fn station(&mut self, index: usize, lamp: &str, actions: Vec<Value>) -> Result<()> {
        let suffix = format!("Trial{index}");
        let switch = format!("Wall{index}");
        let branch = self.branch("iffalse", &switch);
        let locked = c("iffalse", &[&format!("{}TrialLocked", self.room.id)]);
        let script = self.rows(&suffix)?;
        ensure!(script.get(1) == Some(&locked), "unexpected trial guard");
        script[1] = branch;
        self.put(&switch, actions)?;
        let label = format!("{}{suffix}", self.room.id);
        let wall = self
            .room
            .events
            .bg_events
            .iter()
            .find(|e| e.script == label)
            .context("wall switch")?;
        let signal = format!("Signal{}At{}", wall.x & !1, wall.y & !1);
        let original = format!("{}TrialLamp{index}", self.room.id);
        let muted = [
            self.check("DEFEATED"),
            c("iftrue", &[&original]),
            self.check(lamp),
            c("iftrue", &[&format!("{}{signal}Lit", self.room.id)]),
        ];
        let rows = self.rows(&signal)?;
        let old = rows.clone();
        rows.splice(..2, muted);
        ensure!(
            self.room
                .scripts
                .insert(original, Value::Array(old))
                .is_none()
        );
        Ok(())
    }

    // A cleared room always stays clear, including saves predating the puzzle.
    fn require(&mut self, keys: &[&str]) -> Result<()> {
        let deny = format!("{}V2QualifyDenied", self.room.id);
        let mut guards = Vec::new();
        for key in keys {
            guards.extend([self.check(key), c("iffalse", &[&deny])]);
        }
        let badge = self.check("DEFEATED");
        let qualify = self.rows("V2Qualify")?;
        ensure!(qualify.first() == Some(&badge), "missing victory bypass");
        qualify.splice(2..2, guards);
        Ok(())
    }

    fn simple_switch(&mut self, index: usize, key: &str, text: &str) -> Result<()> {
        let mut rows = vec![self.set(key)];
        rows.extend(self.finish(text));
        self.station(index, key, rows)
    }

    fn menu(&mut self, name: &str, choices: &[(&str, &str)]) -> Result<Vec<Value>> {
        let options = format!("{name}Options");
        let header = format!("{name}Header");
        let mut rows = vec![
            c("db", &["STATICMENU_CURSOR"]),
            c("db", &[&choices.len().to_string()]),
        ];
        let mut body = vec![
            c("opentext", &[]),
            self.branch("writetext", &format!("{name}Text")),
            self.branch("loadmenu", &header),
            c("verticalmenu", &[]),
            c("closewindow", &[]),
        ];
        for (i, (option, target)) in choices.iter().enumerate() {
            rows.push(c("db", &[&format!("\"{option}@\"")]));
            body.push(c("ifequal", &[&(i + 1).to_string(), &self.label(target)]));
        }
        body.extend([c("closetext", &[]), c("end", &[])]);
        self.put(&options, rows)?;
        self.put(
            &header,
            vec![
                c("db", &["MENU_BACKUP_TILES"]),
                c("menu_coords", &["0", "0", "17", "9"]),
                self.branch("dw", &options),
                c("db", &["1"]),
            ],
        )?;
        Ok(body)
    }
}

/// Adds first-visit lamp logic and physical shortcuts, retaining the room's
/// trainer receipts and its original leader, prize and rematch programs.
pub(super) fn install(
    pack: &mut CompiledGamePack,
    room: &mut MapModule,
    slot: usize,
) -> Result<()> {
    let mut course = Course { room, slot };
    match slot {
        1 => relay(&mut course)?,
        2 => quarry(&mut course)?,
        3 => substation(&mut course)?,
        4 => foundry(&mut course)?,
        5 => airworks(&mut course)?,
        6 => lake(&mut course)?,
        7 => nursery(&mut course)?,
        8 => harbor(&mut course)?,
        _ => anyhow::bail!("invalid Gym {slot}"),
    }
    northstar_gym_floors::install(pack, room, slot)
}

fn relay(g: &mut Course<'_>) -> Result<()> {
    g.simple_switch(1, "CLOCK", "Start")?;
    for (index, end, text) in [(2, "MOON", "West"), (3, "STAR", "East")] {
        let mut rows = vec![g.set(end), g.set("LAP")];
        rows.extend(g.finish(text));
        g.station(index, end, rows)?;
    }
    let gate = [
        g.check("DEFEATED"),
        c("iftrue", &[&format!("{}V2Gate0Open", g.room.id)]),
        g.check("CLOCK"),
        c("iffalse", &[&format!("{}V2Gate0Closed", g.room.id)]),
    ];
    g.rows("V2Gate0")?.splice(0..0, gate);
    g.require(&["CLOCK", "LAP"])
}

fn quarry(g: &mut Course<'_>) -> Result<()> {
    let mut load = vec![g.check("BALANCED"), g.branch("iftrue", "Balanced")];
    load.extend(g.menu("Load", &[("ONE STONE", "One"), ("THREE STONES", "Three")])?);
    g.station(2, "LOADED", load)?;
    for (count, op) in [("One", "clearevent"), ("Three", "setevent")] {
        let mut rows = vec![
            c("closetext", &[]),
            g.set("LOADED"),
            c(op, &[&g.event("HEAVY")]),
        ];
        rows.extend(g.finish(count));
        g.put(count, rows)?;
    }
    let mut weigh = vec![
        g.check("BALANCED"),
        g.branch("iftrue", "Balanced"),
        g.check("LOADED"),
        g.branch("iffalse", "Empty"),
    ];
    weigh.extend(g.menu(
        "Weigh",
        &[
            ("TWO STONES", "Two"),
            ("THREE STONES", "Miss"),
            ("FOUR STONES", "Four"),
        ],
    )?);
    g.station(3, "BALANCED", weigh)?;
    g.put("Empty", vec![g.say("Empty")])?;
    for (count, correct) in [("Two", "iftrue"), ("Four", "iffalse")] {
        g.put(
            count,
            vec![
                g.check("HEAVY"),
                g.branch(correct, "Even"),
                g.branch("sjump", "Miss"),
            ],
        )?;
    }
    g.put(
        "Miss",
        vec![
            c("closetext", &[]),
            g.check("HEAVY"),
            g.branch("iftrue", "Heavy"),
            g.say("Light"),
        ],
    )?;
    g.put("Heavy", vec![g.say("Heavy")])?;
    g.put(
        "Even",
        vec![
            c("closetext", &[]),
            g.set("BALANCED"),
            g.branch("sjump", "Balanced"),
        ],
    )?;
    g.put("Balanced", g.finish("Balanced").into())?;
    g.require(&["BALANCED"])
}

// The Moon is on the far side of the west bridge. Breaking the feed
// retracts that bridge. The one-way service drop still reaches the lobby.
fn substation(g: &mut Course<'_>) -> Result<()> {
    let mut trip = vec![
        g.check("V2_EAST_FEED_ON"),
        g.branch("iftrue", "Join"),
        g.set("ISOLATED"),
        c("clearevent", &[&g.event("V2_WEST_FEED_ON")]),
        g.set("V2_WEST_FEED_OFF"),
    ];
    trip.extend(g.finish("Trip"));
    g.station(2, "ISOLATED", trip)?;
    let mut join = vec![
        g.check("ISOLATED"),
        g.branch("iffalse", "Overload"),
        g.set("LINKED"),
        g.set("V2_WEST_FEED_ON"),
        c("clearevent", &[&g.event("V2_WEST_FEED_OFF")]),
    ];
    join.extend(g.finish("Join"));
    g.put("Join", join)?;
    g.put("Overload", vec![g.say("Overload")])?;
    let guard = [
        g.check("ISOLATED"),
        g.branch("iffalse", "Live"),
        g.check("V2_WEST_FEED_ON"),
        g.branch("iftrue", "Live"),
    ];
    g.rows("EAST_FEEDERRoutingON")?.splice(2..2, guard);
    g.put("Live", vec![c("closetext", &[]), g.say("Live")])?;
    let locked = [
        g.check("LINKED"),
        c("iftrue", &[&format!("{}V2Complete", g.room.id)]),
    ];
    for side in ["EAST", "WEST"] {
        g.rows(&format!("{side}_FEEDERRouting"))?
            .splice(0..0, locked.clone());
    }
    let court = g.check("COURT_OPEN");
    let gate = g.rows("V2Gate2")?;
    gate[2] = court;
    g.require(&["LINKED", FIRST, SECOND])
}

fn foundry(g: &mut Course<'_>) -> Result<()> {
    g.simple_switch(2, "DIE", "Die")?;
    g.simple_switch(3, "BLANK", "Blank")?;
    let mut press = vec![
        g.check("DIE"),
        g.branch("iffalse", "MissingDie"),
        g.check("BLANK"),
        g.branch("iffalse", "MissingBlank"),
        g.set("MINTED"),
    ];
    press.extend(g.finish("Minted"));
    g.station(1, "MINTED", press)?;
    g.put("MissingDie", vec![g.say("MissingDie")])?;
    g.put("MissingBlank", vec![g.say("MissingBlank")])?;
    // A single vote still opens the middle lift landing. The stamped
    // medallion lifts the grille to the north of it.
    let open = c("iftrue", &[&format!("{}V2Gate1Open", g.room.id)]);
    let votes = [g.check(FIRST), open.clone(), g.check(SECOND), open];
    g.rows("V2Gate1")?.splice(0..0, votes);
    g.require(&["MINTED"])
}

fn airworks(g: &mut Course<'_>) -> Result<()> {
    // The Moon uncouples the belts. From then on the upper bank always
    // runs opposite to the lower one, in either setting of the four dials.
    g.simple_switch(2, "CROSSED", "Belt")?;
    for i in [2, 3] {
        let gate = format!("V2Gate{i}");
        let suffix = format!("Reverse{i}");
        let program = [g.check("CROSSED"), g.branch("iftrue", &suffix)];
        g.rows(&gate)?.splice(0..0, program);
        g.put(
            &suffix,
            vec![
                g.check(EAST),
                c("iftrue", &[&format!("{}{gate}Closed", g.room.id)]),
                c("sjump", &[&format!("{}{gate}Open", g.room.id)]),
            ],
        )?;
    }
    let finish = c("sjump", &[&format!("{}V2QualifyAccepted", g.room.id)]);
    g.rows("V2Qualify")?.splice(4.., [finish]);
    g.require(&["CROSSED", EAST])
}

fn lake(g: &mut Course<'_>) -> Result<()> {
    for (i, win, side, text) in [
        (2, SECOND, "WEST_LOCK", "West"),
        (3, FIRST, "EAST_LOCK", "East"),
    ] {
        let mut rows = vec![
            g.check(win),
            g.branch("iffalse", &format!("Need{text}")),
            g.set(side),
            g.set("LOW_TIDE"),
        ];
        rows.extend(g.finish(text));
        g.station(i, side, rows)?;
        g.put(&format!("Need{text}"), vec![g.say(&format!("Need{text}"))])?;
    }
    g.require(&["LOW_TIDE"])
}

fn nursery(g: &mut Course<'_>) -> Result<()> {
    // The two outside grow lamps share the Moon's return wire. Each
    // reverses the middle lamp as well as itself. The Moon toggles alone.
    for (index, name) in [(1, "SUN"), (2, "MOON"), (3, "STAR")] {
        let flip = format!("Flip{name}");
        let dark = format!("Dark{name}");
        g.put(
            &flip,
            vec![
                g.check(name),
                g.branch("iftrue", &dark),
                g.set(name),
                c("end", &[]),
            ],
        )?;
        g.put(
            &dark,
            vec![c("clearevent", &[&g.event(name)]), c("end", &[])],
        )?;
        let mut rows = vec![
            g.check("BLOOM"),
            g.branch("iftrue", "Bloom"),
            g.branch("scall", &flip),
        ];
        if index != 2 {
            rows.push(g.branch("scall", "FlipMOON"));
        }
        rows.extend([
            g.branch("scall", "Grow"),
            c("scall", &[&format!("{}RefreshGates", g.room.id)]),
            g.check("BLOOM"),
            g.branch("iftrue", "Bloom"),
            g.check("SUN"),
            g.branch("iffalse", "NeedSun"),
            g.check("STAR"),
            g.branch("iffalse", "NeedStar"),
            g.say("NeedMoon"),
        ]);
        g.station(index, name, rows)?;
    }
    let mut grow = Vec::new();
    for lamp in ["SUN", "MOON", "STAR"] {
        grow.extend([g.check(lamp), g.branch("iffalse", "Dormant")]);
    }
    grow.extend([g.set("BLOOM"), c("end", &[])]);
    g.put("Grow", grow)?;
    g.put("Dormant", vec![c("end", &[])])?;
    for reply in ["Bloom", "NeedSun", "NeedStar"] {
        g.put(reply, vec![g.say(reply)])?;
    }
    let open = [
        g.check("BLOOM"),
        c("iftrue", &[&format!("{}V2Gate0Open", g.room.id)]),
    ];
    g.rows("V2Gate0")?.splice(0..0, open);
    g.require(&["BLOOM"])
}

fn harbor(g: &mut Course<'_>) -> Result<()> {
    let mut rows = vec![
        g.check(FIRST),
        g.branch("iffalse", "NeedWest"),
        g.set("BEACON"),
    ];
    rows.extend(g.finish("Skate"));
    g.station(2, "BEACON", rows)?;
    g.put("NeedWest", vec![g.say("NeedWest")])?;
    let open = [
        g.check("DEFEATED"),
        c("iftrue", &[&format!("{}V2Gate0Open", g.room.id)]),
        g.check("BEACON"),
        c("iffalse", &[&format!("{}V2Gate0Closed", g.room.id)]),
    ];
    g.rows("V2Gate0")?.splice(0..0, open);
    g.require(&["BEACON"])
}
