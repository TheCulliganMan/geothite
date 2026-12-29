//! Five floor department store: physical purpose-specific products and
//! continuous original counter runs. Every stock case is on an exact
//! native WALL/MART_SHELF/COUNTER footprint; no walkable prop or new stair.
use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::Quat;

use super::{GridGeometry, Kit, Paint, Plan, Plot, TerrainMeshData, Vec3, VisualWorldFrame};
use super::{append_quad, finish, link, plans};
use crate::mesh::housewares::{self, Stand};
const DARK:Paint=[0.09,0.14,0.19];
const BRASS:Paint=[0.75,0.50,0.18];
const IVORY:Paint=[0.80,0.79,0.63];
fn index(p: &Plan) -> Option<usize> {
    match p.map.as_str() {
        "MnMinneapolisDepartmentStore1F" => Some(0),
        "MnMinneapolisDepartmentStore2F" => Some(1),
        "MnMinneapolisDepartmentStore3F" => Some(2),
        "MnMinneapolisDepartmentStore4F" => Some(3),
        "MnMinneapolisDepartmentStore5F" => Some(4),
        _ => None,
    }
}
fn palette(i:usize)->(Paint,Paint){[([0.42,0.28,0.16],[0.27,0.48,0.55]),([0.50,0.67,0.67],[0.20,0.47,0.52]),([0.47,0.31,0.15],[0.43,0.30,0.54]),([0.38,0.48,0.27],[0.58,0.68,0.34]),([0.38,0.49,0.55],[0.12,0.36,0.52])][i]}
pub(super) fn wall(k:&mut Kit<'_>,p:&Plan)->bool{
    let Some(i)=index(p) else{return false;};
    if k.plot.role!=b'W'{return false;}
    let (body,trim)=palette(i);
    let rear=k.plot.z<2;
    let front=k.plot.z+2>=p.height;
    let h=if rear{if k.plot.z==0{28.}else{25.}}else if front{2.5}else{5.4};
    let start=k.mesh.solid.positions.len();
    k.block([0.,16.,0.,1.4,0.,16.],DARK);
    k.block([0.,16.,1.4,h-0.65,0.35,15.65],body);
    k.block([0.,16.,h-0.65,h,0.,16.],trim);
    if rear{
        // The actual native sign, shelf or window picture stays readable
        // on the rear-facing wall, with a proper raised brass sill.
        k.block([0.6,15.4,7.3,23.1,15.65,15.85],DARK);
        if k.plot.z==1 && k.plot.row>=2 && p.role(k.plot.x,0)==b'W' {
            let (u0,_,v0,_)=k.grid.uv(k.plot.column,k.plot.row-2);
            let (_,u1,_,v1)=k.grid.uv(k.plot.column+1,k.plot.row+1);
            let pts=[[1.,8.,15.87],[15.,8.,15.87],[15.,22.5,15.87],[1.,22.5,15.87]].map(|v|k.point(v));
            append_quad(&mut k.mesh.textured,pts,[0.,0.,1.],[[u0,v1],[u1,v1],[u1,v0],[u0,v0]],[1.;4]);
        }else{k.front([1.,15.,8.0,22.5,15.87]);}
        for x in [0.2,15.0]{k.block([x,x+0.65,6.8,23.55,15.65,15.99],BRASS);}
        k.block([0.,16.,6.8,7.4,15.6,15.99],IVORY);
    }else{
        k.block([0.,16.,1.8,2.4,15.66,15.96],BRASS);
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
pub(super) fn floor(k:&mut Kit<'_>,p:&Plan)->bool{
    if index(p).is_none()||!matches!(k.plot.role,b'C'|b'D'|b'S'){return false;}
    // A complete case run gets its real display below. The source artwork
    // remains as fallback if a camera crops a whole fixture's extent.
    k.top(0.025);
    true
}
#[derive(Clone,Copy)]
struct Group {rect:[usize;4],role:u8}
fn groups(p:&Plan)->Vec<Group>{
    if index(p).is_none(){return vec![];}
    let mut used=vec![false;p.width*p.height];let mut out=Vec::new();
    for z in 0..p.height{for x in 0..p.width{
        let role=p.role(x,z);if used[z*p.width+x]||!matches!(role,b'C'|b'D'|b'S'){continue;}
        let xlimit=if role==b'C'{4}else{2};
        let mut w=1;
        while w<xlimit&&x+w<p.width&&!used[z*p.width+x+w]&&p.role(x+w,z)==role{w+=1;}
        let mut h=1;
        while h<2&&z+h<p.height&&(x..x+w).all(|xx|!used[(z+h)*p.width+xx]&&p.role(xx,z+h)==role){h+=1;}
        for zz in z..z+h{for xx in x..x+w{used[zz*p.width+xx]=true;}}
        out.push(Group{rect:[x,z,w,h],role});
    }}
    out
}
struct Department {
    placard: &'static str,
    samples: [&'static str; 4],
    companion: [&'static str; 4],
}

const LEVELS: [Department; 5] = [
    Department {
        placard: "Level1",
        samples: ["mplsBallPair", "storePack", "cord", "mplsMist"],
        companion: ["storeLantern", "rolledMap", "storeFlasks", "storeChest"],
    },
    Department {
        placard: "Level2",
        samples: ["vials", "firstAid", "medicine", "storeFlasks"],
        companion: ["mplsMist", "Vitamins", "firstAid", "storeLetters"],
    },
    Department {
        placard: "Level3",
        samples: ["magnets", "mplsCarbon", "storeChest", "toolbox"],
        companion: ["mplsCarbon", "nest", "storePack", "storeRolls"],
    },
    Department {
        placard: "Level4",
        samples: ["Balance", "Mortar", "Vitamins", "storePreserves"],
        companion: ["storeFlasks", "Vitamins", "storeRolls", "tins"],
    },
    Department {
        placard: "Level5",
        samples: ["discs", "mplsCases", "storeLetters", "mplsCases"],
        companion: ["mplsCases", "discs", "discs", "storeChest"],
    },
];

// These are addresses within the source plan. In particular the fifth-floor
// register faces away from the open centre of the listening booth.
fn counter(i: usize, x: usize, z: usize) -> (&'static str, f32) {
    match (i, x, z) {
        (0, 9, 1) | (2, 5, 1) => ("storeLedger", -FRAC_PI_2),
        (0, 12, 1) | (2, 8, 1) => ("storeCounter", FRAC_PI_2),
        (0, 10, 2) => ("mplsBallPair", 0.),
        (2, 6, 2) => ("magnets", 0.),
        (0, 11, 2) | (2, 7, 2) => ("storeRegister", 0.),
        (0, 12, 2) | (2, 8, 2) => ("storeChime", 0.),
        (1 | 3, 13, 4) | (4, 8, 4) => ("storeRegister", PI),
        (1 | 3, 15, 4) | (4, 9, 4) => ("storeChime", PI),
        (1, 14, 4) => ("firstAid", PI),
        (3, 14, 4) => ("Mortar", PI),
        (4, 7, 4) => ("discs", PI),
        (_, _, 4) => ("storeEnd", PI),
        (4, 9, 5) => ("storeCounter", FRAC_PI_2),
        (_, _, 5) | (1, 12, 6) => ("storeCounter", -FRAC_PI_2),
        (1, 13, 7) => ("storeFlasks", 0.),
        (1, 14, 7) | (4, 7, 6) => ("storeWriting", 0.),
        (1, 15, 7) | (4, 9, 6) => ("storeSprig", 0.),
        (4, 8, 6) => ("mplsCases", 0.),
        _ => ("storeEnd", 0.),
    }
}

fn furnishing(p: &Plan, level: usize, plot: &Plot) -> Option<(Stand, Quat)> {
    let (x, z) = (plot.x, plot.z);
    if plot.role == b'C' {
        let (item, angle) = counter(level, x, z);
        return Some((Stand::counter(item)?, Quat::from_rotation_y(angle)));
    }
    let stock = &LEVELS[level];
    let name = match (level, x, z) {
        (2, 12, 6) => "mplsCarbon",
        (2, 13, 6) => "magnets",
        (2, 14, 6) => "storePack",
        (2, 15, 6) => "storeRolls",
        (3, 6 | 13, 4 | 6) => "Mortar",
        (3, 12, 6) => "storeFlasks",
        (3, 7 | 14, 4 | 6) => "storeRolls",
        (3, 15, 6) => "Vitamins",
        (_, _, 1) => stock.samples[x % 4],
        _ if plot.role == b'S' => stock.companion[(x + z) % 4],
        _ => stock.samples[(x + z) % 4],
    };
    let turn = match (level, x, z) {
        (1, 3 | 7, 4 | 5) | (2, 5, 4..=7) => -FRAC_PI_2,
        (1, 15, 5 | 6) => FRAC_PI_2,
        _ => 0.,
    };
    let stand = Stand::stocked(&p.map, name, z == 1, z != 1 && z % 2 == 1)?;
    Some((stand, Quat::from_rotation_y(turn)))
}

pub(super) fn append(mesh: &mut TerrainMeshData, grid: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|plot| &plans()[plot.plan]) else { return };
    let Some(level) = index(p) else { return };
    let floor = &LEVELS[level];
    let unit = housewares::unit(grid);
    for group in groups(p) {
        let Some(parts) = link::group(mesh, grid, plots, group.role, group.rect) else { continue };
        let [x, z, width, depth] = group.rect;
        if group.role == b'D' && width == 2 && depth == 2 {
            let start = mesh.solid.positions.len();
            let k = link::model(mesh, grid, &parts, finish(&p.style));
            let at = Vec3::from_array(k.point([8., 0.051, 8.]));
            let samples = if (x + z) % 4 == 0 { floor.companion } else { floor.samples };
            if Stand::island(&mut k.mesh.solid, at, unit, floor.placard, samples) {
                k.mesh.solid.cutaway_ranges.push(start..k.mesh.solid.positions.len());
                continue;
            }
        }
        for plot in parts {
            let Some((stand, turn)) = furnishing(p, level, plot) else { continue };
            let (west, _, north, _) = grid.bounds(plot.column, plot.row);
            let at = Vec3::new(west, 0., north) + Vec3::new(8., 0.051, 8.) * unit;
            let start = mesh.solid.positions.len();
            stand.attach(&mut mesh.solid, at, unit, turn);
            mesh.solid.cutaway_ranges.push(start..mesh.solid.positions.len());
        }
    }
}
/// Same axial wing wayfinding floor on all departments, on the actual
/// $04 walking surface. 5F's existing classic listening-bay runner is
/// retained and this dimensional surface adopts its source position.
pub(super) fn runner_floor(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,g:&GridGeometry){
    let Some(p)=plans().iter().find(|p|p.map==frame.map_id.as_ref()) else{return;};
    let Some(kind)=index(p) else{return;};
    if !frame.source_map_size_core_tiles.is_some_and(|s|s.x==28&&s.y==12){return;}
    let(_,trim)=palette(kind);
    for tile in frame.tiles.iter(){
        let (col,row)=(tile.column as usize,tile.row as usize);
        if col>=g.width||row>=g.height||tile.priority{continue;}
        let(sx,sz)=(frame.grid_origin.x+col as i32,frame.grid_origin.y+row as i32);
        if sx<0||sz<0{continue;}
        let(x,z)=(sx as usize/2,sz as usize/2);
        if !matches!(x,16|17)||!(2..=7).contains(&z)||p.cell(x,z)!=Some((4,b'.')){continue;}
        let s=&tile.source;
        if s.tileset_id.as_ref()!=p.bank||s.metatile_id!=4||usize::from(s.subtile_column)!=sx as usize%4||usize::from(s.subtile_row)!=sz as usize%4||frame.boundary_warps.iter().any(|v|v.x==x as i32&&v.y==z as i32){continue;}
        let i=row*g.width+col;
        if mesh.authored_cells[i].is_some()||mesh.footing_heights[i].abs()>0.05*g.tile_height{continue;}
        let(w,e,n,s)=g.bounds(col,row);
        let h=0.12*g.tile_height/8.;
        let paint=[crate::scenery_finish::ATLAS_PAINT_UV;4];
        let color=[trim[0],trim[1],trim[2],1.];
        append_quad(&mut mesh.solid,[[w,h,n],[w,h,s],[e,h,s],[e,h,n]],[0.,1.,0.],paint,color);
        if sx%4==0||sx%4==3{
            let (a,b)=if sx%4==0{(w+(e-w)*0.12,w+(e-w)*0.22)}else{(e-(e-w)*0.22,e-(e-w)*0.12)};
            let hh=h+0.002*g.tile_height;
            append_quad(&mut mesh.solid,[[a,hh,n],[a,hh,s],[b,hh,s],[b,hh,n]],[0.,1.,0.],paint,[BRASS[0],BRASS[1],BRASS[2],1.]);
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn all_department_cases_cover_exact_non_floor_native_preimages(){
        let stores:Vec<_>=plans().iter().filter(|p|index(p).is_some()).collect();
        assert_eq!(stores.len(),5);
        for p in stores{
            let mut claim=vec![false;336];
            for group in groups(p){let [x,z,w,h]=group.rect;
                for zz in z..z+h{for xx in x..x+w{
                    let j=zz*p.width+xx;
                    assert!(!claim[j]);assert_eq!(p.role(xx,zz),group.role);claim[j]=true;
                }}
            }
            for z in 0..p.height{for x in 0..p.width{
                assert_eq!(claim[z*p.width+x],matches!(p.role(x,z),b'C'|b'D'|b'S'));
            }}
            for(x,z)in[(2,0),(10,3),(24,8)]{assert!(!claim[z*p.width+x]);}
        }
    }
}
