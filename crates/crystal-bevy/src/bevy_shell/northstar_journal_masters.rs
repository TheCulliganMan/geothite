//! Master Trials pages share the station layout with the map authoring step.
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use serde::Deserialize;

use super::{Entry, GYM_TOWNS, Section, Stars, gym_record, medals, note};

pub(super) fn enabled(modpack: &str) -> bool {
    modpack
        .split('+')
        .any(|part| part == "northstar-masters-v1")
}

#[derive(Deserialize)]
struct Layout {
    stations: [[u8; 2]; 3],
    order: [usize; 3],
}

static LAYOUTS: LazyLock<BTreeMap<String, Layout>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../planning/minnesota/gyms/trials.json"
    ))
    .expect("validated Master Trials station layouts")
});

const MARKS: [&str; 3] = ["SUN", "MOON", "STAR"];

struct Guide {
    map: &'static str,
    leader: &'static str,
    gift: &'static str,
    // In physical Sun, Moon, Star order, independent of the solution.
    landmarks: [&'static str; 3],
    tactic: [&'static str; 2],
}

const GUIDES: [Guide; 8] = [
    Guide {
        map: "MnRochesterGym",
        leader: "VAREL",
        gift: "PINK BOW",
        landmarks: [
            "LEFT TRIM IN THE LOBBY.",
            "HIGH ON THE WEST WALL.",
            "EAST EDGE OF TEAL COURT.",
        ],
        tactic: ["GREYTAG HAS ENDURE.", "WATCH FOR REVERSAL."],
    },
    Guide {
        map: "MnMankatoGym",
        leader: "TORVEN",
        gift: "HARD STONE",
        landmarks: [
            "JUST LEFT OF THE DOORS.",
            "HIGH ON THE WEST BLUFF.",
            "EAST WALL BELOW JOREL.",
        ],
        tactic: ["FLYERS DODGE EARTHQUAKE.", "MIND THUNDRAZE'S BOLT."],
    },
    Guide {
        map: "MnMinneapolisGym",
        leader: "AVRIN",
        gift: "QUICK CLAW",
        landmarks: [
            "LEFT OF THE BOLT SIGN.",
            "WEST WALL PAST BRIDGE 1.",
            "AVRIN'S HALL, FAR RIGHT.",
        ],
        tactic: ["GROUND STOPS THUNDERBOLT.", "CASCAVOLT KNOWS SURF."],
    },
    Guide {
        map: "MnStPaulGym",
        leader: "BRANNIC",
        gift: "FOCUS BAND",
        landmarks: [
            "LEFT WALL IN THE LOBBY.",
            "BETWEEN ARCHIVE SHELVES.",
            "WORKSHOP, FAR RIGHT.",
        ],
        tactic: ["GOALOSSUS HAS REFLECT.", "OPEN WITH SPECIAL MOVES."],
    },
    Guide {
        map: "MnStCloudGym",
        leader: "SAVEN",
        gift: "SCOPE LENS",
        landmarks: [
            "WEST LOBBY WALL.",
            "LOW LANE, FAR EAST END.",
            "WINDOW ABOVE SAVEN.",
        ],
        tactic: ["DAKOTASKIP CAN PASS ON", "AGILITY. TRY HAZE."],
    },
    Guide {
        map: "MnBrainerdGym",
        leader: "SIVREN",
        gift: "KING'S ROCK",
        landmarks: [
            "RIGHT OF THE DOCK.",
            "WEST TREE BELOW LORLA.",
            "EAST TREE BY BRAVEL.",
        ],
        tactic: ["RAIN HELPS PADDARRAY'S", "THUNDER. TRY SUNNY DAY."],
    },
    Guide {
        map: "MnBemidjiGym",
        leader: "ORLIS",
        gift: "LUCKY EGG",
        landmarks: [
            "WEST LOBBY WALL.",
            "JUST WEST OF MOSLEN.",
            "ORLIS' CLEARING, NE EDGE.",
        ],
        tactic: ["RAIN SLOWS SOLARBEAM", "AND WEAKENS FIRE MOVES."],
    },
    Guide {
        map: "MnDuluthGym",
        leader: "NOREK",
        gift: "LEFTOVERS",
        landmarks: [
            "RIGHT WALL BY THE GUIDE.",
            "EAST LAUNCH, LEFT WALL.",
            "NOREK'S HALL, EAST WALL.",
        ],
        tactic: ["WHITEWHIRL KNOWS HAZE.", "SAVE BOOSTS FOR LATER."],
    },
];

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) struct Record {
    gym: usize,
    progress: usize,
    wins: [bool; 8],
}

impl Record {
    fn layout(self) -> &'static Layout {
        &LAYOUTS[GUIDES[self.gym].map]
    }

    pub(super) fn render(self, heading: &str, body: &[String; 4]) -> Vec<u8> {
        medals::render(
            self.gym,
            self.progress,
            self.layout().order,
            self.wins,
            heading,
            [&body[0], &body[1], &body[2]],
        )
    }

    pub(super) fn append_status(self, lines: &mut Vec<String>) {
        let lit = &self.layout().order[..self.progress];
        for (i, mark) in MARKS.iter().enumerate() {
            let state = if lit.contains(&(i + 1)) { "LIT" } else { "OFF" };
            lines.push(format!("{mark} / {state}"));
        }
        let medals: String = self
            .wins
            .map(|win| if win { '+' } else { '-' })
            .iter()
            .collect();
        lines.push(format!("GOLD 1-8 / {medals}"));
        lines.push(format!("UP/DOWN GYM {}/8", self.gym + 1));
    }

    fn next_mark(self) -> [String; 3] {
        let layout = self.layout();
        let guide = &GUIDES[self.gym];
        let target = layout.order[self.progress] - 1;
        let clue = if self.progress == 0 {
            format!("PRIZE / {}", guide.gift)
        } else {
            let last = layout.order[self.progress - 1] - 1;
            let [x, y] = layout.stations[target];
            let [px, py] = layout.stations[last];
            let vertical = match y.cmp(&py) {
                Ordering::Less => "NORTH",
                Ordering::Greater => "SOUTH",
                Ordering::Equal => "",
            };
            let horizontal = match x.cmp(&px) {
                Ordering::Less => "WEST",
                Ordering::Greater => "EAST",
                Ordering::Equal => "",
            };
            format!("{vertical}{horizontal} OF THE {}.", MARKS[last])
        };
        [
            format!("PRESS A AT THE {} MARK.", MARKS[target]),
            guide.landmarks[target].into(),
            clue,
        ]
    }

    fn advice(self, flags: &BTreeSet<String>) -> [String; 3] {
        let guide = &GUIDES[self.gym];
        let leader = guide.leader;
        let gym = self.gym + 1;
        let has = |suffix: &str| flags.contains(&format!("EVENT_MN_GYM_{gym}_{suffix}"));
        // The wall checks the leader event even if the badge bit is set.
        if !has("DEFEATED") {
            return [
                format!("BEAT {leader} TO START."),
                "LIGHT THREE GYM MARKS.".into(),
                format!("PRIZE / {}", guide.gift),
            ];
        }
        if self.progress < 3 {
            return self.next_mark();
        }
        let local = gym_record(flags, gym);
        let remaining = local.trainers.iter().filter(|&&won| !won).count();
        let tm = has("TM_RECEIVED");
        let champion = flags.contains("EVENT_MN_LEAGUE_CHAMPION");
        let rematch_gift = has("REMATCH_GIFT");
        let prize = flags.contains("EVENT_MN_GYM_MASTER_PRIZE");
        if !has("TRIAL_GIFT") {
            // The Master offer can be available while the local prize is
            // waiting for space. These two rewards have independent receipts.
            let hint = if self.wins.iter().all(|&won| won) && !prize {
                "AGAIN FOR A MASTER BALL."
            } else if !self.wins[self.gym]
                && remaining == 0
                && tm
                && champion
                && local.rematch
                && rematch_gift
            {
                "MASTER MATCH READY TOO."
            } else {
                "MAKE ROOM IN YOUR PACK."
            };
            return [
                format!("CLAIM YOUR {}.", guide.gift),
                "CHECK ANY MARK HERE.".into(),
                hint.into(),
            ];
        }
        if self.wins[self.gym] {
            if let Some(next) = self.wins.iter().position(|&won| !won) {
                return [
                    format!("{leader}'S GOLD MEDAL!"),
                    format!("NEXT / {}", GYM_TOWNS[next]),
                    "EIGHT WINS EARN A PRIZE.".into(),
                ];
            }
            return if prize {
                [
                    "EIGHT GOLD MEDALS!",
                    "MASTER BALL CLAIMED.",
                    "ALL TRIALS COMPLETE.",
                ]
            } else {
                [
                    "EIGHT GOLD MEDALS!",
                    "CHECK ANY MARK HERE FOR",
                    "YOUR MASTER BALL.",
                ]
            }
            .map(str::to_owned);
        }
        if remaining != 0 {
            return [
                format!("GYM TRAINERS LEFT / {remaining}"),
                "BEAT EVERY TRAINER HERE".into(),
                "FOR THE MASTER MATCH.".into(),
            ];
        }
        if !tm {
            return [
                "MAKE ROOM FOR THE TM.".into(),
                format!("ASK {leader} FOR IT"),
                "BEFORE THE REMATCH.".into(),
            ];
        }
        if !champion {
            return [
                "WIN THE LEAGUE IN ELY.".into(),
                "THEN COME BACK FOR A".into(),
                format!("REMATCH WITH {leader}."),
            ];
        }
        if !local.rematch {
            return [
                format!("REMATCH {leader}."),
                "WIN AND TAKE THE GIFT".into(),
                "TO OPEN THE MASTER MATCH.".into(),
            ];
        }
        if !rematch_gift {
            return [
                "MAKE ROOM IN YOUR PACK.".into(),
                format!("ASK {leader} FOR YOUR"),
                "REMATCH GIFT.".into(),
            ];
        }
        [
            format!("ASK {leader} FOR 6 ON 6."),
            guide.tactic[0].into(),
            guide.tactic[1].into(),
        ]
    }
}

pub(super) fn page(gym: usize, flags: &BTreeSet<String>) -> Entry {
    let record = Record {
        gym,
        progress: (1..=3)
            .take_while(|n| flags.contains(&format!("EVENT_MN_GYM_{}_TRIAL_{n}", gym + 1)))
            .count(),
        wins: std::array::from_fn(|i| {
            flags.contains(&format!("EVENT_MN_GYM_{}_MASTER_WON", i + 1))
        }),
    };
    let [first, second, third] = record.advice(flags);
    let town = GYM_TOWNS[gym];
    let heading = if record.wins[gym] {
        let count = record.wins.iter().filter(|&&won| won).count();
        format!("{town} / {count}/8 GOLD")
    } else if record.progress == 3 {
        format!("{town} / LV.{}-{}", gym + 60, gym + 63)
    } else {
        format!("{town} / MARKS {}/3", record.progress)
    };
    Entry {
        section: Section::Masters(gym),
        heading,
        body: [first, second, third, String::new()],
        trial: Some(record),
        ..note(Stars, "", [""; 4])
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{GUIDES, LAYOUTS, MARKS, Section, page};

    #[test]
    fn only_the_masters_pack_inserts_eight_pages_after_gyms() {
        use Section::{Gyms, Mail, Masters, Passport, Trail, Waters};

        for first in [Trail, Passport, Waters(0)] {
            for legacy in [
                "minnesota+northstar-gyms-v1",
                "minnesota+northstar-masters-v10",
            ] {
                assert_eq!(Gyms.next(first, legacy), Mail);
                assert_eq!(Mail.previous(first, legacy), Gyms);
            }
            let pack = "minnesota+northstar-gyms-v1+northstar-masters-v1+realtime-clock";
            assert_eq!(Gyms.next(first, pack), Masters(0));
            assert_eq!(Mail.previous(first, pack), Masters(0));
            for i in 0..8 {
                assert_eq!(Masters(i).next(first, pack), Mail);
                assert_eq!(Masters(i).previous(first, pack), Gyms);
                assert_eq!(Masters(i).browse(1), Some(Masters((i + 1) % 8)));
                assert_eq!(Masters(i).browse(-1), Some(Masters((i + 7) % 8)));
            }
        }
    }

    #[test]
    fn all_trials_follow_local_flags_and_fit_the_native_page() {
        let lessons: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../planning/minnesota/gyms/lessons.json"
        ))
        .expect("trial rewards");
        let teams: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../planning/minnesota/gyms/master_teams.json"
        ))
        .expect("master lineups");
        for (gym, guide) in GUIDES.iter().enumerate() {
            let n = gym + 1;
            let flag = |suffix: &str| format!("EVENT_MN_GYM_{n}_{suffix}");
            assert_eq!(
                lessons[guide.map]["item"],
                guide.gift.replace(' ', "_").replace('\'', "")
            );
            let mut flags = BTreeSet::new();
            let check = |flags: &BTreeSet<String>, text: &str| {
                let page = page(gym, flags);
                let summary = page.lines().join(" ");
                assert!(summary.contains(text), "{summary} missing {text}");
                assert!(
                    page.heading.len() <= 25 && page.body.iter().all(|s| s.len() <= 25),
                    "{summary}"
                );
                assert_eq!(page.render().len(), 160 * 144 * 4);
                summary
            };
            check(&flags, "TO START");
            flags.insert(flag("DEFEATED"));
            for (step, mark) in LAYOUTS[guide.map].order.into_iter().enumerate() {
                let summary = check(&flags, guide.landmarks[mark - 1]);
                assert!(summary.contains(&format!("{} / OFF", MARKS[mark - 1])));
                assert_eq!(summary.matches(" / LIT").count(), step);
                flags.insert(flag(&format!("TRIAL_{}", step + 1)));
            }
            check(&flags, &format!("CLAIM YOUR {}", guide.gift));
            flags.insert(flag("TRIAL_GIFT"));
            for trainer in 1..=if gym < 6 { 2 } else { 3 } {
                check(&flags, "TRAINERS LEFT");
                flags.insert(flag(&format!("TRAINER_{trainer}_DEFEATED")));
            }
            check(&flags, "ROOM FOR THE TM");
            flags.insert(flag("TM_RECEIVED"));
            check(&flags, "LEAGUE IN ELY");
            flags.insert("EVENT_MN_LEAGUE_CHAMPION".into());
            check(&flags, &format!("REMATCH {}", guide.leader));
            flags.insert(flag("REMATCH_WON"));
            check(&flags, "REMATCH GIFT");
            flags.insert(flag("REMATCH_GIFT"));
            flags.remove(&flag("TRIAL_GIFT"));
            check(&flags, "MASTER MATCH READY");
            flags.insert(flag("TRIAL_GIFT"));
            let ready = check(&flags, guide.tactic[0]);
            let team = &teams[format!("MN_GYM_{n}_MASTER")];
            assert!(ready.contains(&format!("LV.{}-{}", team[0]["level"], team[5]["level"])));
            flags.insert(flag("MASTER_WON"));
            check(&flags, "1/8 GOLD");
            flags.extend((1..=8).map(|i| format!("EVENT_MN_GYM_{i}_MASTER_WON")));
            flags.remove(&flag("TRIAL_GIFT"));
            check(&flags, "AGAIN FOR A MASTER BALL");
            flags.insert(flag("TRIAL_GIFT"));
            check(&flags, "YOUR MASTER BALL");
            flags.insert("EVENT_MN_GYM_MASTER_PRIZE".into());
            check(&flags, "MASTER BALL CLAIMED");
        }
    }
}
