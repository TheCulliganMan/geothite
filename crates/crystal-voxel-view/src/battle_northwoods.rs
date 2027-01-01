//! Trails for the first 28 regional moves. The two banks of four facets
//! in each rank can read as a pair of wings, a blossom or a cutting edge.

use std::f32::consts::{PI, TAU};

use bevy::prelude::Vec3;

use super::{Cel, Design, Mark, Motion};

pub(super) fn design(id: &str) -> Option<Design> {
    use Motion::{Arch, Draw, Echo, Fan, Rush, Volley};

    Some(match id {
        "WATER_PULSE" => (pulse, Echo, "WATER", "ICE"),
        "AQUA_JET" => (jet, Rush, "WATER", "ICE"),
        "GLACIAL_STOMP" => (shard, Echo, "ICE", "FAIRY"),
        "ICICLE_CRASH" => (shard, Fan, "ICE", "WATER"),
        "HIGH_HORSEPOWER" => (helm, Rush, "GROUND", "ROCK"),
        "ICE_SHARD" => (shard, Volley, "ICE", "WATER"),
        "ENERGY_BALL" => (orb, Fan, "GRASS", "ELECTRIC"),
        "DRAIN_PUNCH" => (punch, Draw, "FIRE", "GRASS"),
        "SIGNAL_BEAM" => (signal, Volley, "GRASS", "PSYCHIC"),
        "IRON_HEAD" => (helm, Rush, "ICE", "NORMAL"),
        "X_SCISSOR" => (scissor, Fan, "GRASS", "ICE"),
        "MAGNETIC_RAIL" => (rail, Rush, "ICE", "ELECTRIC"),
        "BOG_SIPHON" => (siphon, Draw, "POISON", "GRASS"),
        "TIP_UP_STRIKE" => (tip_up, Rush, "ICE", "FIRE"),
        "SLIPPER_WALTZ" => (waltz, Echo, "FAIRY", "ELECTRIC"),
        "PIKE_DRILL" => (drill, Rush, "WATER", "ICE"),
        "FAIRY_WIND" => (wind, Arch, "FAIRY", "NORMAL"),
        "DISARMING_VOICE" => (voice, Echo, "FAIRY", "ICE"),
        "DAZZLING_GLEAM" => (gleam, Fan, "FAIRY", "ELECTRIC"),
        "PLAY_ROUGH" => (tumble, Volley, "FAIRY", "FIRE"),
        "MOONBLAST" => (moon, Arch, "FAIRY", "PSYCHIC"),
        "POISON_JAB" => (jab, Rush, "POISON", "PSYCHIC"),
        "RIMEBRAND" => (rimebrand, Arch, "FIRE", "ICE"),
        "PADDLE_SWEEP" => (paddle, Fan, "WATER", "ICE"),
        "GALE_ARC" => (gale, Fan, "ICE", "GRASS"),
        "REED_LASH" => (reed, Rush, "GRASS", "ELECTRIC"),
        "WRAITH_HOOK" => (hook, Echo, "POISON", "PSYCHIC"),
        "FLOE_RAM" => (floe, Rush, "WATER", "ICE"),
        "ORE_GLINT" => (glint, Fan, "NORMAL", "ICE"),
        "WAKE_SPLIT" => (wake, Rush, "WATER", "NORMAL"),
        "RIDGE_COIL" => (coil, Arch, "PSYCHIC", "ELECTRIC"),
        _ => return None,
    })
}

fn pulse(p: Cel) -> Mark {
    let (s, c) = p.ring(p.t * 1.2);
    let radius = 0.12 + 0.63 * p.t;
    let crest = Vec3::new(p.along + 0.035 * c, radius * c, radius * s);
    Mark::new(
        crest,
        Vec3::new(-0.15 * s, -s, c),
        0.084,
        0.52 * radius,
        c > 0.5,
    )
}

fn jet(p: Cel) -> Mark {
    let (s, c) = (p.row * PI * 0.5 + p.t * 2.).sin_cos();
    let mist = 0.06 + p.bead * 0.046;
    let stream = Vec3::new(p.along, -0.28 * p.arch + c * mist, s * mist);
    p.streamer(stream, Vec3::new(1., -c * mist, -s * mist), 0.16)
}

fn shard(p: Cel) -> Mark {
    let barb = p.bead / 7.;
    let center = Vec3::new(
        p.along - 0.126 * barb,
        p.lane * 0.31 * p.arch + (0.5 - barb) * 0.24,
        p.side * 0.25 + (p.row + 1.) * 0.045,
    );
    Mark::new(
        center,
        Vec3::new(1., 0.31, p.side * 0.18),
        0.05 + barb * 0.065,
        0.27 - 0.14 * barb,
        p.bead > 5.,
    )
}

// Two crossing hoops turn about their common diagonal. The other two
// ranks pulse in counterphase inside the hollow sphere.
fn orb(p: Cel) -> Mark {
    let (s, c) = p.ring(5. * p.t * p.side);
    let (spin, tilt) = (p.row * PI * 0.5 + 2. * p.t).sin_cos();
    let radius = 0.31 + 0.13 * p.arch + 0.1 * (p.t * TAU * 2. + p.row * PI).sin();
    let ribbon = Vec3::new(0.18 * s * tilt, c, s * spin);
    let center = Vec3::new(p.along, 0.28 * p.arch, 0.) + ribbon * radius;
    Mark::new(
        center,
        Vec3::new(c * tilt, -s, c * spin),
        0.09,
        0.2,
        p.row == 1.,
    )
}

fn punch(p: Cel) -> Mark {
    let (s, c) = p.ring(1.1 * p.t);
    let radius = 0.18 + p.arch * 0.19;
    let center = Vec3::new(
        p.along + 0.02 * c,
        p.lane * 0.2 + radius * s * 0.5,
        c * radius,
    );
    Mark::new(
        center,
        Vec3::new(1., p.lane * 0.1, c * 0.23),
        0.105,
        0.24,
        p.bead >= 6.,
    )
}

fn signal(p: Cel) -> Mark {
    let wave = p.t * TAU * 1.75 - 0.65 * p.bead;
    let (s, c) = wave.sin_cos();
    let center = Vec3::new(p.along - 0.036 * p.bead, 0.26 * s * p.side, 0.18 * p.lane);
    Mark::new(
        center,
        Vec3::new(1., 0.87 * c * p.side, 0.),
        0.084,
        0.2,
        p.side < 0.,
    )
}

fn helm(p: Cel) -> Mark {
    let brow = (p.bead - 3.5) / 3.5;
    let center = Vec3::new(
        p.along - 0.071 * brow * brow,
        0.23 * p.lane + 0.19 * (1. - brow * brow),
        0.56 * brow,
    );
    Mark::new(
        center,
        Vec3::new(1., p.lane * 0.11, 0.6 * brow),
        0.112,
        0.21,
        p.row == 0.,
    )
}

fn scissor(p: Cel) -> Mark {
    let edge = (p.bead - 3.5) * 0.19;
    let (s, c) = (0.85 - 1.63 * p.t).sin_cos();
    let center = Vec3::new(
        p.along - 0.046 * edge.abs(),
        p.side * (edge * s + 0.13 * p.arch),
        edge * c + p.lane * 0.11,
    );
    Mark::new(
        center,
        Vec3::new(0.28, p.side * s, c),
        0.094,
        0.22,
        p.bead < 1. || p.bead > 6.,
    )
}

fn rail(p: Cel) -> Mark {
    let field = (0.53 - 0.43 * p.t) * p.side;
    let center = Vec3::new(p.along, field, p.lane * 0.12);
    if p.bead < 2. {
        Mark::new(
            center,
            Vec3::new(0.08, -p.side, 0.),
            0.07,
            field.abs(),
            true,
        )
    } else {
        Mark::new(center, Vec3::X, 0.075, 0.33, false)
    }
}

fn siphon(p: Cel) -> Mark {
    let (s, c) = (TAU * p.t + p.row * PI * 0.5).sin_cos();
    let r = 0.45 * (1. - p.t) + 0.035;
    let point = Vec3::new(p.along, -0.29 * p.arch + c * r, s * r);
    p.streamer(point, Vec3::new(1., -s * r, c * r), 0.104)
}

// Ice-fishing flag stays low until the cord breaks the surface.
fn tip_up(p: Cel) -> Mark {
    let snap = p.t.powi(4);
    let center = Vec3::new(
        p.along,
        -0.48 + snap * (0.93 + 0.22 * p.lane),
        0.22 * p.lane,
    );
    p.streamer(
        center,
        Vec3::new(1. - 0.88 * snap, 2.3 * snap, p.lane * 0.07),
        0.119,
    )
}

fn waltz(p: Cel) -> Mark {
    let (s, c) = p.ring(3. * p.t + p.row * PI / 2.);
    let length = 0.24 + 0.32 * p.arch;
    let petal = Vec3::new(0.07 * c, length * s, length * c);
    let center = Vec3::new(p.along, 0.38 * p.arch, 0.) + petal;
    Mark::new(center, petal, 0.124, length * 0.55, p.row == 3.)
}

fn drill(p: Cel) -> Mark {
    let (s, c) = (p.t * TAU * 2. + p.row * PI * 0.5).sin_cos();
    let r = 0.06 + 0.057 * p.bead;
    let center = Vec3::new(p.along, r * c, r * s);
    Mark::new(
        center,
        Vec3::new(0.66, -s, c),
        0.11 - 0.007 * p.bead,
        0.22,
        p.row < 2.,
    )
}

fn wind(p: Cel) -> Mark {
    let (s, c) = p.ring(4. * p.t + p.row * 1.2);
    let center = Vec3::new(
        p.along + 0.081 * s,
        0.31 * p.arch + 0.3 * c + 0.19 * p.lane,
        0.46 * s,
    );
    Mark::new(center, Vec3::new(c, -s, c), 0.101, 0.16, p.bead > 5.)
}

// Two lobes close to a point at the base of each expanding note.
fn voice(p: Cel) -> Mark {
    let (s, c) = p.ring(0.);
    let r = 0.25 + 0.46 * p.t;
    let offset = Vec3::new(
        p.along,
        0.1 + r * (c - 0.34 * (2. * c * c - 1.)),
        s.powi(3) * r,
    );
    Mark::new(offset, Vec3::new(0.12, -s, c), 0.08, r * 0.59, p.row == 0.)
}

fn gleam(p: Cel) -> Mark {
    let (s, c) = p.ring(p.t * PI * 0.5);
    let radius = (0.17 + p.row * 0.21) * (0.34 + p.arch);
    let direction = Vec3::new(0.015, c, s);
    let center = Vec3::new(p.along, 0.26, 0.) + direction * radius;
    Mark::new(center, direction, 0.11 - p.row * 0.019, 0.25, p.row == 3.)
}

fn tumble(p: Cel) -> Mark {
    let (s, c) = p.ring(p.t * TAU * 1.6);
    let hop = (p.t * 3. * PI).sin().abs();
    let center = Vec3::new(
        p.along + 0.056 * c,
        -0.3 + 0.65 * hop + 0.26 * s,
        p.lane * 0.21,
    );
    Mark::new(center, Vec3::new(-s, c, 0.15), 0.115, 0.19, p.bead < 3.)
}

fn moon(p: Cel) -> Mark {
    let angle = (p.bead - 3.5) * 0.68;
    let (s, c) = angle.sin_cos();
    let center = Vec3::new(p.along + 0.082 * c, 0.96 * p.arch + 0.56 * s, 0.17 * p.lane);
    Mark::new(
        center,
        Vec3::new(-s, c, 0.),
        0.09 + 0.049 * c,
        0.227,
        p.row == 0.,
    )
}

fn jab(p: Cel) -> Mark {
    let spread = 0.035 + p.bead * 0.046;
    let center = Vec3::new(p.along, p.lane * spread, p.side * spread);
    p.streamer(center, Vec3::new(1., -p.lane * spread, 0.), 0.137)
}

// The frozen edge leads the fiery rake through its downswing.
fn rimebrand(p: Cel) -> Mark {
    let flame = (p.t * 16. - p.bead * 0.64).sin() * 0.14;
    let lift = p.arch * (1.2 - 0.07 * p.bead) + p.lane * 0.19 + flame;
    let center = Vec3::new(p.along - p.bead * 0.021, lift, p.lane * (0.21 + 0.25 * p.t));
    Mark::new(
        center,
        Vec3::new(1., 1.28 - 2.72 * p.t, p.lane * 0.31),
        0.13 - p.bead * 0.01,
        0.26,
        p.bead <= 1.,
    )
}

fn paddle(p: Cel) -> Mark {
    let stroke = p.bead / 7.;
    let (s, c) = (p.t * PI - 1.48 + 1.3 * stroke).sin_cos();
    let center = Vec3::new(
        p.along - 0.082 * stroke,
        -0.4 + (0.5 + 0.17 * p.lane) * (1. - c) + p.arch * stroke,
        s * (0.9 + 0.18 * p.lane),
    );
    Mark::new(
        center,
        Vec3::new(1., s + stroke, c),
        0.105,
        0.23,
        p.bead > 5.,
    )
}

fn gale(p: Cel) -> Mark {
    let blade = (p.bead - 3.5) / 3.5;
    let center = Vec3::new(
        p.along - 0.13 * blade * blade,
        0.25 + p.side * p.arch * 0.53 + 0.46 * blade,
        p.lane * 0.27,
    );
    Mark::new(
        center,
        Vec3::new(-1.3 * blade, 1., 0.),
        0.091,
        0.218,
        blade.abs() > 0.8,
    )
}

fn reed(p: Cel) -> Mark {
    let bend = 1. - p.t;
    let (s, c) = (p.t * 8. - 0.46 * p.bead).sin_cos();
    let center = Vec3::new(
        p.along - 0.043 * p.bead * p.t,
        (0.15 + 0.42 * bend) * s,
        0.12 * p.lane + 0.25 * c,
    );
    p.streamer(center, Vec3::new(1., 1.3 * c, -s * 0.4), 0.107)
}

fn hook(p: Cel) -> Mark {
    let turn = ((p.t - 0.56) / 0.44).max(0.);
    let (s, c) = (turn * PI - 0.15 * p.bead).sin_cos();
    let center = Vec3::new(
        p.along + 0.13 * s - 0.12 * turn,
        0.3 - 0.57 * c,
        p.lane * 0.18 + p.arch * 0.37,
    );
    p.streamer(center, Vec3::new(c, s, 0.12 * p.lane), 0.15)
}

fn floe(p: Cel) -> Mark {
    let front = p.bead / 7.;
    let height = (1. - front) * (0.35 + 0.34 * p.t);
    let center = Vec3::new(p.along - 0.18 * front, -0.41 + height, 0.27 * p.lane);
    Mark::new(
        center,
        Vec3::new(0.45, 1., p.lane * 0.12),
        0.14,
        0.16 + height * 0.32,
        front < 0.33,
    )
}

fn glint(p: Cel) -> Mark {
    let (s, c) = p.ring(2.4 * p.t + 0.36 * p.lane);
    let r = 0.09 + 0.53 * (TAU * p.t + 0.38 * p.row).sin().abs();
    let center = Vec3::new(p.along + c * 0.07, 0.23 + s * r, c * r);
    Mark::new(
        center,
        Vec3::new(c, s, c),
        0.075,
        0.15 + 0.29 * r,
        p.bead % 2. == 0.,
    )
}

fn wake(p: Cel) -> Mark {
    let spray = p.bead / 7.;
    let split = p.side * (0.06 + spray * (0.43 + 0.58 * p.arch));
    let center = Vec3::new(
        p.along - 0.1 * spray,
        -0.21 + spray * spray * 0.61,
        split + 0.08 * p.lane,
    );
    Mark::new(
        center,
        Vec3::new(1., -spray, -split),
        0.094,
        0.264,
        spray > 0.72,
    )
}

fn coil(p: Cel) -> Mark {
    let (s, c) = (p.t * TAU * 1.2 - p.bead * 0.61).sin_cos();
    let r = 0.35 + p.lane * 0.13;
    let center = Vec3::new(p.along - p.bead * 0.03, 0.64 * p.arch + c * r, s * r);
    Mark::new(center, Vec3::new(1., -s, c), 0.099, 0.19, p.row == 3.)
}
