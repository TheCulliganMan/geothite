//! Keep the trainer and the next bend in clear air. Use the depth of the
//! landscape behind that bend to separate the second and third tree lines.
use bevy::math::Vec2;
use bevy::prelude::{Color, Mix};

use super::palette::LightPair;
use super::{RegionalAtmosphere, for_ground};
use crate::minnesota;
use crate::minnesota::habitat::{self, Habitat, Preserve};

fn air(area: Habitat) -> RegionalAtmosphere {
    let (haze_scale, fog_start, fog_end, [r, g, b]) = match area {
        Habitat::Prairie => (0.17, 27., 71., [1., 0.966, 0.888]),
        Habitat::Bluffs => (0.38, 18., 53., [1., 0.966, 0.91]),
        Habitat::Bottomland => (0.55, 15., 49., [1., 0.974, 0.936]),
        Habitat::Thicket => (0.75, 12., 42., [1., 0.964, 0.894]),
        Habitat::Pine | Habitat::Town => (0.48, 17., 51., [1., 0.969, 0.924]),
        Habitat::Fen => (0.72, 13., 43., [0.969, 1., 0.984]),
        Habitat::Tamarack => (0.59, 16., 52., [0.965, 0.986, 1.]),
        Habitat::Iron => (0.34, 20., 57., [1., 0.963, 0.919]),
        Habitat::Granite => (0.28, 21., 62., [0.96, 0.985, 1.]),
        Habitat::Lakes => (0.49, 23., 61., [0.938, 0.986, 1.]),
        Habitat::Superior => (0.65, 25., 68., [0.921, 0.978, 1.]),
    };
    RegionalAtmosphere {
        light: LightPair::habitat(area),
        sun_tint: Color::srgb(r, g, b),
        haze_scale,
        fog_start,
        fog_end,
    }
}

impl RegionalAtmosphere {
    fn blend(self, next: Self, amount: f32) -> Self {
        let t = amount.clamp(0., 1.);
        let t = t * t * (3. - 2. * t);
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Self {
            light: self.light.mix(next.light, t),
            sun_tint: self.sun_tint.mix(&next.sun_tint, t),
            haze_scale: mix(self.haze_scale, next.haze_scale),
            fog_start: mix(self.fog_start, next.fog_start),
            fog_end: mix(self.fog_end, next.fog_end),
        }
    }
}

// Cool skylight separates the far bank from the nearer trees. Fade back
// to forest light in the narrows and on the sheltered portages.
// Centers and radii are in the connected 8px chart used by the turf.
fn lake_air(
    inland: RegionalAtmosphere,
    [x, z]: [f32; 2],
    reaches: &[[f32; 4]],
) -> RegionalAtmosphere {
    let mut exposure = 0.0_f32;
    for &[cx, cz, rx, rz] in reaches {
        let delta = Vec2::new((x - cx) / rx, (z - cz) / rz);
        exposure = exposure.max(1.0 - delta.length_squared());
    }
    let lake = RegionalAtmosphere {
        haze_scale: 0.71,
        fog_start: 16.,
        fog_end: 48.,
        ..air(Habitat::Lakes)
    };
    inland.blend(lake, exposure)
}

pub(super) fn at(map: &str, ground: Option<bool>, local: Vec2) -> RegionalAtmosphere {
    if !minnesota::route(map) && map != "MnBoundaryWaters" {
        return for_ground(map, ground);
    }
    // Use the same connected chart as the turf. The preserve and Route 19
    // both cross ecological boundaries in the middle of individual chunks.
    let point = (local + Vec2::from_array(habitat::origin(map))).to_array();
    let summer = match minnesota::chunk(map).unwrap_or(map) {
        "MnR11" => {
            // The cedar-lined gorges are in shade until the last bend.
            // Keep long, bright sightlines from the headlands out to sea.
            let [x, z] = point;
            let ridge = 64. + (z * 0.037).sin() * 6.;
            let gorge = air(Habitat::Pine).blend(air(Habitat::Granite), 0.38);
            gorge.blend(air(Habitat::Superior), (x - ridge) / 32.)
        }
        "MnBoundaryWaters" => lake_air(
            air(Habitat::Pine),
            point,
            &[[28., 24., 27., 23.], [165., 24., 38., 22.], [205., 64., 25., 16.]],
        ),
        "MnR19" => {
            let meadow = habitat::prairie_weight(point);
            air(Habitat::Pine)
                .blend(air(Habitat::Bluffs), meadow / 0.5)
                .blend(air(Habitat::Prairie), (meadow - 0.5) / 0.5)
        }
        "MnBoundarySafari" => {
            let p = Preserve::at(point);
            let west = air(Habitat::Pine)
                .blend(air(Habitat::Thicket), p.thicket)
                .blend(air(Habitat::Fen), p.marsh);
            let east = air(Habitat::Granite).blend(air(Habitat::Lakes), p.quiet);
            lake_air(
                west.blend(east, p.east),
                point,
                &[
                    [28., 44., 23., 22.],
                    [90., 53., 33., 51.],
                    [140., 87., 54., 24.],
                    [211., 101., 49., 28.],
                    [119., 155., 92., 44.],
                    [48., 188., 29., 21.],
                    [160., 195., 40., 32.],
                ],
            )
        }
        _ => air(Habitat::at(map, local.to_array())),
    };
    let snow = minnesota::snow_at(ground, map, local.to_array());
    let winter = RegionalAtmosphere {
        light: LightPair::outside_ground(map, Some(true)),
        sun_tint: Color::srgb(0.91, 0.958, 1.),
        fog_start: summer.fog_start + 1.5,
        fog_end: summer.fog_end * 1.04,
        haze_scale: summer.haze_scale * 0.85,
    };
    summer.blend(winter, snow)
}
