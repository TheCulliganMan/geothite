//! Lake Country battle formations. The five self-directed moves build
//! around the casting body, leaving the opposing half of the stage clear.

use std::f32::consts::{PI, TAU};

use bevy::prelude::Vec3;

use super::{Cel, Design, Mark, Motion};

pub(super) fn design(id: &str) -> Option<Design> {
    use Motion::{Arch, Draw, Echo, Fan, Rush, Stamp, Volley, Ward};

    Some(match id {
        "AGATE_PRISM" => (agate, Fan, "FAIRY", "FIRE"),
        "RICE_RIPPLE" => (rice, Draw, "GRASS", "NORMAL"),
        "PORTAGE" => (canoe, Rush, "NORMAL", "WATER"),
        "MILL_RUSH" => (mill, Fan, "NORMAL", "ICE"),
        "MIDWAY_POP" => (pop, Volley, "FIRE", "ELECTRIC"),
        "SKATE_STOP" => (skate, Rush, "ICE", "WATER"),
        "WRECK_BELL" => (bell, Echo, "POISON", "NORMAL"),
        "FALLS_VOLT" => (turbine, Fan, "ELECTRIC", "WATER"),
        "IRON_RANGE" => (range, Stamp, "NORMAL", "FIRE"),
        "PRAIRIE_BEAT" => (hoof, Stamp, "NORMAL", "ELECTRIC"),
        "SILK_STITCH" => (stitch, Rush, "ELECTRIC", "GRASS"),
        "SKY_FERRY" => (wings, Arch, "ICE", "NORMAL"),
        "SEICHE" => (seiche, Echo, "WATER", "ICE"),
        "PEAT_LIGHT" => (peat, Volley, "GRASS", "FIRE"),
        "WHITEOUT" => (whiteout, Fan, "ICE", "WATER"),
        "TWINE_TOSS" => (twine, Arch, "NORMAL", "PSYCHIC"),
        "SOUR_PRESS" => (press, Fan, "GRASS", "POISON"),
        "SUGAR_SURGE" => (sugar, Draw, "ELECTRIC", "FAIRY"),
        "NOTE_FOLD" => (fold, Fan, "ELECTRIC", "PSYCHIC"),
        "NIGHT_CACHE" => (seeds, Volley, "POISON", "NORMAL"),
        "BOG_LANTERN" => (lantern, Echo, "PSYCHIC", "GRASS"),
        "DRIFTLESS" => (cave, Stamp, "NORMAL", "ICE"),
        "COLD_SNAP" => (frost, Rush, "ICE", "PSYCHIC"),
        "PINECONE" => (cone, Volley, "GRASS", "NORMAL"),
        "FAIR_RIBBON" => (ribbon, Fan, "WATER", "FAIRY"),
        "AURORA_DOME" => (aurora, Ward, "GRASS", "PSYCHIC"),
        "HIVE_PATCH" => (comb, Ward, "ELECTRIC", "NORMAL"),
        "ICE_ROAD" => (road, Ward, "ICE", "WATER"),
        "LOG_JAM" => (logs, Ward, "NORMAL", "GRASS"),
        "THAW_SONG" => (thaw, Ward, "FAIRY", "ICE"),
        _ => return None,
    })
}

// Concentric bands peel off the agate and separate like light in a prism.
fn agate(p: Cel) -> Mark {
    let (s, c) = p.ring(0.55 * p.t);
    let radius = 0.13 + p.row * (0.19 - 0.13 * p.t);
    let band = Vec3::new(
        p.along + 0.026 * p.lane * p.t,
        0.18 + c * radius + p.lane * 0.41 * p.t,
        s * radius,
    );
    Mark::new(
        band,
        Vec3::new(0., -s, c),
        0.083,
        radius * 0.55,
        p.row % 2. == 1.,
    )
}

fn rice(p: Cel) -> Mark {
    let height = (0.43 + 0.19 * p.row) * p.arch;
    let center = Vec3::new(
        p.along,
        -0.25 + height,
        0.25 * p.lane + 0.09 * (p.bead * PI).cos(),
    );
    Mark::new(
        center,
        Vec3::new(1., (1. - 2. * p.t) * (0.8 + 0.35 * p.row), 0.15 * p.lane),
        0.067,
        0.14,
        p.bead < 3.,
    )
}

fn canoe(p: Cel) -> Mark {
    let keel = 0.55 * (1. - p.bead / 7.).powi(3);
    let side = 0.27 * p.lane * (0.13 + (PI * p.bead / 8.).sin());
    let center = Vec3::new(p.along - 0.019 * p.bead, 0.13 + keel + 0.23 * p.arch, side);
    Mark::new(
        center,
        Vec3::new(1., keel * 1.8, -side),
        0.115,
        0.28,
        p.lane.abs() > 1.,
    )
}

fn mill(p: Cel) -> Mark {
    let (s, c) = p.ring(-p.t * TAU * 1.6);
    let radius = 0.17 + 0.13 * p.row;
    let center = Vec3::new(
        p.along + 0.19 * c * radius,
        -0.08 + s * radius,
        0.22 * p.lane,
    );
    Mark::new(center, Vec3::new(-s, c, 0.), 0.106, 0.26, p.row == 3.)
}

fn pop(p: Cel) -> Mark {
    let burst = ((p.t - 0.38) * 2.1).clamp(0., 1.);
    let (s, c) = p.ring(p.row * 1.8);
    let center = Vec3::new(
        p.along + 0.072 * s * burst,
        -0.18 + 0.82 * p.arch + (0.08 + burst * 0.44) * c,
        0.21 * p.lane + burst * s * 0.35,
    );
    Mark::new(
        center,
        Vec3::new(0.36 * s, 1. - 1.5 * p.t + c, s),
        0.086 + 0.064 * burst,
        0.18,
        p.bead < 4.,
    )
}

fn skate(p: Cel) -> Mark {
    let stop = ((p.t - 0.58) / 0.42).max(0.);
    let snow = 0.15 * p.bead * stop;
    let center = Vec3::new(
        p.along - 0.11 * snow,
        -0.56 + snow,
        p.side * p.arch * 0.34 + p.lane * (0.12 + 0.39 * stop),
    );
    Mark::new(
        center,
        Vec3::new(1. - 2.1 * stop, 0.09 + snow, 0.14 * p.lane),
        0.087,
        0.26 - 0.12 * snow,
        p.bead <= 1.,
    )
}

fn bell(p: Cel) -> Mark {
    let (s, c) = p.ring(0.);
    let swing = (TAU * p.t).sin() * 0.38;
    let r = 0.16 + 0.047 * p.row * p.row;
    let center = Vec3::new(
        p.along + 0.19 * r * c,
        0.27 - 0.23 * p.lane + c * swing * r,
        r * s,
    );
    Mark::new(
        center,
        Vec3::new(-s, -s * swing, c),
        0.1,
        0.52 * r,
        p.row == 3.,
    )
}

fn turbine(p: Cel) -> Mark {
    let (s, c) = p.ring(1.65 * TAU * p.t);
    let radius = 0.17 + 0.14 * p.row;
    let center = Vec3::new(
        p.along + 0.15 * radius * c,
        0.8 - p.t + radius * s,
        0.28 * c,
    );
    Mark::new(
        center,
        Vec3::new(c - s, c + s, 0.5),
        0.099,
        0.22,
        p.bead % 2. == 1.,
    )
}

fn range(p: Cel) -> Mark {
    let peak = 1. - (p.bead - 3.5).abs() / 4.;
    let x = 0.125 + 0.19 * p.row + 0.014 * (p.bead - 3.5);
    let y = -0.56 + peak * (0.68 + 0.18 * p.row) * p.t;
    let center = Vec3::new(x, y, (p.bead * PI).cos() * 0.38 * (1. - p.t));
    Mark::new(
        center,
        Vec3::new(0.21 * p.lane, 1., 0.),
        0.128,
        0.16 + 0.12 * p.t,
        peak > 0.6,
    )
}

fn hoof(p: Cel) -> Mark {
    let (s, c) = p.ring(0.);
    let r = 0.12 + 0.36 * p.t;
    let bank = if p.row % 2. == 0. { -0.26 } else { 0.26 };
    let center = Vec3::new(
        0.14 + 0.18 * p.row + 0.19 * c * r,
        -0.6 + 0.39 * p.arch,
        bank + r * s,
    );
    Mark::new(
        center,
        Vec3::new(c, 0.18 + p.arch, s),
        0.11,
        0.17,
        p.bead <= 2.,
    )
}

fn stitch(p: Cel) -> Mark {
    let zig = (4. * p.t).fract() - 0.5;
    let center = Vec3::new(p.along, 1.7 * zig.abs() - 0.28, 0.15 * p.lane);
    Mark::new(
        center,
        Vec3::new(1., 1.7 * zig.signum(), 0.16),
        0.055,
        0.29,
        p.row == 2.,
    )
}

fn wings(p: Cel) -> Mark {
    let wing = (p.bead - 3.5) / 3.5;
    let beat = (TAU * 2. * p.t + p.row).sin();
    let center = Vec3::new(
        p.along - 0.074 * p.lane.abs() - 0.043 * wing.abs(),
        0.61 * p.arch + 0.27 * wing.abs() * beat,
        0.49 * p.lane + 0.26 * wing,
    );
    Mark::new(
        center,
        Vec3::new(-wing, beat * wing, 1.),
        0.077,
        0.147,
        wing.abs() > 0.77,
    )
}

// The crests cross mid-lake and surge back up the opposite banks.
fn seiche(p: Cel) -> Mark {
    let wave = PI * p.t + 0.24 * p.bead;
    let (s, c) = wave.sin_cos();
    let center = Vec3::new(
        p.along - 0.042 * p.bead,
        0.37 * p.side * c + 0.28 * s,
        0.36 * p.side * s + 0.14 * p.lane,
    );
    Mark::new(
        center,
        Vec3::new(1., p.side * s, -c * p.side),
        0.112,
        0.26,
        p.bead < 2.,
    )
}

fn peat(p: Cel) -> Mark {
    let flicker = (13. * p.t + p.lane * 2.3 - 0.43 * p.bead).sin();
    let center = Vec3::new(
        p.along + 0.038 * flicker,
        -0.43 + p.bead * 0.12 + 0.23 * p.arch,
        0.21 * p.lane + 0.18 * flicker,
    );
    Mark::new(
        center,
        Vec3::new(0.32, 1., flicker),
        0.16 - p.bead * 0.016,
        0.23,
        p.bead < 3.,
    )
}

fn whiteout(p: Cel) -> Mark {
    let gust = (5. * p.t + 0.65 * p.bead).sin();
    let center = Vec3::new(
        p.along + 0.072 * gust,
        -0.64 + 0.21 * p.bead + p.arch * 0.27,
        0.37 * p.lane + gust * 0.17,
    );
    Mark::new(
        center,
        Vec3::new(1., -0.35 + 0.23 * gust, 0.18),
        0.101,
        0.34,
        p.row == 3.,
    )
}

fn twine(p: Cel) -> Mark {
    let (s, c) = p.ring(p.lane + 2. * p.t);
    let r = 0.16 + (0.51 + 0.08 * p.lane) * p.arch;
    let center = Vec3::new(p.along + 0.061 * p.lane, 0.41 * p.arch + r * c, r * s);
    Mark::new(center, Vec3::new(0.24, -s, c), 0.066, 0.55 * r, p.row == 0.)
}

fn press(p: Cel) -> Mark {
    let (s, c) = p.ring(0.43 * p.lane);
    let r = 0.12 + 0.6 * p.t.powi(3);
    let center = Vec3::new(
        p.along + r * 0.063 * c,
        0.43 * p.arch + r * c,
        p.lane * (1. - p.t) * 0.34 + r * s,
    );
    Mark::new(center, Vec3::new(0.41, c, s), 0.119, 0.173, p.row < 2.)
}

fn sugar(p: Cel) -> Mark {
    let (s, c) = (p.t * 2. * TAU + p.lane * PI * 0.5).sin_cos();
    let r = 0.24 + 0.18 * p.arch;
    let center = Vec3::new(p.along, 0.27 + r * c, r * s);
    Mark::new(
        center,
        Vec3::new(0.46, -s, c),
        0.087,
        0.25,
        p.row % 2. == 1.,
    )
}

fn fold(p: Cel) -> Mark {
    let crease = (p.bead * PI).cos();
    let angle = 0.27 + 1.23 * (TAU * p.t).sin().abs();
    let (s, c) = angle.sin_cos();
    let center = Vec3::new(
        p.along + 0.026 * (p.bead - 3.5) * s,
        0.3 + 0.18 * crease * c + p.arch * 0.21,
        0.21 * p.lane,
    );
    Mark::new(
        center,
        Vec3::new(s, -c * crease, 0.),
        0.137,
        0.175,
        crease < 0.,
    )
}

fn seeds(p: Cel) -> Mark {
    let (s, c) = p.ring(p.row);
    let bury = (PI * p.t).sin();
    let center = Vec3::new(
        p.along + c * 0.058,
        -0.66 * bury + 0.13 * s,
        0.26 * p.lane + 0.13 * c,
    );
    Mark::new(
        center,
        Vec3::new(1., -1. + p.t * 2., c),
        0.097,
        0.12,
        p.bead < 2.,
    )
}

fn lantern(p: Cel) -> Mark {
    let (s, c) = p.ring(0.);
    let height = 0.67 * p.t + 0.22 * (p.t * TAU + 1.3 * p.row).sin();
    let center = Vec3::new(
        p.along + 0.039 * c,
        -0.19 + height + 0.18 * s,
        0.29 * p.lane,
    );
    Mark::new(
        center,
        Vec3::new(0.27 * c, 1., 0.),
        0.079,
        0.146,
        p.bead > 4.,
    )
}

fn cave(p: Cel) -> Mark {
    let (s, c) = p.ring(p.row * 1.2);
    let fall = p.t * p.t;
    let center = Vec3::new(
        0.14 + 0.18 * p.row + c * 0.046,
        0.76 + 0.24 * s - 1.25 * fall,
        0.51 * s * (1. - fall),
    );
    Mark::new(
        center,
        Vec3::new(c, -1., s),
        0.147,
        0.21 + 0.064 * c,
        p.bead == 0.,
    )
}

fn frost(p: Cel) -> Mark {
    let (s, c) = p.ring(0.);
    let r = (0.11 + 0.18 * p.row) * (0.43 + 0.79 * p.t);
    let fork = if p.row < 2. {
        0.
    } else {
        0.66 * (p.bead * PI).cos()
    };
    let center = Vec3::new(p.along, 0.19 + c * r, s * r);
    Mark::new(
        center,
        Vec3::new(0.05, c + fork * s, s - fork * c),
        0.062,
        0.18,
        p.row == 0.,
    )
}

fn cone(p: Cel) -> Mark {
    let (s, c) = p.ring(3. * p.t);
    let r = 0.07 + (0.53 + 0.072 * p.lane) * p.arch;
    let center = Vec3::new(p.along + c * 0.053, 0.31 * p.arch + r * s, r * c);
    Mark::new(center, Vec3::new(1., s, c), 0.111, 0.154, p.bead % 2. == 1.)
}

fn ribbon(p: Cel) -> Mark {
    let (s, c) = p.ring(2. * p.t);
    let r = 0.25 + 0.11 * p.row;
    if p.row < 2. {
        let wave = (0.73 * p.bead - p.t * TAU).sin();
        let offset = Vec3::new(p.along - 0.026 * p.bead, 0.14 + 0.36 * wave, p.lane * 0.23);
        Mark::new(offset, Vec3::new(1., wave, 0.), 0.106, 0.185, false)
    } else {
        let rosette = Vec3::new(p.along, 0.18 + r * c, r * s);
        Mark::new(rosette, Vec3::new(0.18, c, s), 0.15, 0.182, p.row == 2.)
    }
}

// Self moves use a body-relative radius. A large gap between opponents
// must not pull the back of the light curtain off its owner.
fn aurora(p: Cel) -> Mark {
    let (s, c) = p.ring(p.t * 2.5);
    let r = 1.04 - 0.23 * p.t - 0.16 * p.lane;
    let y = p.t * (0.9 + 0.27 * (TAU * p.t + p.bead).sin()) + p.lane * 0.27;
    Mark::new(
        Vec3::new(c * r, y, s * r),
        Vec3::new(-s * 0.4, 1., c * 0.4),
        0.113,
        0.31,
        p.row == 3.,
    )
}

fn comb(p: Cel) -> Mark {
    let (s, c) = (p.bead * TAU / 6. + (1. - p.t) * PI).sin_cos();
    let (x, z) = (p.row * PI * 0.5 + p.t * 3.2).sin_cos();
    let radius = 1.31 - 0.84 * p.t;
    let patch = Vec3::new(x * radius, -0.31 + 1.16 * p.t, z * radius);
    if p.bead < 6. {
        let rim = Vec3::new(z * s, c, -x * s);
        Mark::new(
            patch + rim * 0.28,
            Vec3::new(z * c, -s, -x * c),
            0.08,
            0.177,
            false,
        )
    } else {
        Mark::new(
            patch,
            if p.bead == 6. {
                Vec3::Y
            } else {
                Vec3::new(z, 0., -x)
            },
            0.062,
            0.21,
            true,
        )
    }
}

fn road(p: Cel) -> Mark {
    let lane = 0.29 * p.lane;
    let streak = (p.bead / 8. - 1.6 * p.t).rem_euclid(1.);
    let length = 0.34 * (PI * streak).sin() + 0.001;
    Mark::new(
        Vec3::new(2. * streak - 1., -0.69 + 0.13 * streak, lane),
        Vec3::X,
        length * 0.32,
        length,
        p.lane.abs() < 1.,
    )
}

fn logs(p: Cel) -> Mark {
    let height = (4. * p.t - p.row).clamp(0., 1.);
    let along = (p.bead - 3.5) * 0.24;
    let y = -0.74 + height * (0.19 + p.row * 0.32);
    let center = Vec3::new(1.29 - height * 0.34, y, along);
    Mark::new(center, Vec3::Z, 0.162, 0.23, along.abs() > 0.7)
}

fn thaw(p: Cel) -> Mark {
    let (s, c) = p.ring(p.t * 1.2 + p.row);
    let lift = (1.4 * p.t - 0.14 * p.row).max(0.);
    let r = 0.91 + 0.28 * (PI * lift).sin();
    let center = Vec3::new(r * c, -0.56 + 1.26 * lift + 0.11 * p.row, r * s);
    Mark::new(
        center,
        Vec3::new(-s * lift, 1., c * lift),
        0.096,
        0.28 - 0.12 * lift,
        lift < 0.64,
    )
}
