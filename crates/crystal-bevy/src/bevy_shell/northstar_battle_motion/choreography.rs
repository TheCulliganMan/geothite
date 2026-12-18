//! Exposure sheets for the two views of each regional species. The timing is
//! expressed as a fraction of the reveal, so a switch, wild arrival and
//! staggered partner release can use the same drawings at different speeds.

use std::collections::HashMap;
use std::sync::OnceLock;

use crystal_runtime::RuntimeShellSnapshot;

use super::VisibleMoveAnimation;
use super::eyes::Lid;

const CHART: &str =
    include_str!("../../../../../planning/minnesota/pokemon/sprites/northstar-v01/entry.txt");

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Pounce,
    Bloom,
    Flutter,
    Dive,
    Stomp,
    Charge,
    Call,
    Swim,
    Spring,
    Cast,
}

#[derive(Clone, Copy)]
pub(super) struct Chart {
    pub action: Action,
    pub front: [[i8; 7]; 2],
    pub back: [[i8; 7]; 2],
}

fn parse(line: &'static str) -> Option<(&'static str, Chart)> {
    let mut fields = line.split_ascii_whitespace();
    let species = fields.next()?;
    let action = match fields.next()? {
        "pounce" => Action::Pounce,
        "bloom" => Action::Bloom,
        "flutter" => Action::Flutter,
        "dive" => Action::Dive,
        "stomp" => Action::Stomp,
        "charge" => Action::Charge,
        "call" => Action::Call,
        "swim" => Action::Swim,
        "spring" => Action::Spring,
        "cast" => Action::Cast,
        _ => return None,
    };
    let mut part = || {
        let mut values = [0; 7];
        for v in &mut values {
            *v = fields.next()?.parse().ok()?;
        }
        Some(values)
    };
    let front = [part()?, part()?];
    let back = [part()?, part()?];
    fields.next().is_none().then_some((
        species,
        Chart {
            action,
            front,
            back,
        },
    ))
}

fn records() -> impl Iterator<Item = &'static str> {
    CHART
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
}

pub(super) fn lookup(species: &str) -> Option<(&'static str, &'static Chart)> {
    static INDEX: OnceLock<HashMap<&str, Chart>> = OnceLock::new();
    INDEX
        .get_or_init(|| records().filter_map(parse).collect())
        .get_key_value(species)
        .map(|(&name, chart)| (name, chart))
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Cel {
    #[default]
    Rest,
    Gather,
    Coil,
    Release,
    Peak,
    Follow,
    Land,
    Settle,
    Listen,
    Alert,
    Relax,
    Blink,
    Brace,
    Strike,
    Flinch,
    Inhale,
    Dip,
    Drive,
    Trail,
    Recover,
}

impl Cel {
    pub const STRIP: [Self; 20] = [
        Self::Rest,
        Self::Gather,
        Self::Coil,
        Self::Release,
        Self::Peak,
        Self::Follow,
        Self::Land,
        Self::Settle,
        Self::Listen,
        Self::Alert,
        Self::Relax,
        Self::Blink,
        Self::Brace,
        Self::Strike,
        Self::Flinch,
        Self::Inhale,
        Self::Dip,
        Self::Drive,
        Self::Trail,
        Self::Recover,
    ];

    pub fn lid(self) -> Lid {
        match self {
            Self::Gather | Self::Land | Self::Brace | Self::Recover => Lid::Lowered,
            Self::Coil | Self::Blink | Self::Flinch => Lid::Closed,
            _ => Lid::Open,
        }
    }

    // Each strike opens the mouth or crest over three exposures. No
    // entrance particles or platform lift are baked into these drawings.
    pub fn attack(animation: &VisibleMoveAnimation, snapshot: &RuntimeShellSnapshot) -> Self {
        let (start, span, stance) = if let Some((cue, stance)) = super::gesture(animation) {
            (cue.frame, cue.duration, stance)
        } else if animation.move_id == "RETURN_MON" {
            // Turn at the recall call, then fold before PicResize takes over.
            return match animation.frame {
                0..=5 => Self::Listen,
                6..=16 => Self::Alert,
                17..=27 => Self::Relax,
                28..=38 => Self::Dip,
                _ => Self::Brace,
            };
        } else if !animation
            .bg_events
            .iter()
            .any(|event| event.effect_id.starts_with(super::PREFIX))
            && snapshot.moves.iter().any(|data| data.move_id == animation.move_id)
        {
            // Regional object programs can outlast the launch by many
            // frames. Start only once, even if the projectile loops.
            (0, 36, "CAST")
        } else {
            return Self::Rest;
        };
        let duration = span.min(animation.total_frames.saturating_sub(start));
        let age = animation.frame - start;
        if age >= duration || animation.frame.saturating_add(1) >= animation.total_frames {
            return Self::Rest;
        }
        Self::gesture(stance, f32::from(age) / f32::from(duration))
    }

    pub fn gesture(stance: &str, progress: f32) -> Self {
        // Time the extension to the script's lunge, cast or landing.
        // The trailing joint keeps travelling as the body pulls back.
        let tick = (progress * 100.) as u32;
        let ends = match stance {
            "CAST" => [12, 24, 32, 45, 63, 75, 85, 93],
            "ARC" => [9, 18, 26, 39, 58, 72, 83, 94],
            "STAMP" => [12, 26, 36, 54, 67, 78, 87, 95],
            "PUSH" => [9, 18, 26, 40, 56, 67, 78, 90],
            "STRIKE" => [10, 22, 30, 43, 58, 70, 80, 92],
            _ => return Self::support(stance, tick),
        };
        let sequence = [
            Self::Inhale,
            Self::Brace,
            Self::Listen,
            Self::Drive,
            Self::Strike,
            Self::Trail,
            Self::Relax,
            Self::Dip,
            Self::Rest,
        ];
        sequence[ends.partition_point(|&end| end <= tick)]
    }

    fn support(stance: &str, tick: u32) -> Self {
        match (stance, tick) {
            ("BRACE", 0..=12 | 72..=89) => Self::Inhale,
            ("BRACE", 13..=71) => Self::Brace,
            ("DRAW", 0..=10) => Self::Dip,
            ("DRAW", 11..=22) => Self::Relax,
            ("DRAW", 23..=39) => Self::Alert,
            ("DRAW", 40..=52) => Self::Listen,
            ("DRAW", 53..=63 | 79..=91) => Self::Inhale,
            ("DRAW", 64..=78) => Self::Brace,
            ("RISE", 0..=13) => Self::Inhale,
            ("RISE", 14..=30) => Self::Listen,
            ("RISE", 31..=60) => Self::Alert,
            ("RISE", 61..=79) => Self::Relax,
            ("RISE", 80..=92) => Self::Dip,
            ("SWAY", 0..=10 | 81..=91) => Self::Inhale,
            ("SWAY", 11..=25 | 67..=80) => Self::Listen,
            ("SWAY", 26..=38 | 54..=66) => Self::Alert,
            ("SWAY", 39..=53) => Self::Relax,
            ("CALL", 0..=9) => Self::Inhale,
            ("CALL", 10..=17) => Self::Listen,
            ("CALL", 18..=27) => Self::Drive,
            ("CALL", 28..=40 | 57..=70) => Self::Strike,
            ("CALL", 41..=56 | 71..=79) => Self::Trail,
            ("CALL", 80..=87) => Self::Relax,
            ("CALL", 88..=94) => Self::Dip,
            _ => Self::Rest,
        }
    }
}

impl Action {
    // End of each exposure, in hundredths of the available time. Hold the
    // strong silhouette. Recovery always finishes on the actual pack picture.
    pub fn entry(self, progress: f32) -> Cel {
        let ends = match self {
            Self::Stomp | Self::Charge => [10, 29, 38, 50, 57, 79, 94],
            Self::Pounce | Self::Spring | Self::Dive => [8, 23, 31, 51, 62, 74, 91],
            Self::Flutter | Self::Swim => [9, 20, 31, 43, 54, 67, 87],
            Self::Bloom | Self::Call | Self::Cast => [9, 19, 32, 56, 73, 83, 94],
        };
        let tick = (progress.clamp(0., 1.) * 100.) as u8;
        match ends.iter().position(|&end| tick < end) {
            Some(i) => Cel::STRIP[i + 1],
            None => Cel::Rest,
        }
    }

    // The idle has its own arcs. A wing folds in the wake of the other
    // wing, a fin pushes against its counterpart, and a heavy foot stays
    // planted while the opposite shoulder rises. Values give each joint's
    // travel in tenths and the body's lean toward the opponent in pixels.
    #[rustfmt::skip]
    fn idle_poses(self) -> [[i8; 3]; 5] {
        match self {
            //                 Inhale     Listen      Alert       Relax       Dip
            Self::Pounce  => [[-2,-1, 0], [ 1,-2, 0], [ 4, 0, 1], [ 3, 3, 1], [ 0, 2, 0]],
            Self::Bloom   => [[-2,-1, 0], [ 1, 0, 0], [ 4, 2, 0], [ 3, 4, 1], [ 1, 2, 0]],
            Self::Flutter => [[ 3, 2, 0], [ 5, 5, 0], [ 1, 2, 1], [-3,-2, 1], [-1,-2, 0]],
            Self::Dive    => [[ 0, 2, 0], [-2, 4,-1], [ 1, 3, 0], [ 4, 0, 1], [ 2,-2, 0]],
            Self::Stomp   => [[ 2,-1, 0], [ 4,-2,-1], [ 3, 1,-1], [ 0, 3, 0], [-1, 2, 0]],
            Self::Charge  => [[-2, 1, 0], [-3, 4,-1], [ 0, 3, 0], [ 4, 1, 1], [ 2,-1, 0]],
            Self::Call    => [[-2, 0, 0], [ 1,-1, 0], [ 4, 1, 1], [ 2, 4, 1], [ 0, 2, 0]],
            Self::Swim    => [[-2, 2, 0], [-1, 4,-1], [ 2, 1, 0], [ 3,-2, 1], [ 0,-3, 0]],
            Self::Spring  => [[-2,-2, 0], [ 1,-1, 0], [ 4, 2, 1], [ 3, 4, 1], [ 1, 2, 0]],
            Self::Cast    => [[ 2,-1, 0], [ 4, 0,-1], [ 3, 3,-1], [ 1, 4, 0], [-1, 2, 0]],
        }
    }

    // The loaded stance and follow-through meet the adjoining idle poses.
    // Keep the shoulders moving through contact even as the lead limb stops.
    #[rustfmt::skip]
    fn attack_poses(self) -> [[i8; 3]; 4] {
        match self {
            //                 Brace       Drive       Strike      Trail
            Self::Pounce  => [[-4,-2,-1], [ 3,-2, 0], [ 9, 3, 1], [ 6, 7, 1]],
            Self::Bloom   => [[-4,-3,-1], [ 3, 0, 0], [ 8, 5, 1], [ 6, 9, 1]],
            Self::Flutter => [[ 7, 6,-1], [ 2, 3, 0], [-4,-3, 1], [-1,-4, 1]],
            Self::Dive    => [[-3, 5,-1], [ 2, 7, 0], [ 8, 3, 1], [ 7,-3, 1]],
            Self::Stomp   => [[ 6,-3,-1], [ 8, 1, 0], [ 2, 8, 1], [-3, 7, 1]],
            Self::Charge  => [[-4, 4,-1], [ 2, 7, 0], [ 8, 3, 1], [ 7,-2, 1]],
            Self::Call    => [[-4,-2,-1], [ 3,-1, 0], [ 9, 3, 1], [ 6, 8, 1]],
            Self::Swim    => [[-4, 4,-1], [ 1, 6, 0], [ 8, 0, 1], [ 5,-5, 1]],
            Self::Spring  => [[-4,-3,-1], [ 3, 0, 0], [ 8, 5, 1], [ 6, 8, 1]],
            Self::Cast    => [[ 4,-3,-1], [ 8, 0, 0], [ 6, 6, 1], [ 2, 8, 1]],
        }
    }

    // Only jumping or flying front views can leave the platform. The
    // script already moves the whole actor during a move.
    #[rustfmt::skip]
    pub fn drawing(self, cel: Cel) -> [i8; 4] {
        let [inhale, listen, alert, relax, dip] = self.idle_poses();
        let [brace, drive, strike, trail] = self.attack_poses();
        let [a, b, lean] = match cel {
            Cel::Rest | Cel::Blink => [0; 3],
            Cel::Inhale => inhale,
            Cel::Listen => listen,
            Cel::Alert => alert,
            Cel::Relax => relax,
            Cel::Dip => dip,
            Cel::Brace => brace,
            Cel::Drive => drive,
            Cel::Strike => strike,
            Cel::Trail => trail,
            Cel::Flinch => [-5, 4, -1],
            Cel::Recover => [-2, 2, 0],
            _ => {
                let [near, far, lift] = match self {
                    Self::Pounce  => [[-2,-5, 3,10, 7,-1, 1], [ 1,-3,-3, 5,10, 4, 0], [0,0,2,5,3,0,0]],
                    Self::Bloom   => [[-3,-5, 3,10, 9, 4, 1], [-1,-4,-1, 7,10, 6, 2], [0; 7]],
                    Self::Flutter => [[ 4,10, 2,-5, 2, 9, 4], [ 3, 9, 3,-4, 1, 9, 5], [1,3,5,5,3,2,1]],
                    Self::Dive    => [[ 1,-4,-1, 7,10, 4, 0], [ 4, 8,10, 5,-2,-3, 1], [1,4,6,3,0,1,0]],
                    Self::Stomp   => [[ 2, 8,10, 3,-5,-3, 1], [-2,-4, 1, 7,10, 6, 0], [0; 7]],
                    Self::Charge  => [[-2,-5, 0, 8,10, 5, 1], [ 2, 6,10, 7, 1,-3,-1], [0; 7]],
                    Self::Call    => [[-2,-4, 4,10, 7, 9, 3], [ 1,-2,-3, 3,10, 7, 2], [0; 7]],
                    Self::Swim    => [[-3,-5, 2,10, 4,-3,-2], [ 3, 8, 6,-2,-4, 3, 2], [0,1,3,4,2,1,0]],
                    Self::Spring  => [[-2,-5, 3, 9,10, 1,-2], [-2,-4,-2, 6,10, 3, 0], [0,0,3,6,4,1,0]],
                    Self::Cast    => [[ 3, 6,10, 8, 2,-3, 1], [-2,-4, 0, 7,10, 5, 2], [0; 7]],
                };
                let i = cel as usize - 1;
                return [near[i], far[i], [0, -1, 0, 1, 1, 0, 0][i], lift[i]];
            }
        };
        [a, b, lean, 0]
    }

    pub fn idle(self, millis: u64, eyes: bool) -> Cel {
        // Expose small, distinct changes throughout the breath. The brief
        // return to the original drawing is also the blink window.
        let (period, ends) = match self {
            Self::Flutter => (780, [95, 225, 310, 465, 580]),
            Self::Swim => (1_240, [190, 420, 595, 815, 1_015]),
            Self::Spring => (1_370, [240, 370, 555, 840, 1_015]),
            Self::Pounce => (1_650, [245, 485, 660, 975, 1_210]),
            Self::Dive => (1_510, [210, 500, 665, 925, 1_160]),
            Self::Bloom => (2_050, [305, 560, 950, 1_285, 1_610]),
            Self::Cast => (1_850, [260, 590, 910, 1_190, 1_485]),
            Self::Stomp => (2_230, [295, 745, 1_035, 1_450, 1_760]),
            Self::Charge => (1_930, [285, 675, 880, 1_260, 1_510]),
            Self::Call => (1_740, [335, 515, 745, 1_015, 1_310]),
        };
        let tick = millis % period;
        let cycle = millis / period;
        let slot = ends.partition_point(|&end| end <= tick);
        if slot == ends.len() {
            let blink = ends[4] + 50;
            let cadence = if period < 1_000 { 5 } else { 3 };
            return if eyes && cycle % cadence == 1 && (blink..blink + 100).contains(&tick) {
                Cel::Blink
            } else {
                Cel::Rest
            };
        }
        // A return flick sometimes starts with the trailing joint. Wings
        // and fins keep a continuous stroke in the same direction.
        if cycle % 3 == 2 && !matches!(self, Self::Flutter | Self::Swim) {
            [Cel::Dip, Cel::Relax, Cel::Alert, Cel::Relax, Cel::Dip][slot]
        } else {
            [Cel::Inhale, Cel::Listen, Cel::Alert, Cel::Relax, Cel::Dip][slot]
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use serde_json::Value;

    use super::{Cel, parse, records};

    #[test]
    fn every_active_species_has_both_entry_drawings() {
        let roster: Value = serde_json::from_str(include_str!(
            "../../../../../planning/minnesota/pokemon/roster.json"
        ))
        .expect("regional roster");
        let curation: Value = serde_json::from_str(include_str!(
            "../../../../../planning/minnesota/pokemon/roster-curation.json"
        ))
        .expect("retired families");
        let retired = curation["retired_families"]
            .as_array()
            .expect("retired families");
        let mut active = BTreeSet::new();
        for family in roster["families"].as_array().expect("families") {
            if retired.iter().any(|cut| cut["id"] == family["id"]) {
                continue;
            }
            for member in family["members"].as_array().expect("family members") {
                active.insert(
                    member["name"]
                        .as_str()
                        .expect("species")
                        .to_ascii_lowercase(),
                );
            }
        }
        for record in records() {
            let (name, chart) = parse(record).unwrap_or_else(|| panic!("invalid drawing {record}"));
            assert!(active.remove(name), "unknown or duplicate species {name}");
            for (width, joints) in [(56, chart.front), (48, chart.back)] {
                for [x, y, tx, ty, radius, dx, dy] in joints {
                    assert!(
                        [x, y, tx, ty].iter().all(|p| (0..width).contains(p)),
                        "{record}"
                    );
                    assert!(
                        radius > 0 && (x, y) != (tx, ty) && (dx, dy) != (0, 0),
                        "{record}"
                    );
                }
            }
            // A ball release has thirty ticks left after the initial resize.
            let mut cels: Vec<_> = (0..30)
                .map(|i| chart.action.entry(i as f32 / 30.))
                .collect();
            cels.dedup();
            assert_eq!(cels[..7], Cel::STRIP[1..8], "{name}");
            assert_eq!(cels.last(), Some(&Cel::Rest), "{name}");
        }
        assert!(active.is_empty(), "missing battle drawings {active:?}");
    }
}
