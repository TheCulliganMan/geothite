use super::*;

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
    let mut b = |a:[f32;6],c| boxy(mesh,[x+a[0]*u,x+a[1]*u,h+a[2]*u,h+a[3]*u,z+a[4]*u,z+a[5]*u],c);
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
            let center=Vec3::new(x+a*u,h+r*u,z+q*u);
            ellipsoid(mesh,center,Vec3::new(r*u,r*u,0.44*u),RUBBER,16);
            let face=center+Vec3::new(0.,0.,q.signum()*0.37*u);
            ellipsoid(mesh,face,Vec3::new(r*0.49*u,r*0.49*u,0.12*u),[0.67,0.65,0.51,1.],12);
            ellipsoid(mesh,face+Vec3::new(0.,0.,q.signum()*0.10*u),Vec3::new(0.18*u,0.18*u,0.08*u),IRON,10);
        }
    }
    if green {
        let mut b = |a:[f32;6],c| boxy(mesh,[x+a[0]*u,x+a[1]*u,h+a[2]*u,h+a[3]*u,z+a[4]*u,z+a[5]*u],c);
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
            ellipsoid(mesh,Vec3::new(x+9.33*u,h+0.71*u,z+q*u),Vec3::new(0.71*u,0.71*u,0.33*u),RUBBER,14);
        }
    }
}

pub(super) fn append(mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,claimed:&mut[bool],reserved:&[bool]) {
    let by_map: HashMap<_,_> = cells.iter().enumerate().map(|(i,t)| ((owner(frame,t),local(frame,t)),i)).collect();
    let valid = |i:usize, claimed:&[bool], mesh:&TerrainMeshData| !claimed[i] && !reserved[i] && mesh.authored_cells[i].is_none() && !cells[i].priority && cells[i].animation_frames.is_none();
    for (origin,width,blocks,green) in [(IVec2::new(108,44),12,&RED[..],false),(IVec2::new(24,0),16,&GREEN[..],true)] {
        let height=blocks.len()*16/width;
        let mut plot=Vec::new();
        for row in 0..height { for col in 0..width {
            let p=origin+IVec2::new(col as i32,row as i32);
            let Some(&i)=by_map.get(&(FARM,p)) else { continue };
            let block=blocks[row/4*(width/4)+col/4];
            if valid(i,claimed,mesh) && tractor_source(&cells[i].source,block,row%4,col%4) { plot.push(i); }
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
        tractor(&mut mesh.solid,w+if green {1.4*u} else {3.0*u},n+height as f32*g.tile_height/2.,base,u,green,winter);
    }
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
