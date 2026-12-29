//! Native merch, shelving and checkout furniture, all tied to verified
//! original collision and exact shop source signatures.
use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use super::{GridGeometry, Kit, Paint, Plan, Plot, TerrainMeshData, VisualWorldFrame};
use super::{append_quad, finish, link, plans};
use crate::mesh::housewares::{self, Stand, Suite};
use crate::mesh::mothlight::windows;
use crystal_render_api::timber;
const DARK:Paint=[0.07,0.11,0.15];
const CREAM:Paint=[0.76,0.72,0.57];
fn index(p:&Plan)->Option<usize>{["MnDuluthDockSupplies","MnDuluthHillSupplies","MnDuluthLakeOutfitter","MnDuluthPointOutfitter","MnDuluthToolExchange"].iter().position(|&m|p.map==m)}
fn colors(i:usize)->(Paint,Paint) {
    [([0.39,0.23,0.13],[0.16,0.48,0.48]),([0.44,0.49,0.29],[0.64,0.35,0.14]),([0.32,0.50,0.53],[0.77,0.46,0.13]),([0.54,0.36,0.20],[0.14,0.44,0.62]),([0.36,0.40,0.41],[0.74,0.36,0.14])][i]
}
pub(super) fn wall(k:&mut Kit<'_>,p:&Plan)->bool {
    let Some(i)=index(p) else{return false;};
    if i < 2 && k.plot.z == 2 && matches!(k.plot.x, 7 | 8) {
        k.top(0.025);
        return true;
    }
    let (body,accent)=colors(i);
    let rear=k.plot.z<3;
    let h=if rear {if k.plot.z<2 {26.}else{22.}} else if k.plot.z>=10 {2.5}else{4.5};
    k.block([0.,16.,0.,h-0.6,0.5,15.5],body);
    k.block([0.,16.,h-0.6,h,0.,16.],accent);
    let boat_bay = matches!(i, 2 | 3) && matches!(k.plot.x, 8 | 9);
    if rear && k.plot.z==2 && k.plot.x>1 && k.plot.x<12 && !boat_bay {
        // Rear source pictures are retained on actual vertical glazing/sign
        // bays; 3D glass face and sill instead of a stamp on a floor square.
        k.block([0.3,15.7,8.,20.7,15.5,15.84],DARK);
        k.front([0.9,15.1,9.,20.,15.86]);
        for x in [0.2,15.1] {k.block([x,x+0.6,8.,20.8,15.5,15.95],accent);}
        k.block([0.3,15.7,8.,8.65,15.4,15.95],CREAM);
    }
    true
}
pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if index(p).is_none() || !matches!(k.plot.role, b'S' | b'C') {
        return false;
    }
    // Until a whole display is in the loaded window, keep its native drawing.
    k.top(0.026);
    true
}

fn pairs(shop: usize) -> &'static [(usize, Suite, &'static str)] {
    match shop {
        0 => &[(2, Suite::Ports, "Cargo"), (10, Suite::Ports, "Gauges")],
        1 => &[(2, Suite::Ports, "Locker"), (10, Suite::Ports, "Locker")],
        2 => &[(8, Suite::Sailing, "Chart")],
        3 => &[(8, Suite::Sailing, "Skiffs")],
        _ => &[(2, Suite::Ports, "Gauges"), (10, Suite::Ports, "Locker")],
    }
}

fn stock(shop: usize, x: usize, z: usize) -> &'static str {
    match (x, z) {
        (4, 3) => "storeLedger",
        (4, 4) => "storeCounter",
        (4, 5) => "storeRegister",
        (4, 6) => "storeBell",
        (2, 6) => ["storeFlasks", "storeRolls", "storePack", "storeLantern", "storeChest"][shop],
        (3, 6) => ["storeLantern", "storeLantern", "storeFlasks", "storePack", "storeLantern"][shop],
        (11, 6) => ["Ring", "waterproof", "bait", "Vest", "Vice"][shop],
        (11, 7) => ["cord", "boots", "float", "Ring", "toolbox"][shop],
        (2, 7) => ["storeChest", "linen", "reel", "Vest", "gear"][shop],
        (3, 7) => ["float", "mittens", "bait", "waterproof", "mallet"][shop],
        _ => {
            let wall = [
                ["cord", "storeChest", "Ring", "float", "cord", "waterproof"],
                ["storePack", "linen", "boots", "storeRolls", "mittens", "waterproof"],
                ["bait", "float", "reel", "rolledMap", "bait", "Ring"],
                ["Vest", "Ring", "waterproof", "cord", "Vest", "float"],
                ["Vice", "toolbox", "gear", "mallet", "Vice", "storeChest"],
            ];
            wall[shop][(x + 1) % 6]
        }
    }
}

pub(super) fn append(mesh: &mut TerrainMeshData, grid: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|plot| &plans()[plot.plan]) else { return };
    let Some(shop) = index(p) else { return };
    let unit = housewares::unit(grid);
    if shop < 2
        && let Some(pair) = link::group(mesh, grid, plots, b'W', [7, 2, 2, 1])
        && let Some(pane) = timber::shop_window(&p.map, 2, 0).and_then(timber::pane)
        && let Some(opening) = windows::assemble(pane)
    {
        let k = link::model(mesh, grid, &pair, finish(&p.style));
        let at = Vec3::from_array(k.point([8., 0.042, 8.]));
        let first = k.mesh.solid.positions.len();
        opening.place(&mut k.mesh.solid, at, unit, Quat::IDENTITY);
        k.mesh.solid.cutaway_ranges.push(first..k.mesh.solid.positions.len());
    }
    for &(left, suite, node) in pairs(shop) {
        let Some(pair) = link::group(mesh, grid, plots, b'S', [left, 3, 2, 1]) else { continue };
        let k = link::model(mesh, grid, &pair, finish(&p.style));
        let at = Vec3::from_array(k.point([8., 0.045, 8.]));
        let out = &mut k.mesh.solid;
        let first = out.positions.len();
        if suite.attach(out, node, at, unit, Quat::IDENTITY) {
            out.cutaway_ranges.push(first..out.positions.len());
        }
    }
    for &plot in plots {
        let (x, z) = (plot.x, plot.z);
        if !matches!(plot.role, b'C' | b'S')
            || (z == 3 && pairs(shop).iter().any(|&(left, _, _)| x == left || x == left + 1))
            || plot.indices(grid.width).iter().any(|&i| {
                mesh.authored_cells[i] != Some("northstar/room-relief")
            })
        {
            continue;
        }
        let name = stock(shop, x, z);
        let turn = match (x, z) {
            (4, _) => FRAC_PI_2,
            (11, 6 | 7) => -FRAC_PI_2,
            _ => 0.,
        };
        let window = shop < 2 && z == 3 && matches!(x, 7 | 8);
        let Some(stand) = Stand::stocked(&p.map, name, z == 3 && !window, z == 7 || window)
        else { continue };
        let (west, _, north, _) = grid.bounds(plot.column, plot.row);
        let at = Vec3::new(west, 0., north) + Vec3::new(8., 0.045, 8.) * unit;
        let out = &mut mesh.solid;
        let start = out.positions.len();
        stand.attach(out, at, unit, Quat::from_rotation_y(turn));
        out.cutaway_ranges.push(start..out.positions.len());
    }
}
pub(super) fn floor(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,g:&GridGeometry){
    let Some(p)=plans().iter().find(|p|p.map==frame.map_id.as_ref()) else{return;};
    let Some(kind)=index(p) else{return;};
    if !frame.source_map_size_core_tiles.is_some_and(|s|s.x==14&&s.y==12){return;}
    for tile in frame.tiles.iter() {
        let (col,row)=(tile.column as usize,tile.row as usize);
        if col>=g.width||row>=g.height||tile.priority{continue;}
        let (sx,sz)=(frame.grid_origin.x+col as i32,frame.grid_origin.y+row as i32);
        if sx<0||sz<0{continue;}
        let (x,z)=(sx as usize/2,sz as usize/2);
        let Some((b,b'.'))=p.cell(x,z) else{continue;};
        // Explicit native floor quadrants from dd083. No exit block or
        // counter quadrant can enter the new level finish.
        let floor=match b {43|72=>true,34|73=>x%2==1 && b==34 || x%2==0 && b==73,41=>x%2!=0||z%2!=0,_=>false};
        if !floor||frame.boundary_warps.iter().any(|v|v.x==x as i32&&v.y==z as i32){continue;}
        let s=&tile.source;
        if s.tileset_id.as_ref()!=p.bank||s.metatile_id!=b||usize::from(s.subtile_column)!=sx as usize%4||usize::from(s.subtile_row)!=sz as usize%4{continue;}
        let i=row*g.width+col;
        if mesh.authored_cells[i].is_some()||mesh.footing_heights[i].abs()>0.05*g.tile_height{continue;}
        let (w,e,n,s)=g.bounds(col,row);
        let (body,accent)=colors(kind);
        let c=if kind==1 && (x+z)%2==0 {CREAM}else if x==6||x==7 {if z==8||z==9 {accent}else{body}}else{body};
        let gain=0.94+((x*7+z*11)%5) as f32*0.018;
        let h=0.11*g.tile_height/8.;
        let tint=[c[0]*gain,c[1]*gain,c[2]*gain,1.];
        // Thin, physically planar micro-grout or plank join. Same actual
        // footing and shader's opaque paint response, no surface collision.
        append_quad(&mut mesh.solid,[[w,h,n],[w,h,s],[e,h,s],[e,h,n]],[0.,1.,0.],[crate::scenery_finish::ATLAS_PAINT_UV;4],tint);
        if sx%2==0 && (kind==2||kind==4||kind==3) {
            let xx=w+(e-w)*0.025;let yy=h+0.002*g.tile_height;
            append_quad(&mut mesh.solid,[[w,yy,n],[w,yy,s],[xx,yy,s],[xx,yy,n]],[0.,1.,0.],[crate::scenery_finish::ATLAS_PAINT_UV;4],[c[0]*0.72,c[1]*0.72,c[2]*0.72,1.]);
        }
        if sz%2==0 && kind!=3 {
            let zz=n+(s-n)*0.025;let yy=h+0.002*g.tile_height;
            append_quad(&mut mesh.solid,[[w,yy,n],[w,yy,zz],[e,yy,zz],[e,yy,n]],[0.,1.,0.],[crate::scenery_finish::ATLAS_PAINT_UV;4],[c[0]*0.72,c[1]*0.72,c[2]*0.72,1.]);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn five_native_stores_reserve_only_non_walkable_source_footprints(){
        let shops:Vec<_>=plans().iter().filter(|p|index(p).is_some()).collect();
        assert_eq!(shops.len(),5);
        for p in shops {
            assert_eq!((p.width,p.height),(14,12));
            for (x,z) in [(3,5),(5,5),(6,10),(7,10),(6,11),(7,11),(8,7),(6,4)]{assert_eq!(p.role(x,z),b'.');}
            assert_eq!(p.role(4,5),b'C');
            assert_eq!(p.cell(2,3),Some((66,b'S')));
            assert_eq!(p.cell(11,6),Some((73,b'S')));
        }
    }
}
