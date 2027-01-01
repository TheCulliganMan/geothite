//! Minnesota's field line. Story progress unlocks calls and the print album.
//! Contact selection is transient. A save never depends on the order of the book.
use std::sync::LazyLock;

use anyhow::{Context, Result};
use crystal_assets::northstar_friend::CURRENT;

use super::{
    BevyRuntimeShell, PokegearPage, RuntimeShellSnapshot, keepsakes_album, keepsakes_enabled,
    mark_runtime_presentation_dirty, queue_visible_shell_sound_effect,
    record_visible_runtime_action, start_menu_contest_active,
};

#[path = "keepsakes_screen.rs"]
mod screen;
pub(super) use screen::start::{pause, pause_label};

pub(super) fn uses_pause_screen(snapshot: &RuntimeShellSnapshot) -> bool {
    keepsakes_enabled(snapshot)
        && snapshot.link_session.link_mode == 0
        && !start_menu_contest_active(snapshot)
}

#[path = "keepsakes_call_book.rs"]
mod call_book;
use call_book::{Contact, Exchange};

static BOOK: LazyLock<Vec<Contact<'static>>> = LazyLock::new(|| {
    call_book::parse(include_str!(concat!(env!("OUT_DIR"), "/field_calls.json")))
    .unwrap_or_else(|error| {
        // The pause screen must remain usable even without an incoming call indicator.
        bevy::log::error!("Could not read the Keepsakes call book: {error}");
        Vec::new()
    })
});

impl Contact<'_> {
    fn location(&self, snapshot: &RuntimeShellSnapshot) -> &str {
        let flags = &snapshot.progression.active_event_flags;
        match self.name {
            "Ivy" if flags.contains("EVENT_MN_LIGHTHOUSE_SIGNAL") => "Intake",
            "Finn" if flags.contains("EVENT_MN_SURVEY_RESTORED") => "Grand Rapids",
            "Finn" if flags.contains("EVENT_MN_LIGHTHOUSE_SIGNAL") => "Intake",
            _ => self.place,
        }
    }

    fn history(&self, snapshot: &RuntimeShellSnapshot) -> Vec<&Exchange<'_>> {
        let flags = &snapshot.progression.active_event_flags;
        let current = snapshot.boot.modpack_id.split('+').any(|id| id == CURRENT);
        self.updates
            .iter()
            .rev()
            .filter(|update| {
                flags.contains(update.when)
                    && update.requires.is_none_or(|flag| flags.contains(flag))
                    && update.current.is_none_or(|edition| edition == current)
                    && !update.unless.iter().any(|flag| flags.contains(*flag))
            })
            .collect()
    }
}

#[derive(Clone, Copy)]
enum Row {
    Person(&'static Contact<'static>),
    Prints,
    Numbers,
    Rematches,
    Outings,
}

fn directory(s: &RuntimeShellSnapshot) -> Vec<Row> {
    let mut rows: Vec<_> = BOOK
        .iter()
        .filter(|c| !c.history(s).is_empty())
        .map(Row::Person)
        .collect();
    if !keepsakes_album::unlocked(s).is_empty() {
        rows.insert(1.min(rows.len()), Row::Prints);
    }
    if rows.is_empty()
        || s.script_events
            .phone_number_order
            .iter()
            .any(Option::is_some)
    {
        rows.push(Row::Numbers);
    }
    if s.boot.modpack_id.split('+').any(|part| part == "northstar-echoes-v1") {
        rows.push(Row::Rematches);
        rows.push(Row::Outings);
    }
    rows
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
enum View {
    #[default]
    Book,
    Incoming,
    Call {
        age: usize,
        choice: usize,
        answered: bool,
    },
    Album(usize),
    Offline,
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(super) struct Line {
    cursor: usize,
    view: View,
}

#[derive(Clone, Copy)]
pub(super) enum Input {
    Choose,
    Cancel,
    Step(isize),
    Card(isize),
}

fn wrap(index: usize, delta: isize, len: usize) -> usize {
    (index as isize + delta).rem_euclid(len.max(1) as isize) as usize
}

fn service(snapshot: &RuntimeShellSnapshot) -> bool {
    snapshot
        .maps
        .iter()
        .find(|map| map.map_name == snapshot.overworld.map_name)
        .and_then(|map| map.metadata.as_ref())
        .is_some_and(|m| m.phone_service >> 4 == 0)
}

// Offer a single call on the next visit to the Gear. Calls never take control
// in the field. The player can decline and find the topic again in the book.
fn pending(
    shell: &BevyRuntimeShell,
    snapshot: &RuntimeShellSnapshot,
) -> Option<(&'static str, &'static str, usize)> {
    if !snapshot
        .progression
        .active_engine_flags
        .contains("ENGINE_PHONE_CARD")
        || !service(snapshot)
    {
        return None;
    }
    let flags = &snapshot.progression.active_event_flags;
    let (when, who) = [
        ("EVENT_MN_WINONA_CHAMPION_SUPPER", "Mom"),
        ("EVENT_MN_LEAGUE_CHAMPION", "Cousin"),
        ("EVENT_MN_TAPE_AIRED", "Mina"),
        ("EVENT_MN_TAPE_DECIDED", "Finn"),
        ("EVENT_MN_SURVEY_RESTORED", "Jo"),
        ("EVENT_MN_ARC_LINK_SENT", "Ivy"),
        ("EVENT_MN_SURVEY_CHIEF_DEFEATED", "Ivy"),
        ("EVENT_MN_LIGHTHOUSE_SIGNAL", "Ivy"),
        ("EVENT_MN_DEPOT_CLEARED", "Finn"),
        ("EVENT_MN_MINE_INSTRUMENT_RECOVERED", "Sera"),
        ("EVENT_MN_DRILL_STOPPED", "Sera"),
        ("EVENT_MN_HEADWATERS_REPORT", "Tamarack"),
        ("EVENT_MN_BRAINERD_REPORT", "Ivy"),
        ("EVENT_MN_REED_WORKER_RELEASED", "Sera"),
        ("EVENT_MN_ROLL_DECIDED", "Mina"),
        ("EVENT_MN_ICE_CAPTIVE_RESCUED", "Jo"),
        ("EVENT_MN_SLIP_DECIDED", "Jo"),
        ("EVENT_MN_SAT_WITH_CROOKIT", "Cousin"),
        ("EVENT_MN_DELIVERED_ROCHESTER_PARCEL", "Mom"),
        ("EVENT_MN_REED_FIRST_MET", "Tamarack"),
    ]
    .into_iter()
    .find(|(key, _)| flags.contains(*key))?;
    if shell.keepsakes_notified == Some(when) {
        return None;
    }
    let cursor = directory(snapshot)
        .iter()
        .position(|row| matches!(row,Row::Person(c) if c.name==who))?;
    Some((when, who, cursor))
}

pub(super) fn open(shell: &mut BevyRuntimeShell, snapshot: &RuntimeShellSnapshot) -> Result<()> {
    shell.keepsakes_line = None;
    if keepsakes_enabled(snapshot)
        && snapshot
            .progression
            .active_engine_flags
            .contains("ENGINE_PHONE_CARD")
    {
        shell.pokegear_page = PokegearPage::Phone;
        shell.keepsakes_line = Some(shell.northstar_gear.directory.take().unwrap_or_default());
        if let Some((when, who, cursor)) = pending(shell, snapshot) {
            queue_visible_shell_sound_effect(shell, "SFX_CALL")?;
            record_visible_runtime_action(shell, format!("field_line:incoming:{who}"))?;
            shell.keepsakes_notified = Some(when);
            shell.keepsakes_line = Some(Line {
                cursor,
                view: View::Incoming,
            });
        }
    }
    Ok(())
}

pub(super) fn active(shell: &BevyRuntimeShell) -> Option<Line> {
    shell.keepsakes_line.filter(|_| {
        shell.pokegear_menu_open
            && !shell.pokegear_standalone_map
            && shell.pokegear_page == PokegearPage::Phone
            && shell.pokegear_phone_call.is_none()
            && shell.pokegear_phone_menu.is_none()
    })
}

pub(super) fn input(shell: &mut BevyRuntimeShell, input: Input) -> Result<bool> {
    let Some(mut line) = active(shell) else {
        return Ok(false);
    };
    if matches!((line.view, input), (View::Book, Input::Card(_))) {
        shell.northstar_gear.directory = Some(line);
        return Ok(false);
    }
    if matches!((line.view, input), (View::Book, Input::Cancel)) {
        return Ok(false);
    }
    let snapshot = shell.shell.snapshot()?;
    let rows = directory(&snapshot);
    line.cursor = line.cursor.min(rows.len() - 1);
    let selected = rows[line.cursor];
    let mut sound = None;
    match (line.view, input) {
        (View::Incoming, Input::Choose) => {
            line.view = View::Call {
                age: 0,
                choice: 0,
                answered: false,
            }
        }
        (View::Incoming, Input::Cancel) => {
            line.view = View::Book;
            sound = Some("SFX_HANG_UP");
        }
        (View::Book, Input::Step(delta)) => line.cursor = wrap(line.cursor, delta, rows.len()),
        (View::Book, Input::Choose) => match selected {
            Row::Rematches | Row::Outings => {
                super::close_visible_pokegear_menu(shell)?;
                shell.start_menu_cursor = None;
                super::outings::open(shell)?;
                if matches!(selected, Row::Rematches) {
                    super::outings::invitations(shell);
                }
                return Ok(true);
            }
            Row::Prints => {
                line.view =
                    View::Album(keepsakes_album::unlocked(&snapshot).len().saturating_sub(1))
            }
            Row::Numbers => {
                shell.northstar_gear.directory = Some(line);
                shell.keepsakes_line = None;
                mark_runtime_presentation_dirty(shell);
                return Ok(true);
            }
            Row::Person(c) => {
                if service(&snapshot) {
                    sound = Some("SFX_CALL");
                    line.view = View::Call {
                        age: 0,
                        choice: 0,
                        answered: false,
                    };
                    record_visible_runtime_action(shell, format!("field_line:{}", c.name))?;
                } else {
                    sound = Some("SFX_NO_SIGNAL");
                    line.view = View::Offline;
                }
            }
        },
        (View::Call { .. }, Input::Cancel) | (View::Call { answered: true, .. }, Input::Choose) => {
            line.view = View::Book;
            sound = Some("SFX_HANG_UP");
        }
        (
            View::Call {
                age,
                choice,
                answered: false,
            },
            Input::Choose,
        ) => {
            line.view = View::Call {
                age,
                choice,
                answered: true,
            };
            record_visible_runtime_action(
                shell,
                format!("field_line:reply:{}:{age}:{choice}", line.cursor),
            )?;
        }
        (
            View::Call {
                age,
                choice,
                answered: false,
            },
            Input::Step(delta),
        ) => {
            line.view = View::Call {
                age,
                choice: wrap(choice, delta, 2),
                answered: false,
            };
        }
        (View::Call { age, .. }, Input::Card(delta)) => {
            let Row::Person(contact) = selected else {
                anyhow::bail!("expected an active contact")
            };
            line.view = View::Call {
                age: wrap(age, -delta, contact.history(&snapshot).len()),
                choice: 0,
                answered: false,
            };
        }
        (View::Album(index), Input::Card(delta) | Input::Step(delta)) => {
            line.view = View::Album(wrap(
                index,
                delta,
                keepsakes_album::unlocked(&snapshot).len(),
            ));
        }
        (View::Album(index), Input::Choose) => {
            line.view = View::Album(wrap(index, 1, keepsakes_album::unlocked(&snapshot).len()))
        }
        (View::Offline, Input::Choose | Input::Cancel) | (View::Album(_), Input::Cancel) => {
            line.view = View::Book
        }
        _ => return Ok(true),
    }
    if let Some(id) = sound {
        queue_visible_shell_sound_effect(shell, id)?;
    }
    shell.keepsakes_line = Some(line);
    mark_runtime_presentation_dirty(shell);
    Ok(true)
}

fn expand(text: &str, snapshot: &RuntimeShellSnapshot) -> String {
    let name: String = snapshot
        .trainer
        .player_name
        .chars()
        .take(10)
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '\'' | ' ') {
                c
            } else {
                '?'
            }
        })
        .collect();
    let flags = &snapshot.progression.active_event_flags;
    let pal = if flags.contains("EVENT_MN_WINONA_CHIKORITA") {
        "Pouchid"
    } else if flags.contains("EVENT_MN_WINONA_CYNDAQUIL") {
        "Kindlit"
    } else if flags.contains("EVENT_MN_WINONA_TOTODILE") {
        "Birchit"
    } else {
        "partner"
    };
    text.replace("{name}", &name)
        .replace("{pal}", pal)
        .to_ascii_uppercase()
}

impl Line {
    pub(super) fn render_with_print(
        self, snapshot: &RuntimeShellSnapshot, shell: &BevyRuntimeShell,
    ) -> Result<Vec<u8>> {
        let mut pixels = self.render(snapshot)?;
        if let View::Album(i) = self.view
            && let Some(memory) = keepsakes_album::unlocked(snapshot).get(i)
            && memory.scene == 22
            && let Some(print) = &snapshot.progression.fair_print
        {
            super::outings::show::print_winner(&mut pixels, shell, print);
        }
        Ok(pixels)
    }

    pub(super) fn render(self, snapshot: &RuntimeShellSnapshot) -> Result<Vec<u8>> {
        Ok(screen::draw(self, snapshot)?.pixels())
    }
    pub(super) fn lines(self, snapshot: &RuntimeShellSnapshot) -> Result<Vec<String>> {
        screen::lines(self, snapshot).context("field phone content")
    }
}

#[cfg(test)]
pub(super) fn audit(snapshot: &mut RuntimeShellSnapshot) -> Result<()> {
    use anyhow::ensure;
    snapshot.trainer.player_name = "MMMMMMMMMM".into();
    let original = snapshot.boot.modpack_id.clone();
    let mut count = 0;
    for person in BOOK.iter() {
        for exchange in &person.updates {
            snapshot.boot.modpack_id = match exchange.current {
                Some(true) => format!("northstar-keepsakes-v1+{CURRENT}"),
                Some(false) => "northstar-keepsakes-v1".into(),
                None => original.clone(),
            };
            let flags = &mut snapshot.progression.active_event_flags;
            flags.clear();
            flags.insert(exchange.when.into());
            if let Some(required) = exchange.requires {
                ensure!(
                    !person
                        .history(snapshot)
                        .iter()
                        .any(|c| c.title == exchange.title)
                );
                snapshot
                    .progression
                    .active_event_flags
                    .insert(required.into());
            }
            for &blocker in &exchange.unless {
                snapshot
                    .progression
                    .active_event_flags
                    .insert(blocker.into());
                ensure!(
                    !person
                        .history(snapshot)
                        .iter()
                        .any(|c| c.title == exchange.title)
                );
                snapshot.progression.active_event_flags.remove(blocker);
            }
            let cursor = directory(snapshot)
                .iter()
                .position(|r| matches!(r,Row::Person(c) if c.name==person.name))
                .context("reachable contact")?;
            let age = person
                .history(snapshot)
                .iter()
                .position(|r| r.title == exchange.title)
                .context("reachable call")?;
            let book = Line {
                cursor,
                view: View::Book,
            };
            book.render(snapshot)?;
            let incoming = Line {
                cursor,
                view: View::Incoming,
            };
            incoming.render(snapshot)?;
            let preview = incoming.lines(snapshot)?.join(" ");
            let latest = person.history(snapshot)[0];
            ensure!(
                preview.contains("OPTIONAL")
                    && preview.contains(&latest.title.to_ascii_uppercase())
            );
            ensure!(!preview.contains(&expand(latest.hello, snapshot)));
            for choice in 0..2 {
                for answered in [false, true] {
                    let view = View::Call {
                        age,
                        choice,
                        answered,
                    };
                    let call = Line { cursor, view };
                    call.render(snapshot)?;
                    let text = call.lines(snapshot)?.join(" ");
                    ensure!(
                        text.contains(&exchange.title.to_ascii_uppercase()),
                        "wrong topic"
                    );
                    let expected = expand(exchange.topics[choice][usize::from(answered)], snapshot);
                    ensure!(text.contains(&expected), "missing response: {expected}");
                }
            }
            count += 1;
        }
    }
    ensure!(count == 67, "unexpected number of call topics");
    // Old station errands must never appear in Current, including when
    // paging back through the log after the clerk has finished the call.
    let sera = BOOK.iter().find(|c| c.name == "Sera").context("Sera")?;
    for (edition, first, sent) in [
        ("northstar-daybreak-v1", "Warn Nell", "Nell answered"),
        (CURRENT, "The station desk", "A missed reply"),
    ] {
        snapshot.boot.modpack_id = format!("northstar-keepsakes-v1+{edition}");
        snapshot.progression.active_event_flags.clear();
        for (flag, title) in [
            ("EVENT_MN_REED_WORKER_RELEASED", first),
            ("EVENT_MN_SERA_RADIO_SENT", sent),
            ("EVENT_MN_SERA_RADIO_REPORTED", "Two taps"),
        ] {
            snapshot.progression.active_event_flags.insert(flag.into());
            let history = sera.history(snapshot);
            ensure!(history.first().context("station topic")?.title == title);
            ensure!(
                history
                    .iter()
                    .all(|entry| entry.title == title || entry.title == "Brass handle")
            );
        }
    }
    snapshot.boot.modpack_id = original;
    snapshot.progression.active_event_flags.clear();
    for key in [
        "EVENT_MN_HOME_INTRO",
        "EVENT_MN_STARTER_RECEIVED",
        "EVENT_MN_REED_FIRST_MET",
        "EVENT_MN_R01_PARCEL_RECEIVED",
        "EVENT_MN_DISPATCH_NOTE",
        "EVENT_MN_COURIER_DEFEATED",
        "EVENT_MN_REED_WORKER_RELEASED",
        "EVENT_MN_BRAINERD_REPORT",
        "EVENT_MN_DRILL_STOPPED",
        "EVENT_MN_LIGHTHOUSE_SIGNAL",
        "EVENT_MN_SURVEY_RESTORED",
        "EVENT_MN_LEAGUE_CHAMPION",
        "EVENT_MN_WINONA_CHAMPION_SUPPER",
        "EVENT_MN_FAIR_PRIZE_CLAIMED",
        "EVENT_MN_FAIR_FIDDLE",
        "EVENT_MN_FAIR_ENCORE",
        "EVENT_MN_FAIR_ROAST",
        "EVENT_MN_FAIR_HERD",
        "EVENT_MN_FAIR_SKY",
        "EVENT_MN_FAIR_FAMILY",
    ] {
        snapshot.progression.active_event_flags.insert(key.into());
    }
    let total = keepsakes_album::total(snapshot);
    ensure!(keepsakes_album::unlocked(snapshot).len() == total);
    for i in 0..total {
        Line {
            cursor: 1,
            view: View::Album(i),
        }
        .render(snapshot)?;
    }
    Ok(())
}
