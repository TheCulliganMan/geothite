//! Additional lake, prairie and rink formations. Weather spans the stage,
//! safeguards surround the caster and scree settles on the far side.

use std::f32::consts::{PI, TAU};

use bevy::prelude::Vec3;

use super::{Cel, Design, Mark, Motion};

pub(super) fn design(id: &str) -> Option<Design> {
    use Motion::{Arch, Draw, Echo, Fan, Rush, Stamp, Trap, Volley, Ward, Weather};

    Some(match id {
        "MINNOW_RUN" => (minnows, Volley, "WATER", "ICE"),
        "SHORE_SKIP" => (skip, Rush, "NORMAL", "WATER"),
        "KILN_KICK" => (kiln, Arch, "FIRE", "ELECTRIC"),
        "STORM_HOOF" => (storm, Stamp, "ELECTRIC", "ICE"),
        "BUR_BURST" => (bur, Fan, "GRASS", "NORMAL"),
        "HATCH_CLOUD" => (mayflies, Volley, "GRASS", "ICE"),
        "CURD_CRUNCH" => (curds, Echo, "ELECTRIC", "NORMAL"),
        "ORE_FANG" => (jaws, Fan, "PSYCHIC", "NORMAL"),
        "RAIL_SPIKE" => (spike, Rush, "ICE", "FIRE"),
        "RINK_CHECK" => (boards, Rush, "ICE", "WATER"),
        "OWL_HUSH" => (owl, Fan, "POISON", "ELECTRIC"),
        "DECOY_DASH" => (decoy, Rush, "POISON", "ICE"),
        "SOD_BREAK" => (sod, Stamp, "NORMAL", "GRASS"),
        "TAIL_GUST" => (tornado, Echo, "ICE", "FAIRY"),
        "CAVE_SONAR" => (sonar, Echo, "PSYCHIC", "ICE"),
        "DEW_CHIME" => (chime, Arch, "FAIRY", "ICE"),
        "SAP_STING" => (amber, Volley, "POISON", "ELECTRIC"),
        "TAG_TEAM" => (relay, Stamp, "FIRE", "NORMAL"),
        "SNACK_STACK" => (stack, Draw, "NORMAL", "ELECTRIC"),
        "ROD_BEND" => (line, Fan, "WATER", "ICE"),
        "COLD_SMOKE" => (smoke, Echo, "FIRE", "NORMAL"),
        "BUOY_BEAM" => (beacon, Volley, "ELECTRIC", "WATER"),
        "NEEDLE_SIP" => (needle, Draw, "GRASS", "FIRE"),
        "SKY_SERPENT" => (serpent, Arch, "PSYCHIC", "GRASS"),
        "SNOW_FENCE" => (fence, Ward, "ICE", "WATER"),
        "PRAIRIE_SUN" => (sun, Weather, "ELECTRIC", "FIRE"),
        "SQUALL_LINE" => (rain, Weather, "WATER", "ICE"),
        "FLASHBACK" => (rewind, Ward, "PSYCHIC", "ELECTRIC"),
        "TALUS_TRAP" => (talus, Trap, "NORMAL", "FIRE"),
        "DUSK_CHORUS" => (chorus, Ward, "NORMAL", "PSYCHIC"),
        _ => return None,
    })
}

fn minnows(p: Cel) -> Mark {
    let (s, c) = (TAU * (p.t * 1.4 - p.bead * 0.13) + p.row).sin_cos();
    let center = Vec3::new(p.along - 0.031 * p.bead, 0.17 * p.lane + 0.19 * s, 0.34 * c);
    Mark::new(
        center,
        Vec3::new(1., 0.41 * c, -0.54 * s),
        0.068,
        0.15,
        s > 0.35,
    )
}

// Each ricochet is shorter and lower than the last.
fn skip(p: Cel) -> Mark {
    let (s, c) = (PI * p.t * (2. + p.t)).sin_cos();
    let hop = s.abs() * (0.83 - 0.52 * p.t);
    let center = Vec3::new(p.along, hop - 0.42, p.lane * (0.09 + 0.16 * c.abs()));
    p.streamer(center, Vec3::new(1., s.signum() * c, -0.16 * p.lane), 0.116)
}

fn kiln(p: Cel) -> Mark {
    let (s, c) = (p.t * PI - 0.21 * p.bead).sin_cos();
    let radius = 0.83 + 0.16 * p.lane;
    let center = Vec3::new(p.along - 0.085 * c, 0.19 + radius * s, 0.15 * p.lane);
    p.streamer(center, Vec3::new(s + 0.3, c, -0.1 * p.lane), 0.158)
}

fn storm(p: Cel) -> Mark {
    let lightning = (p.bead * PI).cos();
    let fall = (1. - p.t).powi(2);
    let x = 0.14 + 0.19 * p.row + lightning * 0.023;
    let y = -0.61 + fall + p.bead * (0.045 + 0.147 * fall);
    let center = Vec3::new(x, y, p.side * 0.18 + p.arch * 0.23 * lightning);
    Mark::new(
        center,
        Vec3::new(-lightning, 1., p.lane * 0.2),
        0.075,
        0.21,
        p.bead < 2.,
    )
}

fn bur(p: Cel) -> Mark {
    let (s, c) = p.ring(2. * p.t + 0.39 * p.row);
    let r = 0.21 + 0.68 * p.t.powi(3);
    let center = Vec3::new(p.along + 0.063 * p.lane * r, 0.31 * p.arch + c * r, s * r);
    Mark::new(
        center,
        Vec3::new(0.48 * p.lane, c, s),
        0.088,
        0.27,
        p.lane.abs() > 1.,
    )
}

fn mayflies(p: Cel) -> Mark {
    let phase = 1.9 * p.bead + 2.7 * p.row;
    let (s, c) = (phase + p.t * 11.).sin_cos();
    let flutter = (32. * p.t + phase).sin();
    let center = Vec3::new(
        p.along + 0.07 * s,
        p.arch * 0.42 + 0.26 * p.lane + 0.22 * c,
        0.66 * s,
    );
    Mark::new(
        center,
        Vec3::new(0.26, flutter, c),
        0.067,
        0.163,
        flutter > 0.24,
    )
}

fn curds(p: Cel) -> Mark {
    let (s, c) = p.ring(5.4 * p.t);
    let bounce = (2. * PI * p.t + p.side * 0.49).sin().abs();
    let center = Vec3::new(
        p.along + 0.041 * s,
        -0.46 + 0.78 * bounce + c * 0.19,
        p.side * 0.27,
    );
    Mark::new(
        center,
        Vec3::new(-c, s, p.lane),
        0.142,
        0.18,
        p.row % 2. == 0.,
    )
}

fn jaws(p: Cel) -> Mark {
    let tooth = (p.bead * PI).cos();
    let gap = 0.18 + p.arch * (0.25 + 0.041 * p.bead);
    let center = Vec3::new(
        p.along - 0.026 * p.bead,
        p.side * gap,
        0.14 * p.lane + 0.13 * tooth,
    );
    Mark::new(
        center,
        Vec3::new(0.59, -p.side, tooth * 0.17),
        0.11,
        0.24 + 0.06 * tooth,
        tooth > 0.,
    )
}

fn spike(p: Cel) -> Mark {
    let cap = p.bead > 5.;
    let spread = if cap { 0.19 } else { 0.031 + 0.015 * p.bead };
    let center = Vec3::new(p.along, spread * p.lane, p.side * spread);
    let axis = if cap { Vec3::Y } else { Vec3::X };
    Mark::new(center, axis, 0.085, if cap { 0.19 } else { 0.37 }, cap)
}

fn boards(p: Cel) -> Mark {
    let check = p.t.powi(5);
    let edge = p.bead - 3.5;
    let center = Vec3::new(
        p.along - 0.015 * edge.abs(),
        -0.13 + 0.19 * p.lane + 0.18 * check * edge.abs(),
        edge * (0.17 + 0.18 * check),
    );
    Mark::new(
        center,
        Vec3::new(1. - check, 0.24 + check, check * edge),
        0.099,
        0.26,
        p.row == 1.,
    )
}

// Golden eyes stay level as a silent pair of wings cups around them.
fn owl(p: Cel) -> Mark {
    let eye = p.lane.abs() < 1.;
    let (s, c) = p.ring(0.);
    if eye {
        let center = Vec3::new(p.along, 0.39 + 0.13 * c, 0.24 * p.side + 0.13 * s);
        return Mark::new(center, Vec3::new(0., -s, c), 0.064, 0.095, true);
    }
    let span = p.bead / 7.;
    let center = Vec3::new(
        p.along - 0.12 * span,
        0.41 + (p.arch - 0.57) * span,
        p.side * (0.33 + 0.86 * span),
    );
    Mark::new(
        center,
        Vec3::new(-0.72, p.arch - 0.6, p.side),
        0.117,
        0.26,
        false,
    )
}

fn decoy(p: Cel) -> Mark {
    let (s, c) = (TAU * p.t).sin_cos();
    let center = Vec3::new(
        p.along,
        0.38 * p.side * s + 0.16 * p.lane,
        0.82 * p.side * p.arch,
    );
    p.streamer(center, Vec3::new(1., p.side * c, -p.side * s), 0.131)
}

fn sod(p: Cel) -> Mark {
    let (s, c) = (p.t * PI).sin_cos();
    let edge = p.bead - 3.5;
    let center = Vec3::new(
        0.14 + 0.18 * p.row + 0.041 * c,
        -0.53 + s * (0.82 - 0.11 * edge.abs()),
        edge * 0.19,
    );
    Mark::new(center, Vec3::new(c, s, 0.27), 0.145, 0.27, edge.abs() > 2.)
}

fn tornado(p: Cel) -> Mark {
    let (s, c) = p.ring(8. * p.t - p.row);
    let r = 0.19 + p.row * (0.14 + 0.064 * p.arch);
    let center = Vec3::new(
        p.along + 0.15 * r * c,
        -0.47 + p.row * 0.36 + 0.23 * p.t,
        s * r,
    );
    Mark::new(center, Vec3::new(-s, 0.38, c), 0.084, 0.29, p.bead < 2.)
}

fn sonar(p: Cel) -> Mark {
    let (s, c) = p.ring(0.);
    let r = 0.17 + 0.69 * p.t;
    let fold = (p.bead * PI).cos() * 0.064;
    let center = Vec3::new(p.along + fold * p.arch, c * r * 0.74, s * r);
    Mark::new(
        center,
        Vec3::new(fold * 5., -s, c),
        0.071,
        0.6 * r,
        p.row == 0.,
    )
}

fn chime(p: Cel) -> Mark {
    let (s, c) = p.ring(0.45 * p.row);
    let r = 0.25 + p.arch * 0.19;
    let center = Vec3::new(
        p.along + 0.042 * s,
        0.6 * p.arch + r * c,
        p.lane * 0.32 + s * r,
    );
    Mark::new(
        center,
        Vec3::new(0.11, -1., s * p.arch),
        0.092,
        0.19 - 0.053 * c,
        c < 0.,
    )
}

fn amber(p: Cel) -> Mark {
    let (s, c) = p.ring(p.row + 1.1 * p.t);
    let r = 0.11 + 0.49 * (1. - p.t);
    let center = Vec3::new(p.along + 0.064 * c, 0.28 * p.arch + r * c, r * s);
    Mark::new(
        center,
        Vec3::new(1., -0.65 * c, -0.65 * s),
        0.074,
        0.3 - 0.019 * p.row,
        p.bead < 3.,
    )
}

fn relay(p: Cel) -> Mark {
    let foot = if p.row % 2. == 0. { -1. } else { 1. };
    let heel = p.bead < 4.;
    let center = Vec3::new(
        0.11 + 0.18 * p.row + p.bead * 0.008,
        -0.56 + 0.67 * (1. - p.t).powi(2),
        0.35 * foot + (p.bead % 4. - 1.5) * 0.11,
    );
    Mark::new(
        center,
        Vec3::new(1., -p.arch, foot * 0.29),
        if heel { 0.12 } else { 0.074 },
        0.16,
        heel,
    )
}

fn stack(p: Cel) -> Mark {
    let (s, c) = p.ring(p.t * 3. + p.lane);
    let r = 0.39 - p.row * 0.036;
    let center = Vec3::new(
        p.along + 0.19 * r * c,
        0.37 * p.arch + p.lane * (0.13 + 0.13 * p.arch),
        r * s,
    );
    Mark::new(center, Vec3::new(-s, 0., c), 0.115, 0.21, p.row == 3.)
}

fn line(p: Cel) -> Mark {
    let (s, c) = p.ring(9. * p.t - 0.97 * p.row);
    let r = 0.58 - 0.115 * p.row;
    let center = Vec3::new(
        p.along + 0.18 * c * r,
        -0.39 + 0.12 * p.row + p.arch * 0.29 * p.row,
        s * r,
    );
    Mark::new(
        center,
        Vec3::new(-s, 0.16 * p.row, c),
        0.071,
        0.49 * r,
        p.row == 3.,
    )
}

fn smoke(p: Cel) -> Mark {
    let (s, c) = p.ring(p.t * 4. + p.row);
    let r = 0.11 + 0.31 * p.t;
    let center = Vec3::new(
        p.along + 0.13 * c * r,
        -0.24 + p.t * (0.61 + 0.28 * p.row),
        0.17 * p.lane + s * r,
    );
    Mark::new(
        center,
        Vec3::new(-s, 1., c),
        0.07 + 0.058 * p.t,
        0.18,
        p.row >= 2.,
    )
}

fn beacon(p: Cel) -> Mark {
    let sweep = (TAU * p.t).sin();
    let ray = p.bead / 7.;
    let center = Vec3::new(
        p.along - 0.17 * ray,
        0.21 + p.lane * (0.06 + 0.16 * ray),
        sweep * ray,
    );
    Mark::new(
        center,
        Vec3::new(1., -0.19 * p.lane, -sweep),
        0.098,
        0.29,
        p.bead >= 6.,
    )
}

fn needle(p: Cel) -> Mark {
    let (s, c) = (PI * 0.5 * p.row + 1.2 * p.t).sin_cos();
    let r = 0.045 + 0.011 * p.bead.powi(2);
    let center = Vec3::new(p.along - 0.019 * p.bead, 0.28 * p.arch + r * c, r * s);
    p.streamer(center, Vec3::new(1., -c * r, -s * r), 0.083)
}

fn serpent(p: Cel) -> Mark {
    let (s, c) = (TAU * p.t - 0.58 * p.bead).sin_cos();
    let center = Vec3::new(
        p.along - 0.028 * p.bead,
        0.74 * p.arch + 0.38 * c + 0.12 * p.lane,
        0.52 * s,
    );
    Mark::new(
        center,
        Vec3::new(1., -0.81 * s, c),
        0.14 - 0.01 * p.bead,
        0.23,
        p.row == 3.,
    )
}

fn fence(p: Cel) -> Mark {
    let height = (p.t * 2.1 - 0.12 * p.bead).clamp(0., 1.);
    let center = Vec3::new(
        1.04,
        -0.67 + height * (0.28 + p.row * 0.33),
        (p.bead - 3.5) * 0.26,
    );
    let rail = p.row == 1. || p.row == 3.;
    Mark::new(
        center,
        if rail { Vec3::Z } else { Vec3::Y },
        0.109,
        0.24,
        rail,
    )
}

fn sun(p: Cel) -> Mark {
    let (s, c) = p.ring(1.42 * p.t);
    let r = (0.13 + 0.23 * p.row) * (0.6 + 0.55 * p.arch);
    let center = Vec3::new(
        0.48 + 0.18 * c * r,
        0.62 + p.t * 0.74 + r * s,
        p.lane * 0.07,
    );
    Mark::new(
        center,
        Vec3::new(c, s, 0.),
        0.126 - 0.017 * p.row,
        0.25,
        p.row == 3.,
    )
}

fn rain(p: Cel) -> Mark {
    let drop = (p.t * 2.7 + 0.356 * p.bead + 0.42 * p.row).fract();
    let fade = (PI * drop).sin() + 0.003;
    let center = Vec3::new(
        0.085 + 0.082 * p.bead + 0.12 * drop,
        1.64 - 2. * drop,
        0.33 * p.lane,
    );
    Mark::new(
        center,
        Vec3::new(0.33, -1., 0.),
        0.052 * fade,
        0.26 * fade,
        p.row == 0.,
    )
}

fn rewind(p: Cel) -> Mark {
    let (s, c) = (p.row * PI * 0.5 - TAU * p.t + 0.09 * p.bead).sin_cos();
    let r = 1.22 - 0.41 * p.t;
    let center = Vec3::new(r * c, 0.79 - 1.07 * p.t + 0.17 * (p.bead % 4.), r * s);
    Mark::new(center, Vec3::new(s, 0.36, -c), 0.124, 0.19, p.bead >= 6.)
}

fn talus(p: Cel) -> Mark {
    let stone = p.bead / 7.;
    let travel = (1.5 * p.t).min(1.);
    let center = Vec3::new(
        0.13 + travel * (0.51 + 0.05 * p.row),
        -0.69 * travel + (PI * travel).sin() * (0.61 + 0.46 * stone),
        (stone - 0.5) * 1.41 * travel,
    );
    Mark::new(
        center,
        Vec3::new(1. - travel, 1., 0.24 * p.lane),
        0.126,
        0.15 + 0.12 * stone,
        p.row == 3.,
    )
}

fn chorus(p: Cel) -> Mark {
    let (s, c) = p.ring(TAU * p.t + p.lane * 0.23);
    let harmony = (p.bead * PI * 0.5 + p.t * TAU).sin();
    let r = 0.98 + p.arch * 0.24;
    let center = Vec3::new(c * r, 0.15 + p.lane * 0.19 + 0.41 * harmony, s * r);
    Mark::new(center, Vec3::new(-s, harmony, c), 0.095, 0.21, p.row == 0.)
}
