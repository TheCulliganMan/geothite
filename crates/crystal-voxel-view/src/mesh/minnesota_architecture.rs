//! Street-facing Minnesota buildings assembled from whole native courses.
//! The host can recover the original tile family one block at a time. A
//! repacked building can therefore have a Kanto roof, a Modern window row
//! and a Minnesota-only entrance. Keep their live painted atlas intact.

use bevy::prelude::{Vec2, Vec3};
use crystal_render_api::{VisualTile, VisualTileSource, VisualWorldFrame};

use super::{
    CellCoverageKind, GridGeometry, SurfaceMeshData, TerrainMeshData, minnesota_skyline,
    modeled_interiors, northstar,
};
use crate::city_lights;
use crate::profile::CellShape;

mod authored_civic;
mod cedar_plaza;
mod shore_gate;
pub(in crate::mesh) mod fair_wheel_motion;
mod cottages;
mod detroit_gate;
pub(super) mod depots;
mod elevation;
mod fronts;
mod homes;
mod marais;
mod north_bays;
mod regional_returns;
mod north_districts;
pub(super) fn reserve_landmarks(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) {
    north_districts::reserve_landmarks(frame, cells, g, reserved);
    rochester_clock::reserve(frame,cells,g,reserved);
    winona_homes::reserve(frame,cells,g,reserved);
    winona_sugarloaf::reserve(frame,cells,g,reserved);
    cedar_plaza::reserve(frame, cells, g, reserved);
    shore_gate::reserve(frame,cells,g,reserved);
    winona_mart::reserve(frame,cells,g,reserved);
    rochester_gym::reserve(frame,cells,g,reserved);
    rochester_clinic::reserve(frame,cells,g,reserved);
}
pub(super) fn append_landmarks(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    north_districts::append_landmarks(mesh, frame, cells, g, claimed);
    rochester_clock::append(mesh,frame,cells,g,claimed);
    winona_homes::append_landmarks(mesh,frame,cells,g,claimed);
    winona_sugarloaf::append(mesh,frame,cells,g,claimed);
    cedar_plaza::append(mesh, frame, cells, g, claimed);
    shore_gate::append(mesh,frame,cells,g,claimed);
    winona_mart::append(mesh,frame,cells,g,claimed);
    rochester_gym::append(mesh,frame,cells,g,claimed);
    rochester_clinic::append(mesh,frame,cells,g,claimed);
}
mod prairie_lab;
mod campus_hall;
mod mankato_canoe;
mod mankato_press;
mod mankato_bakery;
mod mankato_river_house;
mod mankato_weaver;
mod mankato_seed;
mod rochester_clock;
mod rochester_clerk;
mod rochester_patient;
mod mankato_vault_snow_art;
mod mankato_gym;
mod mankato_clinic;
mod moorhead_clinic;
mod leech_care;
mod mankato_mart;
mod city_greenhouse;
mod rooflines;
mod shopfronts;
pub(in crate::mesh) mod south_districts;
mod visitor_center;
mod fair_grandstand;
mod warehouse;
mod winona_clinic;
mod winona_homes;
mod winona_sugarloaf;
mod winona_mart;
mod rochester_gym;
mod rochester_clinic;
mod winona_clinic_roof_art;
use self::elevation::Elevation;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Block {
    Johto(u16),
    Modern(u16),
    Kanto(u16),
    Regional(u16),
}

impl Block {
    fn matches(self, owner: &str, source: &VisualTileSource) -> bool {
        let family = match self {
            Self::Johto(id) if source.metatile_id == id => "johto",
            Self::Modern(id) if source.metatile_id == id => "johto_modern",
            Self::Kanto(id) if source.metatile_id == id => "kanto",
            Self::Regional(id) if source.metatile_id == id => match owner {
                "MnMinneapolis" => "mn_minneapolis_city",
                "MnStateFairgrounds" => "mn_state_fair_native",
                "MnStPaul" => "kanto_glacier_rail",
                "MnMaraisCedarApproach" => "mn_mothlight_exterior",
                "MnBemidji" => "mn_winter_bemidji",
                _ => return false,
            },
            _ => return false,
        };
        source.tileset_id.as_ref() == family
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Style {
    Mill,
    Warehouse,
    Harbor,
    Civic,
    Timber,
    Fair,
    Lodge,
    Lighthouse,
    Gym,
    Clinic,
    Market,
}

#[derive(Clone, Copy)]
struct Drawing {
    roof: &'static [Block],
    windows: &'static [Block],
    front: &'static [Block],
    style: Style,
}

const fn shop(style: Style, roof: &'static [Block], front: &'static [Block]) -> Drawing {
    Drawing {
        roof,
        windows: &[],
        front,
        style,
    }
}

impl Drawing {
    const fn floors(self, windows: &'static [Block]) -> Self {
        Self { windows, ..self }
    }
}

// A single letter denotes the original tile family of each metatile. Kanto
// 0x0d and Modern 0x1f are different gutters even on the same city block.
use Block::{Johto as J, Kanto as K, Modern as M, Regional as R};
use Style::{Civic, Clinic, Fair, Gym, Harbor, Lighthouse, Lodge, Market, Mill, Timber, Warehouse};

const MINNEAPOLIS: &[Drawing] = &[
    shop(Timber, &[K(0x38), K(0x39)], &[K(0x3c), K(0x3d)]),
    shop(
        Mill,
        &[K(0x20), K(0x0d), K(0x0d), K(0x0d), K(0x21)],
        &[K(0x37), K(0x7d), K(0x3a), K(0x7d), K(0x7e)],
    )
    .floors(&[K(0x68), K(0x7f), K(0x7f), K(0x7f), K(0x69)]),
    shop(
        Mill,
        &[K(0x20), K(0x0d), K(0x0d), K(0x21)],
        &[K(0x37), K(0x7d), K(0x3a), K(0x7e)],
    )
    .floors(&[K(0x68), K(0x7f), K(0x7f), K(0x69)]),
    shop(
        Mill,
        &[K(0x20), K(0x0d), K(0x21)],
        &[K(0x37), K(0x3a), K(0x7e)],
    ),
    shop(
        Timber,
        &[K(0x20), K(0x0d), K(0x21)],
        &[K(0x37), R(0xb9), R(0x9e)],
    ),
    shop(Timber, &[K(0x20), K(0x21)], &[K(0x37), R(0x9e)]),
    shop(
        Harbor,
        &[K(0x20), K(0x0d), K(0x0d), K(0x21)],
        &[M(0x10), R(0xa3), R(0xa4), M(0x11)],
    )
    .floors(&[M(0x27), M(0x23), M(0x23), M(0x28)]),
    shop(
        Civic,
        &[M(0x18), M(0x1f), M(0x1f), M(0x19)],
        &[M(0x10), R(0xa3), R(0xa4), M(0x11)],
    )
    .floors(&[M(0x27), M(0x23), M(0x23), M(0x28)]),
    shop(
        Mill,
        &[M(0x18), M(0x1f), M(0x19)],
        &[M(0x10), R(0xa4), M(0x11)],
    ),
    shop(
        Gym,
        &[M(0x18), M(0x1f), M(0x19)],
        &[M(0x1c), M(0x1d), M(0x1e)],
    )
    .floors(&[M(0x27), M(0x23), M(0x28)]),
    shop(
        Civic,
        &[M(0x21), M(0x26), M(0x21)],
        &[R(0xa7), R(0xa4), R(0xa8)],
    )
    .floors(&[M(0x22), M(0x25), M(0x22)]),
    shop(
        Timber,
        &[J(0x2c), J(0x2a), J(0x2d)],
        &[J(0x26), R(0xb1), J(0x2f)],
    ),
];

const ST_PAUL: &[Drawing] = &[
    shop(Timber, &[K(0x02), K(0x03)], &[]),
    shop(Timber, &[K(0x02)], &[]),
    shop(Civic, &[K(0x20), K(0x21)], &[K(0x7c), K(0x7e)]),
    shop(
        Civic,
        &[
            K(0x20),
            K(0x54),
            K(0x54),
            K(0x54),
            K(0x54),
            K(0x54),
            K(0x21),
        ],
        &[
            K(0x37),
            K(0x7d),
            R(0x89),
            R(0x8a),
            R(0x8b),
            K(0x7d),
            K(0x7e),
        ],
    )
    .floors(&[
        K(0x68),
        K(0x7f),
        R(0x87),
        R(0x88),
        K(0x7f),
        K(0x7f),
        K(0x69),
    ]),
    shop(
        Civic,
        &[K(0x20), K(0x54), K(0x54), K(0x54), K(0x54), K(0x21)],
        &[K(0x37), K(0x3a), K(0x7d), K(0x7d), K(0x7d), K(0x7e)],
    )
    .floors(&[K(0x68), K(0x7f), K(0x7f), K(0x7f), K(0x7f), K(0x69)]),
    shop(
        Civic,
        &[K(0x20), K(0x54), K(0x54), K(0x54), K(0x21)],
        &[K(0x37), K(0x3a), K(0x7d), K(0x7d), K(0x7e)],
    )
    .floors(&[K(0x68), K(0x7f), K(0x7f), K(0x7f), K(0x69)]),
    shop(
        Civic,
        &[K(0x20), K(0x54), K(0x54), K(0x21)],
        &[K(0x37), K(0x3a), K(0x7d), K(0x7e)],
    )
    .floors(&[K(0x68), K(0x7f), K(0x7f), K(0x69)]),
    shop(
        Civic,
        &[K(0x20), K(0x54), K(0x21)],
        &[K(0x37), K(0x3a), K(0x7e)],
    )
    .floors(&[K(0x68), K(0x7f), K(0x69)]),
    shop(
        Gym,
        &[K(0x0c), K(0x0d), K(0x0e)],
        &[K(0x10), K(0x11), K(0x12)],
    ),
];

const DULUTH: &[Drawing] = &[
    MODERN_HOUSE,
    warehouse::DRAWING,
    shop(Timber, &[M(0x14), M(0x15)], &[]),
    shop(
        Harbor,
        &[M(0x18), M(0x1f), M(0x19)],
        &[M(0x10), M(0x24), M(0x11)],
    )
    .floors(&[M(0x27), M(0x23), M(0x28)]),
    shop(
        Harbor,
        &[M(0x18), M(0x1f), M(0x1f), M(0x19)],
        &[M(0x10), M(0x24), M(0x23), M(0x11)],
    )
    .floors(&[M(0x27), M(0x23), M(0x23), M(0x28)]),
    shop(
        Harbor,
        &[M(0x18), M(0x1f), M(0x1f), M(0x1f), M(0x1f), M(0x19)],
        &[M(0x10), M(0x24), M(0x23), M(0x23), M(0x23), M(0x11)],
    )
    .floors(&[M(0x27), M(0x23), M(0x23), M(0x23), M(0x23), M(0x28)]),
    shop(
        Mill,
        &[K(0x20), K(0x0d), K(0x21)],
        &[K(0x37), K(0x3a), K(0x7e)],
    ),
    shop(
        Mill,
        &[K(0x20), K(0x0d), K(0x0d), K(0x21)],
        &[K(0x37), K(0x3a), K(0x7d), K(0x7e)],
    ),
    shop(
        Mill,
        &[K(0x20), K(0x0d), K(0x0d), K(0x0d), K(0x21)],
        &[K(0x37), K(0x3a), K(0x7d), K(0x7d), K(0x7e)],
    )
    .floors(&[K(0x68), K(0x7f), K(0x7f), K(0x7f), K(0x69)]),
    shop(
        Mill,
        &[K(0x20), K(0x0d), K(0x0d), K(0x0d), K(0x0d), K(0x21)],
        &[K(0x37), K(0x3a), K(0x7d), K(0x7d), K(0x7d), K(0x7e)],
    )
    .floors(&[K(0x68), K(0x7f), K(0x7f), K(0x7f), K(0x7f), K(0x69)]),
    MODERN_GYM,
];

const FAIRGROUNDS: &[Drawing] = &[
    shop(
        Fair,
        &[
            J(0x18),
            J(0x1f),
            J(0x1f),
            J(0x1f),
            J(0x1f),
            J(0x1f),
            J(0x19),
        ],
        &[
            J(0x16),
            R(0x8b),
            R(0x8b),
            R(0x8b),
            R(0x8b),
            R(0x8b),
            J(0x1e),
        ],
    ),
    shop(
        Fair,
        &[J(0x18), J(0x1f), J(0x1f), J(0x1f), J(0x1f), J(0x19)],
        &[J(0x16), R(0x8b), R(0x8b), R(0x8b), R(0x8b), J(0x1e)],
    ),
    shop(
        Fair,
        &[J(0x22), R(0x8c), R(0x8c), R(0x8c), J(0x23)],
        &[J(0x28), R(0x8d), R(0x8d), R(0x8d), J(0x29)],
    ),
];

const MODERN_GYM: Drawing = shop(
    Gym,
    &[M(0x18), M(0x1f), M(0x19)],
    &[M(0x1c), M(0x1d), M(0x1e)],
);
const MODERN_HOUSE: Drawing = shop(Timber, &[M(0x18), M(0x19)], &[M(0x1a), M(0x11)]);
const TIMBER_HOUSE: Drawing = shop(Timber, &[J(0x22), J(0x23)], &[J(0x28), J(0x29)]);
const SHORE_LIGHT: Drawing =
    shop(Lighthouse, &[J(0x08), J(0x09)], &[J(0x1a), J(0x11)]).floors(&[J(0x13), J(0x0f)]);

// These shops share the same doorway, but the register and clinic signs
// occupy distinct end blocks. Retain the live atlas on the roof and apron
// even when the town uses more pigments than the generic model can sample.
const SERVICES: &[Drawing] = &[
    shop(Clinic, &[M(0x18), M(0x19)], &[M(0x1a), M(0x1b)]),
    shop(Market, &[M(0x18), M(0x19)], &[M(0x1a), M(0x33)]),
    shop(Clinic, &[J(0x18), J(0x19)], &[J(0x1a), J(0x1b)]),
    shop(Market, &[J(0x18), J(0x19)], &[J(0x1a), J(0x17)]),
    shop(Clinic, &[K(0x20), K(0x21)], &[K(0x7c), K(0x72)]),
    shop(Market, &[K(0x20), K(0x21)], &[K(0x7c), K(0x73)]),
];

// Country houses reuse four whole drawings. Require both courses and the
// correct final door glyphs. In particular the 08/09 gate roof must never
// qualify for the 18/19 fishing cottage, even with the same doorway below.
const COUNTRY_HOUSES: &[Drawing] = &[
    shop(Timber, &[J(0x18), J(0x19)], &[J(0x16), J(0x1e)]),
    shop(Timber, &[J(0x2c), J(0x2d)], &[J(0x2e), J(0x2f)]),
    shop(Timber, &[K(0x38), K(0x39)], &[K(0x3c), K(0x3d)]),
    shop(Timber, &[K(0x02), K(0x03)], &[]),
];

fn drawings(owner: &str) -> &'static [Drawing] {
    match owner {
        "MnStPaul" => ST_PAUL,
        "MnMinneapolis" => MINNEAPOLIS,
        "MnDuluth" => DULUTH,
        "MnStateFairgrounds" => FAIRGROUNDS,
        "MnGrandMarais" => {
            const {
                &[
                    SHORE_LIGHT,
                    TIMBER_HOUSE,
                    shop(Harbor, &[J(0x18), J(0x19)], &[J(0x16), J(0x1e)]),
                ]
            }
        }
        "MnR11C00R01" => const { &[SHORE_LIGHT] },
        "MnStCloud" => const { &[MODERN_GYM] },
        "MnBemidji" => {
            const {
                &[
                    MODERN_GYM,
                    MODERN_HOUSE,
                    shop(Timber, &[R(0x85), R(0x86)], &[J(0x28), J(0x29)])
                        .floors(&[J(0x22), J(0x23)]),
                ]
            }
        }
        "MnRochester" => {
            const {
                &[
                    MODERN_GYM,
                    shop(Timber, &[M(0x18), M(0x19)], &[M(0x16), M(0x1e)]),
                    // Runtime neighborhood overlay installs three actual homes
                    // at [11,17], [15,25], [25,25], each with this full course.
                    shop(Timber, &[M(0x08), M(0x09)], &[M(0x1a), M(0x11)]),
                ]
            }
        }
        "MnEly" => {
            const {
                &[shop(
                    Civic,
                    &[K(0x0c), K(0x0d), K(0x0d), K(0x0e)],
                    &[K(0x37), K(0x53), K(0x3a), K(0x7e)],
                )
                .floors(&[K(0x68), K(0x7f), K(0x7f), K(0x69)])]
            }
        }
        "MnGrandRapids" => {
            const {
                &[shop(
                    Mill,
                    &[M(0x18), M(0x1f), M(0x19)],
                    &[M(0x1a), M(0x0f), M(0x11)],
                )]
            }
        }
        "MnMankato" | "MnBrainerd" => {
            const {
                &[
                    shop(Timber, &[J(0x14), J(0x15)], &[]),
                    shop(
                        Gym,
                        &[J(0x18), J(0x1f), J(0x19)],
                        &[J(0x1c), J(0x1d), J(0x1e)],
                    ),
                ]
            }
        }
        "MnBoundaryWaters" | "MnLeechLake" => {
            const { &[shop(Timber, &[J(0x2c), J(0x2d)], &[J(0x2e), J(0x2f)])] }
        }
        "MnMaraisCedarApproach" => {
            const {
                &[shop(
                    Lodge,
                    &[
                        R(0x88),
                        R(0x89),
                        R(0x8a),
                        R(0x8b),
                        R(0x8c),
                        R(0x8d),
                        R(0x8e),
                        R(0x8f),
                    ],
                    &[
                        R(0xa0),
                        R(0xa1),
                        R(0xa2),
                        R(0xa3),
                        R(0xa4),
                        R(0xa5),
                        R(0xa6),
                        R(0xa7),
                    ],
                )]
            }
        }
        _ => &[],
    }
}

#[derive(Clone, Copy)]
struct Facade {
    left: usize,
    top: usize,
    width: usize,
    height: usize,
    roof_rows: usize,
    door: usize,
    double: bool,
    west_sign: bool,
    style: Style,
}

// A metatile lookup alone would accept a building cropped by the camera,
// or a modified right half. Check the 16 source cells of every course.
fn course(
    cells: &[&VisualTile],
    grid: &GridGeometry,
    owner: &str,
    left: usize,
    top: usize,
    blocks: &[Block],
) -> bool {
    if blocks.is_empty() || left + blocks.len() * 4 > grid.width || top + 4 > grid.height {
        return false;
    }
    for (index, block) in blocks.iter().enumerate() {
        for y in 0..4 {
            for x in 0..4 {
                let source = &cells[(top + y) * grid.width + left + index * 4 + x].source;
                if usize::from(source.subtile_column) != x
                    || usize::from(source.subtile_row) != y
                    || !block.matches(owner, source)
                {
                    return false;
                }
            }
        }
    }
    true
}

fn locate(
    cells: &[&VisualTile],
    grid: &GridGeometry,
    tile: &VisualTile,
    owner: &str,
) -> Option<Facade> {
    let source = &tile.source;
    if source.subtile_column != 0 || source.subtile_row != 0 || !crate::minnesota::outdoors(owner) {
        return None;
    }
    if let Some(site) = winona_homes::locate(cells, grid, tile, owner) {
        return Some(site);
    }
    if let Some(site) = fair_grandstand::locate(cells, grid, tile, owner) {
        return Some(site);
    }
    if let Some(site) = visitor_center::locate(cells, grid, tile, owner) {
        return Some(site);
    }
    if let Some(site) = south_districts::locate(cells, grid, tile, owner) {
        return Some(site);
    }
    if let Some(site) = north_districts::locate(cells, grid, tile, owner) {
        return Some(site);
    }
    drawings(owner)
        .iter()
        .chain(SERVICES)
        .chain(cottages::drawings(owner))
        .chain(
            COUNTRY_HOUSES
                .iter()
                .filter(|_| crate::minnesota::route(owner)),
        )
        .filter(|drawing| drawing.roof[0].matches(owner, source))
        .find_map(|&drawing| match_drawing(cells, grid, tile, owner, drawing))
}

fn match_drawing(
    cells: &[&VisualTile],
    grid: &GridGeometry,
    tile: &VisualTile,
    owner: &str,
    drawing: Drawing,
) -> Option<Facade> {
    let left = tile.column as usize;
    let top = tile.row as usize;
    let row = |offset, blocks: &[Block]| course(cells, grid, owner, left, top + offset, blocks);
    if !row(0, drawing.roof) {
        return None;
    }
    let width = drawing.roof.len() * 4;
    let skip = match drawing.roof[0] {
        J(0x2c) | R(0x85) | K(0x38) => 2,
        _ => 0,
    };
    let mut height = 4;
    if drawing.style == Lodge {
        if !row(
            4,
            &[
                R(0x90),
                R(0x91),
                R(0x92),
                R(0x93),
                R(0x94),
                R(0x95),
                R(0x96),
                R(0x97),
            ],
        ) || !row(
            8,
            &[
                R(0x98),
                R(0x99),
                R(0x9a),
                R(0x9b),
                R(0x9c),
                R(0x9d),
                R(0x9e),
                R(0x9f),
            ],
        ) {
            return None;
        }
        height = 12;
    } else if drawing.style == Lighthouse {
        if !row(4, &[J(0x7e), J(0x7f)]) {
            return None;
        }
        height = 8;
    }
    while row(height, drawing.windows) {
        height += 4;
    }
    if !drawing.front.is_empty() {
        if !row(height, drawing.front) {
            return None;
        }
        height += 4;
    }
    // Recover the actual paired door glyphs from the final two rows. Even
    // adjacent identical shops can place their entrances in different bays.
    let origin = (top + height - 2) * grid.width + left;
    let glyphs = |x: usize| {
        [0, 1, grid.width, grid.width + 1].map(|i| cells[origin + x + i].source.tile_index)
    };
    let has_door = |x: usize| {
        matches!(
            glyphs(x),
            [0x37, 0x38, 0x39, 0x3a]
                | [0x27, 0x28, 0x29, 0x2a]
                | [0x0b, 0x0c, 0x1b, 0x1c]
                | [0xa0, 0xa1, 0xa2, 0xa3]
                | [0xf4, 0xf5, 0xf6, 0xf7]
                | [0xfe, 0xfd, 0xfc, 0xfb]
                | [0x69, 0x68, 0x6a, 0x68]
                | [0x81, 0x82, 0x7c, 0x7c]
        )
    };
    // The warehouse has a continuous sill. Its front midpoint anchors
    // terrain height and the cutaway without adding an entrance.
    let (door, double) = if drawing.style == Warehouse {
        if height != 12 || !warehouse::closed(glyphs) {
            return None;
        }
        (width / 2, false)
    } else {
        let door = (0..width).step_by(2).find(|&x| has_door(x))?;
        (door, door + 4 <= width && has_door(door + 2))
    };
    if matches!(drawing.style, Clinic | Market)
        || (owner == "MnMankato" && drawing.roof[0] == J(0x08))
        || (owner == "MnRochester" && drawing.roof[0] == M(0x08))
    {
        let expected = match drawing.roof[0] {
            K(_) => [0x0b, 0x0c, 0x1b, 0x1c],
            _ => [0x37, 0x38, 0x39, 0x3a],
        };
        if door != 2 || double || has_door(6) || glyphs(door) != expected {
            return None;
        }
    }
    // The 38/39 cottage starts with a strip of lawn and two roof rows.
    // Its remaining four rows include an upper window over the entrance.
    let roof_rows = match drawing.style {
        Lodge | Lighthouse => 8,
        _ if height == 4 || drawing.roof[0] == K(0x38) => 2,
        _ => 4,
    };
    Some(Facade {
        left,
        top: top + skip,
        width,
        height: height - skip,
        roof_rows,
        door,
        double,
        west_sign: drawing.front.contains(&R(0xb9)),
        style: drawing.style,
    })
}

impl Facade {
    // The expanded Mankato valley houses use the very same complete
    // two-course drawing as the greenhouse. A shape cannot identify the lab.
    fn mankato_two_course(self, owner: &str) -> bool {
        owner == "MnMankato" && self.style == Timber && self.width == 8 && self.height == 8
    }

    fn prairie_lab(self, owner: &str, door: [i32; 2]) -> bool {
        self.mankato_two_course(owner) && door == [15, 27]
    }

    fn at_address(self, owner: &str, door: [i32; 2]) -> bool {
        if south_districts::recognized(self) {
            return south_districts::valid_address(owner, door, self);
        }
        if self.roof_rows == 0 {
            return north_districts::address(owner, door, self);
        }
        // A single left-hand bay is a complete townhouse only at the
        // Street Garden. The lab and both houses on Rochester's western
        // street share a drawing, as do several unrelated route gates.
        if self.width == 4 {
            return owner == "MnStPaul" && door == [15, 33];
        }
        if self.mankato_two_course(owner) {
            return self.prairie_lab(owner, door)
                || super::atlas_houses::mankato_home_address(door);
        }
        match (owner, self.style) {
            ("MnR13C00R02", Civic) => {
                door == [27, 17] && self.width == 24 && self.height == 16 && self.double
            }
            (_, Warehouse) => owner == "MnDuluth" && door == [13, 35],
            ("MnWinona", Timber) => winona_homes::applies(owner,door,self),
            ("MnRochester", Timber) => matches!(door, [7, 7] | [7, 17] | [23, 9])
                || rochester_neighborhood_address(door),
            ("MnDetroitLakes", Timber) => matches!(door, [25, 3] | [33, 27] | [41, 27]),
            _ => true,
        }
    }
}

// The source overlay in crystal-assets/neighborhood_homes.rs publishes
// Rochester Bike House, Camera House and Tea House at these exact doors.
// Their original FLOOR parcels become real WALL/DOOR courses. No generic
// roof, stale floor image, adjacent town or similar route gate may claim one.
fn rochester_neighborhood_address(door: [i32;2]) -> bool {
    matches!(door,[11,17]|[15,25]|[25,25])
}

fn rochester_neighborhood_preimage(owner: &str, door: [i32;2], site: Facade,
    cells: &[&VisualTile], grid: &GridGeometry) -> bool {
    if owner!="MnRochester" { return true; }
    let first=&cells[site.top*grid.width+site.left].source;
    let family=first.tileset_id.as_ref()=="johto_modern" && first.metatile_id==0x08;
    if !rochester_neighborhood_address(door) { return !family; }
    if !family || (site.width,site.height,site.door,site.style)!=(8,8,2,Timber) || site.double { return false; }
    // Actual johto_modern metatiles 08/09/1a/11, including the two by
    // two final door glyphs. Seasonal recoloring must not change this art
    // identity. The generated runtime houses use these same native blocks.
    const BLOCKS:[u16;4]=[0x08,0x09,0x1a,0x11];
    const GLYPHS:[[u16;16];4]=[
        [49,50,50,50,65,70,70,70,65,70,70,70,81,82,82,82],
        [50,50,50,52,70,70,70,68,70,70,70,68,82,82,82,84],
        [26,7,7,7,26,7,7,7,26,7,55,56,1,2,57,58],
        [7,7,7,28,7,38,38,28,7,7,7,28,2,2,2,22],
    ];
    (0..8).all(|y|(0..8).all(|x| {
        let source=&cells[(site.top+y)*grid.width+site.left+x].source;
        let block=(y/4)*2+x/4;
        source.tileset_id.as_ref()=="johto_modern"
            && source.metatile_id==BLOCKS[block]
            && source.subtile_column==x as u8%4 && source.subtile_row==y as u8%4
            && source.tile_index==GLYPHS[block][(y%4)*4+x%4]
    }))
}

/// Use the same full-sheet recognition as the mesher in map-local audits.
pub(super) fn audit(
    owner: &str,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    coverage: &mut [CellCoverageKind],
) {
    if !crate::minnesota::outdoors(owner) {
        return;
    }
    for tile in cells {
        let Some(site) = locate(cells, grid, tile, owner) else {
            continue;
        };
        let bottom = site.top + site.height;
        let door = [
            ((site.left + site.door) / 2) as i32,
            ((bottom - 1) / 2) as i32,
        ];
        if site.at_address(owner, door) && rochester_neighborhood_preimage(owner,door,site,cells,grid)
            && moorhead_clinic::preimage(owner,door,site,cells,grid) {
            for row in site.top..bottom {
                let first = row * grid.width + site.left;
                coverage[first..first + site.width].fill(CellCoverageKind::Building);
            }
        }
    }
}

type Paint = [f32; 3];
const CREAM: Paint = [0.87, 0.76, 0.55];
const SPRUCE: Paint = [0.04, 0.24, 0.20];
const IRON: Paint = [0.066, 0.096, 0.15];
const OXIDE: Paint = [0.54, 0.135, 0.062];
const TIMBER: Paint = [0.32, 0.16, 0.075];
const SLATE: Paint = [0.13, 0.22, 0.32];
const GOLD: Paint = [0.99, 0.58, 0.09];
const COPPER: Paint = [0.064, 0.38, 0.33];
const STONE: Paint = [0.94, 0.88, 0.73];

impl Style {
    fn finishes(self) -> (Paint, Paint, Paint) {
        match self {
            Mill | Warehouse => (OXIDE, IRON, CREAM),
            Harbor => (SLATE, IRON, GOLD),
            Civic => ([0.64, 0.52, 0.38], SPRUCE, CREAM),
            Timber | Lodge => (TIMBER, SPRUCE, [0.68, 0.39, 0.16]),
            Lighthouse => (CREAM, IRON, OXIDE),
            Fair => (TIMBER, OXIDE, CREAM),
            Gym => (SLATE, OXIDE, CREAM),
            Clinic => (CREAM, [0.72, 0.055, 0.047], STONE),
            Market => (CREAM, [0.024, 0.21, 0.44], GOLD),
        }
    }
}

struct Structure<'a> {
    surface: &'a mut SurfaceMeshData,
    grid: &'a GridGeometry,
    west: f32,
    south: f32,
}

impl Structure<'_> {
    // Distances are measured in 8px source units, north from the door line.
    fn block(&mut self, x: [f32; 2], y: [f32; 2], depth: [f32; 2], color: Paint) {
        let x = x.map(|v| self.west + self.grid.tile_width * v);
        let y = y.map(|v| self.grid.tile_height * v);
        let z = depth.map(|v| self.south - self.grid.tile_height * v);
        modeled_interiors::architecture_box(
            self.surface,
            [x[0], x[1], y[0], y[1], z[1], z[0]],
            color,
        );
    }

    // Mount a two-cell emblem from the live atlas at the front of a
    // projecting bay. Leave it linked to the same cutaway as the walls.
    fn trade_sign(
        &self,
        paint: &mut SurfaceMeshData,
        [col, row]: [usize; 2],
        span: [f32; 2],
        height: [f32; 2],
        depth: f32,
    ) {
        let (u0, _, v0, _) = self.grid.uv(col, row);
        let (_, u1, _, v1) = self.grid.uv(col + 1, row + 1);
        let [a, b] = span.map(|x| self.west + self.grid.tile_width * x);
        let [lo, hi] = height.map(|y| self.grid.tile_height * y);
        let front = self.south - self.grid.tile_height * depth;
        super::append_quad(
            paint,
            [
                [b, lo, front],
                [b, hi, front],
                [a, hi, front],
                [a, lo, front],
            ],
            [0., 0., 1.],
            [[u1, v1], [u1, v0], [u0, v0], [u0, v1]],
            [1.; 4],
        );
    }

    fn panel(&mut self, corners: [[f32; 3]; 4], color: Paint) {
        let points = corners.map(|[x, y, d]| {
            Vec3::new(
                self.west + x * self.grid.tile_width,
                y * self.grid.tile_height,
                self.south - d * self.grid.tile_height,
            )
        });
        let [a, b, c, _] = points;
        super::append_solid_quad(
            self.surface,
            points.map(|p| p.to_array()),
            (b - a).cross(c - a).normalize().to_array(),
            [color[0], color[1], color[2], 1.],
        );
    }

    // The portico follows the actual west entrance. The dome above stays
    // centered on the full building. Both pairs of shafts flank the sign.
    fn portico(&mut self, center: f32, top: f32, back: f32) {
        for offset in [-3., -1.68, 1.68, 3.] {
            let x = center + offset;
            self.block([x - 0.36, x + 0.36], [0., 0.44], [0.09, 0.86], CREAM);
            self.block([x - 0.31, x + 0.31], [0.42, 0.59], [0.13, 0.83], STONE);
            self.block([x - 0.23, x + 0.23], [0.56, top - 0.2], [0.23, 0.74], STONE);
            self.block(
                [x - 0.08, x + 0.08],
                [0.59, top - 0.24],
                [0.19, 0.29],
                CREAM,
            );
            self.block([x - 0.33, x + 0.33], [top - 0.26, top], [0.12, 0.85], CREAM);
        }
        self.block(
            [center - 3.52, center + 3.52],
            [top - 0.02, top + 0.29],
            [0.09, back + 0.04],
            STONE,
        );
        self.block(
            [center - 3.63, center + 3.63],
            [top + 0.23, top + 0.39],
            [0.05, back + 0.06],
            SPRUCE,
        );
        let base = top + 0.35;
        let peak = base + 1.08;
        self.panel(
            [
                [center - 3.53, base, 0.11],
                [center + 3.53, base, 0.11],
                [center + 0.06, peak, 0.11],
                [center - 0.06, peak, 0.11],
            ],
            CREAM,
        );
        for (a, b, y, z) in [
            (center - 3.73, center, base, peak + 0.11),
            (center, center + 3.73, peak + 0.11, base),
        ] {
            self.panel(
                [[a, y, 0.02], [b, z, 0.02], [b, z, back], [a, y, back]],
                COPPER,
            );
            self.panel(
                [
                    [a, y - 0.15, 0.02],
                    [b, z - 0.15, 0.02],
                    [b, z, 0.02],
                    [a, y, 0.02],
                ],
                SPRUCE,
            );
        }
        // Brass diamond in a recessed copper field.
        for (radius, d, paint) in [(0.43, 0.08, SPRUCE), (0.28, 0.04, GOLD)] {
            let y = base + 0.48;
            self.panel(
                [
                    [center - radius, y, d],
                    [center, y - radius, d],
                    [center + radius, y, d],
                    [center, y + radius, d],
                ],
                paint,
            );
        }
    }

    fn canopy(&mut self, span: [f32; 2], height: f32, back: f32, stripe: Paint, count: usize) {
        let pitch = (span[1] - span[0]) / count as f32;
        for i in 0..count {
            let x = span[0] + i as f32 * pitch;
            let right = x + pitch;
            let color = if i % 2 == 0 { stripe } else { STONE };
            let lip = height - 0.23;
            self.panel(
                [
                    [x, lip, 0.06],
                    [right, lip, 0.06],
                    [right, height, back],
                    [x, height, back],
                ],
                color,
            );
            self.block([x, right], [lip - 0.18, lip + 0.01], [0.04, 0.12], color);
        }
        self.block(
            span,
            [height - 0.48, height - 0.4],
            [0.03, 0.14],
            if count == 1 { GOLD } else { IRON },
        );
    }

    fn frontage(&mut self, site: Facade, wall: f32, back: f32, capitol: bool) {
        let width = site.width as f32;
        let center = site.door as f32 + if site.double { 2. } else { 1. };
        let scale = wall / (site.height - site.roof_rows) as f32;
        // A repainted entrance can have a trade sign immediately above its
        // door. Hang hoods from the course above that whole two-panel bay.
        let hood = (scale * 4. + 0.74).min(wall - 0.04);
        match site.style {
            Harbor | Fair => {
                let paint = if site.style == Fair {
                    OXIDE
                } else {
                    [0.035, 0.29, 0.54]
                };
                self.canopy([0.44, width - 0.44], hood, back, paint, site.width + 1);
            }
            Mill | Civic => {
                let mill = site.style == Mill;
                let deep = if mill { OXIDE } else { CREAM };
                let trim = if mill { IRON } else { SPRUCE };
                for floor in (4..site.height - site.roof_rows).step_by(4) {
                    let y = (floor as f32 + 0.4) * scale;
                    self.block(
                        [0.27, width - 0.27],
                        [y - 0.12, y + 0.06],
                        [back - 0.32, back + 0.06],
                        deep,
                    );
                    self.block(
                        [0.23, width - 0.23],
                        [y + 0.04, y + 0.12],
                        [back - 0.38, back + 0.05],
                        if mill { CREAM } else { STONE },
                    );
                }
                let step = if mill { 4 } else { 8 };
                for column in (0..site.width)
                    .step_by(step)
                    .chain(std::iter::once(site.width))
                {
                    let x = (column as f32).clamp(0.65, width - 0.65);
                    if (x - center).abs() < 1.6 {
                        continue;
                    }
                    self.block(
                        [x - 0.19, x + 0.19],
                        [0., wall],
                        [back - 0.46, back + 0.03],
                        deep,
                    );
                    self.block(
                        [x - 0.29, x + 0.29],
                        [0., 0.53],
                        [back - 0.53, back + 0.04],
                        trim,
                    );
                    self.block(
                        [x - 0.29, x + 0.29],
                        [wall - 0.44, wall],
                        [back - 0.54, back + 0.05],
                        CREAM,
                    );
                }
                if capitol {
                    self.portico(center, hood, back);
                } else if mill {
                    self.canopy([center - 1.83, center + 1.83], hood, back, IRON, 1);
                }
            }
            _ => {}
        }
    }

    fn cornice(&mut self, site: Facade, eave: f32, rise: f32) {
        let width = site.width as f32;
        let depth = site.height as f32;
        match site.style {
            Civic => {
                // Copper coping on limestone piers and a course of dentils.
                for x in [0.48, width - 0.48] {
                    self.block(
                        [x - 0.31, x + 0.31],
                        [eave - 0.3, eave + 0.58],
                        [0.09, 0.89],
                        CREAM,
                    );
                    self.block(
                        [x - 0.42, x + 0.42],
                        [eave + 0.54, eave + 0.75],
                        [0.04, 0.96],
                        SPRUCE,
                    );
                }
                for bay in 1..site.width {
                    let x = bay as f32;
                    self.block(
                        [x - 0.12, x + 0.12],
                        [eave - 0.38, eave - 0.18],
                        [0.07, 0.42],
                        CREAM,
                    );
                }
            }
            Mill => {
                // Stepped brick end caps project above the low mill roofs.
                for side in [0., width - 1.9] {
                    let high = if side == 0. { side } else { side + 0.94 };
                    self.block(
                        [side, side + 1.9],
                        [eave - 0.21, eave + 0.4],
                        [0.02, 0.62],
                        OXIDE,
                    );
                    self.block(
                        [high, high + 0.96],
                        [eave + 0.35, eave + 0.79],
                        [0.035, 0.61],
                        OXIDE,
                    );
                    self.block(
                        [high, high + 0.96],
                        [eave + 0.76, eave + 0.92],
                        [0.01, 0.69],
                        CREAM,
                    );
                }
            }
            Harbor | Fair | Warehouse => {}
            Clinic | Market => {}
            Timber | Lodge => {
                let back = depth * 0.66;
                let cap = eave + rise + 0.75;
                let x = width - 1.15;
                self.block(
                    [x - 0.39, x + 0.39],
                    [eave - 0.05, cap],
                    [back - 0.39, back + 0.39],
                    OXIDE,
                );
                self.block(
                    [x - 0.48, x + 0.48],
                    [cap - 0.17, cap + 0.04],
                    [back - 0.48, back + 0.48],
                    CREAM,
                );
                self.block(
                    [x - 0.28, x + 0.28],
                    [cap + 0.02, cap + 0.08],
                    [back - 0.28, back + 0.28],
                    IRON,
                );
            }
            Gym | Lighthouse => {
                for x in [0.64, width - 0.64] {
                    self.block(
                        [x - 0.39, x + 0.39],
                        [eave - 0.25, eave + 0.47],
                        [0.05, 0.71],
                        IRON,
                    );
                    self.block(
                        [x - 0.23, x + 0.23],
                        [eave - 0.18, eave + 0.41],
                        [0.01, 0.11],
                        OXIDE,
                    );
                    self.block(
                        [x - 0.46, x + 0.46],
                        [eave + 0.42, eave + 0.58],
                        [0.02, 0.77],
                        CREAM,
                    );
                }
            }
        }
    }

    fn frame(&mut self, site: Facade, wall: f32, rise: f32, back: f32, capitol: bool) {
        let first = self.surface.positions.len();
        let (siding, trim, accent) = site.style.finishes();
        let width = site.width as f32;
        let depth = site.height as f32;
        let eave = wall + 0.2;
        self.block(
            [0.2, width - 0.2],
            [0., wall],
            [back + 0.04, depth - 0.35],
            siding,
        );
        self.block([0., width], [wall, eave], [0.04, depth - 0.04], trim);
        self.block(
            [0.1, width - 0.1],
            [wall + 0.04, wall + 0.13],
            [0.01, 0.12],
            accent,
        );
        for (x, outward) in [(0.2, -1.), (width - 0.2, 1.)] {
            for z in [back - 0.01, depth - 0.37] {
                self.block([x - 0.13, x + 0.13], [0., wall], [z - 0.13, z + 0.13], trim);
                self.block(
                    [x - 0.17, x + 0.17],
                    [0., 0.39],
                    [z - 0.17, z + 0.17],
                    accent,
                );
            }
            // Houses and storefronts carry the glazing around their corners.
            if matches!(site.style, Timber | Clinic | Market) {
                continue;
            }
            if regional_returns::append(self, site, wall, back, x, outward, first) {
                continue;
            }
            // Framed glass bays on the side returns and a raised sill for
            // each upper floor. Do not wrap door or sign paint around a side.
            let floors = ((site.height - site.roof_rows) / 4).max(1);
            let public = matches!(site.style, Mill | Warehouse | Harbor | Civic | Gym);
            let panels = if public {
                (site.height / 3).max(1)
            } else {
                (site.height / 4).clamp(1, 3)
            };
            let step = wall / floors as f32;
            for floor in 0..floors {
                let base = floor as f32 * step + step * 0.26;
                if public {
                    let y = floor as f32 * step;
                    let band = if site.style == Civic { CREAM } else { trim };
                    self.block(
                        [x - 0.12, x + 0.12],
                        [y, y + 0.19],
                        [back - 0.03, depth - 0.28],
                        band,
                    );
                    if floor == 0 {
                        for bay in 1..panels {
                            let z = back + bay as f32 * (depth - back) / panels as f32;
                            self.block(
                                [x - 0.09, x + 0.09],
                                [0.19, wall],
                                [z - 0.16, z + 0.16],
                                siding.map(|v| v * 0.74),
                            );
                        }
                    }
                }
                for bay in 0..panels {
                    let z = back + (bay as f32 + 0.5) * (depth - back) / panels as f32;
                    self.block(
                        [x - 0.035, x + 0.035],
                        [base, base + step * 0.49],
                        [z - 0.7, z + 0.7],
                        IRON,
                    );
                    // A single outward-facing glass quad owns the light.
                    // Inset frames and sills never contribute a second spill.
                    let side = self.west + (x + outward * 0.068) * self.grid.tile_width;
                    let [lo, hi] =
                        [base + 0.11, base + step * 0.45].map(|y| y * self.grid.tile_height);
                    let [a, b] = [z + outward * 0.58, z - outward * 0.58]
                        .map(|d| self.south - d * self.grid.tile_height);
                    super::append_quad(
                        self.surface,
                        [[side, lo, a], [side, hi, a], [side, hi, b], [side, lo, b]],
                        [outward, 0., 0.],
                        [[first as f32 / 16_777_216., city_lights::UV_BASE]; 4],
                        [0.19, 0.4, 0.48, 1.],
                    );
                    // Keep the single lit pane behind the sash. The deep
                    // header also casts a shadow onto the return wall.
                    let sash = x + outward * 0.09;
                    let rail = base + step * 0.32;
                    self.block(
                        [sash - 0.018, sash + 0.018],
                        [base + 0.08, base + step * 0.46],
                        [z - 0.04, z + 0.04],
                        trim,
                    );
                    self.block(
                        [sash - 0.025, sash + 0.025],
                        [rail - 0.04, rail + 0.04],
                        [z - 0.63, z + 0.63],
                        trim,
                    );
                    let head = base + step * 0.48;
                    self.block(
                        [x - 0.13, x + 0.13],
                        [head, head + 0.11],
                        [z - 0.79, z + 0.79],
                        trim,
                    );
                    self.block(
                        [x - 0.12, x + 0.12],
                        [base - 0.1, base + 0.07],
                        [z - 0.81, z + 0.81],
                        accent,
                    );
                }
            }
        }
        // Shops own their jambs. The warehouse has a sealed street wall.
        if matches!(site.style, Clinic | Market | Warehouse) {
            return;
        }
        // Project the lintel just above the opening.
        let left = site.door as f32;
        let right = left + if site.double { 4. } else { 2. };
        let lintel = (wall * 2. / (site.height - site.roof_rows) as f32).min(wall - 0.23);
        // MnCornerSign fills both bays directly west of the door. Leave its
        // entire painted panel visible from either interaction square.
        let start = if site.west_sign {
            left
        } else {
            (left - 0.33).max(0.)
        };
        self.block(
            [start, (right + 0.33).min(width)],
            [lintel, lintel + 0.09],
            [back - 0.23, back + 0.09],
            accent,
        );
        for x in [left - 0.19, right + 0.19] {
            if x < 0.5 || x > width - 0.5 || (site.west_sign && x < left) {
                continue;
            }
            self.block(
                [x - 0.07, x + 0.07],
                [0., lintel],
                [back - 0.14, back + 0.08],
                trim,
            );
            let lamp = self.surface.positions.len();
            self.block(
                [x - 0.12, x + 0.12],
                [lintel - 0.48, lintel - 0.12],
                [back - 0.31, back - 0.08],
                GOLD,
            );
            city_lights::mark_window(
                self.surface,
                lamp..self.surface.positions.len(),
                first,
                false,
            );
            self.block(
                [x - 0.15, x + 0.15],
                [lintel - 0.16, lintel - 0.06],
                [back - 0.35, back - 0.08],
                IRON,
            );
        }
        self.frontage(site, wall, back, capitol);
        self.cornice(site, eave, rise);
    }
}

fn build(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    owner: &str,
    door: [i32; 2],
    site: Facade,
    paintings: &mut northstar::Paintings,
    local_snow: bool,
) {
    if winona_homes::applies(owner,door,site) {
        winona_homes::append(mesh,grid,site,paintings,door,local_snow);
        return;
    }
    if rochester_patient::applies(owner, door, site) {
        rochester_patient::append(mesh, grid, site, paintings, local_snow);
        return;
    }
    if rochester_clerk::applies(owner, door, site) {
        rochester_clerk::append(mesh, grid, site, paintings, local_snow);
        return;
    }
    if mankato_seed::applies(owner, door, site) {
        mankato_seed::append(mesh, grid, site, paintings, local_snow);
        return;
    }
    if mankato_weaver::applies(owner, door, site) {
        mankato_weaver::append(mesh, grid, site, paintings, local_snow);
        return;
    }
    if mankato_river_house::applies(owner, door, site) {
        mankato_river_house::append(mesh, grid, site, paintings, local_snow);
        return;
    }
    if mankato_bakery::applies(owner, door, site) {
        mankato_bakery::append(mesh, grid, site, paintings, local_snow);
        return;
    }
    if mankato_press::applies(owner, door, site) {
        mankato_press::append(mesh, grid, site, paintings, local_snow);
        return;
    }
    if mankato_canoe::applies(owner, door, site) {
        mankato_canoe::append(mesh, grid, site, paintings, local_snow);
        return;
    }
    if mankato_mart::applies(owner,door,site) {
        mankato_mart::append(mesh,grid,site,paintings,local_snow);
        return;
    }
    if moorhead_clinic::applies(owner,door,site) {
        moorhead_clinic::append(mesh,grid,site,paintings,local_snow);
        return;
    }
    if mankato_clinic::applies(owner,door,site) {
        mankato_clinic::append(mesh,grid,site,paintings,local_snow);
        return;
    }
    if mankato_gym::applies(owner,door,site) {
        mankato_gym::append(mesh,grid,site,paintings,local_snow);
        return;
    }
    if campus_hall::applies(owner, door, site) {
        campus_hall::append(mesh, grid, site, paintings, local_snow);
        return;
    }
    if fair_grandstand::applies(owner, door, site) {
        fair_grandstand::append(mesh, grid, site, paintings);
        return;
    }
    if owner == "MnDetroitLakes" && door == [25, 3] && (site.width, site.height, site.door) == (8, 8, 2) {
        detroit_gate::append(mesh, grid, site, paintings, local_snow);
        return;
    }
    if owner == "MnR13C00R02" && site.style == Civic && door == [27, 17] {
        visitor_center::append(mesh, grid, site, paintings);
        return;
    }
    if south_districts::recognized(site) {
        south_districts::append(mesh, grid, owner, door, site, paintings);
        return;
    }
    if site.roof_rows == 0 && north_districts::append(mesh, grid, owner, door, site) {
        return;
    }
    if authored_civic::append(mesh, grid, owner, door, site) {
        return;
    }
    if site.style == Lodge && owner == "MnMaraisCedarApproach" && door == [30, 9] {
        super::mothlight::lodge_exterior::append(mesh, grid, [site.left, site.top], paintings);
        return;
    }
    if owner == "MnR11C00R02" && door == [51, 3] && site.style == Lighthouse {
        marais::split_rock(mesh, grid, site, paintings);
        return;
    }
    if owner == "MnGrandMarais" && marais::append(mesh, grid, site, door, paintings) {
        return;
    }
    if owner == "MnMinneapolis" && door == [25, 55] && site.style == Timber
        && site.width == 16 && site.height == 8
    {
        city_greenhouse::append(mesh, grid, site, paintings);
        return;
    }
    if site.prairie_lab(owner, door) {
        prairie_lab::append(mesh, grid, site, paintings);
        return;
    }
    if !site.west_sign
        && !site.double
        && !site.book_arcade(owner)
        && super::atlas_houses::street(
            mesh,
            grid,
            paintings,
            (owner, door),
            site.style,
            [site.left, site.top, site.width, site.height],
            site.door + 1,
        )
    {
        return;
    }
    let (west, _, north, _) = grid.bounds(site.left, site.top);
    let (_, east, _, south) = grid.bounds(site.left + site.width - 1, site.top + site.height - 1);
    let unit = grid.tile_height;
    let elevation = Elevation::new_ground(site, owner, door, mesh.snow_ground);
    let Elevation {
        wall,
        rise,
        setback,
        capitol,
        ..
    } = elevation;
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    // Recess the wall behind the portico or projecting canopy. Even the
    // outermost column and valance remain inside the blocked building.
    let mut house = Structure {
        surface: &mut mesh.solid,
        grid,
        west,
        south,
    };
    let roof = rooflines::Roof::new(site, elevation, owner, door);
    house.frame(site, wall, rise, setback, capitol);
    north_bays::append(&mut house, site, elevation, owner);
    match site.style {
        Clinic | Market => {
            shopfronts::finish(&mut house, site, elevation, owner, door);
            shopfronts::emblem(&mut house, site, owner, &mut paintings.surface);
            if winona_clinic::applies(owner, site) {
                winona_clinic::sign(&mut house, elevation);
            } else {
                shopfronts::lettering(&mut house, site, elevation, &mut paintings.surface);
            }
        }
        Timber => homes::finish(
            &mut house,
            site,
            elevation,
            owner,
            door,
            &mut paintings.surface,
        ),
        Warehouse => warehouse::finish(&mut house, elevation),
        _ => fronts::finish(&mut house, site, elevation, owner, door),
    }
    if site.book_arcade(owner) {
        // A deep arch otherwise cuts across the book at the normal camera pitch.
        house.block([4.04, 5.96], [1.99, 3.69], [0.145, setback + 0.01], SPRUCE);
        house.trade_sign(
            &mut paintings.surface,
            [site.left + site.door, site.top + site.height - 4],
            [4.19, 5.81],
            [2.03, 3.65],
            0.12,
        );
    }
    if site.style == Fair && owner == "MnStateFairgrounds" {
        midway::avenue::hall(&mut house, site.width, wall + 0.2 + rise);
    }
    let eave = (wall + 0.2) * unit;
    let ridge = (north + south) * 0.5;
    let peak = eave + roof.rise() * unit;
    let (u0, _, _, _) = grid.uv(site.left, site.top);
    let (_, u1, _, v1) = grid.uv(site.left + site.width - 1, site.top + site.height - 1);
    let fold = (site.top + site.roof_rows) as f32 / grid.height as f32;
    roof.cover(&mut house, site, elevation, &mut paintings.surface);
    let front = south - unit * setback;
    let height = wall * unit;
    super::append_quad(
        &mut paintings.surface,
        [
            [east, 0., front],
            [east, height, front],
            [west, height, front],
            [west, 0., front],
        ],
        Vec3::Z.to_array(),
        [[u1, v1], [u1, fold], [u0, fold], [u0, v1]],
        elevation.wall_tint,
    );
    let center = (west + east) * 0.5;
    let (x, z) = if site.style == Warehouse {
        (center, south - unit)
    } else {
        minnesota_skyline::append_weathered(&mut mesh.solid, owner, door, [center, peak, ridge], unit,local_snow);
        let (x, _, z, _) = grid.bounds(site.left + site.door + 1, site.top + site.height - 1);
        (x, z)
    };
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    super::mark_authored_rect(
        mesh,
        grid,
        [site.left, site.top, site.width, site.height],
        "northstar/street-front",
    );
}

mod midway;

// Vendors stand inside the U-shaped 80/82*/81 counter. A small stall backs
// onto the bottom half of 49, while the pavilions have a whole roof row.
// Only the counter and the rear wall support new geometry.
fn stall_width(cells: &[&VisualTile], grid: &GridGeometry, tile: &VisualTile) -> Option<usize> {
    let x = tile.column as usize;
    let y = tile.row as usize;
    let wall = y.checked_sub(4)?;
    let row = |top, blocks: &[Block]| course(cells, grid, "MnStateFairgrounds", x, top, blocks);
    let mut front = [R(0x82); 16];
    front[0] = R(0x80);
    for width in [2, 6, 7, 8, 16] {
        front[width - 1] = R(0x81);
        if row(y, &front[..width]) {
            let valid = match width {
                2 => row(wall, &[J(0x49), J(0x49)]),
                8 => row(
                    wall,
                    &[
                        R(0x88),
                        R(0x89),
                        R(0x89),
                        R(0x89),
                        R(0x89),
                        R(0x89),
                        R(0x89),
                        R(0x8a),
                    ],
                ),
                _ => {
                    let mut roof = [J(0x1f); 16];
                    roof[0] = J(0x18);
                    roof[width - 1] = J(0x19);
                    row(wall, &roof[..width])
                }
            };
            return valid.then_some(width * 4);
        }
        front[width - 1] = R(0x82);
    }
    None
}

// The existing quiz attendant stands in the Wheel booth's front service
// bay (native map x9,y24, two gameplay tiles north of player x8,y26).
// Its full pitched canopy was visibly covering the head at the standard
// field camera. Keep that exact roof behind the standing point; other
// vendors retain the previously authored service profile.
fn fair_canopy_front(address:[i32;2])->f32 {
    if address == [8,24] {3.25} else {1.54}
}

fn stall(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    tile: &VisualTile,
    width: usize,
    address: [i32; 2],
) {
    let snowy = crate::minnesota::snow_at(
        mesh.snow_ground,
        "MnStateFairgrounds",
        address.map(|v| v as f32 * 2. + 1.),
    ) >= 0.5;
    let (west, _, _, south) = grid.bounds(tile.column as usize, tile.row as usize + 3);
    let start = mesh.solid.positions.len();
    let mut stand = Structure {
        surface: &mut mesh.solid,
        grid,
        west,
        south,
    };
    let span = width as f32;
    let color = match address[1] {
        8 | 40 => SPRUCE,
        10 | 24 | 58 => OXIDE,
        16 | 38 => SLATE,
        _ => [0.77, 0.35, 0.06],
    };
    // Keep the counter low enough to see the attendants' feet and hands.
    if address == [8, 24] && width == 8 {
        midway::quiz_counter(&mut stand);
    } else {
        stand.block([0.08, span - 0.08], [0., 0.55], [0.1, 1.76], color);
        stand.block([0., span], [0.54, 0.74], [0.04, 1.86], CREAM);
    }
    for x in [0.48, span - 0.48] {
        stand.block([x - 0.19, x + 0.19], [0., 2.68], [2.98, 4.42], TIMBER);
        let lamp = stand.surface.positions.len();
        stand.block([x - 0.21, x + 0.21], [1.85, 2.32], [2.69, 3.04], GOLD);
        city_lights::mark_window(
            stand.surface,
            lamp..stand.surface.positions.len(),
            start,
            false,
        );
    }
    // The awning stops behind the vendor row; the serving gap stays open.
    for index in 0..width / 2 {
        let x = (index * 2) as f32;
        let stripe = if index % 2 == 0 {
            midway::stripe(address, index / 4).unwrap_or(color)
        } else {
            CREAM
        };
        stand.block([x, x + 2.], [2.45, 2.83], [4.01, 5.94], stripe);
        if snowy {
            stand.block(
                [x + 0.08, x + 1.92],
                [2.83, 2.91],
                [4.28, 5.92],
                [0.86, 0.93, 0.97],
            );
        }
        stand.block([x + 0.04, x + 1.96], [2.21, 2.48], [4.03, 4.27], stripe);
    }
    // A fair stall is a roofed pavilion, not a low table in a field.
    // The full canopy floats above the vendor's head; piers stay in the
    // blocked rear course rather than occupied counter/visitor cells.
    if width == 8 {
        let accent = midway::stripe(address, 0).unwrap_or(color);
        let front = fair_canopy_front(address);
        stand.block([0.12, span - 0.12], [0.15, 2.48], [5.82, 5.99], TIMBER);
        for x in [0.35, span - 0.35] {
            stand.block([x - 0.19, x + 0.19], [0.0, 2.9], [4.3, 5.88], accent);
            stand.block([x - 0.2, x + 0.2], [2.75, 3.0], [front + 0.01, 4.33], TIMBER);
        }
        for i in 0..width {
            let a = i as f32;
            let b = a + 1.;
            let band = if i % 2 == 0 { accent } else { CREAM };
            // Sloped fabric remains behind the native Wheel attendant;
            // all other kiosks retain a complete front service canopy.
            stand.panel([[a, 2.72, front], [b, 2.72, front],
                         [b, 3.06, 4.05], [a, 3.06, 4.05]], band);
            stand.panel([[a, 2.48, front], [b, 2.48, front],
                         [b, 2.72, front], [a, 2.72, front]], band);
            if snowy {
                stand.panel([[a+0.035, 2.745, front + 0.10], [b-0.035, 2.745, front + 0.10],
                             [b-0.035, 3.085, 4.02], [a+0.035, 3.085, 4.02]],
                             [0.89, 0.95, 0.98]);
            }
        }
        stand.block([0.06, span - 0.06], [2.68, 2.78], [front - 0.08, front + 0.03], CREAM);
        // Mid-span horizontal string lighting: discrete warm lamps
        // distinguish every booth at night without creating a floor obstacle.
        for i in 1..width {
            let x = i as f32;
            let lamp = stand.surface.positions.len();
            stand.block([x-0.075,x+0.075],[2.42,2.58],[front - 0.06, front + 0.08],GOLD);
            city_lights::mark_window(stand.surface,lamp..stand.surface.positions.len(),start,false);
        }
    }
    midway::food_pavilion(&mut stand, address, width, snowy);
    midway::append(&mut stand, address, width, snowy);
    let range = start..mesh.solid.positions.len();
    mesh.solid.cutaway_ranges.push(range.clone());
    mesh.depth_coverage_solid_ranges.push(range);
}

/// Claim whole native buildings before the generic catalog can claim a
/// shorter facade embedded in a wider one. Connected views keep the map
/// identity of the actual door, including Split Rock's two-chunk tower.
#[allow(clippy::too_many_arguments)]
pub(super) fn append_facades(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    grid: &GridGeometry,
    claimed: &mut [bool],
    reserved: &[bool],
    paintings: &mut northstar::Paintings,
) {
    if !crate::minnesota::outdoors(&frame.map_id) {
        return;
    }
    for tile in cells {
        let source = &tile.source;
        if source.subtile_column != 0 || source.subtile_row != 0 {
            continue;
        }
        let owner = frame.scenery_map_at(tile.column, tile.row);
        if owner == "MnStateFairgrounds" && source.metatile_id == 0x71 {
            midway::avenue::crossing(mesh, frame, cells, grid, tile);
        }
        if owner == "MnStateFairgrounds"
            && source.metatile_id == 0x80
            && let Some(width) = stall_width(cells, grid, tile)
        {
            let left = tile.column as usize;
            let top = tile.row as usize;
            let occupied = (top - 2..top + 4).any(|y| {
                let first = y * grid.width + left;
                (first..first + width).any(|i| {
                    // The small booth shares its rear wall with the low
                    // modeled fence. Its canopy clears the rail by a full
                    // tile. Other props still exclude the entire structure.
                    let existing = mesh.authored_cells.get(i).copied().flatten();
                    let back_rail = y < top
                        && width == 8
                        && existing == Some(crate::exterior_models::Kind::TimberFence.label());
                    claimed[i] || (!back_rail && (reserved[i] || existing.is_some()))
                })
            });
            if !occupied {
                let origin = frame.scenery_grid_origin_at(tile.column, tile.row);
                stall(
                    mesh,
                    grid,
                    tile,
                    width,
                    [
                        (origin.x + tile.column as i32).div_euclid(2),
                        (origin.y + tile.row as i32).div_euclid(2),
                    ],
                );
            }
            continue;
        }
        let Some(site) = locate(cells, grid, tile, owner) else {
            continue;
        };
        let top = site.top;
        let bottom = top + site.height;
        let left = site.left;
        let right = left + site.width;
        let indices =
            (top..bottom).flat_map(|row| row * grid.width + left..row * grid.width + right);
        if indices.clone().any(|i| {
            claimed[i]
                || reserved[i]
                || mesh.authored_cells.get(i).is_some_and(Option::is_some)
                || ((south_districts::recognized(site) || owner == "MnWinona" && site.style == Timber)
                    && frame.scenery_map_at(cells[i].column, cells[i].row) != owner)
        }) {
            continue;
        }
        let x = (left + site.door) as u32;
        let y = (bottom - 1) as u32;
        let door_owner = frame.scenery_map_at(x, y);
        let origin = frame.scenery_grid_origin_at(x, y);
        let door = [
            (origin.x + x as i32).div_euclid(2),
            (origin.y + y as i32).div_euclid(2),
        ];
        if door_owner != owner && !(owner == "MnR11C00R01" && door_owner == "MnR11C00R02") {
            continue;
        }
        if !site.at_address(owner, door) || !rochester_neighborhood_preimage(owner,door,site,cells,grid)
            || !moorhead_clinic::preimage(owner,door,site,cells,grid) {
            continue;
        }
        // A small foundation remains under the cutaway. Sample a proven
        // level paving cell from the approach, never an adjacent town's art.
        let approach = bottom * grid.width + x as usize;
        let sample = cells.get(approach).filter(|tile| {
            matches!(
                shapes[approach],
                CellShape::Flat | CellShape::PlaneAt { height: 0. }
            ) && frame.scenery_map_at(tile.column, tile.row) == door_owner
                && matches!(
                    (tile.source.tileset_id.as_ref(), tile.source.metatile_id),
                    ("johto" | "johto_modern" | "johto_glacier_rail", 1 | 2)
                        | ("kanto", 1 | 0x31 | 0x55)
                        | ("mn_mothlight_exterior", 0xa8)
                )
        });
        // Two actual garden frontages in the medical district enter the
        // near-camera cutaway in the native paired proof. Their foundation
        // may not borrow a repeated atlas glyph from the street (the old
        // pale stippled slab and huge stripe). Authenticate the full facade
        // and the neighboring real floor donor, then lay solid stone at the
        // same zero datum. The building/cutaway remains independently owned.
        let city_foundation=owner=="MnMinneapolis"
            && matches!((door,site.width,site.height),([5,57],8,8)|([25,55],16,8))
            && cells.get(approach).is_some_and(|t| {
                let o=frame.scenery_grid_origin_at(t.column,t.row);
                frame.scenery_map_at(t.column,t.row)==owner
                    && super::new_bark::minneapolis_medical_street(owner,[o.x+t.column as i32,o.y+t.row as i32],t).is_some()
            });
        for i in indices {
            claimed[i] = true;
            let bounds = grid.bounds(i % grid.width, i / grid.width);
            if city_foundation {
                let (w,e,n,s)=bounds;
                let first=mesh.solid.positions.len();
                let origin=frame.scenery_grid_origin_at(cells[i].column,cells[i].row).to_array();
                let local=[origin[0]+cells[i].column as i32,origin[1]+cells[i].row as i32];
                super::new_bark::city_paving::append(&mut mesh.solid,[[w,0.,n],[w,0.,s],[e,0.,s],[e,0.,n]],grid,origin,super::new_bark::GroundMaterial::Path,0);
                let tint=if door==[25,55] {[0.46,0.59,0.60]} else {[0.70,0.60,0.46]};
                let frost=crate::minnesota::snow_at(mesh.snow_ground,owner,[local[0] as f32+0.5,local[1] as f32+0.5])*0.78;
                for color in &mut mesh.solid.colors[first..] {
                    for c in 0..3 { color[c]=(color[c]*tint[c]/[0.72,0.69,0.60][c])*(1.-frost)+[0.79,0.86,0.92][c]*frost; }
                }
            } else if let Some(tile) = sample {
                super::append_top(
                    &mut mesh.textured,
                    bounds.into(),
                    0.,
                    grid.uv(tile.column as usize, tile.row as usize),
                );
            } else {
                let (w, e, n, s) = bounds;
                super::append_solid_quad(
                    &mut mesh.solid,
                    [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]],
                    Vec3::Y.to_array(),
                    [0.32, 0.28, 0.24, 1.],
                );
            }
        }
        let local_snow=crate::minnesota::frame_snow_cover(frame,door_owner,[door[0] as f32*2.,door[1] as f32*2.])>=0.5;
        if leech_care::applies(door_owner,door,site) && leech_care::preimage(frame,cells,grid,site) {
            leech_care::append(mesh,grid,site,paintings,local_snow);
        } else {
            build(mesh, grid, door_owner, door, site, paintings,local_snow);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{IVec2, Vec2, Vec3};
    use crystal_render_api::VisualWorldFrame;

    use super::{GridGeometry, TerrainMeshData};
    use crate::mesh::tests as fixture;
    use crate::profile::CellShape;

    fn mill() -> VisualWorldFrame {
        // The Minneapolis row house keeps a repacked door in its east bay.
        let mut sources = Vec::new();
        for y in 0..8 {
            for x in 0..8 {
                let id = [[0x20, 0x21], [0x37, 0x9e]][y / 4][x / 4];
                let glyph = if (4..6).contains(&x) && y >= 6 {
                    [[0xa0, 0xa1], [0xa2, 0xa3]][y - 6][x - 4]
                } else {
                    0x06
                };
                let mut source = fixture::source_with_tile(id, (x % 4) as u8, (y % 4) as u8, glyph);
                source.tileset_id = if id == 0x9e {
                    "mn_minneapolis_city"
                } else {
                    "kanto"
                }
                .into();
                sources.push(source);
            }
        }
        let mut frame = fixture::frame(8, 8, sources);
        frame.map_id = "MnMinneapolis".into();
        frame
    }

    pub(super) fn render(
        frame: &VisualWorldFrame,
        reserved: &[bool],
    ) -> (TerrainMeshData, Vec<bool>) {
        let count = frame.tiles.len();
        let grid = GridGeometry {
            width: frame.grid_size.x as usize,
            height: frame.grid_size.y as usize,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -32.,
            origin_z: -32.,
        };
        let mut mesh = TerrainMeshData {
            snow_ground:frame.snow_ground,
            footing_heights: vec![0.; count],
            authored_cells: vec![None; count],
            ..Default::default()
        };
        for (i, tile) in frame.tiles.iter().enumerate() {
            if reserved[i] && tile.source.metatile_id == 0x49 {
                mesh.authored_cells[i] = Some(crate::exterior_models::Kind::TimberFence.label());
            }
        }
        let mut claimed = vec![false; count];
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        let mut paintings = super::northstar::Paintings::default();
        super::append_facades(
            &mut mesh,
            frame,
            &cells,
            &vec![CellShape::Flat; count],
            &grid,
            &mut claimed,
            reserved,
            &mut paintings,
        );
        paintings.finish(&mut mesh);
        (mesh, claimed)
    }

    #[test]
    fn route_homes_keep_their_footprints_while_gates_and_cropped_roofs_stay_native() {
        // These four source combinations occur in the hosted Minnesota pack.
        for (owner, location, family, blocks, entrance, lawn) in [
            (
                "MnR02C00R00",
                [11, 11],
                "kanto",
                [0x38, 0x39, 0x3c, 0x3d],
                [0x0b, 0x0c, 0x1b, 0x1c],
                2,
            ),
            (
                "MnR03C00R00",
                [31, 29],
                "johto",
                [0x18, 0x19, 0x16, 0x1e],
                [0x37, 0x38, 0x39, 0x3a],
                0,
            ),
            (
                "MnR06C00R01",
                [9, 13],
                "johto",
                [0x18, 0x19, 0x16, 0x1e],
                [0x37, 0x38, 0x39, 0x3a],
                0,
            ),
            (
                "MnR11C00R03",
                [35, 7],
                "johto",
                [0x2c, 0x2d, 0x2e, 0x2f],
                [0x27, 0x28, 0x29, 0x2a],
                2,
            ),
            (
                "MnR15C00R00",
                [53, 11],
                "kanto",
                [1, 1, 2, 3],
                [0x0b, 0x0c, 0x1b, 0x1c],
                4,
            ),
        ] {
            let mut frame = mill();
            frame.map_id = owner.into();
            frame.grid_origin = IVec2::new(2 * location[0] - 2, 2 * location[1] - 6);
            for tile in &mut frame.tiles {
                let (x, y) = (tile.column as usize, tile.row as usize);
                tile.source.tileset_id = family.into();
                tile.source.metatile_id = blocks[y / 4 * 2 + x / 4];
                tile.source.tile_index = if y >= 6 && (2..4).contains(&x) {
                    entrance[(y - 6) * 2 + x - 2]
                } else {
                    6
                };
            }
            let (mesh, claimed) = render(&frame, &[false; 64]);
            assert_eq!(
                claimed.iter().filter(|&&v| v).count(),
                (8 - lawn) * 8,
                "{owner}"
            );
            assert!(
                mesh.solid.positions.len() > 8000,
                "missing model at {owner}"
            );
            assert_eq!(mesh.rigid_buildings[0].doorway, Vec2::new(-8., 24.));
            assert_eq!(mesh.rigid_paint[0].doorway, mesh.rigid_buildings[0].doorway);
            assert_eq!(mesh.cutaway_links.len(), 1);
            frame.tiles[lawn * 8].source.subtile_column = 3;
            assert!(!render(&frame, &[false; 64]).1.contains(&true), "{owner}");
        }
        let mut gate = mill();
        gate.map_id = "MnTallTaleTrail".into();
        for tile in &mut gate.tiles {
            let (x, y) = (tile.column as usize, tile.row as usize);
            tile.source.tileset_id = "johto".into();
            tile.source.metatile_id = [0x08, 0x09, 0x1a, 0x11][y / 4 * 2 + x / 4];
            tile.source.tile_index = if y >= 6 && (2..4).contains(&x) {
                [0x37, 0x38, 0x39, 0x3a][(y - 6) * 2 + x - 2]
            } else {
                6
            };
        }
        assert!(!render(&gate, &[false; 64]).1.contains(&true));
    }

    #[test]
    fn rochester_runtime_neighborhood_houses_own_exact_source_and_settled_snow() {
        let blocks=[0x08,0x09,0x1a,0x11];
        let glyphs:[[u16;16];4]=[
            [49,50,50,50,65,70,70,70,65,70,70,70,81,82,82,82],
            [50,50,50,52,70,70,70,68,70,70,70,68,82,82,82,84],
            [26,7,7,7,26,7,7,7,26,7,55,56,1,2,57,58],
            [7,7,7,28,7,38,38,28,7,7,7,28,2,2,2,22],
        ];
        for [door_x,door_y] in [[11,17],[15,25],[25,25]] {
            let mut frame=mill();frame.map_id="MnRochester".into();
            frame.grid_origin=IVec2::new(door_x*2-2,door_y*2-6);
            for t in &mut frame.tiles {
                let (x,y)=(t.column as usize,t.row as usize);let q=y/4*2+x/4;
                t.source.tileset_id="johto_modern".into();t.source.metatile_id=blocks[q];
                t.source.tile_index=glyphs[q][y%4*4+x%4];
            }
            let mut actual=Vec::new();
            for snow in [false,true] {
                frame.snow_ground=Some(snow);let (mesh,claimed)=render(&frame,&[false;64]);
                assert!(claimed.iter().all(|&v|v),"missing real Rochester lot [{door_x},{door_y}]");
                assert_eq!(mesh.rigid_buildings.len(),1);
                assert!(mesh.solid.positions.iter().any(|p|p[1] > 20.),"flat painted house is not dimensional");
                assert!(mesh.solid.positions.iter().all(|p|p[0]>=-32.01 && p[0]<=32.01 && p[2]>=-32.01 && p[2]<=32.01));
                let caps=mesh.solid.positions.iter().enumerate().filter(|(i,p)|p[1]>20. && mesh.solid.normals[*i][1]>0.55).map(|(i,p)|(*p,mesh.solid.colors[i])).collect::<Vec<_>>();
                assert!(!caps.is_empty());
                if snow { assert!(caps.iter().any(|(_,c)|c[2]>0.7&&c[2]>=c[1]&&c[1]>=c[0]),"roof lacks real snow cap"); }
                // The roof geometry and entrance stay identical. Low garden
                // displays can legitimately switch from blooms to winter spruce.
                actual.push((mesh.rigid_buildings[0].doorway,caps));
            }
            assert_eq!(actual[0].0,actual[1].0);
            assert_eq!(actual[0].1.iter().map(|(p,_)|*p).collect::<Vec<_>>(),actual[1].1.iter().map(|(p,_)|*p).collect::<Vec<_>>());
            assert_ne!(actual[0].1,actual[1].1);
            frame.grid_origin.x += 4;
            assert!(!render(&frame,&[false;64]).1.contains(&true),"wrong address accepted");
            frame.grid_origin.x -= 4;
            frame.tiles[0].source.tile_index ^= 1;
            assert!(!render(&frame,&[false;64]).1.contains(&true),"stale glyph accepted");
            frame.tiles[0].source.tile_index ^= 1;
            frame.tiles[63].source.metatile_id ^= 1;
            assert!(!render(&frame,&[false;64]).1.contains(&true),"partial facade accepted");
        }
    }
    #[test]
    fn route_two_native_farmhouse_lawn_matches_the_live_snow_climate() {
        let a:[u16;16]=[35,35,35,35,57,35,35,35,5,6,7,7,21,22,23,23];
        let b:[u16;16]=[35,35,35,35,57,35,35,35,7,7,8,9,23,23,24,25];
        let c:[u16;16]=[37,38,50,34,92,23,23,23,15,34,11,12,29,26,27,28];
        let d:[u16;16]=[50,50,40,41,23,23,23,93,10,10,34,31,26,26,26,60];
        let mut frame=mill();frame.map_id="MnR02C00R00".into();frame.grid_origin=IVec2::new(20,16);
        for tile in &mut frame.tiles {let (x,y)=(tile.column as usize,tile.row as usize);let q=y/4*2+x/4;
            tile.source.tileset_id="kanto".into();tile.source.metatile_id=[0x38,0x39,0x3c,0x3d][q];
            tile.source.tile_index=[a,b,c,d][q][y%4*4+x%4];}
        let mut receipts=Vec::new();
        for snow in [false,true] {frame.snow_ground=Some(snow);let (mesh,claimed)=render(&frame,&[false;64]);
            assert_eq!(claimed.iter().filter(|&&q|q).count(),48);
            // Last plinth's bounded horizontal crown and edging geometry
            // stay below the actual cottage, but their pigments follow snow.
            let cap=mesh.solid.positions.iter().enumerate().filter(|(i,p)|mesh.solid.normals[*i][1]>0.99&&p[1]>0.35&&p[1]<0.51).map(|(i,_)|mesh.solid.colors[i]).collect::<Vec<_>>();
            assert!(!cap.is_empty());
            assert!(cap.iter().any(|c|if snow{c[0]>0.64&&c[2]>0.75}else{c[1]>c[0]&&c[2]<0.19}),"farmhouse foundation snow={snow}");
            // Check every low upward face, including the separate authored
            // footing ring above the plinth (0.074..0.211 native cells).
            let ring=mesh.solid.positions.iter().enumerate().filter(|(i,p)|mesh.solid.normals[*i][1]>0.99&&p[1]>0.55&&p[1]<1.8).map(|(i,_)|mesh.solid.colors[i]).collect::<Vec<_>>();
            assert!(!ring.is_empty());
            if snow { assert!(ring.iter().all(|c| !(c[1]>c[0] && c[2]<0.19)), "summer green contact ring on snowy farmhouse"); }
            else { assert!(ring.iter().any(|c| c[1]>c[0] && c[2]<0.19), "clear farmhouse contact ring disappeared"); }
            receipts.push(claimed);
        }assert_eq!(receipts[0],receipts[1]);
    }
    #[test]
    fn prairie_lab_owns_the_full_glasshouse_and_keeps_the_live_threshold() {
        let mut frame = mill();
        frame.map_id = "MnMankato".into();
        frame.grid_origin = IVec2::new(28, 48);
        for tile in &mut frame.tiles {
            let (x, y) = (tile.column as usize, tile.row as usize);
            tile.source.tileset_id = "johto".into();
            tile.source.metatile_id = [0x08, 0x09, 0x1a, 0x11][y / 4 * 2 + x / 4];
            tile.source.tile_index = if y >= 6 && (2..4).contains(&x) {
                [0x37, 0x38, 0x39, 0x3a][(y - 6) * 2 + x - 2]
            } else {
                6
            };
        }
        let (mesh, claimed) = render(&frame, &[false; 64]);
        assert!(claimed.into_iter().all(|cell| cell));
        assert_eq!(mesh.cutaway_links.len(), 1);
        assert_eq!(mesh.rigid_buildings[0].doorway, Vec2::new(-8., 24.));
        assert_eq!(mesh.rigid_paint[0].doorway, mesh.rigid_buildings[0].doorway);
        assert_eq!(
            mesh.textured.uvs,
            [[0.5, 1.], [0.5, 0.75], [0.25, 0.75], [0.25, 1.]]
        );
        assert_eq!(crate::city_lights::collect(&mesh.solid).len(), 2);
        // The ground under the cutaway includes the walkable porch itself.
        // Test every part of the building, including posts rooted at y = 0.
        let structure = mesh.rigid_buildings[0].vertices.clone();
        assert!(
            mesh.solid.positions[..structure.start]
                .iter()
                .all(|p| p[1] == 0.)
        );
        for &[x, y, z] in &mesh.solid.positions[structure] {
            assert!(x.abs() <= 32. && z.abs() <= 32., "off lot at {x}, {y}, {z}");
            if y < 20. && z > 26. {
                assert!(!(-16.0..0.0).contains(&x), "blocked porch at {x}, {y}, {z}");
            }
        }
        let mut occupied = [false; 64];
        occupied[8] = true;
        assert!(!render(&frame, &occupied).1.contains(&true));
        frame.grid_origin.x += 2;
        assert!(!render(&frame, &[false; 64]).1.contains(&true));
        frame.grid_origin.x -= 2;
        frame.tiles[6 * 8 + 2].source.tile_index = 6;
        assert!(!render(&frame, &[false; 64]).1.contains(&true));
    }

    #[test]
    fn mankato_nine_native_homes_are_not_greenhouse_fallbacks() {
        let addresses = [[7, 5], [13, 5], [19, 5], [21, 21], [29, 21],
                         [41, 15], [9, 27], [21, 27], [29, 31]];
        let mut front_models = Vec::new();
        for (index, [x,y]) in addresses.into_iter().enumerate() {
            let mut frame = mill();
            frame.map_id = "MnMankato".into();
            frame.grid_origin = IVec2::new(2*x-2, 2*y-6);
            for tile in &mut frame.tiles {
                let (x,y) = (tile.column as usize, tile.row as usize);
                tile.source.tileset_id = "johto".into();
                tile.source.metatile_id = [0x08,0x09,0x1a,0x11][y/4*2+x/4];
                tile.source.tile_index = if y >= 6 && (2..4).contains(&x) {
                    [0x37,0x38,0x39,0x3a][(y-6)*2+x-2]
                } else { 6 };
            }
            let (mesh, claimed) = render(&frame, &[false;64]);
            assert!(claimed.into_iter().all(|v|v), "Mankato {x},{y}");
            assert!(mesh.authored_cells.iter().all(|cell|
                *cell == Some("northstar/street-front")));
            assert_eq!(mesh.rigid_buildings.len(), 1);
            assert_eq!(mesh.rigid_buildings[0].doorway, Vec2::new(-8., 24.));
            assert!(mesh.footing_heights.iter().all(|y| *y == 0.));
            assert!(!crate::city_lights::collect(&mesh.solid).is_empty());
            if index < 3 {
                let range = mesh.rigid_buildings[0].vertices.clone();
                assert!(mesh.rigid_paint.is_empty(), "no projected raw facade");
                assert!(mesh.solid.positions[range.clone()].iter().all(|&[x,_,z]|
                    x.abs() <= 32. && z.abs() <= 32.));
                front_models.push(mesh.solid.colors[range].to_vec());
            }
            // One malformed cell or a reserved overlapping geometry cell
            // cannot authorize the model despite a known named address.
            frame.tiles[6*8+2].source.tile_index = 6;
            assert!(!render(&frame,&[false;64]).1.contains(&true));
            frame.tiles[6*8+2].source.tile_index = 0x37;
            let mut reserved=[false;64];
            reserved[8]=true;
            assert!(!render(&frame,&reserved).1.contains(&true));
        }
        assert_ne!(front_models[0],front_models[1], "stone and music are not palette clones");
        assert_ne!(front_models[1],front_models[2], "student flats have their own form");
    }

    #[test]
    fn twin_cities_cottages_keep_the_lawn_and_use_the_complete_window_row() {
        for (owner, blocks, first_row) in [
            ("MnMinneapolis", [[0x38, 0x39], [0x3c, 0x3d]], 2),
            ("MnStPaul", [[0x01, 0x01], [0x02, 0x03]], 4),
        ] {
            let mut frame = mill();
            frame.map_id = owner.into();
            for tile in &mut frame.tiles {
                let (x, y) = (tile.column as usize, tile.row as usize);
                tile.source.tileset_id = "kanto".into();
                tile.source.metatile_id = blocks[y / 4][x / 4];
                tile.source.tile_index = if y >= 6 && (2..4).contains(&x) {
                    [[0x0b, 0x0c], [0x1b, 0x1c]][y - 6][x - 2]
                } else {
                    0x23
                };
            }
            let mut reserved = [false; 64];
            reserved[..8 * first_row].fill(true);
            let (mesh, claimed) = render(&frame, &reserved);
            assert_eq!(claimed, reserved.map(|cell| !cell));
            assert_eq!(mesh.rigid_paint[0].doorway, Vec2::new(-8., 24.));
            let top = first_row as f32 / 8.;
            assert_eq!(mesh.textured.uvs[1], [1., top]);
            assert_eq!(mesh.textured.uvs[9], [1., top + 0.25]);
            frame.tiles[63].source.metatile_id = 0x01;
            assert!(!render(&frame, &reserved).1.contains(&true));
        }
    }

    #[test]
    fn service_fronts_require_the_complete_local_sheet_and_entrance() {
        for (owner, family, end) in [
            ("MnWinona", "johto", 0x17),
            ("MnBrainerd", "johto", 0x1b),
            ("MnMoorhead", "johto_modern", 0x1b),
            ("MnBemidji", "johto_modern", 0x33),
            ("MnEly", "kanto", 0x72),
            ("MnStPaul", "kanto", 0x73),
        ] {
            let (blocks, door) = if family == "kanto" {
                ([[0x20, 0x21], [0x7c, end]], [[0x0b, 0x0c], [0x1b, 0x1c]])
            } else {
                ([[0x18, 0x19], [0x1a, end]], [[0x37, 0x38], [0x39, 0x3a]])
            };
            let mut frame = mill();
            frame.map_id = owner.into();
            for tile in &mut frame.tiles {
                let (x, y) = (tile.column as usize, tile.row as usize);
                tile.source.tileset_id = family.into();
                tile.source.metatile_id = blocks[y / 4][x / 4];
                tile.source.tile_index = if y >= 6 && (2..4).contains(&x) {
                    door[y - 6][x - 2]
                } else {
                    6
                };
            }
            let (mesh, claimed) = render(&frame, &[false; 64]);
            assert!(claimed.into_iter().all(|cell| cell), "{owner}");
            assert_eq!(mesh.rigid_paint[0].doorway, Vec2::new(-8., 24.));
            frame.map_id = "VioletCity".into();
            assert!(!render(&frame, &[false; 64]).1.contains(&true));
            frame.map_id = owner.into();
            frame.tiles[50].source.tile_index = 0;
            assert!(!render(&frame, &[false; 64]).1.contains(&true));
        }
    }

    #[test]
    fn complete_mixed_front_keeps_threshold_cutaway_and_paint_together() {
        let mut frame = mill();
        let mut coverage = vec![super::CellCoverageKind::Flat; 64];
        let grid = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -32.,
            origin_z: -32.,
        };
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        super::audit(&frame.map_id, &cells, &grid, &mut coverage);
        assert!(
            coverage
                .iter()
                .all(|&cell| cell == super::CellCoverageKind::Building)
        );
        let (mesh, claimed) = render(&frame, &[false; 64]);
        assert!(claimed.into_iter().all(|cell| cell));
        assert_eq!(mesh.rigid_buildings.len(), 1);
        assert_eq!(mesh.rigid_paint[0].doorway, Vec2::new(8., 24.));
        assert_eq!(mesh.rigid_buildings[0].doorway, mesh.rigid_paint[0].doorway);
        assert_eq!(mesh.cutaway_links.len(), 1);
        assert_eq!(mesh.footing_heights, vec![0.; 64]);
        let lamps = crate::city_lights::collect(&mesh.solid);
        assert_eq!(
            lamps.len(),
            8,
            "two doorway lamps, four side windows, the bow window and the dormer"
        );
        for direction in [Vec3::X, Vec3::NEG_X, Vec3::Z] {
            assert_eq!(
                lamps
                    .iter()
                    .filter(|lamp| lamp.direction.truncate() == direction)
                    .count(),
                if direction == Vec3::Z { 4 } else { 2 }
            );
        }
        assert_eq!(mesh.textured.uvs.len(), 12);
        assert_eq!(
            mesh.textured.uvs[4..8],
            [[0., 0.25], [0., 0.], [1., 0.], [1., 0.25]]
        );
        assert_eq!(
            mesh.textured.uvs[8..],
            [[1., 1.], [1., 0.5], [0., 0.5], [0., 1.]]
        );
        for surface in [&mesh.solid, &mesh.textured] {
            for &[a, b, c] in surface.indices.as_chunks::<3>().0 {
                let [p, q, r] = [a, b, c].map(|i| Vec3::from_array(surface.positions[i as usize]));
                let normal = Vec3::from_array(surface.normals[a as usize]);
                assert!(
                    (q - p).cross(r - p).normalize().dot(normal) > 0.999,
                    "inverted face at {p:?}"
                );
            }
        }
        frame.grid_origin = IVec2::new(10, 24);
        assert_eq!(mesh, render(&frame, &[false; 64]).0);
    }

    #[test]
    fn civic_and_shop_projections_stay_on_the_lot_and_clear_the_entry() {
        let grid = GridGeometry {
            width: 16,
            height: 16,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for (style, setback) in [
            (super::Civic, 1.36),
            (super::Harbor, 1.04),
            (super::Mill, 0.93),
        ] {
            let mut surface = super::SurfaceMeshData::default();
            let site = super::Facade {
                left: 0,
                top: 0,
                width: 16,
                height: 16,
                roof_rows: 4,
                door: 4,
                double: false,
                west_sign: false,
                style,
            };
            super::Structure {
                surface: &mut surface,
                grid: &grid,
                west: 0.,
                south: 0.,
            }
            .frontage(site, 8.08, setback, style == super::Civic);
            assert!(!surface.positions.is_empty());
            for &[x, y, z] in &surface.positions {
                assert!((0.0..=128.).contains(&x) && z <= 0.);
                assert!(
                    x <= 32. || x >= 48. || y >= 21.5,
                    "blocked sign or door at {x}, {y}, {z}"
                );
            }
            for &[a, b, c] in surface.indices.as_chunks::<3>().0 {
                let [p, q, r] = [a, b, c].map(|i| Vec3::from_array(surface.positions[i as usize]));
                let normal = Vec3::from_array(surface.normals[a as usize]);
                assert!((q - p).cross(r - p).normalize().dot(normal) > 0.999);
            }
        }
    }

    #[test]
    fn corner_sign_has_two_unobstructed_read_positions() {
        let base = mill();
        let mut sources = Vec::new();
        for (y, row) in base.tiles.as_chunks::<8>().0.iter().enumerate() {
            sources.extend(row[..4].iter().map(|tile| tile.source.clone()));
            for x in 0..4 {
                let (family, id) = if y < 4 {
                    ("kanto", 0x0d)
                } else {
                    ("mn_minneapolis_city", 0xb9)
                };
                let mut block = fixture::source_with_tile(id, x, (y % 4) as u8, 0x06);
                block.tileset_id = family.into();
                sources.push(block);
            }
            sources.extend(row[4..].iter().map(|tile| tile.source.clone()));
        }
        let mut frame = fixture::frame(12, 8, sources);
        frame.map_id = base.map_id;
        frame.grid_origin = IVec2::new(104, 96);
        let (mesh, claimed) = render(&frame, &[false; 96]);
        assert!(claimed.into_iter().all(|cell| cell));
        assert_eq!(mesh.rigid_buildings[0].doorway, Vec2::new(40., 24.));
        let front = 32. - 8. * 0.44;
        for &[x, y, z] in &mesh.solid.positions {
            assert!(
                x <= 0. || x >= 32. || z <= front || y >= 8. * 1.6 || y == 0.,
                "trim overlaps the sign at {x}, {y}, {z}"
            );
        }
    }

    #[test]
    fn foreign_incomplete_or_occupied_drawings_keep_their_source() {
        for case in 0..5 {
            let mut frame = mill();
            let mut reserved = [false; 64];
            match case {
                0 => frame.map_id = "CeladonCity".into(),
                1 => frame.tiles[63].source.subtile_column = 1,
                2 => frame.tiles[53].source.tile_index = 0,
                3 => reserved[18] = true,
                _ => frame.tiles[27].source.tileset_id = "johto".into(),
            }
            let (mesh, claimed) = render(&frame, &reserved);
            assert!(
                !claimed.contains(&true),
                "unexpected ownership in case {case}"
            );
            assert!(mesh.solid.positions.is_empty() && mesh.textured.positions.is_empty());
        }
    }

    fn fair_booth() -> VisualWorldFrame {
        let mut frame = mill();
        frame.map_id = "MnStateFairgrounds".into();
        for tile in &mut frame.tiles {
            let (family, block) = match (tile.row, tile.column) {
                (0..4, _) => ("johto", 0x49),
                (_, 0..4) => ("mn_state_fair_native", 0x80),
                _ => ("mn_state_fair_native", 0x81),
            };
            tile.source.tileset_id = family.into();
            tile.source.metatile_id = block;
        }
        frame
    }

    #[test]
    fn fair_midway_follows_the_real_counter_address_and_its_cutaway() {
        let mut frame = fair_booth();
        let mut reserved = [false; 64];
        reserved[16..32].fill(true);
        for (x, y, min_height) in [
            (8, 24, 13.),
            (16, 24, 7.),
            (24, 24, 9.),
            (32, 24, 7.),
            (20, 64, 7.),
            (6, 38, 2.),
        ] {
            frame.grid_origin = IVec2::new(x * 2, y * 2 - 4);
            let (mesh, claimed) = render(&frame, &reserved);
            let solid = &mesh.solid;
            assert!(!claimed.contains(&true));
            assert_eq!(solid.cutaway_ranges.len(), 1);
            assert_eq!(solid.cutaway_ranges[0], 0..solid.positions.len());
            assert_eq!(crate::city_lights::collect(solid).len(), 2);
            let peak = solid.positions.iter().map(|p| p[1]).fold(0., f32::max) / 8.;
            assert!(
                peak > min_height && peak < min_height + 1.,
                "{x},{y} height {peak}"
            );
            if y == 24 {
                assert!(
                    solid
                        .uvs
                        .iter()
                        .any(|uv| uv[1] == crate::city_lights::UV_BASE + 2.)
                );
            }
            for &[_, height, depth] in &solid.positions {
                if height > 2.84 * 8. {
                    assert!((-16.0..=0.0).contains(&depth), "vendor aisle at {x},{y}");
                }
            }
        }
    }

    #[test]
    fn fair_quiz_counter_respects_the_exact_u_and_open_attendant_cells() {
        // Original 80 [COUNTER,FLOOR,COUNTER,COUNTER] and
        // 81 [FLOOR,COUNTER,COUNTER,COUNTER]. The quiz host stands in
        // the left central FLOOR at (9,24), right central FLOOR is open.
        let grid = GridGeometry {
            width: 8, height: 8, tile_width: 8., tile_height: 8.,
            origin_x: 0., origin_z: 0.,
        };
        let mut surface = super::SurfaceMeshData::default();
        super::midway::quiz_counter(&mut super::Structure {
            surface: &mut surface, grid: &grid, west: 0., south: 0.,
        });
        assert!(surface.positions.len() > 200);
        for &[x,y,z] in &surface.positions {
            let (x,y,d)=(x/8.,y/8.,-z/8.);
            assert!((0.0..=8.).contains(&x));
            if y < 1. {
                assert!((0.0..=4.).contains(&d), "counter leaves original front course");
                assert!(d <= 2. || x < 2. || x > 6.,
                    "ground-supported fitting intrudes into resident floor: {x},{y},{d}");
                assert!(y <= 0.72);
            } else {
                assert!(d > 3.5 && d < 4.5 && y <= 2.8,
                    "rear sign overhangs actor's face or course: {x},{y},{d}");
            }
        }
    }

    #[test]
    fn fair_wheel_canopy_keeps_attendant_head_out_of_the_forward_roof() {
        // Native x9,y24 actor's center is three 8px cells north of the
        // south edge of the counter; the new front edge is behind this
        // center. Other vendors and the rear roof course are unchanged.
        assert!(super::fair_canopy_front([8,24]) > 3.0);
        assert!(super::fair_canopy_front([8,24]) < 4.01);
        assert_eq!(super::fair_canopy_front([86,58]),1.54);
        assert_eq!(super::fair_canopy_front([16,24]),1.54);
    }

    #[test]
    fn fair_booths_keep_the_serving_gap_open() {
        let mut frame = fair_booth();
        let (mesh, claimed) = render(&frame, &[false; 64]);
        assert!(
            !claimed.contains(&true),
            "all original counter cells stay in place"
        );
        assert_eq!(mesh.solid.cutaway_ranges.len(), 1);
        assert_eq!(crate::city_lights::collect(&mesh.solid).len(), 2);
        let mut occupied = [false; 64];
        occupied[16..32].fill(true);
        assert_eq!(
            render(&frame, &occupied).0.solid.positions.len(),
            mesh.solid.positions.len()
        );
        occupied[33] = true;
        assert!(render(&frame, &occupied).0.solid.positions.is_empty());
        // Every box must be on the wall strip (-16..0), an end post
        // (outside -16..16) or the southern counter (16..32).
        for corners in mesh.solid.positions.as_chunks::<24>().0 {
            assert!(
                corners.iter().all(|p| (-16.0..=0.0).contains(&p[2]))
                    || corners.iter().all(|p| p[2] >= 16.)
                    || corners.iter().all(|p| p[0] <= -16.)
                    || corners.iter().all(|p| p[0] >= 16.)
            );
        }
        frame.tiles[61].source.metatile_id = 0x82;
        assert!(render(&frame, &[false; 64]).0.solid.positions.is_empty());
    }
}
