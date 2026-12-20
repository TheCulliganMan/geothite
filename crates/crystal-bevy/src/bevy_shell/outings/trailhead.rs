//! The nine postcard views fit the same three-by-three pad as the field grid.
mod postcards;

use crystal_core::input::GameButton;
use crystal_core::state::GameState;

use super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, SEA};
use super::daybook::{self, Shortcut};
use super::{Action, BevyRuntimeShell, Destination, Visit, angling, cycle, nursery};

const STOPS: [Destination; 9] = [
    Destination::Camp,
    Destination::Partners,
    Destination::Angling,
    Destination::Camera,
    Destination::Cabin,
    Destination::Nursery,
    Destination::City,
    Destination::Frontier,
    Destination::Forecast,
];

fn index(chosen: Destination) -> usize {
    STOPS
        .iter()
        .position(|s| *s == chosen)
        .expect("every outing has a tile")
}

fn pending(stop: Destination, state: &GameState) -> Option<&'static str> {
    let log = &state.northstar;
    match stop {
        Destination::Angling if log.fishing.pending.iter().any(|&n| n > 0) => Some("DERBY PRIZE"),
        Destination::Nursery if nursery::waiting(state).is_some() => Some("EGG READY"),
        Destination::City if log.mail_route.is_some() => Some("PLAYBILL"),
        Destination::Frontier if log.frontier.tour.is_some() => Some("TOUR ON HOLD"),
        _ => None,
    }
}

pub(in crate::bevy_shell) fn reminder(state: &GameState) -> &'static str {
    STOPS
        .into_iter()
        .find_map(|stop| pending(stop, state))
        .unwrap_or("LOCAL ACTIVITIES")
}

pub(super) fn neighbor(chosen: Destination, back: bool) -> Destination {
    STOPS[cycle(index(chosen), STOPS.len(), back)]
}

pub(super) fn input(chosen: &mut Destination, button: GameButton) -> Action {
    use GameButton::{A, B, Down, Left, Right, Select, Start, Up};
    let n = index(*chosen);
    *chosen = match button {
        A => return Action::Go(*chosen),
        B => return Action::Back,
        Start => return Action::Shortcut(Shortcut::Book(*chosen)),
        Select => return Action::Go(Destination::Forecast),
        Up => STOPS[(n + 6) % 9],
        Down => STOPS[(n + 3) % 9],
        Left | Right => neighbor(*chosen, button == Left),
    };
    Action::Stay
}

pub(super) fn draw(
    c: &mut Canvas,
    chosen: Destination,
    shell: &BevyRuntimeShell,
    visit: &Visit,
    spot: angling::Spot,
) {
    let state = shell.shell.session().state();
    let sky = visit.sky;
    let minute = state.time.registers.minutes;
    c.header(
        "OUTINGS",
        &format!("{} {:02}:{minute:02}", sky.region.name(), sky.hour),
    );
    if c.0.pixels.is_empty() {
        c.0.labels
            .push(format!("SELECTED {}", chosen.name().to_uppercase()));
        c.0.labels.push("ARROWS MOVE  SELECT FORECAST".into());
    }
    for (i, stop) in STOPS.into_iter().enumerate() {
        let on = chosen == stop;
        let x = 28 + 52 * (i as i32 % 3);
        let y = 15 + 30 * (i as i32 / 3);
        let border = if on { GOLD } else { SEA };
        c.frame(x - 25, y, 50, 29, border, if on { GOLD } else { NAVY });
        if stop.locked(shell, visit, spot).is_some() {
            c.middle(x, y + 6, "LOCKED", if on { NIGHT } else { SEA });
        } else if !c.0.pixels.is_empty() {
            let t = if on { visit.time() } else { 0 };
            postcards::paint(c, x, y + 2, stop, state, visit, t);
            if on {
                for side in [-1, 1] {
                    for d in 0..4 {
                        c.rect(x + side * (23 - d), y + 7 + d, 1, 7 - 2 * d, GOLD);
                    }
                }
            }
        }
        c.middle(x, y + 20, stop.name(), if on { NIGHT } else { PAPER });
        if let Some(label) = pending(stop, state) {
            if c.0.pixels.is_empty() {
                c.0.labels.push(label.into());
            } else {
                c.frame(x + 13, y + 1, 10, 12, NIGHT, GOLD);
                c.rect(x + 17, y + 3, 2, 5, NIGHT);
                c.rect(x + 17, y + 9, 2, 2, NIGHT);
            }
        }
    }
    c.rect(0, 105, 160, 25, NAVY);
    let [title, detail] = if let Some(reason) = chosen.locked(shell, visit, spot) {
        [format!("{}  LOCKED", chosen.name()), reason.into()]
    } else {
        daybook::notes(chosen, state, visit, spot)
    };
    c.center(108, &title, MINT);
    c.center(119, &detail, PAPER);
    c.footer(if chosen.locked(shell, visit, spot).is_some() {
        "ARROWS BROWSE   B OUT"
    } else {
        "A GO   START DAYBOOK B OUT"
    });
}

pub(super) struct Welcome;

impl super::Page for Welcome {
    fn input(
        &mut self,
        shell: &mut BevyRuntimeShell,
        _: &mut Visit,
        b: GameButton,
    ) -> anyhow::Result<Action> {
        Ok(match b {
            GameButton::A | GameButton::Start => {
                shell
                    .shell
                    .session_mut()
                    .state_mut()
                    .script_runtime
                    .memory
                    .insert(super::access::GUIDE.into(), "1".into());
                Action::Back
            }
            GameButton::B => Action::Field,
            _ => Action::Stay,
        })
    }

    fn draw(&self, c: &mut Canvas, shell: &BevyRuntimeShell, _: &Visit) {
        c.rect(0, 0, 160, 144, NIGHT);
        c.header("OUTINGS", "FIELD GUIDE");
        c.frame(3, 18, 154, 52, SEA, NAVY);
        if shell
            .shell
            .session()
            .state()
            .storage
            .party
            .pokemon
            .iter()
            .flatten()
            .any(|p| !p.is_egg)
        {
            c.center(24, "PLAY WITH YOUR PARTNER", GOLD);
            c.center(36, "OR CAMP ON ROUTE 1.", PAPER);
        } else {
            c.center(24, "CHECK THE FORECAST!", GOLD);
            c.center(36, "MEET A PARTNER TO PLAY.", PAPER);
        }
        c.center(48, "VISIT PLACES TO OPEN", PAPER);
        c.center(59, "MORE LOCAL ACTIVITIES.", PAPER);
        c.center(79, "PHONE  /  REMATCHES", MINT);
        c.center(92, "BEAT A ROUTE TRAINER.", PAPER);
        c.center(103, "WIN 3 OTHER BATTLES,", PAPER);
        c.center(114, "THEN CALL TO MEET UP.", PAPER);
        c.footer("A SEE OUTINGS  B EXIT");
    }
}
