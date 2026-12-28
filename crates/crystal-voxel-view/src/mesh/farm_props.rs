use super::*;
#[path="winter_landmarks.rs"]
mod winter_landmarks;

const SNOW: [f32; 4] = [0.92, 0.96, 0.98, 1.];
const WOOD: [f32; 4] = [0.49, 0.30, 0.14, 1.];
const IRON: [f32; 4] = [0.21, 0.25, 0.26, 1.];
const RUBBER: [f32; 4] = [0.075, 0.09, 0.10, 1.];

// Real authored tractor plots; replacing a shared tile ID globally would
// incorrectly turn distant forest/wall blocks into machinery.
const RED: [u8; 9] = [0x95,0x86,0x93,0x96,0x98,0x95,0x93,0x96,0x93];
const GREEN: [u8; 8] = [0x95,0x98,0x95,0x95,0x98,0x95,0x94,0x93];
fn tractor_glyph(block: u8, phase: usize) -> Option<u16> {
    let recipe = match block {
        0x95 => [0xf8,0xf7,0xf0,0xef,0xfe,0xfd,0xf6,0xf5,0xfa,0xf9,0xf2,0xf1,0xf8,0xf7,0xf0,0xef],
        0x93 => [0xfe,0xfd,0xf8,0xf7,0xfc,0xfb,0xfe,0xfd,0xfa,0xf9,0xfa,0xf9,0xf8,0xf7,0xf8,0xf7],
        0x94 => [0xf8,0xf7,0xfe,0xfd,0xfe,0xfd,0xfc,0xfb,0xfa,0xf9,0xfa,0xf9,0xf8,0xf7,0xf8,0xf7],
        0x98 => [0xfe,0xfd,0xf0,0xef,0xfc,0xfb,0xf6,0xf5,0xfa,0xf9,0xf2,0xf1,0xf8,0xf7,0xf0,0xef],
        0x86 => [0xfe,0xfd,0xf6,0xf5,0xfc,0xfb,0xf4,0xf3,0xfa,0xf9,0xf2,0xf1,0xf8,0xf7,0xf0,0xef],
        0x96 => [0xf8,0xf7,0xf6,0xf5,0xfe,0xfd,0xf4,0xf3,0xfa,0xf9,0xf2,0xf1,0xf8,0xf7,0xf0,0xef],
        _ => return None,
    };
    recipe.get(phase).copied()
}
fn tractor_source(s: &VisualTileSource, block: u8, row: usize, col: usize) -> bool {
    s.tileset_id.as_ref() == "mn_prairie_kanto" && s.metatile_id == u16::from(block)
        && usize::from(s.subtile_row) == row && usize::from(s.subtile_column) == col
        && tractor_glyph(block, row * 4 + col) == Some(s.tile_index)
}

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
fn tractor(mesh: &mut SurfaceMeshData, x:f32,z:f32,h:f32,u:f32,green:bool,winter:bool) {
    let enamel = if green {[0.24,0.49,0.22,1.]} else {[0.71,0.19,0.13,1.]};
    let dark = tint(enamel,0.69);
    let glass = [0.18,0.36,0.43,1.];
    let mut b = |a:[f32;6],c| boxy(mesh,[x-a[1]*u,x-a[0]*u,h+a[2]*u,h+a[3]*u,z+a[4]*u,z+a[5]*u],c);
    // Horizontal chassis, reinforced hood, shaded cab and wheel fenders.
    b([0.4,5.8,0.72,1.12,-0.95,0.95],IRON);
    b([0.6,2.95,1.1,2.18,-0.96,0.96],enamel);
    b([0.58,0.77,1.24,2.02,-0.78,0.78],IRON);
    for i in 0..5 { b([0.49,0.58,1.30+i as f32*0.13,1.36+i as f32*0.13,-0.65,0.65], [0.52,0.56,0.55,1.]); }
    b([3.0,5.0,1.08,2.05,-1.07,1.07],dark);
    b([3.0,5.03,2.05,3.55,-0.98,0.98],glass);
    for a in [2.98,4.91] {
        for q in [-1.02,0.89] { b([a,a+0.14,2.0,3.65,q,q+0.13],enamel); }
    }
    b([2.82,5.22,3.53,3.79,-1.19,1.19],enamel);
    b([1.55,1.72,2.1,3.15,0.63,0.81],IRON);
    for q in [-1.58,0.91] { b([3.45,5.28,2.03,2.24,q,q+0.67],enamel); }
    if winter {
        b([0.66,2.91,2.18,2.28,-0.92,0.92],SNOW);
        b([2.76,5.28,3.79,3.95,-1.23,1.23],SNOW);
        for q in [-1.58,0.91] { b([3.48,5.22,2.24,2.36,q,q+0.65],SNOW); }
    }
    for (a,r) in [(1.36,0.76),(4.44,1.17)] {
        for q in [-1.37,1.37] {
            let center=Vec3::new(x-a*u,h+r*u,z+q*u);
            ellipsoid(mesh,center,Vec3::new(r*u,r*u,0.44*u),RUBBER,16);
            let face=center+Vec3::new(0.,0.,q.signum()*0.37*u);
            ellipsoid(mesh,face,Vec3::new(r*0.49*u,r*0.49*u,0.12*u),[0.67,0.65,0.51,1.],12);
            ellipsoid(mesh,face+Vec3::new(0.,0.,q.signum()*0.10*u),Vec3::new(0.18*u,0.18*u,0.08*u),IRON,10);
        }
    }
    if green {
        let mut b = |a:[f32;6],c| boxy(mesh,[x-a[1]*u,x-a[0]*u,h+a[2]*u,h+a[3]*u,z+a[4]*u,z+a[5]*u],c);
        b([5.7,7.0,0.67,0.87,-0.15,0.15],IRON);
        b([6.85,11.35,0.85,1.08,-1.64,1.64],WOOD);
        for q in [-1.67,1.44] {
            b([6.85,11.35,1.08,1.85,q,q+0.23],WOOD);
            if winter { b([6.83,11.37,1.85,1.98,q-0.04,q+0.27],SNOW); }
            for a in [6.95,8.42,9.87,11.15] { b([a,a+0.13,0.97,1.89,q-0.03,q+0.25],tint(WOOD,0.71)); }
        }
        for a in [6.85,11.12] {
            b([a,a+0.23,1.08,1.85,-1.44,1.44],WOOD);
            if winter { b([a-0.03,a+0.26,1.85,1.98,-1.44,1.44],SNOW); }
        }
        for q in [-1.60,1.60] {
            ellipsoid(mesh,Vec3::new(x-9.33*u,h+0.71*u,z+q*u),Vec3::new(0.71*u,0.71*u,0.33*u),RUBBER,14);
        }
    }
}

// Exact native Prairie Farm sales house with the original amber gabled roof,
// glazed storefront, central circular emblem and a single actual entrance.
const SHOP: [u8; 6] = [0x20,0x54,0x21,0x37,0x3a,0x7e];
fn shop_glyph(block:u8, phase:usize)->Option<u16> {
    let a=match block {
        0x20=>[0x4c,0x4e,0x4e,0x4e,0x5a,0x5e,0x5e,0x5e,0x5a,0x5e,0x5e,0x5e,0x5c,0x5f,0x5f,0x5f],
        0x54=>[0x4e,0x4e,0x4e,0x4e,0x5e,0x5e,0x5e,0x5e,0x5e,0x5e,0x5e,0x5e,0x5f,0x5f,0x5f,0x5f],
        0x21=>[0x4e,0x4e,0x4e,0x4d,0x5e,0x5e,0x5e,0x5a,0x5e,0x5e,0x5e,0x5a,0x5f,0x5f,0x5f,0x5d],
        0x37=>[0x0f,0x32,0x0a,0x0a,0x0f,0x4b,0x4b,0x4b,0x0f,0x4b,0x4b,0x4b,0x1d,0x1a,0x1a,0x1a],
        0x3a=>[0x32,0x4b,0x4b,0x32,0x4b,0x4b,0x4b,0x4b,0x0b,0x0c,0x0a,0x0a,0x1b,0x1c,0x1a,0x1a],
        0x7e=>[0x32,0x0a,0x32,0x1f,0x4b,0x4b,0x4b,0x1f,0x4b,0x4b,0x4b,0x1f,0x1a,0x1a,0x1a,0x3c],
        _=>return None,
    };a.get(phase).copied()
}
fn append_shop(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,claimed:&mut[bool],reserved:&[bool],by_map:&HashMap<(&str,IVec2),usize>) {
    let o=IVec2::new(100,60); let mut plot=Vec::new();
    for y in 0..8 {for x in 0..12 {
        let Some(&i)=by_map.get(&(FARM,o+IVec2::new(x,y))) else {return;};
        let s=&cells[i].source;let block=SHOP[(y/4*3+x/4) as usize];
        if claimed[i]||reserved[i]||mesh.authored_cells[i].is_some()||s.tileset_id.as_ref()!="mn_prairie_kanto"||s.metatile_id!=u16::from(block)||s.subtile_column!=x as u8%4||s.subtile_row!=y as u8%4||shop_glyph(block,(y%4*4+x%4) as usize)!=Some(s.tile_index){return;}
        plot.push(i);
    }}
    let base=mesh.footing_heights[plot[0]];
    if plot.iter().any(|&i|(mesh.footing_heights[i]-base).abs()>0.001){return;}
    let winter=snow(frame,FARM,o+IVec2::new(6,4));
    let (w,_,n,_)=g.bounds(plot[0]%g.width,plot[0]/g.width);
    let u=g.tile_width.min(g.tile_height);
    for &i in &plot {let (a,b,c,d)=g.bounds(i%g.width,i/g.width);ground(&mut mesh.solid,[a,b,c,d],base,winter);claimed[i]=true;mesh.authored_cells[i]=Some("northstar/prairie-farm-sales-house");}
    let wall=[0.55,0.27,0.16,1.];let frame_color=[0.27,0.16,0.10,1.];let glass=[0.11,0.37,0.39,1.];let gold=[0.91,0.62,0.21,1.];let roof=[0.59,0.24,0.12,1.];
    let mut b=|q:[f32;6],c|boxy(&mut mesh.solid,[w+q[0]*u,w+q[1]*u,base+q[2]*u,base+q[3]*u,n+q[4]*u,n+q[5]*u],c);
    b([0.35,11.65,0.,0.42,0.9,7.5],[0.46,0.44,0.36,1.]);
    b([0.6,11.4,0.42,4.15,1.05,7.1],wall);
    for y in [0.45,1.2,1.95,2.7,3.45] {b([0.57,11.43,y,y+0.07,7.1,7.14],tint(wall,0.70));}
    for x in [0.62,3.9,6.3,11.28] {b([x,x+0.13,0.42,4.13,7.12,7.31],frame_color);}
    for (l,r) in [(0.95,3.45),(6.43,8.35),(8.6,10.95)] {
        b([l,r,1.2,3.4,7.14,7.25],frame_color);b([l+0.13,r-0.13,1.36,3.24,7.25,7.30],glass);
        let mid=(l+r)/2.;b([mid-0.07,mid+0.07,1.36,3.24,7.29,7.34],frame_color);
        b([l+0.10,r-0.10,1.9,2.02,7.29,7.34],frame_color);
    }
    b([4.03,6.04,0.42,3.68,7.14,7.29],frame_color);b([4.22,5.85,0.48,3.45,7.29,7.34],tint(wall,0.72));
    b([4.36,5.70,1.95,3.28,7.34,7.39],glass);b([5.49,5.64,1.2,1.34,7.35,7.42],gold);
    b([3.95,6.13,0.,0.18,7.10,7.75],gold);
    b([0.21,11.79,3.96,4.19,0.65,7.58],frame_color);
    b([9.35,10.25,4.1,6.35,1.83,2.6],tint(wall,0.78));b([9.25,10.35,6.35,6.52,1.73,2.7],frame_color);
    if winter {b([9.21,10.39,6.52,6.62,1.7,2.74],SNOW);}
    drop(b);
    let v=|x:f32,y:f32,z:f32|Vec3::new(w+x*u,base+y*u,n+z*u);
    for (a,bz) in [(0.65,4.1),(7.58,4.1)] {
        let mut roof_face=|mut pts:[Vec3;4],c| { if a>bz {pts.reverse();} paint(&mut mesh.solid,pts,c); };
        roof_face([v(0.20,4.2,a),v(0.20,6.18,bz),v(11.8,6.18,bz),v(11.8,4.2,a)],roof);
        for k in 0..8 {let x=0.3+k as f32*1.43;roof_face([v(x,4.23,a),v(x,6.21,bz),v(x+0.055,6.21,bz),v(x+0.055,4.23,a)],tint(roof,0.70));}
        if winter {let edge=a+(bz-a)*0.13;roof_face([v(0.30,4.48,edge),v(0.30,6.29,bz),v(11.7,6.29,bz),v(11.7,4.48,edge)],SNOW);}
    }
    // South-facing central gable and circular brass insignia, as on source art.
    paint(&mut mesh.solid,[v(6.9,4.17,7.62),v(5.1,5.98,7.62),v(3.3,4.17,7.62),v(5.1,4.17,7.62)],frame_color);
    paint(&mut mesh.solid,[v(6.55,4.27,7.65),v(5.1,5.66,7.65),v(3.65,4.27,7.65),v(5.1,4.27,7.65)],wall);
    ellipsoid(&mut mesh.solid,v(5.1,4.91,7.69),Vec3::new(0.57*u,0.57*u,0.11*u),gold,16);
    ellipsoid(&mut mesh.solid,v(5.1,4.91,7.78),Vec3::new(0.35*u,0.35*u,0.075*u),frame_color,12);
}

fn append_watertower(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,claimed:&mut[bool],reserved:&[bool],by_map:&HashMap<(&str,IVec2),usize>) {
    const MAP:&str="MnBrainerd";
    const GLYPHS:[u16;16]=[0x1e,0x1f,0x1e,0x1f,0x2e,0x2f,0x2e,0x2f,0x2e,0x2f,0x2e,0x2f,0x3e,0x3f,0x3e,0x3f];
    let o=IVec2::new(108,64);let mut plot=Vec::new();
    for y in 0..12i32 {for x in 0..8i32 {let Some(&i)=by_map.get(&(MAP,o+IVec2::new(x,y)))else{return;};let s=&cells[i].source;
        if claimed[i]||reserved[i]||mesh.authored_cells[i].is_some()||!matches!(s.tileset_id.as_ref(),"johto"|"mn_outdoor_johto_stairs"|"forest")||s.metatile_id!=5||s.tile_index!=GLYPHS[(y%4*4+x%4)as usize]||s.subtile_row!=y as u8%4||s.subtile_column!=x as u8%4{return;}
        plot.push(i);
    }}
    let base=mesh.footing_heights[plot[0]];if plot.iter().any(|&i|(mesh.footing_heights[i]-base).abs()>0.001){return;}
    let (w,_,n,_)=g.bounds(plot[0]%g.width,plot[0]/g.width);let u=g.tile_width.min(g.tile_height);let winter=snow(frame,MAP,o+IVec2::new(4,6));
    for &i in &plot {let (a,b,c,d)=g.bounds(i%g.width,i/g.width);ground(&mut mesh.solid,[a,b,c,d],base,winter);claimed[i]=true;mesh.authored_cells[i]=Some("northstar/brainerd-water-tower");}
    let center=Vec3::new(w+4.*u,base,n+6.*u);let stone=[0.62,0.46,0.35,1.];let trim=[0.32,0.26,0.25,1.];let copper=[0.19,0.43,0.42,1.];let gold=[0.83,0.60,0.24,1.];
    for i in 0..6 {let a=i as f32*TAU/6.;let x=center.x+2.55*u*a.cos();let z=center.z+2.55*u*a.sin();
        boxy(&mut mesh.solid,[x-0.38*u,x+0.38*u,base,base+5.42*u,z-0.38*u,z+0.38*u],stone);
        for h in [0.15,1.53,2.92,4.25,5.3] {boxy(&mut mesh.solid,[x-0.47*u,x+0.47*u,base+h*u,base+(h+0.17)*u,z-0.47*u,z+0.47*u],trim);}
    }
    let ring=|radius:f32,y:f32,k:usize|center+Vec3::new(radius*u*(k as f32*TAU/24.).cos(),y*u,radius*u*(k as f32*TAU/24.).sin());
    for i in 0..24 {let j=(i+1)%24;
        for (r,lo,hi,c) in [(3.15,5.35,8.38,stone),(3.27,5.38,5.62,trim),(3.28,8.23,8.52,trim)] {
            paint(&mut mesh.solid,[ring(r,lo,j),ring(r,lo,i),ring(r,hi,i),ring(r,hi,j)],if i%3==0{tint(c,0.91)}else{c});
        }
        paint(&mut mesh.solid,[ring(3.35,8.53,i),ring(0.12,10.42,i),ring(0.12,10.42,j),ring(3.35,8.53,j)],copper);
        if winter {paint(&mut mesh.solid,[ring(2.96,8.88,i),ring(0.13,10.53,i),ring(0.13,10.53,j),ring(2.96,8.88,j)],SNOW);}
    }
    ellipsoid(&mut mesh.solid,center+Vec3::new(0.,10.52*u,0.),Vec3::splat(0.19*u),gold,10);
    ellipsoid(&mut mesh.solid,center+Vec3::new(0.,7.09*u,3.17*u),Vec3::new(0.75*u,0.75*u,0.13*u),gold,16);
    ellipsoid(&mut mesh.solid,center+Vec3::new(0.,7.09*u,3.28*u),Vec3::new(0.53*u,0.53*u,0.12*u),copper,12);
}

fn append_pontoons(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,claimed:&mut[bool],reserved:&[bool]) {
    for (i,t) in cells.iter().enumerate(){let map=owner(frame,t);let p=local(frame,t);let s=&t.source;
        if map!="MnDuluth"||s.tileset_id.as_ref()!="mn_duluth_expanded"||claimed[i]||reserved[i]||mesh.authored_cells[i].is_some()||!crystal_render_api::harbor_props::pontoon_receipt(p.x,p.y,s.metatile_id,s.subtile_column as usize,s.subtile_row as usize,s.tile_index){continue;}
        let winter=snow(frame,map,p);let base=mesh.footing_heights[i];let (w,e,n,d)=g.bounds(i%g.width,i/g.width);let u=g.tile_width.min(g.tile_height);
        boxy(&mut mesh.solid,[w,e,base-0.17*u,base,n,d],WOOD);
        for k in 0..3 {let v=n+(d-n)*k as f32/3.;let z=n+(d-n)*(k+1)as f32/3.;
            flat(&mut mesh.solid,[w,e,v,z-0.025*u],base+0.002*u,if winter{[0.81,0.88,0.92,1.]}else{tint(WOOD,1.1+0.06*k as f32)});}
        claimed[i]=true;mesh.authored_cells[i]=Some("northstar/duluth-native-pontoon");
    }
}

fn append_winona_retaining(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,claimed:&mut[bool],reserved:&[bool]) {
    for (i,t) in cells.iter().enumerate(){let map=owner(frame,t);let p=local(frame,t);let s=&t.source;
        if map!="MnWinona"||s.tileset_id.as_ref()!="johto_glacier_rail"||claimed[i]||reserved[i]||mesh.authored_cells[i].is_some()||!crystal_render_api::winter_scenery::winona_retaining(s.metatile_id,s.subtile_row as usize,s.subtile_column as usize,s.tile_index){continue;}
        let winter=snow(frame,map,p);let base=mesh.footing_heights[i];let (w,e,n,d)=g.bounds(i%g.width,i/g.width);let u=g.tile_width.min(g.tile_height);
        let rock=[0.62,0.43,0.28,1.];
        // A retaining course has the same fixed walking datum and original
        // blocked footprint, with real irregular joints and an exposed top.
        for k in 0..3 {let h=base+k as f32*0.43*u;let inset=(2-k)as f32*0.022*u;
            boxy(&mut mesh.solid,[w+inset,e-inset,h,h+0.40*u,n+inset,d-inset],tint(rock,0.79+((p.x+p.y+k)%5)as f32*0.075));
        }
        if winter {boxy(&mut mesh.solid,[w+0.025*u,e-0.025*u,base+1.26*u,base+1.34*u,n+0.035*u,d-0.035*u],SNOW);}
        claimed[i]=true;mesh.authored_cells[i]=Some("northstar/winona-retaining-course");
    }
}

pub(super) fn append_yards(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,claimed:&mut[bool],reserved:&[bool]) {
    let by_map: HashMap<_,_> = cells.iter().enumerate().map(|(i,t)| ((owner(frame,t),local(frame,t)),i)).collect();
    for (origin,width,blocks,green) in [(IVec2::new(108,44),12,&RED[..],false),(IVec2::new(24,0),16,&GREEN[..],true)] {
        let height=blocks.len()*16/width;
        let mut plot=Vec::new();
        for row in 0..height { for col in 0..width {
            let p=origin+IVec2::new(col as i32,row as i32);
            let Some(&i)=by_map.get(&(FARM,p)) else { continue };
            let block=blocks[row/4*(width/4)+col/4];
            if !claimed[i] && !reserved[i] && mesh.authored_cells[i].is_none() && tractor_source(&cells[i].source,block,row%4,col%4) { plot.push(i); }
        }}
        if plot.len()!=width*height { continue; }
        let base=mesh.footing_heights[plot[0]];
        if plot.iter().any(|&i|(mesh.footing_heights[i]-base).abs()>0.001) { continue; }
        let winter=snow(frame,FARM,origin+IVec2::new(width as i32/2,height as i32/2));
        for &i in &plot {
            let (w,e,n,s)=g.bounds(i%g.width,i/g.width);
            ground(&mut mesh.solid,[w,e,n,s],base,winter);
            claimed[i]=true; mesh.authored_cells[i]=Some("northstar/route-two-tractor-yard");
        }
        let (w,_,n,_)=g.bounds(plot[0]%g.width,plot[0]/g.width);
        let u=g.tile_width.min(g.tile_height);
        let front=w+(width as f32-1.2)*u;
        let z=n+height as f32*g.tile_height*0.67;
        tractor(&mut mesh.solid,front,z,base,u*if green {1.10}else{1.35},green,winter);
        // The native drawing has a timber rail behind the
        // machinery; keep that silhouette without enclosing the vehicle in trees.
        for k in 0..width/2 {
            let x=w+(k as f32*2.+0.8)*u;
            boxy(&mut mesh.solid,[x-0.11*u,x+0.11*u,base,base+1.65*u,n+2.2*u,n+2.48*u],WOOD);
            if winter {boxy(&mut mesh.solid,[x-0.15*u,x+0.15*u,base+1.65*u,base+1.76*u,n+2.16*u,n+2.52*u],SNOW);}
        }
        for y in [0.55,1.22] {
            boxy(&mut mesh.solid,[w+0.7*u,w+(width as f32-1.)*u,base+y*u,base+(y+0.15)*u,n+2.22*u,n+2.44*u],WOOD);
            if winter {boxy(&mut mesh.solid,[w+0.7*u,w+(width as f32-1.)*u,base+(y+0.15)*u,base+(y+0.22)*u,n+2.18*u,n+2.48*u],SNOW);}
        }
    }
    append_shop(mesh,frame,cells,g,claimed,reserved,&by_map);
    append_watertower(mesh,frame,cells,g,claimed,reserved,&by_map);
    append_pontoons(mesh,frame,cells,g,claimed,reserved);
    append_winona_retaining(mesh,frame,cells,g,claimed,reserved);
    winter_landmarks::append(mesh,frame,cells,g,claimed,reserved,&by_map);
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
        boxy(&mut mesh.solid,[x-0.17*u,x+0.17*u,base,base+1.47*u,z-0.17*u,z+0.17*u],WOOD);
        ellipsoid(&mut mesh.solid,Vec3::new(x,base+1.43*u,z),Vec3::new(0.22*u,0.17*u,0.22*u),tint(WOOD,1.12),10);
        if winter {
            ellipsoid(&mut mesh.solid,Vec3::new(x,base+1.58*u,z),Vec3::new(0.23*u,0.11*u,0.23*u),SNOW,10);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_tractor_receipts_cover_both_complete_yards() {
        assert_eq!(RED.len()*16,144);
        assert_eq!(GREEN.len()*16,128);
        for &block in RED.iter().chain(GREEN.iter()) {
            assert!((0..16).all(|phase| tractor_glyph(block,phase).is_some()));
            assert!(tractor_glyph(block,16).is_none());
        }
        assert!(tractor_glyph(0x80,0).is_none());
    }
}
