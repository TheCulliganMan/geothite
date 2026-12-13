//! Play the dining-room score on a small jazz ensemble for listening outside the game.
//! The Explorer continues to use the pack's unmodified four-channel recording.
use std::f64::consts::TAU;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use crystal_assets::{northstar_score::MOTHLIGHT_LODGE, read_verified_compiled_game_pack};
use crystal_audio::{synth, wav};

const RATE: f64 = 22_050.0;
const PULSE: f64 = 15.0 * 70_224.0 / 4_194_304.0;
type Frame = [f64; 2];

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [pack, file] = args.as_slice() else {
        anyhow::bail!("usage: mothlight_session NIGHTFALL EXTERNAL_WAV");
    };
    let output = Path::new(file);
    let folder = output.parent().context("output folder")?.canonicalize()?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    ensure!(
        !folder.starts_with(root) && !output.try_exists()?,
        "select a new external WAV"
    );
    let loaded = read_verified_compiled_game_pack(pack)?;
    let asset = loaded
        .data()
        .audio
        .iter()
        .find(|a| a.id == MOTHLIGHT_LODGE.id)
        .context("pack has no dining-room score")?;
    let midi = asset.midi_program.as_ref().context("missing program")?;
    ensure!(
        synth::encode_midi(&MOTHLIGHT_LODGE.program()?)? == midi.midi_base64,
        "score differs from the selected game"
    );
    let frames = asset.pcm_frame_count.context("missing duration")?;
    let mut mix = vec![[0.0; 2]; frames + samples(8.0)];
    play(&mut mix)?;
    room(&mut mix);
    let mut pcm = Vec::with_capacity(mix.len() * 2);
    for (i, pair) in mix.iter().enumerate() {
        let fade = ((mix.len() - i) as f64 / (RATE * 4.0)).min(1.0);
        for &sample in pair {
            pcm.push((0.92 * i16::MAX as f64 * fade * (sample * 1.65).tanh()) as i16);
        }
    }
    wav::write_canonical_wav(output, &pcm)
}

fn samples(seconds: f64) -> usize {
    (RATE * seconds).round() as usize
}

fn frequency(pitch: &str) -> Result<f64> {
    let (key, octave) = pitch.split_at(pitch.len() - 1);
    let keys = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    let index = keys.iter().position(|&s| s == key).context("note name")?;
    Ok(hz(index as f64 + (octave.parse::<f64>()? + 1.0) * 12.0))
}

fn hz(midi: f64) -> f64 {
    440.0 * 2f64.powf((midi - 69.0) / 12.0)
}

fn play(mix: &mut [Frame]) -> Result<()> {
    let mut bar = 0;
    let mut side = 0.0;
    for line in MOTHLIGHT_LODGE.score.lines().map(str::trim) {
        if let Some(pan) = line.strip_prefix("@pan2 ") {
            side = match pan {
                "left" => -0.48,
                "right" => 0.48,
                _ => 0.0,
            };
        }
        if !line.contains('|') {
            continue;
        }
        let mut staves = line.split('|').map(str::trim);
        let start = bar as f64 * 12.0 * PULSE;
        for part in 0..3 {
            let mut offset = 0;
            for token in staves.next().context("staff")?.split_whitespace() {
                let text = token.trim_end_matches(['!', '~', '=', '^', '.']);
                let (pitch, count) = text.split_once(':').unwrap_or((text, "1"));
                let count = count.parse::<usize>()?;
                if pitch != "-" {
                    let (a, b) = pitch.split_once('>').unwrap_or((pitch, pitch));
                    let lag = [0.042, 0.016, 0.0][part]
                        + 0.009 * (bar as f64 * 2.1 + offset as f64).sin();
                    let time = start + offset as f64 * PULSE + lag;
                    let length = count as f64 * PULSE;
                    let accent = if token.ends_with('~') { 0.65 } else { 1.0 };
                    let pan = [-0.09, side, 0.01][part];
                    let instrument = match part {
                        0 if token.ends_with('.') => Voice::Bell,
                        0 => Voice::Reed,
                        1 if token.ends_with('^') => Voice::Bow,
                        1 => Voice::Keys,
                        _ => Voice::Bass,
                    };
                    let (low, high) = (frequency(a)?, frequency(b)?);
                    let level = [0.22, 0.175, 0.30][part] * accent;
                    instrument.note(mix, time, length, [low, high], pan, level);
                    if part == 0 && count >= 4 {
                        // A reversed octave of the next note arrives before the player.
                        Voice::Ghost.note(mix, time - 1.48, 1.48, [high * 2.0; 2], 0.47, 0.055);
                    }
                }
                offset += count;
            }
            ensure!(offset == 12, "the ensemble expects bars of twelve");
        }
        for (tick, drum) in staves.next().context("brushes")?.chars().enumerate() {
            let time = start + tick as f64 * PULSE;
            if drum != '.' {
                brush(mix, time, drum);
            }
        }
        strings(mix, start, bar);
        bar += 1;
    }
    // On the record the pianist stays behind to resolve the turnaround.
    let end = bar as f64 * 12.0 * PULSE;
    Voice::Bass.note(mix, end, 3.0, [hz(38.0); 2], 0.0, 0.21);
    for (i, key) in [50, 57, 65, 76].into_iter().enumerate() {
        Voice::Keys.note(
            mix,
            end + 0.073 * i as f64,
            4.3,
            [hz(key as f64); 2],
            -0.22,
            0.098,
        );
    }
    Ok(())
}

// Inner voices for the bowed trio. Common tones linger across changes in the bass.
fn strings(mix: &mut [Frame], start: f64, bar: usize) {
    let notes = match bar {
        0 | 2 | 4 | 14 | 18 | 20 | 24 => [53, 57, 64],
        1 | 7 | 17 | 23 | 25 => [49, 55, 58],
        3 | 10 | 15 | 19 => [51, 58, 67],
        5 | 21 => [53, 57, 61],
        6 | 16 | 22 => [50, 57, 65],
        9 => [50, 54, 60],
        11 => [49, 58, 64],
        12 => [48, 57, 64],
        13 => [50, 56, 63],
        _ => return,
    };
    let level = if (10..=16).contains(&bar) {
        0.072
    } else {
        0.051
    };
    for (i, note) in notes.into_iter().enumerate() {
        let pan = [-0.55, 0.4, 0.22][i];
        Voice::Bow.note(
            mix,
            start - 0.55 + 0.055 * i as f64,
            3.45,
            [hz(note as f64); 2],
            pan,
            level,
        );
    }
}

enum Voice {
    Bass,
    Keys,
    Reed,
    Ghost,
    Bell,
    Bow,
}

impl Voice {
    fn note(
        &self,
        mix: &mut [Frame],
        start: f64,
        length: f64,
        pitches: [f64; 2],
        pan: f64,
        level: f64,
    ) {
        let [from, to] = pitches;
        let release = match self {
            Self::Bass => 0.16,
            Self::Keys | Self::Bell => 1.9,
            Self::Ghost => 0.025,
            Self::Bow => 1.05,
            Self::Reed => 0.21,
        };
        let mut phase = 0.0;
        let begin = samples(start.max(0.0));
        let end = samples(start + length + release).min(mix.len());
        let mut air = 0.0;
        let mut random = (to * 100.0) as u32 + begin as u32 + 1;
        for (i, frame) in mix[begin..end].iter_mut().enumerate() {
            let now = (i + begin) as f64 / RATE;
            let t = now - start;
            let glide = (t / 0.42).min(1.0);
            let vibrato = (TAU * 4.71 * t + 0.35 * (TAU * 0.93 * t).sin()).sin();
            let drift = 0.0017 * (now * 4.02).sin() + 0.0008 * (now * 11.38).sin();
            let bend = match self {
                Self::Reed => {
                    0.006 * vibrato * (t / 0.42).min(1.0)
                        - 0.023 * (-t * 24.0).exp()
                        - 0.013 * ((t - length + 0.11) * 8.0).clamp(0.0, 1.0)
                }
                Self::Bass => 0.025 * (-30.0 * t).exp(),
                Self::Bow => 0.0036 * vibrato,
                _ => 0.0,
            };
            let freq = to + (from - to) * (1.0 - glide).powi(2);
            phase += TAU * freq * (1.0 + drift + bend) / RATE;
            let p = phase;
            let voice = match self {
                Self::Bass => {
                    let body = p.sin() + 0.47 * (2.0 * p).sin() + 0.13 * (3.0 * p).sin();
                    let click = (6.0 * p).sin() * 0.28 * (-22.0 * t).exp();
                    (body + click) * (t * 115.0).min(1.0) * (-1.12 * t).exp()
                }
                Self::Keys | Self::Bell => {
                    let bell = matches!(self, Self::Bell);
                    let phase = p * (if bell { 2.0 } else { 1.0 });
                    let tone = (phase + 0.63 * (2.008 * phase).sin() * (-4.1 * t).exp()).sin();
                    let hammer = (phase * 3.99).sin() * (-6.4 * t).exp();
                    let detuned = (phase * 1.0021 + 0.3).sin();
                    (0.68 * tone + 0.32 * detuned + 0.14 * hammer)
                        * (t * 230.0).min(1.0)
                        * (-1.42 * t).exp()
                }
                Self::Reed => {
                    air += 0.14 * (noise(&mut random) - air);
                    let tone = p.sin()
                        + 0.32 * (2.0 * p + 0.24).sin()
                        + 0.22 * (3.0 * p + 0.33).sin()
                        + 0.08 * (4.0 * p).sin();
                    let breath = 0.22 * (-10.0 * t).exp() + 0.042;
                    (tone + air * breath)
                        * (1.0 - (-24.0 * t).exp())
                        * (0.79 + 0.13 * (TAU * 4.8 * t).sin() + 0.12 * (-2.0 * t).exp())
                }
                Self::Bow => {
                    let strings = 0.54 * p.sin()
                        + 0.37 * (p * 0.997).sin()
                        + 0.21 * (2.005 * p).sin()
                        + 0.105 * (3.01 * p).sin();
                    strings * (1.0 - (-2.65 * t).exp())
                }
                Self::Ghost => {
                    (p.sin() + 0.22 * (p * 2.011).sin()) * ((t - length).min(0.0) * 2.4).exp()
                }
            };
            let tail = (1.0 - ((t - length) / release).clamp(0.0, 1.0)).powi(2);
            let sample = level * voice * tail;
            frame[0] += sample * (1.0 - pan);
            frame[1] += sample * (1.0 + pan);
        }
    }
}

fn noise(seed: &mut u32) -> f64 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    f64::from(*seed) / f64::from(u32::MAX) * 2.0 - 1.0
}

fn brush(mix: &mut [Frame], start: f64, drum: char) {
    let mut seed = samples(start) as u32 + 1;
    let mut low = 0.0;
    let mut high = 0.0;
    let sweep = matches!(drum, 'v' | 'w' | '>');
    let size = if sweep { PULSE + 0.075 } else { 0.31 };
    for (i, frame) in mix[samples(start)..]
        .iter_mut()
        .take(samples(size))
        .enumerate()
    {
        let t = i as f64 / RATE;
        low += 0.41 * (noise(&mut seed) - low);
        high += 0.12 * (low - high);
        let x = match drum {
            'u' => 0.14 * (TAU * 54.0 * t - 2.7 * (-70.0 * t).exp()).sin() * (-19.0 * t).exp(),
            'v' | 'w' | '>' => 0.059 * (low - high) * (t / size * TAU / 2.0).sin(),
            'b' => 0.11 * (low - 0.6 * high) * (-16.0 * t).exp(),
            _ => 0.059 * (low - high) * (-24.0 * t).exp(),
        };
        frame[0] += x * 0.83;
        frame[1] += x;
    }
}

// Diffuse the piano and strings through a damped, cross-coupled delay network.
fn room(mix: &mut [Frame]) {
    let mut lines = [1429, 1613, 1931, 2179, 2467, 2683, 2957, 3209].map(|n| vec![0.0; n]);
    let mut low = [0.0; 8];
    let mut echo = vec![[0.0; 2]; samples(1.5 * PULSE)];
    let mut feedback = [0.0; 2];
    for (i, frame) in mix.iter_mut().enumerate() {
        let slot = i % echo.len();
        let [l, r] = echo[slot];
        echo[slot] = [frame[0] + r * 0.32, frame[1] + l * 0.32];
        for (k, x) in [r, l].into_iter().enumerate() {
            feedback[k] += 0.21 * (x - feedback[k]);
            frame[k] += 0.19 * feedback[k];
        }
        for (k, line) in lines.iter().enumerate() {
            low[k] += 0.43 * (line[i % line.len()] - low[k]);
        }
        let common = low.iter().sum::<f64>() * 0.25;
        for (k, line) in lines.iter_mut().enumerate() {
            let j = i % line.len();
            line[j] = frame[k % 2] * 0.23 + (common - low[k]) * 0.819;
        }
        frame[0] += 0.62 * (low[0] + low[2] - low[5] - low[7]);
        frame[1] += 0.62 * (low[1] + low[4] - low[3] - low[6]);
    }
}
