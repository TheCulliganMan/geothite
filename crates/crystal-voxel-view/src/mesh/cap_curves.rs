//! Round the exposed ridges using the samples already in the stone mesh.
//! Every shared edge reads the same pair of corner tangents from both sides.

use bevy::math::Vec2;

/// Slopes in source-cell units. An absent tangent pins the corner to the
/// adjacent plane, preserving the exact surface of every walking triangle.
#[derive(Default)]
pub(super) struct Field {
    samples: Vec<Sample>,
}

#[derive(Clone, Copy)]
struct Sample {
    height: f32,
    tangent: Option<Vec2>,
}

fn tangent(before: f32, after: f32) -> f32 {
    // Monotone cubic slopes. Stop at an extremum, then accelerate down the
    // opposite face. A constant gradient stays exactly straight.
    if before * after > 0. {
        2. * before * after / (before + after)
    } else {
        0.
    }
}

/// The same northwest/southeast split drives the support and the sculpt.
pub(super) fn plane([a, b, c, d]: [f32; 4], u: f32, v: f32) -> f32 {
    if u <= v {
        a + (c - a) * v + (d - c) * u
    } else {
        a + (b - a) * u + (d - b) * v
    }
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn bow(t: f32, delta: f32, start: Option<Vec2>, end: Option<Vec2>, axis: usize) -> f32 {
    let a = start.map_or(0., |m| m[axis] - delta);
    let b = end.map_or(0., |m| delta - m[axis]);
    t * (1. - t) * mix(a, b, t)
}

impl Field {
    pub(super) fn new(
        heights: &[f32],
        stride: usize,
        corners: Vec<usize>,
        ground: impl Fn(usize) -> f32,
    ) -> Self {
        if corners.is_empty() {
            return Self::default();
        }
        // Stone gets thin where the ground underneath it rises. Rounding
        // that thickness in isolation cuts a groove into an otherwise
        // continuous crest. Measure the slopes in final elevation instead.
        let mut samples: Vec<_> = heights
            .iter()
            .enumerate()
            .map(|(i, &height)| Sample { height: height + ground(i), tangent: None })
            .collect();
        for i in corners {
            let slope = |step: usize| {
                let h = samples[i].height;
                tangent(h - samples[i - step].height, samples[i + step].height - h)
            };
            let gradient = Vec2::new(slope(1), slope(stride));
            samples[i].tangent = Some(gradient);
        }
        Self { samples }
    }

    pub(super) fn sample(
        &self,
        origin: usize,
        stride: usize,
        [u, v]: [f32; 2],
        thickness: f32,
    ) -> f32 {
        if self.samples.is_empty() {
            return thickness;
        }
        let corners = [origin, origin + 1, origin + stride, origin + stride + 1]
            .map(|i| self.samples[i]);
        let [nw, ne, sw, se] = corners.map(|s| s.tangent);
        if nw.is_none() && ne.is_none() && sw.is_none() && se.is_none() {
            return thickness;
        }
        let [a, b, c, d] = corners.map(|s| s.height);
        let plane = plane([a, b, c, d], u, v);
        // The four edge curves form a Coons patch. Keep some of the
        // original facet and never raise a lip above the highest corner.
        let along = mix(bow(u, b - a, nw, ne, 0), bow(u, d - c, sw, se, 0), v);
        let across = mix(bow(v, c - a, nw, sw, 1), bow(v, d - b, ne, se, 1), u);
        let bilinear = mix(mix(a, b, u), mix(c, d, u), v);
        let strength = [nw, ne, sw, se].map(|s| if s.is_some() { 1. } else { 0. });
        let weight = mix(mix(strength[0], strength[1], u), mix(strength[2], strength[3], u), v);
        let rounded = mix(plane, bilinear, weight) + along + across;
        let crest = rounded.clamp(a.min(b).min(c).min(d), a.max(b).max(c).max(d));
        // The terrain pass applies the underlying plane once, including
        // at the edge of an adjacent patch with no curved corners.
        thickness + (crest - plane) * 0.91
    }
}
