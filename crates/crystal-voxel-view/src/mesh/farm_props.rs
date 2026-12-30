use super::*;
#[path="farm_fence_art.rs"]
mod farm_fence_art;

const SNOW: [f32; 4] = [0.92, 0.96, 0.98, 1.];
const WOOD: [f32; 4] = [0.49, 0.30, 0.14, 1.];

// Exact vertical post pair recipes from the original metatile bank.
// No loose matches against twelve other uses of these glyphs.
fn post(s: &VisualTileSource) -> Option<u16> {
    let (mask, top, bottom) = match s.tileset_id.as_ref() {
        "mn_prairie_kanto" | "kanto_glacier_rail" => {
            let mask = match s.metatile_id {
                0x1b => 0x33, 0x56 => 0x30, 0x5f => 0xcc, 0x77 => 0xf0,
                0x80 if s.tileset_id.as_ref()=="kanto_glacier_rail" => 0x33,
                0x82 if s.tileset_id.as_ref()=="kanto_glacier_rail" => 0xcc,
                _ => return None,
            };
            (mask,0x0e,0x55)
        }
        "mn_headwaters" | "mn_outdoor_headwaters_stairs" | "mn_itasca_thaw" |
        "mn_winter_tamarack" | "mn_tamarack_thaw" | "mn_winter_iron_range" | "mn_prairie_headwaters" => {
            let mask = match s.metatile_id {
                0x81 => 0xf0, 0x82 => 0x0f,
                0xd6 if matches!(s.tileset_id.as_ref(),"mn_itasca_thaw"|"mn_tamarack_thaw") => 0xf0,
                0xd7 if matches!(s.tileset_id.as_ref(),"mn_itasca_thaw"|"mn_tamarack_thaw") => 0x0f,
                _ => return None,
            };
            (mask,0x20,0x30)
        }
        _ => return None,
    };
    if s.subtile_column >= 4 || s.subtile_row >= 4 || s.subtile_row % 2 != 0
        || s.tile_index != top || mask & (1 << (s.subtile_row / 2 * 4 + s.subtile_column)) == 0 {
        return None;
    }
    Some(bottom)
}
fn ground(mesh: &mut SurfaceMeshData, b: [f32;4], h: f32, winter: bool) {
    flat(mesh,b,h,if winter {[0.78,0.86,0.90,1.]} else {[0.65,0.51,0.31,1.]});
}




pub(super) fn append(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,claimed:&mut[bool],reserved:&[bool]) {
    let by_map: HashMap<_,_> = cells.iter().enumerate().map(|(i,t)| ((owner(frame,t),local(frame,t)),i)).collect();
    let valid = |i:usize, claimed:&[bool], mesh:&TerrainMeshData| !claimed[i] && !reserved[i] && mesh.authored_cells[i].is_none() && !cells[i].priority && cells[i].animation_frames.is_none();
    for (i,t) in cells.iter().enumerate() {
        let map=owner(frame,t);
        if !crate::minnesota::outdoors(map) || !valid(i,claimed,mesh) { continue; }
        // East Route 2's dry-stone wall: the two exact recipes expose the
        // native 0x27 rubble course, independently of generic cliff art.
        let src=&t.source;
        if map==FARM && src.tileset_id.as_ref()=="mn_prairie_kanto" &&
            src.tile_index==0x27 && src.subtile_row<4 &&
            ((src.metatile_id==0x28 && src.subtile_column<2) ||
             (src.metatile_id==0x58 && src.subtile_column==0)) {
            let p=local(frame,t);
            let winter=snow(frame,map,p);
            let base=mesh.footing_heights[i];
            let (w,e,n,s)=g.bounds(i%g.width,i/g.width);
            let u=g.tile_width.min(g.tile_height);
            ground(&mut mesh.solid,[w,e,n,s],base,winter);
            for a in 0..2 {
                let z=n+(0.24+0.49*a as f32)*(s-n);
                let x=(w+e)*0.5+(if (p.y+a)%2==0 {0.07}else{-0.06})*u;
                let rock=Vec3::new(x,base+0.19*u,z);
                ellipsoid(&mut mesh.solid,rock,Vec3::new(0.39*u,0.31*u,0.27*u),[0.57,0.50,0.38,1.],8);
                if winter {
                    ellipsoid(&mut mesh.solid,rock+Vec3::new(0.,0.25*u,0.),Vec3::new(0.32*u,0.10*u,0.22*u),SNOW,8);
                }
            }
            claimed[i]=true;mesh.authored_cells[i]=Some("northstar/prairie-dry-rubble-wall");
            continue;
        }
        let Some(bottom)=post(&t.source) else { continue; };
        let p=local(frame,t);
        let Some(&j)=by_map.get(&(map,p+IVec2::Y)) else { continue; };
        let s=&cells[j].source;
        if !valid(j,claimed,mesh) || s.tileset_id!=t.source.tileset_id || s.metatile_id!=t.source.metatile_id
            || s.subtile_column!=t.source.subtile_column || s.subtile_row!=t.source.subtile_row+1 || s.tile_index!=bottom { continue; }
        let base=mesh.footing_heights[j];
        if (mesh.footing_heights[i]-base).abs()>0.001 {continue;}
        let winter=snow(frame,map,p);
        for k in [i,j] {
            let (w,e,n,s)=g.bounds(k%g.width,k/g.width);
            ground(&mut mesh.solid,[w,e,n,s],base,winter);
            claimed[k]=true; mesh.authored_cells[k]=Some("northstar/regional-capped-fence-post");
        }
        let (w,e,n,s)=g.bounds(j%g.width,j/g.width);
        let u=g.tile_width.min(g.tile_height);
        let x=(w+e)*0.5;let z=(n+s)*0.5;
        let root = Vec3::new(x, base, z);
        let first = mesh.solid.positions.len();
        if map == FARM && t.source.tileset_id.as_ref() == "mn_prairie_kanto" {
            let grain = crate::mesh::new_bark::lattice(p.x, p.y);
            for (quad, color) in farm_fence_art::faces(winter, grain) {
                paint(&mut mesh.solid, quad.map(|a| root + Vec3::from_array(a) * u), color);
            }
        } else {
            boxy(
                &mut mesh.solid,
                [x - 0.17 * u, x + 0.17 * u, base, base + 1.47 * u, z - 0.17 * u, z + 0.17 * u],
                WOOD,
            );
            let cap = Vec3::new(0.22, 0.17, 0.22) * u;
            ellipsoid(&mut mesh.solid, root + Vec3::Y * (1.43 * u), cap, tint(WOOD, 1.12), 10);
            if winter {
                let snow = Vec3::new(0.23, 0.11, 0.23) * u;
                ellipsoid(&mut mesh.solid, root + Vec3::Y * (1.58 * u), snow, SNOW, 10);
            }
        }
        crate::mesh::post_finish::weather(&mut mesh.solid, first, root, u, p.to_array());
    }
}
