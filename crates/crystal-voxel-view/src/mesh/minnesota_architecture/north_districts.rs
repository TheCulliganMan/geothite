//! Hand-built northern public buildings. Match every native source subtile
//! and the actual door address; never infer a building from forest colour.
use super::*;
mod details;
mod duluth;
mod heritage;
mod institutions;
mod outfitters;

#[derive(Clone, Copy)]
struct Lot {
    owner: &'static str,
    bank: &'static str,
    wall: u16,
    door: u16,
    address: [i32; 2],
    width: usize,
    depth: usize,
    offset: usize,
    kind: Kind,
}
#[derive(Clone, Copy)]
enum Kind {
    Grain,
    Locks,
    Harbor,
    Hatchery,
    Observatory,
    Canoe,
    Portage,
    LoggingMuseum,
    Millwright,
    Library,
    Cabin,
    Weather,
    Tackle,
    Warming,
    Cafe,
}
const LOTS: &[Lot] = &[
    Lot {
        owner: "MnMoorhead",
        bank: "johto_modern",
        wall: 0x88,
        door: 0x8a,
        address: [19, 31],
        width: 10,
        depth: 6,
        offset: 5,
        kind: Kind::Grain,
    },
    Lot {
        owner: "MnBrainerd",
        bank: "mn_outdoor_johto_stairs",
        wall: 0x96,
        door: 0x97,
        address: [35, 19],
        width: 6,
        depth: 4,
        offset: 1,
        kind: Kind::Locks,
    },
    Lot {
        owner: "MnGrandMarais",
        bank: "mn_marais_shore",
        wall: 0x95,
        door: 0x97,
        address: [31, 5],
        width: 6,
        depth: 4,
        offset: 1,
        kind: Kind::Harbor,
    },
    Lot {
        owner: "MnLeechLake",
        bank: "mn_headwaters",
        wall: 0xa5,
        door: 0xa4,
        address: [19, 13],
        width: 8,
        depth: 6,
        offset: 3,
        kind: Kind::Hatchery,
    },
    Lot {
        owner: "MnMilleLacs",
        bank: "mn_headwaters",
        wall: 0xa5,
        door: 0xa4,
        address: [17, 7],
        width: 8,
        depth: 6,
        offset: 3,
        kind: Kind::Observatory,
    },
    Lot {
        owner: "MnDetroitLakes",
        bank: "mn_detroit_lakes_glacier_rail",
        wall: 0x96,
        door: 0x90,
        address: [7, 17],
        width: 6,
        depth: 4,
        offset: 5,
        kind: Kind::Canoe,
    },
    Lot {
        owner: "MnEly",
        bank: "mn_ely_snow",
        wall: 0x85,
        door: 0x8e,
        address: [21, 27],
        width: 6,
        depth: 4,
        offset: 1,
        kind: Kind::Portage,
    },
    Lot {
        owner: "MnGrandRapids",
        bank: "mn_winter_grand_rapids",
        wall: 0x11,
        door: 0x1a,
        address: [15, 11],
        width: 8,
        depth: 6,
        offset: 3,
        kind: Kind::LoggingMuseum,
    },
    Lot {
        owner: "MnGrandRapids",
        bank: "mn_winter_grand_rapids",
        wall: 0x11,
        door: 0x1a,
        address: [27, 11],
        width: 8,
        depth: 6,
        offset: 3,
        kind: Kind::Millwright,
    },
    Lot {
        owner: "MnGrandRapids",
        bank: "mn_winter_grand_rapids",
        wall: 0x11,
        door: 0x1a,
        address: [21, 17],
        width: 4,
        depth: 4,
        offset: 1,
        kind: Kind::Library,
    },
    Lot {
        owner: "MnGrandRapids",
        bank: "mn_winter_grand_rapids",
        wall: 0x11,
        door: 0x1a,
        address: [35, 17],
        width: 4,
        depth: 4,
        offset: 1,
        kind: Kind::Cabin,
    },
    Lot {
        owner: "MnInternationalFalls",
        bank: "mn_international_falls",
        wall: 0x11,
        door: 0x1a,
        address: [37, 9],
        width: 6,
        depth: 6,
        offset: 3,
        kind: Kind::Weather,
    },
    Lot {
        owner: "MnInternationalFalls",
        bank: "mn_international_falls",
        wall: 0x11,
        door: 0x1a,
        address: [43, 9],
        width: 4,
        depth: 4,
        offset: 1,
        kind: Kind::Tackle,
    },
    Lot {
        owner: "MnInternationalFalls",
        bank: "mn_international_falls",
        wall: 0x11,
        door: 0x1a,
        address: [35, 21],
        width: 4,
        depth: 4,
        offset: 1,
        kind: Kind::Warming,
    },
    Lot {
        owner: "MnInternationalFalls",
        bank: "mn_international_falls",
        wall: 0x11,
        door: 0x1a,
        address: [43, 21],
        width: 6,
        depth: 4,
        offset: 3,
        kind: Kind::Cafe,
    },
];
fn legacy(lot: Lot) -> bool {
    matches!(lot.owner, "MnGrandRapids" | "MnInternationalFalls")
}
fn block_id(lot: Lot, x: usize, y: usize, height: usize) -> u16 {
    if legacy(lot) && y < 4 {
        0x08
    } else if y / 4 == height / 4 - 1 && x / 4 == lot.offset / 2 {
        lot.door
    } else {
        lot.wall
    }
}
fn source_match(s: &VisualTileSource, lot: Lot, id: u16) -> bool {
    if legacy(lot)
        && s.metatile_id == id
        && matches!(s.tileset_id.as_ref(), "johto" | "johto_modern")
    {
        return true;
    }
    (s.metatile_id == id && s.tileset_id.as_ref() == lot.bank)
        || (lot.owner == "MnEly" && s.metatile_id == id && s.tileset_id.as_ref() == "kanto")
}
pub(super) fn locate(
    cells: &[&VisualTile],
    grid: &GridGeometry,
    tile: &VisualTile,
    owner: &str,
) -> Option<Facade> {
    let left = tile.column as usize;
    let top = tile.row as usize;
    for &lot in LOTS.iter().filter(|lot| lot.owner == owner) {
        let (width, height) = (lot.width * 2, lot.depth * 2);
        let door = lot.offset * 2;
        if left + width > grid.width || top + height > grid.height {
            continue;
        }
        let whole = (0..height).all(|y| {
            (0..width).all(|x| {
                let s = &cells[(top + y) * grid.width + left + x].source;
                let id = block_id(lot, x, y, height);
                usize::from(s.subtile_column) == x % 4
                    && usize::from(s.subtile_row) == y % 4
                    && source_match(s, lot, id)
            })
        });
        if whole {
            return Some(Facade {
                left,
                top,
                width,
                height,
                roof_rows: 0,
                door,
                double: false,
                west_sign: false,
                style: Civic,
            });
        }
    }
    None
}
pub(super) fn address(owner: &str, door: [i32; 2], site: Facade) -> bool {
    LOTS.iter().any(|lot| {
        lot.owner == owner
            && lot.address == door
            && lot.width * 2 == site.width
            && lot.depth * 2 == site.height
    })
}

const BLUE: Paint = [0.06, 0.28, 0.43];
const TEAL: Paint = [0.09, 0.42, 0.43];
const GLASS: Paint = [0.26, 0.61, 0.69];
const ZINC: Paint = [0.60, 0.66, 0.67];
const RED: Paint = [0.58, 0.18, 0.12];
const CEDAR: Paint = [0.58, 0.34, 0.17];
const SNOW: Paint = [0.88, 0.94, 0.98];

fn lit(h: &mut Structure, owner: usize, x: [f32; 2], y: [f32; 2], d: [f32; 2], color: Paint) {
    let start = h.surface.positions.len();
    h.block(x, y, d, color);
    let end = h.surface.positions.len();
    city_lights::mark_window(h.surface, start..end, owner, false);
}
fn window(h: &mut Structure, owner: usize, x: f32, y: f32, width: f32, height: f32, d: f32) {
    h.block([x, x + width], [y, y + height], [d - 0.08, d + 0.12], IRON);
    lit(
        h,
        owner,
        [x + 0.12, x + width - 0.12],
        [y + 0.12, y + height - 0.12],
        [d - 0.10, d],
        GLASS,
    );
    h.block(
        [x + width * 0.5 - 0.055, x + width * 0.5 + 0.055],
        [y + 0.10, y + height - 0.10],
        [d - 0.13, d - 0.075],
        CREAM,
    );
    h.block(
        [x - 0.08, x + width + 0.08],
        [y - 0.09, y + 0.08],
        [d - 0.20, d + 0.13],
        STONE,
    );
}
/// Recessed actual doorway, not a decorative black rectangle on the wall.
fn shell(
    h: &mut Structure,
    owner: usize,
    w: f32,
    d: f32,
    c: f32,
    height: f32,
    wall: Paint,
    trim: Paint,
) {
    let front = 1.35;
    let back = d - 0.25;
    h.block([0.24, w - 0.24], [0., 0.33], [0.18, back + 0.08], SLATE);
    for (x0, x1) in [(0.34, c - 0.94), (c + 0.94, w - 0.34)] {
        h.block([x0, x1], [0.31, height], [front, back], wall);
    }
    h.block([c - 0.94, c + 0.94], [2.85, height], [front, back], wall);
    h.block([c - 0.94, c + 0.94], [0.33, 2.85], [2.12, back], IRON);
    for x in [c - 0.94, c + 0.78] {
        h.block([x, x + 0.16], [0.31, 2.9], [1.15, 1.65], trim);
    }
    h.block([c - 0.98, c + 0.98], [2.81, 3.04], [1.06, 1.67], trim);
    lit(
        h,
        owner,
        [c - 0.67, c - 0.11],
        [0.92, 2.48],
        [1.96, 2.10],
        GLASS,
    );
    lit(
        h,
        owner,
        [c + 0.11, c + 0.67],
        [0.92, 2.48],
        [1.96, 2.10],
        GLASS,
    );
    h.block([c - 0.08, c + 0.08], [0.48, 2.61], [1.88, 2.10], trim);
    h.block([c - 0.96, c + 0.96], [0.15, 0.35], [0.15, 2.11], STONE);
    h.block(
        [0.27, w - 0.27],
        [height - 0.22, height + 0.04],
        [1.18, back + 0.1],
        trim,
    );
    let mut x = 0.8;
    while x + 1.45 < w - 0.5 {
        if x + 1.45 < c - 1.10 || x > c + 1.10 {
            window(h, owner, x, 1.25, 1.45, 1.55, front);
        }
        x += 2.15;
    }
    // Fine masonry courses on the visible side, not texture billboards.
    for a in 1..(height * 2.) as usize {
        let y = a as f32 * 0.5;
        h.block([w - 0.34, w - 0.30], [y, y + 0.035], [front, back], trim);
    }
}
fn gable(h: &mut Structure, w: f32, d: f32, y: f32, rise: f32, roof: Paint, snow: bool) {
    let x0 = 0.15;
    let x1 = w - 0.15;
    let mid = w * 0.5;
    let f = 0.78;
    let b = d - 0.10;
    // Front/back solid gable triangles have a tiny flat ridge.
    for (dep, rev) in [(f, false), (b, true)] {
        let mut p = [
            [x0, y, dep],
            [x1, y, dep],
            [mid + 0.035, y + rise, dep],
            [mid - 0.035, y + rise, dep],
        ];
        if rev {
            p.reverse();
        }
        h.panel(p, roof);
    }
    for (a, z0, q, z1) in [(x0, y, mid, y + rise), (mid, y + rise, x1, y)] {
        h.panel(
            [[a, z0, f], [q, z1, f], [q, z1, b], [a, z0, b]],
            if snow { SNOW } else { roof },
        );
        h.panel(
            [[a, z0 - 0.16, f], [q, z1 - 0.16, f], [q, z1, f], [a, z0, f]],
            IRON,
        );
    }
    for i in 0..(d - 1.) as usize {
        let a = f + i as f32 * 0.9;
        let b = (a + 0.055).min(d - 0.10);
        if b <= a {
            break;
        }
        for (x, y0, q, y1) in [(x0, y, mid, y + rise), (mid, y + rise, x1, y)] {
            h.panel(
                [
                    [x, y0 + 0.03, a],
                    [q, y1 + 0.03, a],
                    [q, y1 + 0.03, b],
                    [x, y0 + 0.03, b],
                ],
                if snow { STONE } else { IRON },
            );
        }
    }
    h.block(
        [mid - 0.10, mid + 0.10],
        [y + rise - 0.02, y + rise + 0.17],
        [f, b],
        if snow { SNOW } else { roof },
    );
    details::eaves(h, w, d, y, snow);
}
fn ring(h: &mut Structure, c: [f32; 2], y0: f32, r0: f32, y1: f32, r1: f32, color: Paint) {
    const N: usize = 16;
    for n in 0..N {
        let a = n as f32 * std::f32::consts::TAU / N as f32;
        let b = (n + 1) as f32 * std::f32::consts::TAU / N as f32;
        let p = |a: f32, y: f32, r: f32| [c[0] + r * a.cos(), y, c[1] + r * a.sin()];
        h.panel(
            [p(a, y0, r0), p(b, y0, r0), p(b, y1, r1), p(a, y1, r1)],
            color,
        );
    }
}
fn silo(h: &mut Structure, c: [f32; 2], r: f32, height: f32, snow: bool) {
    ring(h, c, 0.3, r, height, r, ZINC);
    for y in [0.42, 1.9, 3.45, 5.0, height - 0.15] {
        if y < height {
            ring(h, c, y, r + 0.04, y + 0.12, r + 0.04, SLATE);
        }
    }
    ring(
        h,
        c,
        height,
        r + 0.06,
        height + 1.45,
        0.18,
        if snow { SNOW } else { BLUE },
    );
    h.block(
        [c[0] - 0.13, c[0] + 0.13],
        [height + 1.40, height + 1.63],
        [c[1] - 0.13, c[1] + 0.13],
        ZINC,
    );
    for x in [c[0] - 0.28, c[0] + 0.28] {
        h.block(
            [x - 0.045, x + 0.045],
            [0.7, height + 0.1],
            [c[1] - r - 0.14, c[1] - r - 0.04],
            IRON,
        );
    }
    for n in 0..(height * 2.) as usize {
        let y = 0.7 + n as f32 * 0.5;
        if y < height {
            h.block(
                [c[0] - 0.28, c[0] + 0.28],
                [y, y + 0.06],
                [c[1] - r - 0.14, c[1] - r - 0.04],
                IRON,
            );
        }
    }
    for n in 0..8 {
        let a = n as f32 * std::f32::consts::TAU / 8.;
        let p = [
            c[0] + (r + 0.045) * a.cos(),
            4.40_f32.min(height - 0.2),
            c[1] + (r + 0.045) * a.sin(),
        ];
        let q = [p[0], height, p[2]];
        details::beam(h, p, q, 0.026, SLATE);
        details::beam(
            h,
            [p[0], height + 0.055, p[2]],
            [c[0] + 0.19 * a.cos(), height + 1.47, c[1] + 0.19 * a.sin()],
            0.025,
            if snow { STONE } else { SLATE },
        );
    }
}
fn sawtooth(h: &mut Structure, w: f32, d: f32, y: f32, snow: bool, owner: usize) {
    for i in 0..3 {
        let x0 = 0.18 + i as f32 * (w - 0.36) / 3.;
        let x1 = 0.18 + (i + 1) as f32 * (w - 0.36) / 3.;
        h.panel(
            [
                [x0, y, 0.9],
                [x1, y + 1.6, 0.9],
                [x1, y + 1.6, d - 0.1],
                [x0, y, d - 0.1],
            ],
            if snow { SNOW } else { BLUE },
        );
        h.panel(
            [
                [x0, y, 0.9],
                [x1, y, 0.9],
                [x1, y + 1.6, 0.9],
                [x1 - 0.025, y + 1.6, 0.9],
            ],
            ZINC,
        );
        // Rear triangle closes the structure when the camera rotates.
        h.panel(
            [
                [x1, y, d - 0.1],
                [x0, y, d - 0.1],
                [x1 - 0.025, y + 1.6, d - 0.1],
                [x1, y + 1.6, d - 0.1],
            ],
            ZINC,
        );
        h.block(
            [x1 - 0.065, x1 + 0.065],
            [y + 1.53, y + 1.74],
            [0.84, d - 0.1],
            if snow { SNOW } else { IRON },
        );
        h.block(
            [x0 - 0.05, x0 + 0.08],
            [y - 0.17, y + 0.03],
            [0.86, d - 0.1],
            IRON,
        );
        for n in 1..(d - 1.) as usize {
            let z = 0.90 + n as f32 * 0.74;
            if z < d - 0.16 {
                details::beam(
                    h,
                    [x0, y + 0.025, z],
                    [x1, y + 1.625, z],
                    0.026,
                    if snow { STONE } else { SLATE },
                );
            }
        }
        let start = h.surface.positions.len();
        h.panel(
            [
                [x1, y, d - 0.1],
                [x1, y, 0.9],
                [x1, y + 1.6, 0.9],
                [x1, y + 1.6, d - 0.1],
            ],
            GLASS,
        );
        let end = h.surface.positions.len();
        city_lights::mark_window(h.surface, start..end, owner, false);
        h.block(
            [x1 - 0.05, x1 + 0.05],
            [y + 0.75, y + 0.83],
            [0.94, d - 0.13],
            IRON,
        );
        for n in 1..4 {
            let a = 0.9 + (d - 1.) * n as f32 / 4.;
            h.block(
                [x1 - 0.04, x1 + 0.04],
                [y, y + 1.62],
                [a - 0.06, a + 0.06],
                IRON,
            );
        }
    }
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    owner: &str,
    door: [i32; 2],
    site: Facade,
) -> bool {
    let Some(lot) = LOTS
        .iter()
        .find(|lot| lot.owner == owner && lot.address == door)
    else {
        return false;
    };
    let snow = crate::minnesota::snow_at(
        mesh.snow_ground,
        owner,
        [door[0] as f32 * 2., door[1] as f32 * 2.],
    ) >= 0.5;
    let (west, _, _, _) = grid.bounds(site.left, site.top);
    let (_, _, _, south) = grid.bounds(site.left + site.width - 1, site.top + site.height - 1);
    let start = mesh.solid.positions.len();
    let mut h = Structure {
        surface: &mut mesh.solid,
        grid,
        west,
        south,
    };
    let (w, d, c) = (site.width as f32, site.height as f32, site.door as f32 + 1.);
    match lot.kind {
        Kind::Grain => {
            // Historic Red River elevator: a masonry weighing office fronts
            // two functional zinc grain bins and one tall square headhouse.
            // The loading bay is closed scenery, not a false extra warp.
            shell(&mut h,start,w,d,c,3.75,[0.46,0.22,0.12],CREAM);
            h.block([0.18,w-0.18],[3.72,3.95],[0.76,d-0.1],if snow{SNOW}else{SLATE});
            for (x,height) in [(3.7,7.3),(w-3.7,7.9)] {silo(&mut h,[x,d-3.6],2.63,height,snow);}
            let a=w*0.5-2.35;let b=w*0.5+2.35;let z0=d-5.95;let z1=d-0.55;
            let siding=[0.67,0.52,0.29];let dark=[0.35,0.25,0.15];
            h.block([a,b],[3.82,9.45],[z0,z1],siding);
            for i in 0..9{let x=a+0.18+i as f32*0.49;h.block([x,x+0.05],[3.84,9.43],[z0-0.035,z0+0.03],dark);}
            for x in [a+0.10,b-0.25]{h.block([x,x+0.15],[3.81,9.52],[z0-0.06,z0+0.13],CREAM);}
            h.block([a-0.12,b+0.12],[9.38,9.58],[z0-0.14,z1+0.12],SLATE);
            let m=(a+b)*0.5;let roof=if snow{SNOW}else{SLATE};
            h.panel([[a-0.17,9.58,z0-0.18],[m,10.85,z0-0.18],[m,10.85,z1+0.15],[a-0.17,9.58,z1+0.15]],roof);
            h.panel([[m,10.85,z0-0.18],[b+0.17,9.58,z0-0.18],[b+0.17,9.58,z1+0.15],[m,10.85,z1+0.15]],roof);
            for depth in [z0-0.13,z1+0.08]{h.panel([[a,9.55,depth],[b,9.55,depth],[m,10.8,depth],[m,10.8,depth]],siding);}
            h.block([m-0.07,m+0.07],[10.81,10.94],[z0-0.18,z1+0.15],ZINC);
            // Upper inspection louvers and roof-linked covered conveyors.
            for px in [m-1.35,m+0.35] {h.block([px,px+1.0],[8.32,9.12],[z0-0.08,z0+0.04],IRON);
                for y in [8.46,8.62,8.78,8.94]{h.block([px+0.06,px+0.94],[y,y+0.05],[z0-0.13,z0-0.06],ZINC);}}
            for (x,y) in [(3.7,8.35),(w-3.7,8.95)] {
                let start=if x<m {a+0.08}else{b-0.08};
                details::beam(&mut h,[x,y,d-3.6],[start,8.83,d-3.6],0.40,SLATE);
                details::beam(&mut h,[x,y+0.24,d-3.6],[start,9.07,d-3.6],0.18,if snow{SNOW}else{ZINC});
            }
            // Side receiving bay with slatted closed shutter, thick lintel
            // and concrete loading plinth entirely inside original lot.
            h.block([1.02,4.48],[0.34,2.82],[1.22,1.39],IRON);
            for y in 0..11 {let p=0.44+y as f32*0.20;h.block([1.18,4.32],[p,p+0.09],[1.13,1.24],ZINC);}
            h.block([0.92,4.58],[2.77,2.99],[0.72,1.42],CREAM);
            h.block([1.01,4.49],[0.22,0.38],[0.44,1.31],STONE);
            // Copper plaque and protected actual centered threshold.
            h.block([c-3.1,c+3.1],[3.04,3.63],[0.92,1.35],CREAM);
            h.block([c-2.9,c+2.9],[3.12,3.55],[0.78,0.94],BLUE);
        }
        Kind::Locks => {
            institutions::append(&mut h, false, snow, w, d);
        }
        Kind::Harbor => {
            outfitters::append(&mut h, true, snow, w, d);
        }
        Kind::Hatchery => {
            shell(&mut h, start, w, d, c, 4.3, [0.67, 0.72, 0.66], TEAL);
            // Glass sawtooth lab, deep tanks and vent housings above.
            sawtooth(&mut h, w, d, 4.3, snow, start);
            for x in [2.5, w - 2.5] {
                silo(&mut h, [x, d - 2.5], 1.22, 5.55, snow);
            }
            for x in [1.0, w - 3.4] {
                h.block([x, x + 2.4], [0.35, 0.86], [0.55, 1.22], BLUE);
                h.block([x + 0.12, x + 2.28], [0.85, 0.96], [0.65, 1.12], GLASS);
            }
        }
        Kind::Observatory => {
            shell(&mut h, start, w, d, c, 4.05, CREAM, BLUE);
            h.block(
                [0.12, w - 0.12],
                [3.98, 4.24],
                [0.76, d - 0.1],
                if snow { SNOW } else { SLATE },
            );
            let center = [w / 2., d / 2. + 0.5];
            ring(&mut h, center, 4.24, 4.25, 4.7, 4.25, BLUE);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_2 / 8.;
                let b = (i + 1) as f32 * std::f32::consts::FRAC_PI_2 / 8.;
                ring(
                    &mut h,
                    center,
                    4.7 + 4.25 * a.sin(),
                    4.25 * a.cos(),
                    4.7 + 4.25 * b.sin(),
                    (4.25 * b.cos()).max(0.02),
                    if snow && i >= 3 { SNOW } else { BLUE },
                );
            }
            // Real raised meridian housing follows the dome's south face.
            for i in 0..7 {
                let a = (i as f32 + 0.5) * std::f32::consts::FRAC_PI_2 / 8.;
                let y = 4.7 + 4.25 * a.sin();
                let z = center[1] - 4.25 * a.cos();
                h.block(
                    [center[0] - 0.55, center[0] + 0.55],
                    [y - 0.10, y + 0.58],
                    [z - 0.14, z + 0.10],
                    IRON,
                );
            }
            details::dome_ribs(&mut h, center, 4.25, snow);
        }
        Kind::Canoe => {
            shell(&mut h, start, w, d, c, 4.25, CEDAR, CREAM);
            gable(&mut h, w, d, 4.25, 1.25, SPRUCE, snow);
            h.block([0.6, w - 3.1], [3.33, 3.98], [0.84, 1.33], IRON);
            // A shallow wall-mounted cedar canoe with pointed bow/stern.
            let a = 0.95;
            let b = w - 3.45;
            let m = (a + b) * 0.5;
            h.panel(
                [
                    [a, 3.85, 0.73],
                    [b, 3.85, 0.73],
                    [m + 1.8, 3.41, 0.68],
                    [m - 1.8, 3.41, 0.68],
                ],
                GOLD,
            );
            h.block([a, b], [3.79, 3.90], [0.55, 0.77], CEDAR);
        }
        Kind::Portage => {
            outfitters::append(&mut h, false, snow, w, d);
        }
        Kind::LoggingMuseum => {
            super::visitor_center::sculpted_hall(&mut h, false, snow, w, d);
        }
        Kind::Millwright => {
            shell(&mut h, start, w, d, c, 4.8, RED, ZINC);
            sawtooth(&mut h, w, d, 4.8, snow, start);
            // Functional-looking mill wheel on the east bay.
            let center = [w - 2.1, 2.0];
            for n in 0..12 {
                let a = n as f32 * std::f32::consts::TAU / 12.;
                let b = (n + 1) as f32 * std::f32::consts::TAU / 12.;
                let p = |a: f32, r: f32| [center[0] + a.cos() * r, center[1] + a.sin() * r, 0.45];
                h.panel([p(a, 1.54), p(b, 1.54), p(b, 1.8), p(a, 1.8)], CEDAR);
                h.panel(
                    [p(a, 0.20), p(a + 0.10, 0.20), p(a + 0.08, 1.54), p(a, 1.54)],
                    TIMBER,
                );
            }
            h.block(
                [center[0] - 0.22, center[0] + 0.22],
                [1.78, 2.22],
                [0.25, 0.80],
                ZINC,
            );
        }
        Kind::Library => {
            shell(&mut h, start, w, d, c, 4.15, CREAM, BLUE);
            gable(&mut h, w, d, 4.15, 1.3, BLUE, snow);
            // Brass open-book plaque above the actual threshold.
            h.panel(
                [
                    [c - 1.2, 3.32, 0.8],
                    [c, 3.48, 0.65],
                    [c, 3.89, 0.65],
                    [c - 1.2, 3.74, 0.8],
                ],
                STONE,
            );
            h.panel(
                [
                    [c, 3.48, 0.65],
                    [c + 1.2, 3.32, 0.8],
                    [c + 1.2, 3.74, 0.8],
                    [c, 3.89, 0.65],
                ],
                CREAM,
            );
        }
        Kind::Cabin => {
            shell(&mut h, start, w, d, c, 3.95, CEDAR, CREAM);
            gable(&mut h, w, d, 3.95, 1.3, RED, snow);
            h.block([w - 1.5, w - 0.65], [3.5, 5.3], [d - 1.35, d - 0.48], SLATE);
            h.block(
                [w - 1.64, w - 0.51],
                [5.3, 5.48],
                [d - 1.49, d - 0.34],
                STONE,
            );
        }
        Kind::Weather => {
            institutions::append(&mut h, true, snow, w, d);
        }
        Kind::Tackle => {
            shell(&mut h, start, w, d, c, 4.15, BLUE, CREAM);
            gable(&mut h, w, d, 4.15, 1.30, SLATE, snow);
            h.canopy([0.7, w - 0.55], 3.4, 1.35, TEAL, 7);
            for y in [0.4, 0.85] {
                h.block([w - 1.8, w - 0.62], [y, y + 0.4], [0.45, 1.0], CEDAR);
            }
        }
        Kind::Warming => {
            shell(&mut h, start, w, d, c, 4.1, TIMBER, CREAM);
            gable(&mut h, w, d, 4.1, 1.7, RED, snow);
            h.block([w - 1.5, w - 0.7], [4.1, 6.25], [d - 2.6, d - 1.8], RED);
            h.block(
                [w - 1.62, w - 0.58],
                [6.25, 6.45],
                [d - 2.72, d - 1.68],
                IRON,
            );
            for x in [0.8, w - 1.4] {
                lit(
                    &mut h,
                    start,
                    [x, x + 0.55],
                    [2.25, 2.93],
                    [0.79, 1.07],
                    GOLD,
                );
            }
        }
        Kind::Cafe => {
            shell(&mut h, start, w, d, c, 4.3, CREAM, RED);
            gable(&mut h, w, d, 4.3, 1.13, RED, snow);
            h.canopy([0.45, w - 0.45], 3.4, 1.5, RED, 10);
            // A lit coffee cup crest.
            ring(&mut h, [c, 1.2], 4.3, 0.36, 4.85, 0.49, CREAM);
            lit(
                &mut h,
                start,
                [c - 0.3, c + 0.3],
                [3.45, 3.77],
                [0.29, 0.45],
                GOLD,
            );
        }
    }
    if !matches!(
        lot.kind,
        Kind::LoggingMuseum | Kind::Locks | Kind::Weather | Kind::Harbor | Kind::Portage
    ) {
        details::finish(&mut h, start, lot.kind, w, d, c, snow);
    }
    if matches!(lot.kind, Kind::Weather) {
        institutions::weather_motion(mesh, grid, west, south, w, d, snow);
    }
    let end = mesh.solid.positions.len();
    let range = start..end;
    mesh.solid.cutaway_ranges.push(range.clone());
    mesh.depth_coverage_solid_ranges.push(range.clone());
    mesh.rigid_buildings
        .push(super::super::rigid_buildings::Building {
            vertices: range,
            doorway: Vec2::new(west + c * grid.tile_width, south - grid.tile_height * 0.5),
        });
    super::super::mark_authored_rect(
        mesh,
        grid,
        [site.left, site.top, site.width, site.height],
        "north-city-public",
    );
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests as fixture;
    use bevy::prelude::IVec2;

    #[test]
    fn northern_public_buildings_own_exact_native_lot_and_three_dimensions() {
        for &lot in LOTS {
            let (width, depth) = (lot.width * 2, lot.depth * 2);
            let mut sources = Vec::new();
            for y in 0..depth {
                for x in 0..width {
                    let id = block_id(lot, x, y, depth);
                    let mut s = fixture::source_with_tile(id, (x % 4) as u8, (y % 4) as u8, 6);
                    s.tileset_id = lot.bank.into();
                    sources.push(s);
                }
            }
            let mut frame = fixture::frame(width as u32, depth as u32, sources);
            frame.map_id = lot.owner.into();
            frame.grid_origin = IVec2::new(
                (lot.address[0] - lot.offset as i32) * 2,
                (lot.address[1] + 1 - lot.depth as i32) * 2,
            );
            let (mesh, claimed) = super::super::tests::render(&frame, &vec![false; width * depth]);
            assert!(claimed.iter().all(|c| *c), "{}", lot.owner);
            assert_eq!(mesh.rigid_buildings.len(), 1, "{}", lot.owner);
            let range = mesh.rigid_buildings[0].vertices.clone();
            let points = &mesh.solid.positions[range.clone()];
            assert!(points.len() > 500, "{}", lot.owner);
            assert!(points.iter().all(|v| v.iter().all(|x| x.is_finite())));
            assert!(points.iter().any(|v| v[1] > 5.0 * 8.));
            if lot.owner=="MnMoorhead" {
                // Two lower bins remain distinct from one tall central
                // elevator. The receiving bay and conveyor stay in the
                // complete existing frontage, never the real walking court.
                assert!(points.iter().any(|p|p[1]>80.));
                assert!(points.iter().filter(|p|p[1]>80.).all(|p|(25. ..=72.).contains(&p[0])));
                assert!(points.iter().all(|p|p[0]>=-32. && p[0]<=128. && p[2]>=-32. && p[2]<=64.));
            }
            assert_eq!(
                mesh.rigid_buildings[0].doorway.x,
                -32. + (lot.offset as f32 * 2. + 1.) * 8.
            );
            assert!(
                mesh.authored_cells
                    .iter()
                    .all(|cell| *cell == Some("north-city-public"))
            );
            frame.grid_origin.x += 2;
            assert!(
                !super::super::tests::render(&frame, &vec![false; width * depth])
                    .1
                    .contains(&true)
            );
            frame.grid_origin.x -= 2;
            frame.tiles[width + 1].source.subtile_row = 3;
            assert!(
                !super::super::tests::render(&frame, &vec![false; width * depth])
                    .1
                    .contains(&true)
            );
        }
    }
}

// The bridge deck remains the native four-subtile-wide east-west roadway.
// Only original collision WALL courses are replaced by dimensional steel.
#[derive(Clone, Copy)]
struct Landmark {
    owner: &'static str,
    bank: &'static str,
    at: [i32; 2],
    span: [usize; 2],
    kind: u8,
}
const LANDMARKS: &[Landmark] = &[
    Landmark {
        owner: "MnBrainerd",
        bank: "mn_outdoor_johto_stairs",
        at: [54, 32],
        span: [4, 6],
        kind: 0,
    },
    Landmark {
        owner: "MnBemidji",
        bank: "mn_winter_bemidji",
        at: [16, 30],
        span: [8, 6],
        kind: 1,
    },
    Landmark {
        owner: "MnDuluth",
        bank: "mn_duluth_expanded",
        at: [64, 50],
        span: [8, 4],
        kind: 2,
    },
    Landmark {
        owner: "MnDuluth",
        bank: "mn_duluth_expanded",
        at: [62, 48],
        span: [2, 2],
        kind: 3,
    },
    Landmark {
        owner: "MnDuluth",
        bank: "mn_duluth_expanded",
        at: [72, 50],
        span: [2, 2],
        kind: 3,
    },
];
fn landmark_id(l: Landmark, y: usize) -> u16 {
    match l.kind {
        0 | 1 => 5,
        2 if y < 4 => 0x41,
        2 => 0x49,
        _ => 0x0a,
    }
}
fn landmark_source(l: Landmark, s: &VisualTileSource, x: usize, y: usize) -> bool {
    s.metatile_id == landmark_id(l, y)
        && (s.tileset_id.as_ref() == l.bank
            || match l.kind {
                0 => s.tileset_id.as_ref() == "johto",
                2 | 3 => matches!(s.tileset_id.as_ref(), "johto" | "johto_modern"),
                _ => false,
            })
        && s.subtile_column as usize == x % 4
        && s.subtile_row as usize == y % 4
}
fn brace(h: &mut Structure, a: [f32; 2], b: [f32; 2], d: f32, width: f32, color: Paint) {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = (dx * dx + dy * dy).sqrt();
    let (x, y) = (-dy * width / len, dx * width / len);
    let p = [
        [a[0] - x, a[1] - y, d],
        [b[0] - x, b[1] - y, d],
        [b[0] + x, b[1] + y, d],
        [a[0] + x, a[1] + y, d],
    ];
    h.panel(p, color);
    let mut back = p.map(|[x, y, z]| [x, y, z + 0.18]);
    back.reverse();
    h.panel(back, color);
    for i in 0..4 {
        let a = p[i];
        let b = p[(i + 1) % 4];
        h.panel(
            [a, b, [b[0], b[1], b[2] + 0.18], [a[0], a[1], a[2] + 0.18]],
            SLATE,
        );
    }
}
fn landmark_plot(
    l: Landmark,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) -> Option<[usize; 4]> {
    let tile = cells.iter().find(|tile| {
        frame.scenery_map_at(tile.column, tile.row) == l.owner && {
            let o = frame.scenery_grid_origin_at(tile.column, tile.row);
            [o.x + tile.column as i32, o.y + tile.row as i32] == l.at.map(|x| x * 2)
        }
    })?;
    let (left, top) = (tile.column as usize, tile.row as usize);
    let [width, height] = l.span.map(|x| x * 2);
    if left + width > g.width || top + height > g.height {
        return None;
    }
    (0..height)
        .all(|y| {
            (0..width).all(|x| {
                let t = cells[(top + y) * g.width + left + x];
                landmark_source(l, &t.source, x, y)
                    && frame.scenery_map_at(t.column, t.row) == l.owner
            })
        })
        .then_some([left, top, width, height])
}
fn blocked(l: Landmark, y: usize, height: usize) -> bool {
    l.kind != 2 || y < 2 || y >= height - 2
}
/// Reserve verified source lots before generic live-object lookup masks or
/// claims their cells. The central lift deck stays available to native terrain.
pub(in crate::mesh) fn reserve_landmarks(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) {
    duluth::reserve(frame, cells, g, reserved);
    heritage::reserve(frame, cells, g, reserved);
    for &l in LANDMARKS {
        let Some([left, top, width, height]) = landmark_plot(l, frame, cells, g) else {
            continue;
        };
        if (0..height)
            .filter(|&y| blocked(l, y, height))
            .any(|y| (0..width).any(|x| reserved[(top + y) * g.width + left + x]))
        {
            continue;
        }
        for y in (0..height).filter(|&y| blocked(l, y, height)) {
            reserved[(top + y) * g.width + left..(top + y) * g.width + left + width].fill(true);
        }
    }
}
pub(in crate::mesh) fn append_landmarks(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    duluth::append(mesh, frame, cells, g, claimed);
    heritage::append(mesh, frame, cells, g, claimed);
    for &l in LANDMARKS {
        let Some([left, top, width, height]) = landmark_plot(l, frame, cells, g) else {
            continue;
        };
        let occupied = (0..height).filter(|&y| blocked(l, y, height)).any(|y| {
            (0..width).any(|x| {
                let i = (top + y) * g.width + left + x;
                claimed[i] || mesh.authored_cells.get(i).is_some_and(Option::is_some)
            })
        });
        if occupied {
            continue;
        }
        let (west, _, _, _) = g.bounds(left, top);
        let (_, _, _, south) = g.bounds(left + width - 1, top + height - 1);
        let snow =
            crate::minnesota::snow_at(mesh.snow_ground, l.owner, l.at.map(|x| 2. * x as f32))
                >= 0.5;
        let (w, d) = (width as f32, height as f32);
        let start = mesh.solid.positions.len();
        let mut h = Structure {
            surface: &mut mesh.solid,
            grid: g,
            west,
            south,
        };
        let mut bridge_parts = Vec::new();
        match l.kind {
            0 => {
                // Raised cylindrical city tank on four cross-braced iron legs.
                h.block([0.12, w - 0.12], [0., 0.3], [0.12, d - 0.12], STONE);
                let c = [w / 2., d / 2.];
                for x in [1.45, w - 1.45] {
                    for z in [d / 2. - 2.45, d / 2. + 2.45] {
                        h.block(
                            [x - 0.21, x + 0.21],
                            [0.3, 6.9],
                            [z - 0.21, z + 0.21],
                            SLATE,
                        );
                        h.block(
                            [x - 0.45, x + 0.45],
                            [0.28, 0.70],
                            [z - 0.45, z + 0.45],
                            ZINC,
                        );
                    }
                }
                for z in [d / 2. - 2.45, d / 2. + 2.45] {
                    brace(&mut h, [1.45, 1.], [w - 1.45, 6.5], z, 0.09, IRON);
                    brace(&mut h, [w - 1.45, 1.], [1.45, 6.5], z, 0.09, IRON);
                }
                ring(&mut h, c, 5.45, 1.4, 6.8, 3.25, SLATE);
                ring(&mut h, c, 6.8, 3.25, 9.65, 3.25, BLUE);
                ring(&mut h, c, 7.15, 3.29, 7.36, 3.29, CREAM);
                ring(
                    &mut h,
                    c,
                    9.65,
                    3.29,
                    10.85,
                    0.14,
                    if snow { SNOW } else { SLATE },
                );
                h.block(
                    [c[0] - 0.16, c[0] + 0.16],
                    [10.72, 11.15],
                    [c[1] - 0.16, c[1] + 0.16],
                    ZINC,
                );
                details::water_tower(&mut h, c);
            }
            1 => {
                // Historic logging sled, end-grain courses, carved woodsman.
                h.block([0.08, w - 0.08], [0., 0.36], [0.08, d - 0.08], STONE);
                for z in [2.7, d - 2.7] {
                    h.block([0.72, w * 0.63], [0.36, 0.62], [z - 0.22, z + 0.22], IRON);
                    h.block([0.45, 1.08], [0.62, 0.93], [z - 0.24, z + 0.24], IRON);
                    h.block([1.35, w * 0.61], [0.72, 1.0], [z - 0.23, z + 0.23], CEDAR);
                }
                for (i, cy) in [(4, 1.68), (3, 2.70), (2, 3.72)] {
                    for n in 0..i {
                        let x = 1.75 + n as f32 * 1.62 + (4 - i) as f32 * 0.81;
                        let a = 3.25;
                        let b = d - 3.25;
                        for j in 0..12 {
                            let t = j as f32 * std::f32::consts::TAU / 12.;
                            let u = (j + 1) as f32 * std::f32::consts::TAU / 12.;
                            let p = |a: f32, z: f32| [x + a.cos() * 0.75, cy + a.sin() * 0.75, z];
                            h.panel(
                                [p(t, a), p(u, a), p(u, b), p(t, b)],
                                if j % 3 == 0 { TIMBER } else { CEDAR },
                            );
                        }
                        // concentric end-grain discs facing south
                        for (r, col) in
                            [(0.74, TIMBER), (0.58, CREAM), (0.36, CEDAR), (0.21, CREAM)]
                        {
                            for j in 0..12 {
                                let t = j as f32 * std::f32::consts::TAU / 12.;
                                let u = (j + 1) as f32 * std::f32::consts::TAU / 12.;
                                let z = a - 0.03 * (1. - r);
                                h.panel(
                                    [
                                        [x, cy, z],
                                        [x + r * t.cos(), cy + r * t.sin(), z],
                                        [x + r * u.cos(), cy + r * u.sin(), z],
                                        [x + 0.001, cy, z],
                                    ],
                                    col,
                                );
                            }
                        }
                    }
                }
                let x = w - 3.5;
                let z = d / 2.;
                h.block([x - 1.3, x + 1.3], [0.35, 0.7], [z - 1.1, z + 1.1], SLATE);
                for off in [-0.65, 0.65] {
                    h.block(
                        [x + off - 0.40, x + off + 0.40],
                        [0.7, 2.5],
                        [z - 0.47, z + 0.47],
                        BLUE,
                    );
                    h.block(
                        [x + off - 0.45, x + off + 0.45],
                        [0.7, 1.18],
                        [z - 0.79, z + 0.51],
                        TIMBER,
                    );
                }
                h.block([x - 1.15, x + 1.15], [2.5, 4.8], [z - 0.65, z + 0.65], RED);
                for i in 0..4 {
                    let y = 2.6 + i as f32 * 0.55;
                    h.block(
                        [x - 1.17, x + 1.17],
                        [y, y + 0.11],
                        [z - 0.68, z + 0.68],
                        TIMBER,
                    );
                }
                h.block(
                    [x - 0.68, x + 0.68],
                    [4.8, 6.0],
                    [z - 0.63, z + 0.63],
                    CREAM,
                );
                h.block(
                    [x - 0.62, x + 0.62],
                    [4.8, 5.18],
                    [z - 0.74, z - 0.59],
                    TIMBER,
                );
                h.block([x - 0.83, x + 0.83], [5.9, 6.23], [z - 0.77, z + 0.77], RED);
                h.block(
                    [x - 0.60, x + 0.60],
                    [6.23, 6.58],
                    [z - 0.55, z + 0.55],
                    RED,
                );
                h.block(
                    [x + 1.5, x + 1.68],
                    [1.2, 6.4],
                    [z - 0.20, z + 0.20],
                    TIMBER,
                );
                h.block(
                    [x + 1.65, x + 2.5],
                    [5.35, 6.35],
                    [z - 0.26, z + 0.26],
                    ZINC,
                );
                details::woodsman(&mut h, x, z);
            }
            2 => {
                for dep in [0.22, d - 1.75] {
                    // Permanent concrete channel edge, capped granite piers and
                    // small marine clearance lamps. The low stone/rail geometry
                    // must never dissolve with the overhead cutaway.
                    h.block([0., w], [0., 0.20], [dep, dep + 1.53], STONE);
                    h.block([0., w], [0.20, 0.34], [dep, dep + 1.53], [0.63, 0.65, 0.63]);
                    for x in [0.20, w - 1.95] {
                        h.block(
                            [x, x + 1.75],
                            [0.04, 0.51],
                            [dep, dep + 1.53],
                            [0.49, 0.51, 0.49],
                        );
                        h.block(
                            [x + 0.08, x + 1.67],
                            [0.51, 0.58],
                            [dep + 0.08, dep + 1.45],
                            [0.72, 0.72, 0.65],
                        );
                        // Brass capped steel mooring post and inset lamp: fixed
                        // on the blocked native channel edge, not on roadway.
                        let xx = x + 0.87;
                        h.block(
                            [xx - 0.13, xx + 0.13],
                            [0.58, 0.87],
                            [dep + 0.08, dep + 0.34],
                            SLATE,
                        );
                        h.block(
                            [xx - 0.18, xx + 0.18],
                            [0.86, 0.93],
                            [dep + 0.04, dep + 0.38],
                            GOLD,
                        );
                        lit(
                            &mut h,
                            start,
                            [xx - 0.12, xx + 0.12],
                            [0.66, 0.81],
                            [dep + 0.035, dep + 0.085],
                            if dep < 1.0 { RED } else { GLASS },
                        );
                    }
                    // Split low continuous rail from the tall movable steel.
                    h.block(
                        [0.24, w - 0.24],
                        [1.04, 1.16],
                        [dep + 0.49, dep + 0.61],
                        BLUE,
                    );
                    for n in 1..w as usize {
                        let x = n as f32;
                        h.block(
                            [x - 0.045, x + 0.045],
                            [0.34, 1.11],
                            [dep + 0.47, dep + 0.63],
                            ZINC,
                        );
                    }
                    for x in [0.35, w - 1.8] {
                        let tower_start = h.surface.positions.len();
                        details::lattice_tower(&mut h, x, dep, snow);
                        bridge_parts.push(tower_start..h.surface.positions.len());
                    }
                    bridge_parts.extend(details::sculpted_span(&mut h, 1.25, w - 1.25, dep));
                    // Slim deck suspension rods connect the travelling
                    // span to the fixed native rail; do not mask the road.
                    for i in 0..6 {
                        let rod_start = h.surface.positions.len();
                        let x = 1.45 + i as f32 * (w - 2.9) / 6.;
                        h.block(
                            [x - 0.055, x + 0.055],
                            [1.15, 4.75],
                            [dep + 0.08, dep + 0.19],
                            IRON,
                        );
                        bridge_parts.push(rod_start..h.surface.positions.len());
                    }
                }
                // Twin crossbars well above the native walking surface.
                for x in [0.55, w - 1.45] {
                    let cross_start = h.surface.positions.len();
                    // Open cross-tie at the top of the towers, not a wide
                    // opaque blue slab over the road. The braces occupy
                    // only high clearance; native road remains untouched.
                    for yy in [8.95, 9.65] {
                        details::beam(
                            &mut h,
                            [x + 0.45, yy, 0.25],
                            [x + 0.45, yy, d - 0.25],
                            0.095,
                            IRON,
                        );
                    }
                    details::beam(
                        &mut h,
                        [x + 0.45, 8.95, 0.25],
                        [x + 0.45, 9.65, d - 0.25],
                        0.055,
                        ZINC,
                    );
                    details::beam(
                        &mut h,
                        [x + 0.45, 9.65, 0.25],
                        [x + 0.45, 8.95, d - 0.25],
                        0.055,
                        ZINC,
                    );
                    lit(
                        &mut h,
                        start,
                        [x + 0.16, x + 0.76],
                        [5.6, 6.02],
                        [0.06, 0.27],
                        GOLD,
                    );
                    bridge_parts.push(cross_start..h.surface.positions.len());
                }
                // Suspended operator cabin's base is above actor head height.
                let cabin_start = h.surface.positions.len();
                h.block(
                    [w / 2. - 1.15, w / 2. + 1.15],
                    [5.0, 6.65],
                    [d - 1.85, d - 0.22],
                    BLUE,
                );
                window(&mut h, start, w / 2. - 0.82, 5.34, 1.64, 0.84, d - 1.87);
                h.block(
                    [w / 2. - 1.27, w / 2. + 1.27],
                    [6.65, 6.86],
                    [d - 1.97, d - 0.12],
                    if snow { SNOW } else { IRON },
                );
                bridge_parts.push(cabin_start..h.surface.positions.len());
            }
            _ => {
                h.block([0.25, w - 0.25], [0., 0.4], [0.25, d - 0.25], STONE);
                for x in [0.55, w - 0.75] {
                    h.block([x, x + 0.2], [0.4, 2.8], [1.05, 2.95], BLUE);
                }
                h.block([0.72, w - 0.72], [0.55, 2.1], [1.25, 2.75], SLATE);
                for y in [0.7, 1.12, 1.54, 1.96] {
                    h.block([0.70, w - 0.70], [y, y + 0.08], [1.13, 2.87], ZINC);
                }
                h.block(
                    [0.45, w - 0.45],
                    [2.65, 2.9],
                    [0.8, 3.2],
                    if snow { SNOW } else { IRON },
                );
            }
        }
        let range = start..mesh.solid.positions.len();
        if l.kind == 2 {
            mesh.solid
                .cutaway_ranges
                .extend(bridge_parts.iter().cloned());
            // Only complete individual steel members/panel bays reveal.
            // The true source triangle-ray test can fade a near rod or bay
            // without dissolving the entire foreground or distant towers.
            // Do not use a body-depth aperture (it sliced steel and tower
            // feet); native deck, low rail and masonry stay wholly opaque.
        } else {
            mesh.solid.cutaway_ranges.push(range.clone());
            mesh.depth_coverage_solid_ranges.push(range.clone());
        }
        mesh.rigid_buildings
            .push(super::super::rigid_buildings::Building {
                vertices: range,
                doorway: Vec2::new(west + w * g.tile_width / 2., south - g.tile_height / 2.),
            });
        for y in 0..height {
            if blocked(l, y, height) {
                for x in 0..width {
                    claimed[(top + y) * g.width + left + x] = true;
                }
                super::super::mark_authored_rect(
                    mesh,
                    g,
                    [left, top + y, width, 1],
                    "north-city-landmark",
                );
            }
        }
    }
}

#[cfg(test)]
#[test]
fn northern_landmarks_exactly_keep_public_bridge_deck_walkable() {
    use crate::mesh::tests as fixture;
    for &l in LANDMARKS {
        let [w, d] = l.span.map(|x| x * 2);
        let mut sources = Vec::new();
        for y in 0..d {
            for x in 0..w {
                let mut s =
                    fixture::source_with_tile(landmark_id(l, y), (x % 4) as u8, (y % 4) as u8, 6);
                s.tileset_id = l.bank.into();
                sources.push(s);
            }
        }
        let mut f = fixture::frame(w as u32, d as u32, sources);
        f.map_id = l.owner.into();
        f.grid_origin = bevy::prelude::IVec2::new(l.at[0] * 2, l.at[1] * 2);
        let g = GridGeometry {
            width: w,
            height: d,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; w * d],
            ..Default::default()
        };
        let mut claimed = vec![false; w * d];
        let mut reserved = vec![false; w * d];
        reserve_landmarks(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut reserved);
        for y in 0..d {
            let expect = blocked(l, y, d);
            assert!(reserved[y * w..(y + 1) * w].iter().all(|&v| v == expect));
        }
        append_landmarks(
            &mut mesh,
            &f,
            &f.tiles.iter().collect::<Vec<_>>(),
            &g,
            &mut claimed,
        );
        assert_eq!(mesh.rigid_buildings.len(), 1);
        if l.kind == 2 {
            use bevy::prelude::Vec3;
            use crate::occluder_fade as fade;
            assert_eq!(mesh.solid.cutaway_ranges.len(), 35);
            assert!(mesh.depth_coverage_solid_ranges.is_empty());
            let (opaque, groups) = fade::prepare(mesh.solid.clone());
            assert_eq!(groups.len(), 35);
            assert!(!opaque.indices.is_empty());
            assert!(opaque.positions.iter().any(|p| p[1] == 0.));
            assert!(fade::prepared_reveal_policies(&groups).iter().all(|&(coverage, depth, _)| !coverage && !depth));
            // Central suspension rod: from the south-facing camera toward
            // the road's centre. Only this one real near rod is occluding;
            // rear truss, the four towers, both crossbars and all far bays
            // must remain independently opaque. No source ray hits a root,
            // deck or low rail because they are not reveal groups at all.
            let start = Vec3::new(64., 20., 80.);
            let end = Vec3::new(64., 20., 32.);
            let hit: Vec<_> = groups.iter().filter(|g| fade::prepared_source_blocks(g, start, end)).collect();
            assert_eq!(hit.len(), 1);
            let (low, high) = fade::prepared_bounds(std::slice::from_ref(hit[0])).unwrap();
            assert!(high.x - low.x < 1.0 && low.z > 56. && high.z < 64.);
        }
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|v| v.iter().all(|n| n.is_finite()))
        );
        for y in 0..d {
            let should_claim = l.kind != 2 || y < 2 || y >= d - 2;
            assert!(
                claimed[y * w..(y + 1) * w]
                    .iter()
                    .all(|&v| v == should_claim)
            );
        }
    }
}
