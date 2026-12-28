//! Shared crystal artwork and deterministic air motion for both field cameras.

/// Width and height of the RGBA crystal in texels.
pub const SIDE: u32 = 17;

/// Six branching arms, a dense white core and a cool translucent rim.
/// The core keeps distant, sub-arm-sized flakes visible under linear filtering.
pub fn pixels() -> Vec<u8> {
    // One quadrant, including both axes.
    let top = [
        "       .+",
        "     .+.#",
        "      +##",
        "  . +. +#",
        " .#+#..+#",
        "  +###.+#",
        "   .+####",
        "   ..+###",
        "     +###",
    ];
    let mut rgba = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for row in top.iter().chain(top[..8].iter().rev()) {
        for mark in row.bytes().chain(row[..8].bytes().rev()) {
            rgba.extend_from_slice(&match mark {
                b'#' => [255, 255, 255, 255],
                b'+' => [214, 241, 255, 210],
                b'.' => [76, 134, 187, 155],
                _ => [210, 236, 255, 0],
            });
        }
    }
    rgba
}

/// Motion in local air space, before either camera projects the flake.
pub struct Flake {
    /// Relative size, from powder to broad crystals.
    pub size: f32,
    /// Lateral displacement from the prevailing wind.
    pub sway: f32,
    /// Crosswind displacement in the ground plane.
    pub eddy: f32,
    /// Rotation in radians around the viewing axis.
    pub angle: f32,
    /// Projected width as the crystal tips away from the viewer.
    pub width: f32,
    /// Relative brightness as facets turn toward the light.
    pub light: f32,
}

/// Sample the same gust across both views without advancing simulation RNG.
pub fn flake(slot: usize, seconds: f32) -> Flake {
    let seed = slot as f32 * 2.399_963;
    let size = ((slot * 71 + 17) % 157) as f32 / 156.0;
    let gust = (seconds * 0.62 + seed.sin() * 0.32).sin()
        + 0.35 * (seconds * 1.13 + seed.cos() * 0.6).sin();
    let flutter = seconds * (1.15 + size * 0.94) + seed;
    let (swing, tip) = flutter.sin_cos();
    let turn = seed + seconds * (0.42 + 0.38 * seed.cos()) + swing * 0.54;
    Flake {
        size,
        sway: (0.65 + size * 0.55) * (gust * 13.0 + swing * 5.0),
        eddy: tip * 3.5 + (seed + seconds * 0.51).sin() * 4.0,
        angle: turn,
        width: 0.76 + 0.24 * tip,
        light: 0.83 + 0.17 * (turn * 3.0).cos(),
    }
}
