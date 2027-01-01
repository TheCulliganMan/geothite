//! Four monophonic staves. The drum grid fixes the length of each bar.
use anyhow::{Context, Result, bail, ensure};
use crystal_audio::synth::{MusicData, OutputEnvelope, Program};
use crystal_audio::{AudioCommand, AudioSource};

/// An authored four-channel cue. A bar is a row of the embedded score.
#[derive(Clone, Copy)]
pub struct Tune {
    /// Primary location, or empty when the regional map table or an event selects the cue.
    pub map: &'static str,
    /// Pack audio identifier.
    pub id: &'static str,
    /// Source staves in Minnesota score notation.
    pub score: &'static str,
    /// Initial number of video frames per grid step. A speed change affects all parts.
    pub frames_per_tick: u8,
    /// Initial duty cycle of pulse one.
    pub lead_duty: u8,
    /// Initial duty cycle of pulse two.
    pub answer_duty: u8,
    /// Initial wave instrument.
    pub wave: u8,
}

#[cfg(any(test, feature = "pack-authoring"))]
pub(super) const TUNES: [Tune; 12] = [
    Tune {
        map: "MnWinona",
        id: "MUSIC_MN_SCREEN_DOOR",
        score: include_str!("screen_door.score"),
        frames_per_tick: 8,
        lead_duty: 1,
        answer_duty: 2,
        wave: 0,
    },
    Tune {
        // Wild Rice used this tune on the first road, before the regional album.
        map: "MnR01C00R00",
        ..Tune::GRASS_STAINS
    },
    Tune {
        map: "MnRochester",
        id: "MUSIC_MN_WINDOWS_AT_DAWN",
        score: include_str!("windows_at_dawn.score"),
        frames_per_tick: 11,
        lead_duty: 2,
        answer_duty: 1,
        wave: 0,
    },
    Tune {
        map: "MnStPaul",
        id: "MUSIC_MN_CAPITOL_STEPS",
        score: include_str!("capitol_steps.score"),
        frames_per_tick: 7,
        lead_duty: 1,
        answer_duty: 2,
        wave: 3,
    },
    Tune {
        map: "MnIronHaulage",
        id: "MUSIC_MN_THIRD_SHIFT",
        score: include_str!("third_shift.score"),
        frames_per_tick: 6,
        lead_duty: 2,
        answer_duty: 0,
        wave: 2,
    },
    Tune {
        map: "MnGrandMarais",
        id: "MUSIC_MN_FIVE_SKIPS",
        score: include_str!("five_skips.score"),
        frames_per_tick: 12,
        lead_duty: 0,
        answer_duty: 2,
        wave: 0,
    },
    Tune {
        map: "MnLeagueChampion",
        id: "MUSIC_MN_CROWN_OF_WINTER",
        score: include_str!("crown_of_winter.score"),
        frames_per_tick: 8,
        lead_duty: 2,
        answer_duty: 1,
        wave: 3,
    },
    Tune {
        map: "MnStateFairgrounds",
        id: "MUSIC_MN_MIDWAY",
        score: include_str!("midway.score"),
        frames_per_tick: 5,
        lead_duty: 1,
        answer_duty: 2,
        wave: 3,
    },
    Tune {
        map: "MnLakeItasca",
        id: "MUSIC_MN_FIRST_MILE",
        score: include_str!("first_mile.score"),
        frames_per_tick: 10,
        lead_duty: 2,
        answer_duty: 1,
        wave: 0,
    },
    Tune {
        map: "MnDuluth",
        id: "MUSIC_MN_LIFT_BRIDGE",
        score: include_str!("lift_bridge.score"),
        frames_per_tick: 9,
        lead_duty: 2,
        answer_duty: 0,
        wave: 3,
    },
    Tune {
        map: "MnBoundaryWaters",
        id: "MUSIC_MN_NORTHWIND",
        score: include_str!("northwind.score"),
        frames_per_tick: 8,
        lead_duty: 2,
        answer_duty: 1,
        wave: 0,
    },
    Tune {
        map: "MnMinneapolis",
        id: "MUSIC_MN_GREEN_LINE",
        score: include_str!("green_line.score"),
        frames_per_tick: 6,
        lead_duty: 1,
        answer_duty: 0,
        wave: 2,
    },
];

fn command(name: &str, args: &[&str]) -> AudioCommand {
    AudioCommand {
        command: name.into(),
        args: args.iter().map(|s| (*s).to_owned()).collect(),
    }
}

impl Tune {
    /// Up Past the Orchard • Route 1, Driftless Trail.
    pub const KITE_STRING: Self = Self {
        map: "",
        id: "MUSIC_MN_KITE_STRING",
        score: include_str!("kite_string.score"),
        frames_per_tick: 9,
        lead_duty: 3,
        answer_duty: 2,
        wave: 2,
    };

    /// Along the Fence Line • Route 2, Prairie Farm Road.
    pub const GRASS_STAINS: Self = Self {
        map: "",
        id: "MUSIC_MN_GRASS_STAINS",
        score: include_str!("grass_stains.score"),
        frames_per_tick: 8,
        lead_duty: 1,
        answer_duty: 2,
        wave: 2,
    };

    /// Needle Lake • Route 6, Pine Country Road. The fanfare precedes the faster walk.
    pub const ROUTE_06: Self = Self {
        map: "",
        id: "MUSIC_MN_ROUTE_06",
        score: include_str!("road06.score"),
        frames_per_tick: 10,
        lead_duty: 2,
        answer_duty: 0,
        wave: 0,
    };

    /// Casting Off • Route 7, Leech Lake Approach.
    pub const ROUTE_07: Self = Self {
        map: "",
        id: "MUSIC_MN_ROUTE_07",
        score: include_str!("road07.score"),
        frames_per_tick: 8,
        lead_duty: 1,
        answer_duty: 2,
        wave: 0,
    };

    /// Rust Red Rails • Route 9, Iron Range West.
    pub const ROUTE_09: Self = Self {
        map: "",
        id: "MUSIC_MN_ROUTE_09",
        score: include_str!("road09.score"),
        frames_per_tick: 8,
        lead_duty: 1,
        answer_duty: 2,
        wave: 2,
    };

    /// Cabin Weekend • Route 15, Central Lakes West.
    pub const ROUTE_15: Self = Self {
        map: "",
        id: "MUSIC_MN_ROUTE_15",
        score: include_str!("road15.score"),
        frames_per_tick: 9,
        lead_duty: 2,
        answer_duty: 3,
        wave: 2,
    };

    /// The opening movie and the flag, ending just before the title chime.
    pub const ICE_OUT: Self = Self {
        map: "",
        id: "MUSIC_MN_KEEPSAKES_OPENING",
        score: include_str!("ice_out.score"),
        frames_per_tick: 5,
        lead_duty: 2,
        answer_duty: 1,
        wave: 3,
    };

    /// Minnesota's title theme, shared by pack authoring and the opening player.
    pub const HEADWATERS: Self = Self {
        map: "",
        id: "MUSIC_MN_HEADWATERS",
        score: include_str!("headwaters.score"),
        frames_per_tick: 6,
        lead_duty: 2,
        answer_duty: 1,
        wave: 2,
    };

    /// Six Frames Left • Lena's photo stops and field test.
    pub const FRIEND: Self = Self {
        map: "",
        id: "MUSIC_MN_FRIEND",
        score: include_str!("friend.score"),
        frames_per_tick: 7,
        lead_duty: 1,
        answer_duty: 2,
        wave: 0,
    };

    /// Hold Still! • Lena's optional battles with all three starter choices.
    pub const FRIEND_BATTLE: Self = Self {
        map: "",
        id: "MUSIC_MN_FRIEND_BATTLE",
        score: include_str!("friend_battle.score"),
        frames_per_tick: 6,
        lead_duty: 1,
        answer_duty: 2,
        wave: 2,
    };

    /// Polaris Unbound • Champion.
    pub const NORTH_STAR: Self = Self {
        map: "",
        id: "MUSIC_MN_NORTH_STAR",
        score: include_str!("north_star.score"),
        frames_per_tick: 4,
        lead_duty: 2,
        answer_duty: 1,
        wave: 3,
    };

    /// Four Fronts • Elite Four.
    pub const FOUR_FRONTS: Self = Self {
        map: "",
        id: "MUSIC_MN_FOUR_FRONTS",
        score: include_str!("four_fronts.score"),
        frames_per_tick: 5,
        lead_duty: 1,
        answer_duty: 2,
        wave: 2,
    };

    /// Dare You Twice • Rival.
    pub const DARE_YOU_TWICE: Self = Self {
        map: "",
        id: "MUSIC_MN_DARE_YOU_TWICE",
        score: include_str!("dare_you_twice.score"),
        frames_per_tick: 4,
        lead_duty: 1,
        answer_duty: 0,
        wave: 3,
    };

    /// Black Ice • Team battles.
    pub const BLACK_ICE: Self = Self {
        map: "",
        id: "MUSIC_MN_BLACK_ICE",
        score: include_str!("black_ice.score"),
        frames_per_tick: 6,
        lead_duty: 2,
        answer_duty: 0,
        wave: 3,
    };

    /// Spark Plug • Trainer.
    pub const SPARK_PLUG: Self = Self {
        map: "",
        id: "MUSIC_MN_SPARK_PLUG",
        score: include_str!("spark_plug.score"),
        frames_per_tick: 5,
        lead_duty: 1,
        answer_duty: 2,
        wave: 2,
    };

    /// Something in the Grass! • Wild · day.
    pub const TALL_GRASS: Self = Self {
        map: "",
        id: "MUSIC_MN_TALL_GRASS",
        score: include_str!("tall_grass.score"),
        frames_per_tick: 5,
        lead_duty: 1,
        answer_duty: 2,
        wave: 3,
    };

    /// At the Owl Hour • Wild · night.
    pub const OWL_HOUR: Self = Self {
        map: "",
        id: "MUSIC_MN_OWL_HOUR",
        score: include_str!("owl_hour.score"),
        frames_per_tick: 5,
        lead_duty: 2,
        answer_duty: 0,
        wave: 2,
    };

    /// Something Answers! • Wild encounters in Minnesota caves.
    pub const CAVE_BATTLE: Self = Self {
        map: "",
        id: "MUSIC_MN_CAVE_BATTLE",
        score: include_str!("cave_battle.score"),
        frames_per_tick: 5,
        lead_duty: 2,
        answer_duty: 1,
        wave: 3,
    };

    /// Taking Line! • Wild encounters on a fishing rod.
    pub const FISHING_BATTLE: Self = Self {
        map: "",
        id: "MUSIC_MN_FISHING_BATTLE",
        score: include_str!("fishing_battle.score"),
        frames_per_tick: 8,
        lead_duty: 2,
        answer_duty: 1,
        wave: 2,
    };

    /// Paddle Hard! • Wild encounters while canoeing.
    pub const CANOE_BATTLE: Self = Self {
        map: "",
        id: "MUSIC_MN_CANOE_BATTLE",
        score: include_str!("canoe_battle.score"),
        frames_per_tick: 6,
        lead_duty: 2,
        answer_duty: 1,
        wave: 3,
    };

    /// Look Out Below! • Wild encounters from Headbutt.
    pub const TREE_BATTLE: Self = Self {
        map: "",
        id: "MUSIC_MN_TREE_BATTLE",
        score: include_str!("tree_battle.score"),
        frames_per_tick: 5,
        lead_duty: 2,
        answer_duty: 1,
        wave: 3,
    };

    /// The Last Word • Ryan's post-League championship battle.
    pub const RYAN_BATTLE: Self = Self {
        map: "",
        id: "MUSIC_MN_RYAN_BATTLE",
        score: include_str!("ryan_battle.score"),
        frames_per_tick: 5,
        lead_duty: 2,
        answer_duty: 1,
        wave: 3,
    };

    /// The Third Tap • Adena's post-League battle at the cabin.
    pub const ADENA_BATTLE: Self = Self {
        map: "",
        id: "MUSIC_MN_ADENA_BATTLE",
        score: include_str!("adena_battle.score"),
        frames_per_tick: 5,
        lead_duty: 2,
        answer_duty: 1,
        wave: 3,
    };

    /// Whitecaps • Battle for fishers, sailors and swimmers.
    pub const WHITECAPS: Self = Self {
        map: "",
        id: "MUSIC_MN_WHITECAPS",
        score: include_str!("whitecaps.score"),
        frames_per_tick: 6,
        lead_duty: 2,
        answer_duty: 1,
        wave: 2,
    };

    /// Jackrabbit • Battle for campers, bird keepers and bug catchers.
    pub const JACKRABBIT: Self = Self {
        map: "",
        id: "MUSIC_MN_JACKRABBIT",
        score: include_str!("jackrabbit.score"),
        frames_per_tick: 5,
        lead_duty: 1,
        answer_duty: 2,
        wave: 2,
    };

    /// Switchback • Battle for hikers, boarders, skiers and black belts.
    pub const SWITCHBACK: Self = Self {
        map: "",
        id: "MUSIC_MN_SWITCHBACK",
        score: include_str!("switchback.score"),
        frames_per_tick: 4,
        lead_duty: 2,
        answer_duty: 1,
        wave: 3,
    };

    /// The River Runs Both Ways • Legendary battles.
    pub const LEGENDARY: Self = Self {
        map: "",
        id: "MUSIC_MN_LEGENDARY",
        score: include_str!("legendary.score"),
        frames_per_tick: 5,
        lead_duty: 2,
        answer_duty: 1,
        wave: 3,
    };

    /// Compile the four parts with their pickup, loop or timed release.
    ///
    /// # Errors
    /// Rejects unsupported instruments, malformed bars and invalid loop points.
    pub fn program(&self) -> Result<Program> {
        let (release_ms, gain_percent) = match self.id {
            id if id == Self::ICE_OUT.id => (250, 86),
            "MUSIC_MN_HEAL" => (90, 95),
            _ => return self.compile(true),
        };
        let mut program = self.one_shot()?;
        program.output_envelope = Some(OutputEnvelope {
            attack_ms: 2,
            release_ms,
            gain_percent,
        });
        Ok(program)
    }

    /// Compile a finite cue that hands off to another track on its last tick.
    ///
    /// # Errors
    /// Rejects loop markers, empty scores, invalid instruments and malformed bars.
    pub fn one_shot(&self) -> Result<Program> {
        self.compile(false)
    }

    fn compile(&self, looped: bool) -> Result<Program> {
        ensure!(
            (1..=15).contains(&self.frames_per_tick)
                && self.lead_duty < 4
                && self.answer_duty < 4
                && self.wave < 4,
            "invalid instruments or clock"
        );
        let mut parts = [
            vec![
                command("volume", &["4", "4"]),
                command("duty_cycle", &[&self.lead_duty.to_string()]),
                command("vibrato", &["11", "3", "4"]),
            ],
            vec![
                command("duty_cycle", &[&self.answer_duty.to_string()]),
                command("vibrato", &["18", "2", "5"]),
            ],
            vec![command("volume_envelope", &["2", &self.wave.to_string()])],
            Vec::new(),
        ];
        for part in &mut parts {
            part.push(command("speed", &[&self.frames_per_tick.to_string()]));
        }
        let mut bars = 0;
        let mut levels = [11, 8];
        let mut mixed = false;
        let mut drive = false;
        let mut intro = None;
        let mut speed = self.frames_per_tick;
        let mut loop_speed = speed;
        for (index, line) in self.score.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with("//") {
                continue;
            }
            if line == "@drive" {
                ensure!(bars == 0 && !drive, "put @drive once before the first bar");
                // Hold the two strings in tune through bends in the bass line.
                // Ordinary notes sustain. Accents retain a sharp initial attack.
                drive = true;
                for part in &mut parts[..2] {
                    part.push(command("vibrato", &["0", "0", "0"]));
                }
                continue;
            }
            if line == "@loop" {
                ensure!(looped, "a one-shot score cannot loop");
                ensure!(intro.replace(bars).is_none(), "duplicate loop point");
                loop_speed = speed;
                for part in &mut parts {
                    part.push(command("label", &[".refrain"]));
                }
                // A contrasting section can end in a different register or
                // timbre. Restore both pulse shapes on every trip around.
                parts[0].push(command("duty_cycle", &[&self.lead_duty.to_string()]));
                parts[1].push(command("duty_cycle", &[&self.answer_duty.to_string()]));
                levels = [11, 8];
                if mixed {
                    parts[2].push(command("volume_envelope", &["2", &self.wave.to_string()]));
                }
                continue;
            }
            let location = || format!("{} line {}", self.id, index + 1);
            if let Some(value) = line.strip_prefix("@speed ") {
                speed = value.parse().with_context(location)?;
                ensure!((1..=15).contains(&speed), "bad speed at {}", location());
                for part in &mut parts {
                    part.push(command("speed", &[value]));
                }
                continue;
            }
            if let Some(level) = line.strip_prefix("@master ") {
                ensure!(
                    bars == 0 && matches!(level, "1" | "2" | "3" | "4" | "5" | "6" | "7"),
                    "bad master volume at {}",
                    location()
                );
                parts[0][0] = command("volume", &[level, level]);
                continue;
            }
            if let Some(settings) = line.strip_prefix("@mix ") {
                let mix = settings
                    .split_whitespace()
                    .map(str::parse::<i32>)
                    .collect::<Result<Vec<_>, _>>()
                    .with_context(location)?;
                let [a @ 5..=13, b @ 5..=13, volume @ 1..=3, wave @ 0..=9] = mix[..] else {
                    bail!("bad pulse levels, wave volume or timbre at {}", location());
                };
                levels = [a, b];
                mixed = true;
                parts[2].push(command(
                    "volume_envelope",
                    &[&volume.to_string(), &wave.to_string()],
                ));
                continue;
            }
            // Only the answering pulse moves. Bass and lead stay centered.
            if let Some(side) = line.strip_prefix("@pan2 ") {
                let channels = match side {
                    "left" => ["1", "0"],
                    "right" => ["0", "1"],
                    "center" => ["1", "1"],
                    _ => bail!("bad second pulse pan at {}", location()),
                };
                parts[1].push(command("stereo_panning", &channels));
                continue;
            }
            if let Some(shapes) = line.strip_prefix("@pulse ") {
                let mut levels = shapes.split_whitespace();
                for part in &mut parts[..2] {
                    let duty = levels.next().with_context(location)?;
                    ensure!(
                        matches!(duty, "0" | "1" | "2" | "3"),
                        "bad duty at {}",
                        location()
                    );
                    part.push(command("duty_cycle", &[duty]));
                }
                ensure!(levels.next().is_none(), "extra duty at {}", location());
                continue;
            }
            let (pitches, drums) = line.rsplit_once('|').with_context(location)?;
            let drums = drums.trim();
            percussion(&mut parts[3], drums, speed).with_context(location)?;
            let mut staves = pitches.split('|');
            for (voice, part) in parts[..3].iter_mut().enumerate() {
                let staff = staves.next().with_context(location)?.trim();
                melody(part, staff, &levels, voice, speed, drums.len(), drive)
                    .with_context(|| format!("{}, part {}", location(), voice + 1))?;
            }
            ensure!(staves.next().is_none(), "extra staff on line {}", index + 1);
            bars += 1;
        }
        ensure!(bars > 0, "empty score");
        if looped {
            ensure!(
                intro.is_some_and(|start| start < bars),
                "missing or empty loop"
            );
        }
        let mut channels = std::collections::BTreeMap::new();
        for (number, mut commands) in (1..=4).zip(parts) {
            if looped {
                if speed != loop_speed {
                    commands.push(command("speed", &[&loop_speed.to_string()]));
                }
                commands.push(command("sound_loop", &["0", ".refrain"]));
            }
            channels.insert(
                format!("{}_Ch{number}", self.id),
                AudioSource {
                    number: Some(number),
                    commands,
                },
            );
        }
        Ok(Program {
            profile: "pokecrystal-midi-v1".into(),
            music_data: MusicData {
                channel_count: 4,
                channels,
                subroutines: Default::default(),
                shared_sources: Default::default(),
            },
            cry_pitch: None,
            cry_length: None,
            output_envelope: None,
        })
    }
}

fn parse_pitch(pitch: &str) -> Result<(u32, String)> {
    let octave = pitch
        .chars()
        .last()
        .and_then(|c| c.to_digit(10))
        .context("missing octave")?;
    let name = &pitch[..pitch.len() - 1];
    ensure!(
        matches!(
            name,
            "A" | "A#" | "B" | "C" | "C#" | "D" | "D#" | "E" | "F" | "F#" | "G" | "G#"
        ) && (2..=6).contains(&octave),
        "bad note {pitch}"
    );
    let key = if name.len() == 1 {
        format!("{name}_")
    } else {
        name.to_owned()
    };
    Ok((octave, key))
}

// Scientific pitch, optional tick count and one articulation per note.
// B4>C#5:8 slides into C# over the first two steps and holds it for six.
fn melody(
    part: &mut Vec<AudioCommand>,
    staff: &str,
    levels: &[i32; 2],
    voice: usize,
    speed: u8,
    bar_ticks: usize,
    drive: bool,
) -> Result<()> {
    let pulse_level = levels.get(voice).copied();
    let mut elapsed = 0;
    for token in staff.split_whitespace() {
        let note = token
            .strip_suffix(['!', '~', '=', '^', '.'])
            .unwrap_or(token);
        let articulation = &token[note.len()..];
        let (pitch, duration) = note.split_once(':').unwrap_or((note, "1"));
        let ticks = duration.parse::<u8>()?;
        ensure!(
            ticks > 0 && elapsed + usize::from(ticks) <= bar_ticks,
            "bad duration in {staff}"
        );
        elapsed += usize::from(ticks);
        if pitch == "-" {
            part.push(command("rest", &[duration]));
            continue;
        }
        let slide = pitch.split_once('>');
        let pitch = if let Some((from, to)) = slide {
            ensure!(voice == 0, "only the first pulse can slide");
            let (target, key) = parse_pitch(to)?;
            let steps = ticks.min(2).to_string();
            // Update the pitch register every frame during the bend. The
            // usual delayed vibrato would hold the starting pitch instead.
            part.push(command("vibrato", &["0", "1", "0"]));
            part.push(command(
                "pitch_slide",
                &[&steps, &(target - 1).to_string(), &key],
            ));
            from
        } else {
            pitch
        };
        let (octave, key) = parse_pitch(pitch)?;
        // Wave playback runs one octave below the pulses at the same register.
        let octave = if pulse_level.is_none() {
            octave
        } else {
            octave - 1
        };
        part.push(command("octave", &[&octave.to_string()]));
        if let Some(level) = pulse_level {
            let decay = i32::from((ticks * speed).div_ceil(5).clamp(1, 7));
            let (level, pace) = match articulation {
                "!" if drive => (level + 2, 4),
                "!" => (level + 2, decay),
                "~" => (level - 3, (decay - 1).max(1)),
                "=" => (level - 1, 0),
                "^" => ((level - 5).max(1), -decay),
                "." => (level + 1, 1),
                _ if drive => (level, 0),
                _ => (level, decay),
            };
            part.push(command(
                "volume_envelope",
                &[&level.to_string(), &pace.to_string()],
            ));
        }
        part.push(command("note", &[&key, duration]));
        if slide.is_some() {
            part.push(command(
                "vibrato",
                if drive {
                    &["0", "0", "0"]
                } else {
                    &["11", "3", "4"]
                },
            ));
        }
    }
    ensure!(elapsed == bar_ticks, "short bar {staff}");
    Ok(())
}

fn percussion(part: &mut Vec<AudioCommand>, staff: &str, frames: u8) -> Result<()> {
    ensure!(
        matches!(staff.len(), 10 | 12 | 15 | 16),
        "expected 10, 12, 15 or 16 drum ticks"
    );
    for hit in staff.chars() {
        // Change noise color after one frame, then leave the original clock
        // intact for the next subdivision. Stay in long LFSR mode throughout.
        let strike = match hit {
            'd' => Some(("7", "50", "6", "83")),
            'u' => Some(("4", "50", "4", "83")),
            'n' => Some(("6", "35", "5", "18")),
            'g' => Some(("3", "35", "3", "18")),
            _ => None,
        };
        if let Some((attack, color, tail, body)) = strike {
            part.push(command("speed", &["1"]));
            part.push(command("noise_note", &["0", attack, "1", color]));
            if frames > 1 {
                part.push(command(
                    "noise_note",
                    &[&(frames - 2).to_string(), tail, "1", body],
                ));
            }
            part.push(command("speed", &[&frames.to_string()]));
            continue;
        }
        part.push(match hit {
            '.' => command("rest", &["1"]),
            // Wind swells from a low brush into a brighter tail. Repeat
            // the middle stroke to follow the length of the movement.
            '<' => command("noise_note", &["0", "1", "-2", "35"]),
            // A slower brush swell for long subdivisions at the lodge.
            'v' => command("noise_note", &["0", "1", "-7", "35"]),
            'w' => command("noise_note", &["0", "3", "0", "34"]),
            '>' => command("noise_note", &["0", "3", "1", "17"]),
            'c' => command("noise_note", &["0", "3", "1", "0"]),
            'a' => command("noise_note", &["0", "5", "2", "1"]),
            'k' => command("noise_note", &["0", "6", "1", "58"]),
            'K' => command("noise_note", &["0", "9", "1", "55"]),
            's' => command("noise_note", &["0", "6", "1", "19"]),
            'S' => command("noise_note", &["0", "8", "1", "33"]),
            't' => command("noise_note", &["0", "4", "1", "2"]),
            'b' => command("noise_note", &["0", "3", "2", "35"]),
            'o' => command("noise_note", &["0", "6", "3", "1"]),
            'r' => command("noise_note", &["0", "7", "2", "52"]),
            // Stay in long LFSR mode across the new kit. Changing to the
            // seven-bit kick mid-pattern can leave the noise register silent.
            'p' => command("noise_note", &["0", "6", "1", "50"]),
            'R' => command("noise_note", &["0", "10", "1", "49"]),
            'h' => command("noise_note", &["0", "3", "1", "1"]),
            'x' => command("noise_note", &["0", "9", "3", "18"]),
            _ => bail!("unknown drum hit {hit}"),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Tune;
    use crystal_audio::synth::{self, SynthContext};

    #[test]
    fn headwaters_loops_all_four_voices_after_the_call() -> anyhow::Result<()> {
        let program = Tune::HEADWATERS.program()?;
        let timing = synth::source_channel_timing(&program)?;
        assert_eq!(timing.looping_channels, [1, 2, 3, 4]);
        assert!(timing.channel_frames.values().all(|&n| n == 3840));
        let audio = synth::render(&program, SynthContext::cartridge()?)?;
        let pcm = audio.downsample();
        let start = 141_764;
        assert!(audio.loop_samples.values().all(|&n| n.div_ceil(2) == start));
        assert_eq!(pcm.len(), 1_417_639 * 2);
        for side in 0..2 {
            assert!(pcm[2 * start + side].abs_diff(pcm[pcm.len() - 2 + side]) < 3000);
        }
        assert!(
            pcm.as_chunks::<2>()
                .0
                .iter()
                .any(|[left, right]| left != right)
        );
        Ok(())
    }

    #[test]
    fn slides_require_a_valid_target_on_the_first_pulse() {
        for score in [
            "C4>H4:10 | -:10 | -:10 | ..........",
            "-:10 | C4>D4:10 | -:10 | ..........",
            "-:10 | -:10 | C4>D4:10 | ..........",
            "@pan2 sideways\n-:10 | -:10 | -:10 | ..........",
        ] {
            let tune = Tune {
                score,
                ..Tune::HEADWATERS
            };
            assert!(tune.one_shot().is_err());
        }
    }
}
