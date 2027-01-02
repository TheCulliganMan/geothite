//! Ground pigments and masonry in the source map's own coordinate system.
//! A connected halo and a foreground map use the same palette at each point.

use super::ground_blend::GroundBlend;
use super::minnesota_mosaic::Inlay;
use super::{GridGeometry, GroundMaterial, SurfaceMeshData, city_paving, face_bounds};
use crate::minnesota::habitat::{self, Habitat, Preserve};
use crate::minnesota::{self, SnowLine};

type Color = [f32; 3];

#[path = "black_beach.rs"]
mod black_beach;

#[path = "canal_walk.rs"]
mod canal_walk;

#[path = "minnesota_verge.rs"]
mod verge;

#[path = "street_foundation.rs"]
mod street_foundation;
pub(in crate::mesh) use street_foundation::Foundation;

#[derive(Clone, Copy)]
enum Paving {
    Gravel,
    Brick,
    Limestone,
    Granite,
    Quay,
    Canal,
}

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub(super) inlay: Option<Inlay>,
    pub(super) regional: bool,
    origin: [f32; 2],
    habitat: Option<Habitat>,
    landscape: Landscape,
    paving: Paving,
    snow: SnowLine,
    live_snow: bool,
    south: Option<SouthStreet>,
    iron_trail: Option<IronTrail>,
    silver_bay: bool,
}

/// These two connected Iron Descent source chunks use wheat-colored
/// gravel paths in the native art, unlike the previous R09 mine road.
/// Retain the mine biome's actual lawn, water, blades and mineral work.
#[derive(Clone, Copy)]
enum IronTrail {
    West,
    East,
}
impl IronTrail {
    fn for_map(map: &str) -> Option<Self> {
        match map {
            "MnR10C00R00" => Some(Self::West),
            "MnR10C01R00" => Some(Self::East),
            _ => None,
        }
    }
    fn path(self, [x, _]: [f32; 2]) -> Color {
        // Actual connected chart: 32+16 metatiles, offset 0 at internal
        // seam, Grand Rapids to west and Duluth to east. Only the original
        // traveled Path material changes. Fade into the neighboring path
        // swatches at the outer joins instead of a new hard stripe.
        let x = x + match self {
            Self::West => 0.,
            Self::East => 128.,
        };
        let smooth = |v: f32| {
            let v = v.clamp(0., 1.);
            v * v * (3. - 2. * v)
        };
        let gravel = [0.715, 0.575, 0.355];
        if x <= 0. {
            return [0.519, 0.339, 0.233];
        }
        if x >= 192. {
            return [0.442, 0.481, 0.509];
        }
        if x < 12. {
            return mix([0.519, 0.339, 0.233], gravel, smooth(x / 12.));
        }
        if x > 180. {
            return mix([0.442, 0.481, 0.509], gravel, smooth((192. - x) / 12.));
        }
        gravel
    }
}

/// Public courtyards match the new 2D areas and stay clipped to genuine
/// level Path/Paver faces. The map-local 32px block addresses remain stable
/// traversing a neighboring camera halo; no painted prop alters collision.
#[derive(Clone, Copy)]
enum SouthStreet {
    Winona,
    Rochester,
    Mankato,
    Minneapolis,
    Moorhead,
    StPaul,
    StCloud,
    Fair,
}
impl SouthStreet {
    fn for_map(map: &str) -> Option<Self> {
        Some(match map {
            "MnWinona" => Self::Winona,
            "MnRochester" => Self::Rochester,
            "MnMankato" => Self::Mankato,
            "MnMinneapolis" => Self::Minneapolis,
            "MnMoorhead" => Self::Moorhead,
            "MnStPaul" => Self::StPaul,
            "MnStCloud" => Self::StCloud,
            "MnStateFairgrounds" => Self::Fair,
            _ => return None,
        })
    }
    fn stone(self, [x, z]: [i32; 2]) -> Option<(Color, bool)> {
        let [bx, bz] = [x.div_euclid(4), z.div_euclid(4)];
        Some(match self {
            Self::Winona if matches!((bx, bz), (10..=12, 4..=10)) => ([0.59, 0.35, 0.18], true),
            Self::Rochester if matches!((bx, bz), (15..=18, 3..=5)) => ([0.66, 0.70, 0.69], false),
            Self::Mankato if matches!((bx, bz), (18..=20, 3..=5)) => ([0.65, 0.48, 0.28], false),
            Self::StCloud if matches!((bx, bz), (15..=18, 3..=5) | (17..=20, 12..=14)) => {
                ([0.47, 0.43, 0.45], false)
            }
            Self::Minneapolis if matches!((bx, bz), (2..=13, 23..=26) | (4..=9, 27..=28)) => {
                ([0.46, 0.59, 0.60], false)
            }
            Self::Moorhead if matches!((bx,bz),(6..=13,16..=17)|(13,11..=15)) => ([0.60,0.53,0.37],false),
            Self::Moorhead if matches!((bx,bz),(6..=15,1..=10)|(5,6)) => ([0.61,0.36,0.21],true),
            Self::StPaul if matches!((bx, bz), (32..=37, 20..=21) | (33..=36, 22)) => {
                ([0.71, 0.53, 0.37], false)
            }
            Self::Fair if matches!((bx, bz), (24, 17..=19) | (24, 30..=31) | (23, 32)) => {
                ([0.67, 0.31, 0.20], true)
            }
            _ => return None,
        })
    }
}

#[derive(Clone, Copy)]
enum Landscape {
    Town(Swatches),
    Country(Swatches),
    PrairieForest,
    BoundaryWaters,
    Preserve,
}

/// Ground swatches are linear colors. Tips are multipliers of the native
/// blade's green channel so that each leaf keeps its own folds and shade.
#[derive(Clone, Copy)]
struct Swatches {
    lawn: Color,
    path: Color,
    water: Color,
    tips: Color,
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

impl Swatches {
    // Long patches run across several metatiles. The second, shorter
    // wavelength is the same grain already sampled by the ground mesher.
    fn patch([x, z]: [f32; 2], broad: f32) -> f32 {
        let swath = super::meadow_noise(x * 0.066 + z * 0.035, z * 0.144 - x * 0.028);
        (0.32 + swath * 1.68 + broad * 0.88).clamp(0., 1.)
    }

    fn blend(self, other: Self, t: f32) -> Self {
        if t <= 0. {
            return self;
        }
        if t >= 1. {
            return other;
        }
        let t = t * t * (3. - 2. * t);
        Self {
            lawn: mix(self.lawn, other.lawn, t),
            path: mix(self.path, other.path, t),
            water: mix(self.water, other.water, t),
            tips: mix(self.tips, other.tips, t),
        }
    }
}

const RIVER: Color = [0.078, 0.32, 0.31];
const SUPERIOR: Color = [0.046, 0.235, 0.414];
const LAKE: Color = [0.047, 0.341, 0.388];
const MARSH: Color = [0.092, 0.291, 0.235];
const BLUFF: Color = [0.265, 0.427, 0.115];
const PINE: Color = [0.148, 0.315, 0.129];
const SHORE: Color = [0.17, 0.38, 0.18];
const SEDGE: Color = [1.24, 1.18, 0.32];
const FERN: Color = [0.62, 1.18, 0.33];
const HEATH: Color = [0.93, 0.83, 0.52];
const BLUEGRASS: Color = [0.49, 1.09, 0.74];
const OATS: Color = [1.37, 1.15, 0.36];

const PRAIRIE: Swatches = Swatches {
    lawn: [0.418, 0.399, 0.116],
    path: [0.698, 0.492, 0.309],
    water: RIVER,
    tips: OATS,
};
// Route19's native 2D map is a green oak opening transitioning from the
// pine margin to warm meadow, not the wheat-coloured southern farm belt.
// Only this exact connected landscape receives different turf pigments;
// the original portage-to-prairie path and water endpoints remain intact.
const ROUTE19_MEADOW: Swatches = Swatches {
    lawn: [0.27, 0.49, 0.127],
    tips: [0.83, 1.19, 0.36],
    ..PRAIRIE
};
const PORTAGE: Swatches = Swatches {
    lawn: [0.109, 0.312, 0.167],
    path: [0.587, 0.411, 0.251],
    water: [0.035, 0.256, 0.319],
    tips: FERN,
};
const GRANITE: Swatches = Swatches {
    lawn: [0.176, 0.347, 0.234],
    path: [0.509, 0.534, 0.532],
    water: [0.066, 0.268, 0.422],
    tips: HEATH,
};
const REEDS: Swatches = Swatches {
    lawn: [0.277, 0.383, 0.099],
    path: [0.628, 0.433, 0.223],
    water: MARSH,
    tips: SEDGE,
};
const QUIET_WATER: Swatches = Swatches {
    lawn: [0.154, 0.412, 0.232],
    path: [0.706, 0.556, 0.378],
    water: [0.047, 0.369, 0.368],
    tips: BLUEGRASS,
};

impl Landscape {
    fn route(region: &str) -> Self {
        let (lawn, path, water, tips) = match region {
            "MnR01" | "MnTallTaleTrail" => {
                (BLUFF, [0.706, 0.565, 0.354], RIVER, [1.06, 1.17, 0.21])
            }
            "MnR02" | "MnFieldMargin" => return Self::Country(PRAIRIE),
            "MnR03" | "MnMississippiWinonaMouth" | "MnMississippiConfluence" => {
                ([0.203, 0.406, 0.157], [0.652, 0.48, 0.282], RIVER, SEDGE)
            }
            "MnR04" => (BLUFF, [0.665, 0.586, 0.455], RIVER, FERN),
            "MnR05" => (
                [0.182, 0.339, 0.131],
                [0.719, 0.503, 0.344],
                RIVER,
                mix(FERN, HEATH, 0.42),
            ),
            "MnMississippiLowerWoods" | "MnMississippiUpstreamWoods" | "MnWillowInlet" => (
                [0.127, 0.357, 0.165],
                [0.545, 0.414, 0.232],
                RIVER,
                BLUEGRASS,
            ),
            "MnR06" | "MnBemidjiNorthwoods" => (PINE, [0.602, 0.427, 0.213], LAKE, FERN),
            "MnR07" => ([0.254, 0.419, 0.124], [0.736, 0.616, 0.392], LAKE, SEDGE),
            "MnR08" => ([0.169, 0.387, 0.155], [0.686, 0.579, 0.338], LAKE, FERN),
            "MnR09" | "MnR10" => (
                PINE,
                [0.576, 0.275, 0.151],
                [0.067, 0.285, 0.331],
                [1.38, 0.811, 0.362],
            ),
            "MnR11" | "MnDevilsKettle" | "MnMaraisCedarApproach" | "MnElyShorePass" => {
                (SHORE, [0.566, 0.456, 0.348], SUPERIOR, BLUEGRASS)
            }
            "MnR12" => return Self::Country(GRANITE),
            "MnR13" => (
                [0.141, 0.339, 0.219],
                [0.428, 0.389, 0.484],
                [0.068, 0.221, 0.352],
                BLUEGRASS,
            ),
            "MnR14" | "MnLakeItasca" => ([0.171, 0.391, 0.16], [0.574, 0.443, 0.201], MARSH, SEDGE),
            "MnR15" | "MnDetroitLakesApproach" => {
                ([0.242, 0.416, 0.163], [0.677, 0.518, 0.329], LAKE, FERN)
            }
            "MnR16" | "MnFormerShores" => {
                ([0.505, 0.471, 0.109], [0.766, 0.545, 0.325], RIVER, OATS)
            }
            "MnR17" => (
                [0.118, 0.344, 0.184],
                [0.469, 0.373, 0.237],
                [0.045, 0.296, 0.284],
                FERN,
            ),
            "MnR18" | "MnMilleLacs" => (
                [0.227, 0.411, 0.195],
                [0.764, 0.621, 0.417],
                LAKE,
                BLUEGRASS,
            ),
            "MnR19" => return Self::PrairieForest,
            "MnR20" | "MnRainyRiverIcefields" => (
                [0.194, 0.354, 0.138],
                [0.617, 0.458, 0.24],
                [0.047, 0.329, 0.394],
                SEDGE,
            ),
            "MnBoundarySafari" => return Self::Preserve,
            "MnLayeredFen" | "MnRootHollow" => return Self::Country(REEDS),
            "MnBlueClayHollow" => (PINE, [0.321, 0.29, 0.232], LAKE, BLUEGRASS),
            "MnCedarHollow" => (PINE, [0.467, 0.297, 0.156], RIVER, HEATH),
            "MnStaplesRailJunction" => (PINE, [0.57, 0.443, 0.351], RIVER, HEATH),
            _ => return Self::Country(PORTAGE),
        };
        Self::Country(Swatches {
            lawn,
            path,
            water,
            tips,
        })
    }

    fn sample(self, [x, z]: [f32; 2]) -> Swatches {
        match self {
            Self::Town(habitat) | Self::Country(habitat) => habitat,
            Self::PrairieForest => PORTAGE.blend(ROUTE19_MEADOW, habitat::prairie_weight([x, z])),
            Self::BoundaryWaters => {
                let [rock, marsh] = habitat::boundary_waters([x, z]);
                let duff = Swatches {
                    lawn: [0.113, 0.252, 0.102],
                    path: [0.471, 0.322, 0.182],
                    water: [0.027, 0.192, 0.223],
                    tips: [0.67, 0.88, 0.37],
                };
                let ridge = Swatches {
                    lawn: [0.168, 0.296, 0.151],
                    path: [0.475, 0.409, 0.354],
                    tips: HEATH,
                    ..duff
                };
                duff.blend(ridge, rock).blend(REEDS, marsh * 0.74)
            }
            Self::Preserve => {
                let area = Preserve::at([x, z]);
                let pines = PORTAGE.blend(
                    Swatches {
                        lawn: [0.084, 0.224, 0.121],
                        tips: [0.391, 0.902, 0.433],
                        ..PORTAGE
                    },
                    area.thicket,
                );
                let west = pines.blend(REEDS, area.marsh);
                let east = GRANITE.blend(QUIET_WATER, area.quiet);
                west.blend(east, area.east)
            }
        }
    }
}

impl Palette {
    /// Continue the paint grain and plant colonies through route connections.
    /// Snow boundaries still use the owning map's local climate coordinates.
    pub(super) fn coordinates(self, [x, z]: [f32; 2]) -> [f32; 2] {
        [x + self.origin[0], z + self.origin[1]]
    }

    pub(super) fn trail(self, local: [f32; 2]) -> Option<Habitat> {
        match self.landscape {
            Landscape::PrairieForest => Some(Habitat::oak_openings(self.coordinates(local))),
            Landscape::Preserve => Some(Habitat::preserve(self.coordinates(local))),
            Landscape::BoundaryWaters => Some(Habitat::at("MnBoundaryWaters", local)),
            Landscape::Town(_) | Landscape::Country(_) => self.habitat,
        }
    }

    pub(super) fn snow_cover(self, point: [f32; 2]) -> f32 {
        self.snow.cover(point)
    }

    pub(super) fn gravel(self) -> bool {
        matches!(self.paving, Paving::Gravel)
    }

    pub(super) fn for_map(map: &str) -> Option<Self> { Self::for_ground(map, None) }
    pub(super) fn for_ground(map: &str, ground: Option<bool>) -> Option<Self> {
        use Paving::{Brick, Canal, Granite, Gravel, Limestone, Quay};
        let route = minnesota::route(map);
        let (landscape, paving) = if route {
            let region = minnesota::chunk(map).unwrap_or(map);
            let paving = match region {
                "MnR04" => Limestone,
                "MnStaplesRailJunction" => Brick,
                _ => Gravel,
            };
            (Landscape::route(region), paving)
        } else if map == "MnBoundaryWaters" {
            (Landscape::BoundaryWaters, Gravel)
        } else {
            let (lawn, path, water, paving) = match map {
                "NewBarkTown" => (
                    [0.24, 0.37, 0.105],
                    [0.50, 0.54, 0.46],
                    [0.095, 0.30, 0.32],
                    Gravel,
                ),
                "MnWinona" => (BLUFF, [0.712, 0.538, 0.339], RIVER, Brick),
                "MnRochester" => ([0.225, 0.43, 0.21], [0.68, 0.63, 0.54], RIVER, Limestone),
                "MnMinneapolis" => ([0.173, 0.354, 0.153], [0.54, 0.357, 0.248], RIVER, Brick),
                "MnStPaul" => ([0.237, 0.38, 0.126], [0.76, 0.663, 0.497], RIVER, Limestone),
                "MnStCloud" => (PINE, [0.565, 0.452, 0.446], RIVER, Granite),
                "MnMankato" => ([0.36, 0.436, 0.10], [0.712, 0.493, 0.247], RIVER, Gravel),
                "MnMoorhead" => ([0.345, 0.391, 0.088], [0.624, 0.39, 0.247], RIVER, Brick),
                "MnDuluth" => (SHORE, [0.442, 0.481, 0.509], SUPERIOR, Canal),
                "MnGrandMarais" => (SHORE, [0.677, 0.521, 0.405], SUPERIOR, Quay),
                "MnBrainerd" => ([0.246, 0.416, 0.131], [0.735, 0.604, 0.352], LAKE, Gravel),
                "MnDetroitLakes" => (
                    [0.284, 0.413, 0.122],
                    [0.717, 0.582, 0.345],
                    LAKE,
                    Limestone,
                ),
                "MnStateFairgrounds" => {
                    ([0.329, 0.475, 0.123], [0.768, 0.542, 0.258], RIVER, Gravel)
                }
                "MnBemidji" | "MnGrandRapids" => (PINE, [0.519, 0.339, 0.233], LAKE, Brick),
                "MnInternationalFalls" | "MnEly" | "MnSoudan" => {
                    (PINE, [0.475, 0.532, 0.583], LAKE, Granite)
                }
                "MnLeechLake" => ([0.233, 0.423, 0.157], [0.736, 0.616, 0.392], LAKE, Gravel),
                _ => return None,
            };
            (
                Landscape::Town(Swatches {
                    lawn,
                    path,
                    water,
                    tips: FERN,
                }),
                paving,
            )
        };
        Some(Self {
            inlay: Inlay::for_map(map),
            regional: minnesota::outdoors(map),
            origin: habitat::origin(map),
            habitat: route.then(|| Habitat::at(map, [0.; 2])),
            landscape,
            paving,
            live_snow: ground.is_some(),
            snow: SnowLine::for_ground(ground, map),
            south: SouthStreet::for_map(map),
            iron_trail: IronTrail::for_map(map),
            silver_bay: map == "MnR11C00R01",
        })
    }

    pub(super) fn beach(self, local: [f32; 2]) -> Option<black_beach::Gravel> {
        if self.silver_bay { black_beach::Gravel::at(local) } else { None }
    }

    /// Only Northstar's authored outdoor turf opts into physical lawn blades.
    /// These are decoration, not wild-grass encounter tiles. The same source
    /// climate as the ground pigment governs their seasonal appearance.
    pub(super) fn regional_turf(self, point: [f32; 2]) -> Option<(bool, f32)> {
        self.regional
            .then(|| (matches!(self.landscape, Landscape::Town(_)), self.snow.cover(point)))
    }

    pub(super) fn pigment(self, material: GroundMaterial, local: [f32; 2], broad: f32) -> Color {
        let snow = self.snow.cover(local);
        let point = self.coordinates(local);
        let habitat = self.landscape.sample(point);
        let base = match material {
            GroundMaterial::Lawn if !matches!(self.landscape, Landscape::Town(_)) => {
                let patch = Swatches::patch(point, broad);
                let undergrowth = habitat.tips.map(|gain| gain * 0.416);
                mix(habitat.lawn, undergrowth, patch * 0.52)
            }
            GroundMaterial::Lawn => habitat.lawn,
            GroundMaterial::Water => habitat.water,
            // Both treatments use local coordinates. IronTrail adds the
            // map offset itself when it approaches the Duluth seam.
            GroundMaterial::Path => {
                if let Some(beach) = self.beach(local) {
                    beach.pigment(habitat.path, broad)
                } else {
                    self.iron_trail.map_or(habitat.path, |trail| trail.path(local))
                }
            }
            _ => habitat.path,
        };
        if snow == 0. {
            return base;
        }
        // Snow lies deep on turf and thin on traveled ground. Let iron
        // gravel, granite and pine duff keep their own color under the ruts.
        let winter = match material {
            GroundMaterial::Lawn => mix(
                mix([0.657, 0.767, 0.892], [0.879, 0.915, 0.932], broad + 0.5),
                base,
                0.093,
            ),
            GroundMaterial::Water => mix(base, [0.083, 0.289, 0.368], 0.36),
            _ if self.live_snow => mix(base, [0.78, 0.83, 0.88], 0.82 - broad * 0.11),
            _ => mix(base, [0.343, 0.466, 0.588], 0.55 - broad * 0.22),
        };
        // Let the last drifts recede unevenly inside a thaw line. The
        // endpoints remain exact where a connected green or snowy map begins.
        let t = snow + broad * snow * (1. - snow);
        mix(base, winter, t)
    }

    pub(super) fn street_frost(self, at: [f32;2]) -> f32 {
        if self.live_snow { self.snow.cover(at) * 0.78 } else { 0. }
    }
    /// Lay the city's disjoint coursed stones on verified level streets.
    /// Keep beaches, partial bank caps, doors and height transitions intact.
    pub(super) fn pave(
        self,
        mesh: &mut SurfaceMeshData,
        positions: [[f32; 3]; 4],
        g: &GridGeometry,
        origin: [i32; 2],
        material: GroundMaterial,
        blend: &GroundBlend,
    ) -> bool {
        self.course(mesh, positions, g, origin, material, Some(blend))
    }

    fn course(
        self,
        mesh: &mut SurfaceMeshData,
        positions: [[f32; 3]; 4],
        g: &GridGeometry,
        origin: [i32; 2],
        material: GroundMaterial,
        blend: Option<&GroundBlend>,
    ) -> bool {
        let bounds = face_bounds(&positions);
        let local = [
            ((bounds[0] - g.origin_x) / g.tile_width).round() as i32 + origin[0],
            ((bounds[2] - g.origin_z) / g.tile_height).round() as i32 + origin[1],
        ];
        let district = match self.paving {
            Paving::Canal => canal_walk::stone(local),
            _ => self.south.and_then(|street| street.stone(local)),
        };
        if (matches!(self.paving, Paving::Gravel) && district.is_none())
            || !matches!(material, GroundMaterial::Path | GroundMaterial::Pavers)
            || positions.iter().any(|p| p[1].abs() > 0.001)
        {
            return false;
        }
        let (Landscape::Town(habitat) | Landscape::Country(habitat)) = self.landscape else {
            return false;
        };
        if matches!(self.paving, Paving::Canal)
            && canal_walk::deck(
                mesh,
                bounds,
                positions[0][1],
                local,
                self.street_frost([local[0] as f32 + 0.5, local[1] as f32 + 0.5]),
            )
        {
            return true;
        }
        let sides = blend.map_or([false; 4], |blend| blend.lawn_sides(bounds, g));
        let point = [(bounds[0]+bounds[1])*0.5/g.tile_width+origin[0] as f32-g.origin_x/g.tile_width, (bounds[2]+bounds[3])*0.5/g.tile_height+origin[1] as f32-g.origin_z/g.tile_height];
        let has_verge = sides.contains(&true);
        let clip = if has_verge {
            verge::append(
                mesh,
                positions[0][1],
                bounds,
                sides,
                local,
                if self.live_snow {self.pigment(GroundMaterial::Lawn,point,0.)}else{habitat.lawn},
                if self.live_snow {self.pigment(GroundMaterial::Path,point,0.)}else{habitat.path},
            )
        } else {
            bounds
        };
        let first = mesh.positions.len();
        let st_paul_brick = matches!(self.south,Some(SouthStreet::StPaul)) && material == GroundMaterial::Pavers;
        let brick = st_paul_brick || district.map_or(
            matches!(self.paving, Paving::Brick) && material == GroundMaterial::Pavers,
            |(_, fine)| fine,
        );
        let source = if brick {
            GroundMaterial::Pavers
        } else {
            GroundMaterial::Path
        };
        city_paving::stones(mesh, positions, g, origin, source, clip, false);
        let base = if brick {
            [0.57, 0.43, 0.35]
        } else {
            [0.72, 0.69, 0.60]
        };
        let road = match self.paving {
            Paving::Brick => [0.483, 0.231, 0.153],
            Paving::Limestone => [0.628, 0.511, 0.352],
            Paving::Quay | Paving::Canal => [0.32, 0.395, 0.413],
            _ => [0.419, 0.389, 0.40],
        };
        let tint = if st_paul_brick {
            [0.51, 0.255, 0.175]
        } else if let Some((stone, _)) = district {
            let snow = self
                .snow
                .cover([local[0] as f32 + 0.5, local[1] as f32 + 0.5]);
            if self.live_snow { stone } else { mix(stone, [0.61, 0.72, 0.81], snow * 0.72) }
        } else if material == GroundMaterial::Pavers {
            road
        } else {
            habitat.path
        };
        let frost = if self.live_snow {self.snow.cover(point)} else {0.};
        let unit = g.tile_width.min(g.tile_height);
        for (color, &p) in mesh.colors[first..].iter_mut().zip(&mesh.positions[first..]) {
            let weather = if has_verge {
                verge::patina(p, clip, sides, unit) * (1. - frost)
            } else {
                0.
            };
            for i in 0..3 {
                let stone = color[i] * tint[i] / base[i] * (1. - weather * [0.22, 0.19, 0.29][i]);
                color[i] = stone * (1. - frost * 0.78) + [0.79, 0.86, 0.92][i] * frost * 0.78;
            }
        }
        // The 2D grain yard carries the flat scale/handling markings on
        // genuine FLOOR. Their inset rulings use exactly the same native
        // local metre-scale positions and do not change the walking plane.
        if blend.is_some() && matches!(self.south,Some(SouthStreet::Moorhead)) && material==GroundMaterial::Pavers
            && !self.live_snow {
            let [x,z]=local; let [bx,bz]=[x.div_euclid(4),z.div_euclid(4)];
            let [w,e,n,s]=bounds;
            let mut strip=|mut b:[f32;4],ink:[f32;4]|{
                b[0]=b[0].max(w);b[1]=b[1].min(e);b[2]=b[2].max(n);b[3]=b[3].min(s);
                if b[1]>b[0] && b[3]>b[2] {
                    super::super::append_solid_quad(mesh,[[b[0],0.018,b[2]],[b[0],0.018,b[3]],[b[1],0.018,b[3]],[b[1],0.018,b[2]]],[0.,1.,0.],ink);
                }
            };
            if bz==17 && matches!(bx,7|8|11|12) {
                for offset in [10.,21.] { let band=n+(offset-(z.rem_euclid(4)*8) as f32)*(g.tile_height/8.); strip([w,e,band,band+g.tile_height*0.10],[0.33,0.29,0.20,1.]); }
            }
            if bz==16 && matches!(bx,8|10) && x.rem_euclid(4)==0 {
                for k in [0.,12.,24.] {let band=n+(k-(z.rem_euclid(4)*8) as f32)*(g.tile_height/8.);strip([w+g.tile_width*0.25,w+g.tile_width*0.5,band,band+g.tile_height*0.75],[0.81,0.69,0.40,1.]);}
            }
        }
        true
    }
}

// The source grass silhouette and its sway coordinates stay intact. Retain
// the original shade on each blade and frost the exposed tips first.
pub(in crate::mesh) fn blades(
    mesh: &mut SurfaceMeshData,
    first: usize,
    map: &str,
    cell: [i32; 2],
    unit: f32,
) {
    blades_ground(mesh,first,map,cell,unit,None);
}
pub(in crate::mesh) fn blades_ground(mesh: &mut SurfaceMeshData, first: usize, map: &str, cell: [i32; 2], unit: f32, ground: Option<bool>) {
    let Some(palette) = Palette::for_ground(map, ground) else {
        return;
    };
    let point = cell.map(|v| v as f32 + 0.5);
    let snow = palette.snow.cover(point);
    if matches!(palette.landscape, Landscape::Town(_)) && snow == 0. {
        return;
    }
    let point = palette.coordinates(point);
    let broad = super::meadow_noise(point[0] / 5., point[1] / 5.);
    let habitat = palette.landscape.sample(point);
    let patch = Swatches::patch(point, broad);
    // Warm seed heads grow from a cooler stem. Keep the heath, oat and
    // iron-range tips distinct while letting the green show at eye level.
    let root = mix([0.32, 0.78, 0.305], habitat.tips, 0.18);
    let middle = mix([0.368, 1.114, 0.385], habitat.tips, 0.46);
    let tip = habitat.tips.map(|c| c * (0.911 + 0.204 * patch));
    let frost = mix([0.522, 0.684, 0.792], [0.748, 0.863, 0.937], patch);
    let height = crate::grass_blades::PatchKind::NativeMeadow.overworld_height(unit, map);
    let scale = 1. / (height * 0.94);
    for (color, uv) in mesh.colors[first..].iter_mut().zip(&mesh.uvs[first..]) {
        let t = (uv[1] * scale).clamp(0., 1.);
        // Preserve the blade's own pigment through the regional tint. A
        // younger leaf carries more blue in its shade than an old straw tip.
        let warmth = (color[0] / color[1].max(0.01) - 0.39 - t * 0.265).clamp(-0.32, 0.32);
        let green = mix(root, middle, t * (2. - t));
        let mut leaf = mix(green, tip, t * t).map(|c| c * color[1]);
        leaf[0] *= 1. + warmth * 0.77;
        leaf[2] *= 1. - warmth * 0.60;
        let coat = snow * (0.27 + t * 0.61);
        color[..3].copy_from_slice(&mix(leaf, frost, coat));
    }
}

#[cfg(test)]
mod tests {
    use super::{GridGeometry, GroundMaterial, Palette, SouthStreet, SurfaceMeshData, PORTAGE, PRAIRIE, blades, habitat};
    use crate::grass_blades;

    #[test]
    fn native_iron_descent_path_is_pale_gravel_without_repainting_mine_or_lawn() {
        use GroundMaterial::{Lawn, Path, Water};
        let west = "MnR10C00R00";
        let east = "MnR10C01R00";
        let r09 = "MnR09C00R00";
        // Exact hosted mine approach: $01/$06 FLOOR on both native map
        // edges, western x31 and eastern x0 at metatile rows 12 and 13.
        // The native west/east chart is 128+64 visual cells. Ordinary
        // grass and water must remain independent of the path override.
        let path = crate::mesh::tests::source_with_tile(0x01, 0, 0, 0x06);
        let lawn = crate::mesh::tests::source_with_tile(0x02, 0, 0, 0x05);
        assert_eq!(crate::mesh::new_bark::ground_material(&path), Some(Path));
        assert_eq!(crate::mesh::new_bark::ground_material(&lawn), Some(Lawn));
        let get = |map, snow| Palette::for_ground(map, Some(snow)).unwrap();
        for snow in [false, true] {
            let p = get(west, snow);
            let q = get(east, snow);
            let mine = get(r09, snow);
            for broad in [-0.5, 0., 0.5] {
                for z in [0., 18., 52., 80.] {
                    assert_eq!(
                        p.pigment(Path, [128., z], broad),
                        q.pigment(Path, [0., z], broad)
                    );
                }
                // The new connected grain uses one absolute chart across
                // the seam, while IronTrail's path keeps its local inputs.
                assert_eq!(p.coordinates([128., 52.]), q.coordinates([0., 52.]));
                let g = GridGeometry {width:1,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
                assert_eq!(crate::mesh::new_bark::regional_path_vertex(west, Some(snow), [128.,52.], &g),
                    crate::mesh::new_bark::regional_path_vertex(east, Some(snow), [0.,52.], &g));
                for kind in [Lawn, Water] {
                    let mut without = q; without.iron_trail = None;
                    assert_eq!(q.pigment(kind,[36.,40.],broad),without.pigment(kind,[36.,40.],broad));
                    assert_eq!(
                        p.pigment(kind, [72., 40.], broad),
                        mine.pigment(kind, [72., 40.], broad)
                    );
                    assert_eq!(
                        q.pigment(kind, [36., 40.], broad),
                        mine.pigment(kind, q.coordinates([36., 40.]), broad)
                    );
                }
            }
        }
        let p = get(west, false);
        let q = get(east, false);
        let mine = get(r09, false);
        assert_eq!(mine.pigment(Path, [50., 40.], 0.), [0.576, 0.275, 0.151]);
        assert_eq!(
            p.pigment(Path, [0., 40.], 0.),
            get("MnGrandRapids", false).pigment(Path, [0., 40.], 0.)
        );
        assert_eq!(
            q.pigment(Path, [64., 40.], 0.),
            get("MnDuluth", false).pigment(Path, [0., 40.], 0.)
        );
        let dry = p.pigment(Path, [50., 40.], 0.);
        let snow = get(west, true).pigment(Path, [50., 40.], 0.);
        assert!(dry[1] > 0.50 && dry[2] > 0.30 && dry[0] > dry[1]);
        assert!(snow[2] > dry[2] + 0.30 && snow[1] > dry[1]);
    }

    #[test]
    fn moorhead_grain_yard_distinguishes_handling_concrete_from_brick_route() {
        assert_eq!(SouthStreet::Moorhead.stone([24,64]),Some(([0.60,0.53,0.37],false)));
        assert_eq!(SouthStreet::Moorhead.stone([20,24]),Some(([0.61,0.36,0.21],true)));
        assert!(SouthStreet::Moorhead.stone([8,64]).is_none());
    }
    #[test]
    fn preserve_habitats_follow_the_portages_across_native_chunks() {
        use GroundMaterial::{Lawn, Path, Water};
        let swatches = |map: &str, point| {
            let palette = Palette::for_map(map).expect("preserve exterior");
            [Lawn, Path, Water].map(|kind| palette.pigment(kind, point, 0.))
        };
        let west = "MnBoundarySafariC00R01";
        let east = "MnBoundarySafariC01R01";
        let portage = swatches("MnBoundarySafariC00R00", [42., 62.]);
        let thicket = swatches("MnBoundarySafariC00R00", [18., 68.]);
        let marsh = swatches("MnBoundarySafariC00R02", [32., 12.]);
        let granite = swatches("MnBoundarySafariC01R00", [22., 32.]);
        let quiet = swatches("MnBoundarySafariC01R02", [36., 8.]);
        assert!(thicket[0][1] < portage[0][1]);
        assert_eq!(thicket[2], portage[2]);
        assert!(marsh[2][1] > marsh[2][2] && granite[2][2] > granite[2][1]);
        for (map, north, south, split) in [(west, portage, marsh, 48.), (east, granite, quiet, 16.)]
        {
            assert_eq!(swatches(map, [48., 0.])[2], north[2]);
            assert_eq!(swatches(map, [48., 96.])[2], south[2]);
            let middle = swatches(map, [48., split])[2];
            for i in 0..3 {
                assert!(
                    (middle[i] - (north[2][i] + south[2][i]) * 0.5).abs() < 1e-6,
                    "{map}"
                );
            }
        }
        for z in [0., 8., 16., 48., 96.] {
            assert_eq!(swatches(west, [128., z]), swatches(east, [0., z]));
        }
    }

    #[test]
    fn prairie_forest_link_opens_toward_the_southern_meadow() {
        let north = Palette::for_map("MnR19C00R00").expect("oak opening");
        let south = Palette::for_map("MnR19C00R01").expect("prairie");
        let terrain = |palette: Palette, point| palette.pigment(GroundMaterial::Lawn, point, 0.);
        let pine = terrain(north, [116., 24.]);
        let oak = terrain(north, [68., 52.]);
        let prairie = terrain(south, [48., 6.]);
        assert!(pine[0] < oak[0] && oak[0] < prairie[0]);
        assert!(pine[1] > pine[0] && oak[1] > oak[0] && prairie[1] > prairie[0]);
        for x in [0., 46., 96., 122.] {
            assert_eq!(terrain(north, [x, 96.]), terrain(south, [x, 0.]));
        }
    }

    #[test]
    fn native_route19_meadow_is_green_and_only_the_turf_livery_changes() {
        let north = Palette::for_ground("MnR19C00R00", Some(false)).unwrap();
        let south = Palette::for_ground("MnR19C00R01", Some(false)).unwrap();
        for [x,z] in [[64.,58.],[66.,58.],[48.,42.],[88.,70.],[112.,24.]] {
            let at=[x,z];let w=habitat::prairie_weight(at);
            let old=PORTAGE.blend(PRAIRIE,w);
            let new=north.landscape.sample(at);
            assert_eq!(old.path,new.path);assert_eq!(old.water,new.water);
            for broad in [-0.5,0.,0.5] {
                let c=north.pigment(GroundMaterial::Lawn,at,broad);
                assert!(c[1]>c[0]&&c[1]>c[2]);
            }
        }
        assert_eq!(PRAIRIE.lawn,[0.608,0.465,0.093]);
        for x in [0.,34.,64.,96.,127.] {
            for broad in [-0.5,0.,0.5] {
                assert_eq!(north.pigment(GroundMaterial::Lawn,[x,96.],broad),south.pigment(GroundMaterial::Lawn,[x,0.],broad));
            }
        }
        let snow=Palette::for_ground("MnR19C00R00",Some(true)).unwrap().pigment(GroundMaterial::Lawn,[64.,58.],0.);
        assert!(snow[2]>snow[0]&&snow[1]>snow[0]);
    }

    #[test]
    fn winter_preserves_material_contrast_and_local_trail_colors() {
        use GroundMaterial::{Lawn, Path, Water};
        let mut tracks = Vec::new();
        for map in [
            "MnR09C00R00",
            "MnR12C00R00",
            "MnR13C00R00",
            "MnR17C00R00",
            "MnR20C00R00",
        ] {
            let palette = Palette::for_map(map).expect("winter route");
            let [snow, track, lake] =
                [Lawn, Path, Water].map(|kind| palette.pigment(kind, [12., 6.], 0.));
            assert!(
                snow[1] > track[1] + 0.19 && track[0] > lake[0] + 0.20,
                "{map}"
            );
            assert!(!tracks.contains(&track), "{map} lost its trail material");
            tracks.push(track);
        }
    }

    #[test]
    fn live_ground_season_switches_everywhere_and_reaches_traveled_roads() {
        use GroundMaterial::{Lawn,Path,Pavers};
        for map in ["MnWinona","MnMankato","MnEly","MnBemidji","MnR12C00R00","MnR16C00R00"] {
            let summer=Palette::for_ground(map,Some(false)).unwrap();
            let winter=Palette::for_ground(map,Some(true)).unwrap();
            for material in [Lawn,Path,Pavers] {
                let dry=summer.pigment(material,[12.,6.],0.);
                let snow=winter.pigment(material,[12.,6.],0.);
                assert!(snow[2]>dry[2]+0.12,"{map} {material:?} {dry:?} {snow:?}");
                assert!(snow[0]>0.53 && snow[1]>0.60,"{map}: roads/ground must carry actual snow");
            }
        }
    }
    #[test]
    fn regional_turf_uses_live_climate_and_distinguishes_mown_parks_from_country() {
        let point = [24., 12.];
        assert_eq!(
            Palette::for_ground("MnMinneapolis", Some(false)).unwrap().regional_turf(point),
            Some((true, 0.))
        );
        assert_eq!(
            Palette::for_ground("MnR16C00R00", Some(false)).unwrap().regional_turf(point),
            Some((false, 0.))
        );
        for map in ["MnMinneapolis", "MnR16C00R00"] {
            assert_eq!(Palette::for_ground(map, Some(true)).unwrap().regional_turf(point).unwrap().1, 1.);
        }
        assert!(Palette::for_map("NewBarkTown").unwrap().regional_turf(point).is_none());
    }

    #[test]
    fn regional_blades_share_the_native_silhouette_and_sway_coordinates() {
        let mut mesh = SurfaceMeshData::default();
        grass_blades::append(&mut mesh, [0., 8., 0., 8.], 0., 24., [21, 42], false);
        let shape = mesh.positions.clone();
        let animation = mesh.uvs.clone();
        let original = mesh.colors.clone();
        let mut colors = Vec::new();
        for map in [
            "MnR01C00R00",
            "MnFieldMargin",
            "MnLayeredFen",
            "MnR11C00R01",
            "MnR17C00R00",
        ] {
            mesh.colors.clone_from(&original);
            blades(&mut mesh, 0, map, [21, 42], 8.);
            assert_eq!(mesh.positions, shape, "{map}");
            assert_eq!(mesh.uvs, animation, "{map}");
            assert!(
                mesh.colors.iter().flatten().all(|c| (0.0..=1.).contains(c)),
                "{map}"
            );
            assert!(
                !colors.contains(&mesh.colors),
                "{map} lost its vegetation colors"
            );
            colors.push(mesh.colors.clone());
        }
        mesh.colors.clone_from(&original);
        blades(&mut mesh, 0, "Route29", [21, 42], 8.);
        assert_eq!(mesh.colors, original);
    }

    #[test]
    fn winona_verges_keep_all_sixteen_lawn_layouts_flush_and_complete() {
        let grid = GridGeometry {
            width: 3,
            height: 3,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -8.,
            origin_z: -8.,
        };
        let style = Palette::for_map("MnWinona").expect("station street");
        let positions = [[0., 0., 0.], [0., 0., 8.], [8., 0., 8.], [8., 0., 0.]];
        let path = GroundMaterial::Path;
        for mask in 0..16 {
            let mut materials = [Some(path); 9];
            let sides = [1, 2, 4, 8].map(|bit| mask & bit != 0);
            for (index, lawn) in [3, 5, 1, 7].into_iter().zip(sides) {
                if lawn {
                    materials[index] = Some(GroundMaterial::Lawn);
                }
            }
            let blend = super::GroundBlend::new(&materials, &grid);
            let bounds = [0., 8., 0., 8.];
            assert_eq!(blend.lawn_sides(bounds, &grid), sides);
            let mut mesh = SurfaceMeshData::default();
            assert!(style.pave(&mut mesh, positions, &grid, [24, 15], path, &blend));
            let mut area = 0.;
            for tri in mesh.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|i| mesh.positions[tri[i] as usize]);
                let cross = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
                assert!(cross > 0.);
                area += cross * 0.5;
            }
            assert!((area - 64.).abs() < 0.001);
            assert!(mesh.positions.iter().all(|p| p[1] == 0.));
            let mut heights = [1.; 9];
            heights[4] = 0.;
            let raised = super::GroundBlend::at_heights(&materials, &heights, &grid);
            assert_eq!(raised.lawn_sides(bounds, &grid), [false; 4]);
        }
    }

    #[test]
    fn city_streets_have_distinct_stone_and_preserve_the_walking_plane() {
        let grid = GridGeometry {
            width: 1,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let p = [[0., 0., 0.], [0., 0., 8.], [8., 0., 8.], [8., 0., 0.]];
        let mut colors = Vec::new();
        for name in [
            "MnDuluth",
            "MnStPaul",
            "MnMinneapolis",
            "MnWinona",
            "MnStCloud",
        ] {
            let mut mesh = SurfaceMeshData::default();
            let style = Palette::for_map(name).expect("city");
            let blend = super::GroundBlend::new(&[Some(GroundMaterial::Path)], &grid);
            assert!(style.pave(&mut mesh, p, &grid, [14, 31], GroundMaterial::Path, &blend));
            let mut area = 0.;
            for quad in mesh.positions.as_chunks::<4>().0 {
                area += (quad[2][0] - quad[0][0]) * (quad[2][2] - quad[0][2]);
                assert!(quad.iter().all(|v| v[1] == 0.));
            }
            assert!((area - 64.).abs() < 0.001);
            assert!(!colors.contains(&mesh.colors));
            colors.push(mesh.colors);
        }
        assert!(Palette::for_map("MnDuluthGym").is_none());
        assert!(Palette::for_map("Route29").is_none());
    }

    #[test]
    fn grass_preserves_root_and_tip_height_on_both_sides_of_the_snowline() {
        let mut mesh = SurfaceMeshData::default();
        let green = [0.13, 0.38, 0.08, 1.];
        mesh.colors = vec![green; 4];
        mesh.uvs = vec![[84000., 0.], [84000., 21.], [84000., 0.], [84000., 21.]];
        let before = mesh.uvs.clone();
        blades(&mut mesh, 2, "MnR08C00R01", [30, 72], 8.);
        assert_eq!(mesh.colors[..2], [green; 2]);
        let warm = mesh.colors[3];
        assert!(warm[1] > warm[2] * 2., "the thawed tips must stay green");
        mesh.colors.fill(green);
        blades(&mut mesh, 2, "MnR08C00R01", [30, 3], 8.);
        assert!(mesh.colors[3][2] > mesh.colors[2][2]);
        assert!(
            mesh.colors[3][2] > warm[2] + 0.45,
            "frost did not reach exposed tips"
        );
        blades(&mut mesh, 0, "MnR16C00R00", [21, 42], 8.);
        assert!(mesh.colors[1][0] > mesh.colors[1][1]);
        assert_eq!(mesh.uvs, before);
    }
}
