//! Notes from the current visit. Underlying activities own all transactions,
//! including when a player enters partway through a menu.
use anyhow::Result;
use crystal_core::input::GameButton;
use crystal_core::northstar::weather::Region;
use crystal_core::northstar::{day, partner_id};
use crystal_core::state::GameState;

use super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, SEA, SKY};
use super::northstar_frontier::{self, Entrance};
use super::{
    Action, BevyRuntimeShell, Destination, Page, Visit, angling, cabin, camera, camp, city,
    forecast, nursery, scenery, trailhead,
};

pub(super) enum Shortcut {
    Book(Destination),
    Cook,
    Fetch,
    Finds,
    Log,
    Derby,
    Album,
    Jobs,
    Visits,
    Pair,
    Eggs,
    Schedule,
    Later,
    Trophies,
}

impl Shortcut {
    pub(super) fn open(
        self,
        shell: &mut BevyRuntimeShell,
        visit: &mut Visit,
        spot: angling::Spot,
    ) -> Box<dyn Page> {
        match self {
            Self::Book(stop) => Box::new(Daybook {
                stop,
                second: false,
                spot,
            }),
            Self::Cook | Self::Fetch | Self::Finds => {
                let mut page = camp::Camp::new(shell, visit, !matches!(self, Self::Cook));
                match self {
                    Self::Cook => page.cook(),
                    Self::Fetch => page.fetch(),
                    _ => page.finds(),
                }
                Box::new(page)
            }
            Self::Log | Self::Derby => {
                let mut page = angling::Fishing::new(shell, visit);
                if matches!(self, Self::Log) {
                    page.open_log();
                } else {
                    page.open_derby();
                }
                Box::new(page)
            }
            Self::Album | Self::Jobs => {
                let mut page = camera::Camera::new(shell, visit);
                page.album(shell.shell.session().state(), matches!(self, Self::Jobs));
                Box::new(page)
            }
            Self::Visits => {
                let mut page = cabin::Cabin::new(shell, visit);
                page.visits();
                Box::new(page)
            }
            Self::Pair | Self::Eggs => {
                let mut page = nursery::Nursery::new(shell, visit);
                let state = shell.shell.session().state();
                if matches!(self, Self::Pair) {
                    page.pair(state);
                } else {
                    page.eggs(state);
                }
                Box::new(page)
            }
            Self::Schedule => {
                let mut page = city::Town::new(shell, visit);
                page.schedule();
                Box::new(page)
            }
            Self::Later => Box::new(forecast::Forecast::later()),
            Self::Trophies => Box::new(cabin::Trophies::default()),
        }
    }
}

struct Daybook {
    stop: Destination,
    second: bool,
    spot: angling::Spot,
}

fn tip(stop: Destination, second: bool) -> &'static str {
    let pair = match stop {
        Destination::Camp => ["3 GOOD HITS MASTER A DISH", "A TO GREET  SELECT PHOTO"],
        Destination::Partners => ["LINE UP FIVE RETURNS", "WALK WITH YOUR LEAD"],
        Destination::Angling => ["SELECT FOR LOCAL CATCHES", "A TO CLAIM YOUR PRIZES"],
        Destination::Camera => ["UP OR DOWN SKIPS SIX", "KEEP PRINTS TO EARN CASH"],
        Destination::Cabin => ["A USE  SELECT DECORATE", "ENTER OR REVISIT A CARD"],
        Destination::Nursery => ["SELECT CYCLES GOOD PAIRS", "A SHOWS THE FAMILY"],
        Destination::City => ["SAY HI FOR A PLAYBILL", "SELECT FINDS A NEW STAMP"],
        Destination::Frontier => ["TRACK SIX VENUES", "SPEND BP ON PRIZES"],
        Destination::Forecast => ["SELECT COMPARES REGIONS", "UP OR DOWN MOVES 3 HOURS"],
    };
    pair[usize::from(second)]
}

fn links(stop: Destination) -> [(&'static str, Action); 2] {
    use Action::{Go, Shortcut as Open};
    use Destination::{Cabin, Camp, City, Forecast, Frontier, Partners};
    use Shortcut::{
        Album, Cook, Derby, Eggs, Fetch, Finds, Jobs, Later, Log, Pair, Schedule, Visits,
    };
    match stop {
        Camp => [("COOK", Open(Cook)), ("SHORE", Go(Camp))],
        Partners => [("FETCH", Open(Fetch)), ("FINDS", Open(Finds))],
        Destination::Angling => [("CATCH LOG", Open(Log)), ("DERBY", Open(Derby))],
        Destination::Camera => [("ALBUM", Open(Album)), ("CLUB JOBS", Open(Jobs))],
        Cabin => [("CABIN", Go(Cabin)), ("FRIENDS", Open(Visits))],
        Destination::Nursery => [("PAIR", Open(Pair)), ("EGGS", Open(Eggs))],
        City => [("TOWNS", Go(City)), ("SCHEDULE", Open(Schedule))],
        Frontier => [
            ("MEDALS", Action::Frontier(Entrance::Medals)),
            ("EXCHANGE", Action::Frontier(Entrance::Exchange)),
        ],
        Forecast => [("NOW", Go(Forecast)), ("IN 6 HOURS", Open(Later))],
    }
}

/// Short enough to fit under the grid at the native six-pixel advance.
pub(super) fn notes(
    stop: Destination,
    state: &GameState,
    v: &Visit,
    spot: angling::Spot,
) -> [String; 2] {
    let log = &state.northstar;
    match stop {
        Destination::Camp | Destination::Partners => {
            let Some(mon) = camp::member(state, v.partner) else {
                return ["EGGS ARE RESTING".into(), "BRING A HATCHED PARTNER".into()];
            };
            let name = if mon.nickname.is_empty() {
                &mon.species.id
            } else {
                &mon.nickname
            };
            let name: String = name.chars().take(10).collect();
            if stop == Destination::Camp {
                let dish = camp::favorite_dish(state, mon);
                let mastered = log.recipes.count_ones();
                [
                    format!("{name}  {dish}"),
                    format!("RECIPES {mastered}/4   ¥{}", state.money),
                ]
            } else {
                let memory = log.partners.get(&partner_id(mon));
                let today = day(&state.time);
                let next = match memory {
                    _ if mon.happiness == u8::MAX => "BEST FRIENDS",
                    None => "TRY FIVE GENTLE STROKES",
                    Some(m) if m.last_pet != today => "PET FOR A DAILY BONUS",
                    Some(m) if m.last_game != today => "CATCH FIVE RETURNS",
                    Some(m) if m.last_meal != today && mon.hp > 0 => "COOK A FAVORITE TODAY",
                    Some(_) => "BROWSE YOUR FINDS",
                };
                [format!("{name}  BOND {}/255", mon.happiness), next.into()]
            }
        }
        Destination::Angling => {
            let fishing = &log.fishing;
            let prizes = fishing.pending.iter().copied().map(u32::from).sum::<u32>();
            let goal = if prizes > 0 {
                format!("DERBY PRIZES READY  {prizes}")
            } else {
                angling::next_goal(fishing.landed)
            };
            [spot.report(), goal]
        }
        Destination::Camera => {
            let prints = log.photos.len();
            let tip = if prints == camera::CAPACITY {
                "ALBUM FULL  SWAP OR ERASE"
            } else if v.sky.region == Region::Superior
                && v.sky.night()
                && log.challenges & (1 << 3) == 0
            {
                "HARBOR LIGHT TONIGHT"
            } else if (v.sky.weather.wet() || v.sky.weather.snowing())
                && log.challenges & (1 << 5) == 0
            {
                "STORM CHASER  AIM FOR 4"
            } else if v.visitor.is_some() {
                "A WILD GUEST IS NEARBY"
            } else {
                "POSE AND CATCH THE SPARK"
            };
            let done = log.challenges.count_ones();
            [
                tip.into(),
                format!("{prints}/{} PRINTS  {done}/8 JOBS", camera::CAPACITY),
            ]
        }
        Destination::Cabin => {
            let home = &log.cabin;
            if home.owned {
                let title = cabin::Cabin::home_name(home);
                [
                    format!("{title}  ROOMS {}/3", home.rooms),
                    format!("{} PIECES ON DISPLAY", home.floor.len()),
                ]
            } else {
                [
                    cabin::Cabin::listing(&v.map),
                    format!("WALLET ¥{}  OR VISIT", state.money),
                ]
            }
        }
        Destination::Nursery => nursery::report(state),
        Destination::City => [
            city::headline(state, &v.map),
            format!(
                "STAMPS {}/19  MAIL {}",
                log.festival_stamps.count_ones(),
                log.deliveries
            ),
        ],
        Destination::Frontier => {
            let record = &log.frontier;
            if !northstar_frontier::available(state) {
                return [
                    "ELY BATTLE FRONTIER".into(),
                    "AFTER THE HALL OF FAME".into(),
                ];
            }
            let note = record.tour.as_ref().map_or_else(
                || "ELY AND SOUDAN MINE".into(),
                |t| {
                    if t.venue == crystal_core::northstar::frontier::Venue::Mine {
                        format!("SOUDAN   BOUT {}/7", t.wins + 1)
                    } else {
                        format!("RESUME ROUND {}/{}", t.wins + 1, t.venue.rounds())
                    }
                },
            );
            [
                note,
                format!("{}/6 MEDALS  {} BP", record.medals(), record.points),
            ]
        }
        Destination::Forecast => {
            let [first, second] = v.sky.active_types();
            [
                format!("{}  {}", v.sky.season_name(), v.sky.weather.name()),
                format!("{first} + {second} UP"),
            ]
        }
    }
}

impl Page for Daybook {
    fn input(
        &mut self,
        _shell: &mut BevyRuntimeShell,
        _visit: &mut Visit,
        button: GameButton,
    ) -> Result<Action> {
        use GameButton::{A, B, Down, Left, Right, Select, Start, Up};
        match button {
            B | Start => return Ok(Action::Back),
            Select => return Ok(Action::Shortcut(Shortcut::Trophies)),
            Up | Down => {
                self.stop = trailhead::neighbor(self.stop, button == Up);
                self.second = false;
            }
            Left | Right => self.second = !self.second,
            A => {
                let [first, second] = links(self.stop);
                return Ok(if self.second { second.1 } else { first.1 });
            }
        }
        Ok(Action::Stay)
    }

    fn draw(&self, c: &mut Canvas, shell: &BevyRuntimeShell, v: &Visit) {
        let state = shell.shell.session().state();
        let t = v.time();
        scenery::shore(c, v.sky, t);
        scenery::air(c, v.sky, t);
        c.header("DAYBOOK", &format!("U/D  {}", self.stop.name()));
        if let Some(mon) = camp::member(state, v.partner) {
            c.oval(34, 62, 24, 4, NIGHT);
            c.walker(v.art.partner(mon), 34, 63, 3, 0, t / 28);
        }
        c.frame(70, 19, 85, 25, NAVY, NIGHT);
        c.middle(113, 23, v.sky.region.name(), PAPER);
        c.middle(
            113,
            33,
            &format!("{:02}H  {}", v.sky.hour, v.sky.weather.name()),
            MINT,
        );
        c.rect(0, 65, 160, 65, NIGHT);
        if let Some(reason) = self.stop.locked(shell, v, self.spot) {
            c.center(76, "LOCKED", GOLD);
            c.center(92, reason, PAPER);
            c.footer("U/D BROWSE   B GRID");
            return;
        }
        let [title, _] = notes(self.stop, state, v, self.spot);
        c.center(69, &title, GOLD);
        c.center(80, tip(self.stop, self.second), PAPER);
        for (i, (label, _)) in links(self.stop).into_iter().enumerate() {
            let x = 3 + 78 * i as i32;
            let on = self.second == (i == 1);
            c.frame(
                x,
                92,
                76,
                18,
                if on { GOLD } else { SEA },
                if on { GOLD } else { NAVY },
            );
            c.middle(x + 38, 98, label, if on { NIGHT } else { PAPER });
            if on && c.0.pixels.is_empty() {
                c.0.labels.push(format!("SELECTED {label}"));
            }
        }
        c.center(117, "SELECT  TROPHY CASE", SKY);
        c.footer("L/R PICK  A GO    B GRID");
    }
}
