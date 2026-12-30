//! Route 4's two formal basins share the elevated native plaza. The source
//! painter reused water glyphs in nonwalkable ornamental border blocks; an
//! ordinary sea-level recess pulls them into artificial canyons. Fit only
//! those authenticated map cells after all native terrace and bank shaping.
use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, VisualTile, append_quad, ice_ground, new_bark,
};
use bevy::prelude::{IVec2, Vec3};
use crystal_render_api::VisualWorldFrame;

const MAP: &str = "MnR04C00R00";
#[path = "north_pool.rs"]
mod north_pool;
pub(super) use north_pool::{level_landings, resolve_profiles as resolve_north_profiles};
pub(super) use north_pool::OWNER as NORTH_POOL_LANDSCAPE;
/// Temporary CPU-only ownership label on the sculpture's actual vertices.
/// Cleared before final shader/vertex publication.
pub(super) const SCULPTURE: [f32; 2] = [42971., 13517.];
pub(super) fn sculpture_tag(role:u8)->[f32;2]{[SCULPTURE[0],SCULPTURE[1]+f32::from(role.min(3))]}
pub(super) fn sculpture_owned(uv:[f32;2])->bool{
    uv[0]==SCULPTURE[0] && (SCULPTURE[1]..=SCULPTURE[1]+3.).contains(&uv[1])
}
/// Distinct temporary owner for the dry outline fence; territory fitting
/// seats it to the final plaza, then clears the marker before publication.
pub(super) const CHERRY_RAIL_TAG:[f32;2]=[42972.,13519.];

fn point(frame: &VisualWorldFrame, t: &VisualTile) -> IVec2 {
    frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32)
}
/// Exact *raw* block and water-glyph mask from MnR04's native 28x18
/// layout. The producer can lend a donor's block identifier (or Johto
/// standing-water geometry) while preserving this real native coordinate.
/// This prevents donor remapping from silently discarding a whole basin.
fn raw_basin(p: IVec2) -> Option<(usize, u16)> {
    let (x, z) = (p.x.div_euclid(4), p.y.div_euclid(4));
    if !(12..=16).contains(&x) {
        return None;
    }
    // One authoritative current source mask for the north basin.
    // Legacy 41/42 blocked wings were replaced by native WATER_21 block07
    // and FLOOR piers in the current pack; don't resurrect them via fallback.
    if z < 10 {
        return north_pool::native(p).and_then(|(block,_,role)| role.water().then_some((0,block)));
    }
    let block = match z {
        11..=12 => {
            if x == 12 {
                0x41
            } else if x == 16 {
                0x42
            } else {
                0x07
            }
        }
        10 => {
            if x == 12 || x == 16 {
                0x43
            } else {
                0x47
            }
        }
        13 => {
            if x == 12 {
                0x0c
            } else if x == 16 {
                0x0d
            } else {
                0x45
            }
        }
        _ => return None,
    };
    let mask: u16 = match block {
        0x07 => 0xffff,
        0x0c => 0x0cee,
        0x0d => 0x0377,
        0x41 => 0xeeee,
        0x42 => 0x7777,
        0x45 => 0x0fff,
        0x47 => 0xff00,
        _ => 0,
    };
    let ordinal = p.y.rem_euclid(4) * 4 + p.x.rem_euclid(4);
    (mask & (1u16 << ordinal) != 0).then_some((usize::from(z >= 10), block))
}

/// Own the south basin presentation only. The immutable native collision
/// receipt has WALL on the entire ornamental rim, and WATER_21 on the
/// central six movement tiles wide by four high (raw block $07).
/// Do not claim the FLOOR halves of the $43 approach, the boardwalk, or
/// any unrecognized/mixed source. All raw water cells in the interior are
/// delivered back at the same native actor datum, including live ice holes.
pub(super) const CHERRY_LANDSCAPE: &str = "northstar/spoonbridge-pond";
fn cherry_source(frame: &VisualWorldFrame, t: &VisualTile) -> bool {
    let p=point(frame,t);
    (40..56).contains(&p.y) && (48..68).contains(&p.x)
        && (basin(frame,t)==Some(1) || super::minnesota_route_art::blocked_coping(frame,t))
}
pub(super) fn resolve_cherry_profiles(
    frame:&VisualWorldFrame, cells:&[&VisualTile], shapes:&mut [crate::profile::CellShape],
) {
    for (t,shape) in cells.iter().zip(shapes) {
        if cherry_source(frame,t) {
            // This is the render profile, not the movement permission.
            // No old sea-level ShoreBand/Water profile may manufacture a
            // tall generic retaining wall before the site's own mesh.
            *shape=crate::profile::CellShape::Flat;
        }
    }
}
pub(super) fn claim_cherry_landscape(
    mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],
    claimed:&mut [bool],buildings:&[bool],stools:&[bool],furniture:&[bool],
) {
    for (i,t) in cells.iter().enumerate() {
        if cherry_source(frame,t) && !claimed[i] && !buildings[i] && !stools[i] && !furniture[i]
            && mesh.authored_cells.get(i).is_some_and(Option::is_none)
        {
            claimed[i]=true;
            mesh.authored_cells[i]=Some(CHERRY_LANDSCAPE);
        } else if north_pool::role(frame,t).is_some() && !claimed[i] && !buildings[i] && !stools[i] && !furniture[i]
            && mesh.authored_cells.get(i).is_some_and(Option::is_none) {
            claimed[i]=true;
            mesh.authored_cells[i]=Some(NORTH_POOL_LANDSCAPE);
        }
    }
}

fn basin(frame: &VisualWorldFrame, t: &VisualTile) -> Option<usize> {
    let s = &t.source;
    if frame.scenery_map_at(t.column, t.row) != MAP || s.tile_index != 0x14 {
        return None;
    }
    let (basin, raw) = raw_basin(point(frame, t))?;
    if basin == 0 {
        return north_pool::role(frame,t).is_some_and(|role|role.water()).then_some(0);
    }
    let native = matches!(s.tileset_id.as_ref(), "park" | "mn_river_park")
        && (s.metatile_id == raw
            || (s.tileset_id.as_ref() == "park" && crate::cave_water::standing_water_source(s)));
    // WATER_21 receives an actual standing-water donor or a live native
    // seasonal identity. Block numbers in these aliases are not raw layout.
    let projected = raw == 7
        && ((s.tileset_id.as_ref() == "johto" && s.metatile_id == 0x35)
            || matches!(
                s.tileset_id.as_ref(),
                "mn_live_water" | "mn_live_ice" | "mn_live_ice_hole"
            ));
    (native || projected).then_some(basin)
}

pub(super) fn plaza_level(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    mesh: &TerrainMeshData,
) -> Option<f32> {
    let gather = |wide: bool| {
        let mut heights = cells
            .iter()
            .enumerate()
            .filter_map(|(i, t)| {
                let p = point(frame, t);
                let strip = (44..72).contains(&p.x) && (36..40).contains(&p.y);
                let near = wide
                    && (44..72).contains(&p.x)
                    && (12..56).contains(&p.y)
                    && raw_basin(p).is_none();
                (frame.scenery_map_at(t.column, t.row) == MAP
                    && (strip || near)
                    && matches!(t.source.tileset_id.as_ref(), "park" | "mn_river_park")
                    && matches!(t.source.tile_index, 0 | 6 | 0x16)
                    && (strip || t.source.metatile_id == 1))
                    .then(|| mesh.footing_heights.get(i).copied())
                    .flatten()
                    .filter(|h| h.is_finite())
            })
            .collect::<Vec<_>>();
        heights.sort_by(f32::total_cmp);
        (!heights.is_empty()).then(|| heights[heights.len() / 2])
    };
    gather(false).or_else(|| gather(true))
}

fn remove_sampled_water(surface: &mut SurfaceMeshData, slots: &[Option<usize>], g: &GridGeometry) {
    let mut indices = Vec::with_capacity(surface.indices.len());
    for tri in surface.indices.chunks_exact(3) {
        let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        let center = ids
            .map(|i| Vec3::from_array(surface.positions[i]))
            .into_iter()
            .sum::<Vec3>()
            / 3.;
        let sample = new_bark::sampled_cell(&ids.map(|i| surface.uvs[i]), g)
            .filter(|&i| slots.get(i).is_some_and(Option::is_some));
        // Imported atlas copies outside the actual basin are not its water.
        let match_local = sample.is_some_and(|i| {
            let (w, e, n, s) = g.bounds(i % g.width, i / g.width);
            center.x >= w - g.tile_width
                && center.x <= e + g.tile_width
                && center.z >= n - g.tile_height
                && center.z <= s + g.tile_height
        });
        if !match_local {
            indices.extend_from_slice(tri);
        }
    }
    surface.indices = indices;
}
// Adjacent old shore passes may still generate a leftover solid cliff face
// inside the newly claimed source footprint. Remove only terrain-tagged or
// atlas-sampled faces, and only when all probes lie in owned south cells;
// never touch the actual rail or temporary sculpture material.
fn remove_cherry_relics(surface:&mut SurfaceMeshData,owned:&[bool],g:&GridGeometry,atlas:bool) {
    let mut keep=Vec::with_capacity(surface.indices.len());
    let u=g.tile_width.min(g.tile_height);
    let contains=|v:Vec3| {
        [-0.0003,0.,0.0003].into_iter().any(|dx|[-0.0003,0.,0.0003].into_iter().any(|dz|
            new_bark::cell_at(g,v.x+u*dx,v.z+u*dz).is_some_and(|i|owned.get(i)==Some(&true))))
    };
    for tri in surface.indices.chunks_exact(3) {
        let ids=[tri[0] as usize,tri[1] as usize,tri[2] as usize];
        let p=ids.map(|i|Vec3::from_array(surface.positions[i]));
        let center=(p[0]+p[1]+p[2])/3.;
        let sampled=atlas && new_bark::sampled_cell(&ids.map(|i|surface.uvs[i]),g).is_some_and(|i|owned.get(i)==Some(&true));
        let old_cliff=ids.iter().all(|&i|surface.uvs[i][0]>87900. && surface.uvs[i][0]<88300.
            && surface.uvs[i][1]< -19900. && surface.uvs[i][1]>-20300.);
        let steep=(p[1]-p[0]).cross(p[2]-p[0]).normalize_or_zero().y.abs()<0.82
            && p.iter().map(|q|q.y).fold(f32::NEG_INFINITY,f32::max)
                -p.iter().map(|q|q.y).fold(f32::INFINITY,f32::min)>u*0.21;
        let width=[p[1]-p[0],p[2]-p[1],p[0]-p[2]].into_iter().map(|q|q.with_y(0.).length()).fold(0.,f32::max);
        let old_mineral=steep && width>u*0.42 && ids.iter().all(|&i| {
            let [r,g,b,_]=surface.colors[i];
            surface.uvs[i]==[0.,0.] && r>=g && g>=b && (0.16..0.56).contains(&r) && r-g>0.025
        });
        let old_terrain_bank=ids.iter().all(|&i| {
            let [x,y]=surface.uvs[i];
            (65000.0..69000.0).contains(&x) && ((-110050.0.. -109400.0).contains(&y)||(-100050.0.. -99400.0).contains(&y))
        });
        let old_green_bank=ids.iter().all(|&i| {
            let [r,g,b,_]=surface.colors[i];g>r*1.04 && g>b*1.08
        }) && (p[1]-p[0]).cross(p[2]-p[0]).normalize_or_zero().y.abs()<0.8
            && p.iter().map(|q|q.y).fold(f32::NEG_INFINITY,f32::max)
                -p.iter().map(|q|q.y).fold(f32::INFINITY,f32::min)>u*0.21;
        let inside=p.into_iter().chain([(p[0]+p[1])*0.5,(p[1]+p[2])*0.5,(p[2]+p[0])*0.5,center]).all(contains)
            && p.iter().all(|v|(v.x-center.x).abs()<u*2.1 && (v.z-center.z).abs()<u*2.1);
        if !(inside && (sampled || old_cliff || old_green_bank || old_mineral || old_terrain_bank)) {
            keep.extend_from_slice(tri);
        }
    }
    surface.indices=keep;
}
fn remove_old_ice(
    surface: &mut SurfaceMeshData,
    slots: &[Option<usize>],
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    let mut indices = Vec::with_capacity(surface.indices.len());
    for tri in surface.indices.chunks_exact(3) {
        let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        let p = ids.map(|i| Vec3::from_array(surface.positions[i]));
        let center = (p[0] + p[1] + p[2]) / 3.;
        let owner = new_bark::cell_at(g, center.x, center.z)
            .filter(|&i| slots.get(i).is_some_and(Option::is_some));
        let lake_ice = ids.iter().all(|&i| {
            let uv = surface.uvs[i];
            uv[0] > 90000. && (uv[1] / 100000.).round() == 11.
        });
        let hole = owner.is_some_and(|i| cells[i].source.tileset_id.as_ref() == "mn_live_ice_hole")
            && ids.iter().all(|&i| surface.normals[i][1] > 0.80);
        let keep_sculpture = ids.iter().any(|&i| sculpture_owned(surface.uvs[i]));
        if owner.is_none() || keep_sculpture || !(lake_ice || hole) {
            indices.extend_from_slice(tri);
        }
    }
    surface.indices = indices;
}

fn fit_sculpture(mesh: &mut TerrainMeshData, target: Option<f32>, unit: f32) {
    let bottom = mesh
        .solid
        .positions
        .iter()
        .zip(&mesh.solid.uvs)
        .filter(|(_, uv)| sculpture_owned(**uv))
        .map(|(p, _)| p[1])
        .fold(f32::INFINITY, f32::min);
    if !bottom.is_finite() {
        return;
    }
    let lift = target.map_or(0., |y| y - bottom - 0.025 * unit);
    for (p, uv) in mesh.solid.positions.iter_mut().zip(&mut mesh.solid.uvs) {
        if sculpture_owned(*uv) {
            p[1] += lift;
            *uv = [86610. + (uv[1]-SCULPTURE[1]), 0.];
        }
    }
}

fn fit_cherry_rail(mesh:&mut TerrainMeshData,plaza:Option<f32>,unit:f32) {
    let highest=mesh.solid.positions.iter().zip(&mesh.solid.uvs)
        .filter(|(_,uv)|**uv==CHERRY_RAIL_TAG).map(|(p,_)|p[1]).fold(f32::NEG_INFINITY,f32::max);
    if !highest.is_finite(){return;}
    let lift=plaza.map_or(0.,|y|y+unit*0.78-highest);
    for (p,uv) in mesh.solid.positions.iter_mut().zip(&mut mesh.solid.uvs) {
        if *uv==CHERRY_RAIL_TAG {p[1]+=lift;*uv=[0.;2];}
    }
}

/// Formal basin water is a material-owned native surface, never an atlas
/// donor. UVs contain the exact source-space coordinate on all four corners.
const FORMAL_UV: [f32; 2] = [54000., -54000.];
fn append_formal_pool(mesh: &mut SurfaceMeshData, bounds: [f32; 4], level: f32, point: IVec2) {
    let [w, e, n, s] = bounds;
    let x = FORMAL_UV[0] + point.x as f32;
    let z = FORMAL_UV[1] + point.y as f32;
    append_quad(
        mesh,
        [[w, level, n], [w, level, s], [e, level, s], [e, level, n]],
        [0., 1., 0.],
        [[x, z], [x, z + 1.], [x + 1., z + 1.], [x + 1., z]],
        [0.055, 0.23, 0.25, 1.],
    );
}

/// Deliberately rounded ornamental shoreline, clipped to the exact raw
/// south basin water glyphs. All central $07 movement cells are strictly
/// inside the asymmetric seed; only WALL decoration can transition into land.
fn cherry_distance(x:f32,z:f32)->f32 {
    // Original linden-seed motif: narrow pointed handle-end, fuller
    // cherry-end, with a gentle curved centerline. Different exponents
    // and width on either side create a distinctly unequal outline.
    let u=(x-58.)/9.;
    let center=48.3+0.40*u+0.14*(std::f32::consts::PI*u).sin();
    let half=6.9+0.65*u;
    let exponent=1.6+0.72*((u+0.55)/1.1).clamp(0.,1.);
    let v=((z-center)/half).abs();
    ((u*u+v.powf(exponent)).sqrt()-1.)*6.7
}
fn split_cherry_triangle(tri:[bevy::prelude::Vec2;3],wet:bool)->Vec<bevy::prelude::Vec2> {
    let mut out=Vec::with_capacity(4);
    let mut prev=tri[2];let mut prev_d=cherry_distance(prev.x,prev.y);
    for p in tri {
        let d=cherry_distance(p.x,p.y);
        if (d<0.)!=(prev_d<0.) {
            // The ordinary f32 weighted lerp can move even a constant
            // coordinate by one ULP (e.g. 52.0 to 52.000004). Intersect
            // the edge in one canonical direction so neighboring cells,
            // and both wet/dry halves, get bit-identical boundary points.
            let (a,b,da,db)=if (prev.x,prev.y)<(p.x,p.y) {(prev,p,prev_d,d)} else {(p,prev,d,prev_d)};
            let t=(f64::from(da)/(f64::from(da)-f64::from(db))).clamp(0.,1.);
            let axis=|u:f32,v:f32| (f64::from(u)+(f64::from(v)-f64::from(u))*t) as f32;
            out.push(bevy::prelude::Vec2::new(
                axis(a.x,b.x).clamp(a.x.min(b.x),a.x.max(b.x)),
                axis(a.y,b.y).clamp(a.y.min(b.y),a.y.max(b.y)),
            ));
        }
        if (d<0.)==wet {out.push(p);}
        prev=p;prev_d=d;
    }
    out
}
fn cherry_terrace_height(distance:f32,level:f32,unit:f32)->f32 {
    level+unit*0.15*(distance.max(0.)/0.85).clamp(0.,1.)
}
fn cherry_terrain_color(p:bevy::prelude::Vec2,d:f32,winter:bool)->[f32;4] {
    let grain=new_bark::meadow_noise(p.x*1.7+13.,p.y*1.7-7.);
    // Wet gravel at the very edge, a narrow bright mineral shoulder,
    // then real meadow pigment matching the adjacent park's lawn. The
    // previous olive color covered every blocked cell like a muddy sheet.
    let wet=Vec3::new(0.25,0.29,0.25);
    let gravel=Vec3::new(0.44,0.43,0.35);
    let far=Vec3::new(0.20,0.39,0.14);
    let damp=(d.max(0.)/0.23).clamp(0.,1.);
    let t=((d-0.24)/0.54).clamp(0.,1.);
    let green=t*t*(3.-2.*t);
    let mixed=wet.lerp(gravel,damp).lerp(far,green)+Vec3::splat(grain*0.085);
    let snow=if winter {Vec3::new(0.73,0.82,0.86)}else{mixed};
    mixed.lerp(snow,t).extend(1.).to_array()
}
fn append_cherry_triangle(
    mesh:&mut SurfaceMeshData,points:[Vec3;3],colors:[[f32;4];3],uvs:[[f32;2];3],
) {
    let n=(points[1]-points[0]).cross(points[2]-points[0]);
    if n.length_squared()<1e-8 {return;}
    let n=n.normalize();
    let idx=mesh.positions.len() as u32;
    mesh.positions.extend(points.map(|v|v.to_array()));
    mesh.colors.extend(colors);mesh.uvs.extend(uvs);
    mesh.normals.extend([n.to_array();3]);mesh.indices.extend([idx,idx+1,idx+2]);
}
// Site-specific low planting groups on exact native WALL cells; each
// center and its full visual envelope are checked in the local tests.
const CHERRY_PERENNIALS:[(i32,i32);12]=[(49,42),(51,42),(49,44),(49,51),(51,53),(52,54),(66,42),(66,44),(65,54),(66,54),(50,54),(49,53)];
const CHERRY_SEDGE:[(i32,i32);6]=[(52,42),(50,43),(49,50),(50,52),(64,42),(66,53)];
const CHERRY_PEBBLES:[(i32,i32);7]=[(49,45),(49,52),(50,53),(51,54),(53,54),(65,42),(66,43)];
fn cherry_cell(
    mesh:&mut SurfaceMeshData, p:IVec2,bounds:[f32;4],level:f32,wet_raw:bool,ice:bool,
    winter:bool,g:&GridGeometry,origin:[i32;2],
) {
    use bevy::prelude::Vec2;
    let [w,e,n,s]=bounds;let unit=g.tile_width.min(g.tile_height);
    let to_world=|q:Vec2,y:f32|Vec3::new(w+(q.x-p.x as f32)*(e-w),y,n+(q.y-p.y as f32)*(s-n));
    // Only subdivide the ornamental WALL border where a curve cuts the
    // underlying 8px glyph. Shared exact map coordinates make every
    // neighboring cell generate the same contour vertices while streaming.
    let steps=if wet_raw {4} else {1};
    for z in 0..steps {for x in 0..steps {
        let f=steps as f32;
        let a=p.as_vec2()+Vec2::new(x as f32/f,z as f32/f);
        let b=a+Vec2::new(0.,1./f);let c=a+Vec2::splat(1./f);let d=a+Vec2::new(1./f,0.);
        for tri in [[a,b,c],[a,c,d]] {
            for is_water in [false,true] {
                if is_water && !wet_raw {continue;}
                let poly=if wet_raw {split_cherry_triangle(tri,is_water)} else {tri.to_vec()};
                for j in 1..poly.len().saturating_sub(1) {
                    let uv=[poly[0],poly[j],poly[j+1]];
                    if is_water {
                        let pos=uv.map(|q|to_world(q,level));
                        if ice {
                            ice_ground::append_lake_triangle(mesh,pos,g,origin);
                        } else {
                            append_cherry_triangle(mesh,pos,[[0.055,0.23,0.25,1.];3],uv.map(|v|[FORMAL_UV[0]+v.x,FORMAL_UV[1]+v.y]));
                        }
                    } else {
                        // Old square coping recedes into a warm mineral bank
                        // with a low bevel, never higher than the plaza.
                        let distance=uv.map(|q|cherry_distance(q.x,q.y).max(0.));
                        let pos=std::array::from_fn(|k|to_world(uv[k],cherry_terrace_height(distance[k],level,unit)));
                        let colors=std::array::from_fn(|k|cherry_terrain_color(uv[k],distance[k],winter));
                        // Same native map-anchored lawn grain domain as
                        // surrounding park, rather than an untextured slab.
                        let ground=uv.map(|v|[66000.+v.x,-90000.+v.y]);
                        append_cherry_triangle(mesh,pos,colors,ground);
                    }
                }
            }
        }
    }}
    // Site-designed low perennial pockets: clustered native grasses and
    // flowers rather than random single bushes. All occupy former WALL
    // ornament, never the native promenade or surfable interior.
    let q=p.as_vec2()+Vec2::splat(0.5);
    let d=cherry_distance(q.x,q.y);
    let seed=((p.x.wrapping_mul(73)^p.y.wrapping_mul(151)).rem_euclid(19)) as f32/19.;
    // Four linked perennial borders, including exact dry trim cells
    // beyond the former wet decorative area. The nearer groups hug the
    // curved gravel edge; back rows fill the old barren green band.
    let perennial=CHERRY_PERENNIALS.contains(&(p.x,p.y));
    let sedge=CHERRY_SEDGE.contains(&(p.x,p.y));
    let stone=CHERRY_PEBBLES.contains(&(p.x,p.y));
    if d>0.33 && d<3.0 && (perennial||sedge||stone) {
        let root=to_world(q,cherry_terrace_height(d,level,unit));
        if perennial {
            crate::understory::append_native_perennial(mesh,root,Vec3::new(unit*0.56,unit*0.54,unit*0.56),seed*6.283185,winter);
        } else if sedge {
            crate::understory::append_native_sedge(mesh,root,Vec3::new(unit*0.32,unit*0.50,unit*0.32),seed*6.283185,winter);
        } else {
            // Three ring, beveled, water-worn granite/limestone pebble:
            // no massive rectangular ledge protruding into the pond.
            let radial=|i:usize,r:f32,y:f32| {
                let a=i as f32*std::f32::consts::TAU/7.+seed*7.;
                root+Vec3::new(a.cos()*r*(0.85+seed*0.31),y,a.sin()*r*0.73)*unit
            };
            let stone=if winter {[0.67,0.75,0.79,1.]}else{[0.42,0.41,0.34,1.]};
            for i in 0..7 {
                let j=(i+1)%7;
                let [a,b,c,d]=[radial(i,0.24,-0.02),radial(j,0.24,-0.02),radial(j,0.17,0.105),radial(i,0.17,0.105)];
                for tri in [[a,b,c],[a,c,d],[d,c,root+Vec3::Y*unit*0.14]] {
                    append_cherry_triangle(mesh,tri,[stone;3],[[0.;2];3]);
                }
            }
        }
    }
}

pub(super) fn finish(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    let unit = g.tile_width.min(g.tile_height);
    if cells.len() != g.width * g.height
        || !cells
            .iter()
            .any(|t| frame.scenery_map_at(t.column, t.row) == MAP)
    {
        fit_sculpture(mesh, None, unit);
        fit_cherry_rail(mesh,None,unit);
        return;
    }
    let trace = std::env::var_os("CRYSTAL_RENDER_WATER_BANK_TRACE").is_some();
    let slots = cells.iter().enumerate().map(|(i,t)| {
        if mesh.authored_cells.get(i).copied().flatten()==Some(NORTH_POOL_LANDSCAPE) {
            north_pool::role(frame,t).is_some_and(|r|r.water()).then_some(0)
        } else {
            basin(frame,t)
        }
    }).collect::<Vec<_>>();
    let has_cherry=mesh.authored_cells.iter().any(|&v|v==Some(CHERRY_LANDSCAPE)||v==Some(NORTH_POOL_LANDSCAPE));
    if !slots.iter().any(Option::is_some) && !has_cherry {
        if trace && frame.map_id.as_ref() == MAP {
            eprintln!(
                "northstar park basin no eligible raw water glyphs; origin={:?} grid={:?}",
                frame.grid_origin, frame.grid_size
            );
        }
        fit_sculpture(mesh, None, unit);
        fit_cherry_rail(mesh,None,unit);
        return;
    }
    // The verified raw row 9 boardwalk is entirely FLOOR; its nominal source
    // datum is zero when a retained terrain slice omits that middle strip.
    // Prefer the actual fitted support of any visible boardwalk/near plaza.
    let sampled_plaza = plaza_level(frame, cells, mesh);
    let plaza = sampled_plaza.unwrap_or(0.0);
    let mut frozen = [false; 2];
    for (i, slot) in slots.iter().enumerate() {
        let Some(b) = *slot else {
            continue;
        };
        if matches!(
            cells[i].source.tileset_id.as_ref(),
            "mn_live_ice" | "mn_live_ice_hole"
        ) {
            frozen[b] = true;
        }
    }
    if trace {
        eprintln!(
            "northstar park basin source: counts=({},{}) frozen={frozen:?} plaza={sampled_plaza:?} nominal={plaza} origin={:?}",
            slots.iter().filter(|s| **s == Some(0)).count(),
            slots.iter().filter(|s| **s == Some(1)).count(),
            frame.grid_origin
        );
    }
    let level = plaza - unit * 0.12;
    let owned=mesh.authored_cells.iter().map(|&c|c==Some(CHERRY_LANDSCAPE)).collect::<Vec<_>>();
    if owned.iter().any(|&v|v) {
        remove_cherry_relics(&mut mesh.textured,&owned,g,true);
        remove_cherry_relics(&mut mesh.animated_textured,&owned,g,true);
        remove_cherry_relics(&mut mesh.solid,&owned,g,false);
        remove_cherry_relics(&mut mesh.animated_solid,&owned,g,false);
    }
    let north_owned=mesh.authored_cells.iter().map(|&c|c==Some(NORTH_POOL_LANDSCAPE)).collect::<Vec<_>>();
    if north_owned.iter().any(|&v|v) {
        remove_cherry_relics(&mut mesh.textured,&north_owned,g,true);
        remove_cherry_relics(&mut mesh.animated_textured,&north_owned,g,true);
        remove_cherry_relics(&mut mesh.solid,&north_owned,g,false);
        remove_cherry_relics(&mut mesh.animated_solid,&north_owned,g,false);
    }
    remove_sampled_water(&mut mesh.textured, &slots, g);
    remove_sampled_water(&mut mesh.animated_textured, &slots, g);
    remove_old_ice(&mut mesh.solid, &slots, cells, g);
    remove_old_ice(&mut mesh.animated_solid, &slots, cells, g);
    // The central core stays a complete full wet or ice tile. The south
    // WALL ornament cells alone become a curved low landscape shore.
    for (i,t) in cells.iter().enumerate() {
        if mesh.authored_cells.get(i).copied().flatten()!=Some(CHERRY_LANDSCAPE) {continue;}
        let p=point(frame,t);
        let core=raw_basin(p).is_some_and(|(_,raw)|raw==7);
        if core {continue;}
        let (w,e,n,s)=g.bounds(i%g.width,i/g.width);
        let origin=frame.scenery_grid_origin_at(t.column,t.row).to_array();
        let winter=crate::minnesota::frame_snow_cover(frame,MAP,[p.x as f32,p.y as f32])>=0.5;
        cherry_cell(&mut mesh.solid,p,[w,e,n,s],level,slots[i]==Some(1),frozen[1],winter,g,origin);
    }
    north_pool::render(mesh,frame,cells,g,plaza,level,frozen[0]);
    for (i, slot) in slots.iter().enumerate() {
        let Some(b) = *slot else {
            continue;
        };
        if north_owned[i] {continue;}
        let (w, e, n, s) = g.bounds(i % g.width, i / g.width);
        if mesh.authored_cells.get(i).copied().flatten()==Some(CHERRY_LANDSCAPE)
            && !raw_basin(point(frame,cells[i])).is_some_and(|(_,raw)|raw==7) {
            continue;
        }
        if frozen[b] {
            let points = [[w, level, n], [w, level, s], [e, level, s], [e, level, n]];
            let t = cells[i];
            let origin = frame.scenery_grid_origin_at(t.column, t.row).to_array();
            if t.source.tileset_id.as_ref() == "mn_live_ice_hole" {
                ice_ground::append_lake_hole(
                    &mut mesh.solid,
                    points,
                    g,
                    origin,
                    [t.source.subtile_column % 2, t.source.subtile_row % 2],
                );
            } else {
                ice_ground::append_lake(&mut mesh.solid, points, g, origin);
            }
        } else {
            append_formal_pool(&mut mesh.solid, [w, e, n, s], level, point(frame, cells[i]));
        }
        // Real swimmer/ice actor support follows the new visual sheet only
        // on native basin core cells. The authored blocked trim is unchanged.
        if raw_basin(point(frame, cells[i])).is_some_and(|(_, raw)| raw == 7) {
            if let Some(height) = mesh.footing_heights.get_mut(i) {
                *height = level;
            }
        }
        // The new continuous south landscape owns the waterline; do not
        // reintroduce tiny rectangular bars at the previous source contour.
        if b==1 && mesh.authored_cells.get(i).copied().flatten()==Some(CHERRY_LANDSCAPE) {continue;}
        // Narrow, low dressed limestone lip inside each exact wet-to-dry
        // contact. No overhang onto the public path or existing outer coping.
        for (dx, dz, bounds) in [
            (-1, 0, [w, w + unit * 0.075, n, s]),
            (1, 0, [e - unit * 0.075, e, n, s]),
            (0, -1, [w, e, n, n + unit * 0.075]),
            (0, 1, [w, e, s - unit * 0.075, s]),
        ] {
            let (x, z) = ((i % g.width) as isize + dx, (i / g.width) as isize + dz);
            if x < 0 || z < 0 || x >= g.width as isize || z >= g.height as isize {
                continue;
            }
            if slots[z as usize * g.width + x as usize].is_some() {
                continue;
            }
            let [a, b, c, d] = bounds;
            super::modeled_interiors::architecture_box(
                &mut mesh.solid,
                [a, b, level - unit * 0.04, level + unit * 0.027, c, d],
                [0.58, 0.53, 0.44],
            );
        }
    }
    fit_sculpture(
        mesh,
        slots.iter().any(|v| *v == Some(1)).then_some(level),
        unit,
    );
    fit_cherry_rail(mesh,Some(plaza),unit);
    if std::env::var_os("CRYSTAL_RENDER_WATER_BANK_TRACE").is_some() {
        eprintln!(
            "northstar shallow formal park basins: {} cells level={level} plaza={plaza} unit={unit}",
            slots.iter().filter(|v| v.is_some()).count()
        );
    }
}

/// The north formal pool intentionally keeps its source shape. Its old
/// dry-sampled mineral shelves survived the first water material repair,
/// including geometry appended by the late coping pass. Remove residual
/// terrain only inside native actual wet-glyph cells. Do not change any
/// profile or footing (north sides include real Surf and FLOOR collisions).
pub(super) fn finish_north_pool_relics(
    mesh:&mut TerrainMeshData,frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,
) {
    let mask=cells.iter().enumerate().map(|(i,t)| {
        // The late park limestone pass may append terrain faces after the
        // north basin already rendered. Authored ownership is not evidence
        // those new residual faces are safe. Only the authenticated wet role
        // participates; the two native walkable side piers and coping do not.
        match north_pool::role(frame,t) {
            Some(role) => role.water(),
            None => basin(frame,t)==Some(0) && mesh.authored_cells.get(i).copied().flatten()!=Some(NORTH_POOL_LANDSCAPE),
        }
    }).collect::<Vec<_>>();
    if !mask.iter().any(|&b|b) {return;}
    remove_cherry_relics(&mut mesh.textured,&mask,g,true);
    remove_cherry_relics(&mut mesh.animated_textured,&mask,g,true);
    remove_cherry_relics(&mut mesh.solid,&mask,g,false);
    remove_cherry_relics(&mut mesh.animated_solid,&mask,g,false);
    north_pool::fittings(mesh, frame, cells, g);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_render_api::VisualTileSource;
    #[test]
    fn rounded_cherry_bank_only_carves_native_wall_decoration_never_walking_water() {
        use bevy::prelude::Vec2;
        // This exact horizontal edge used to extrude outside native cell
        // (66,49), because glam weighted f32 lerp yielded y=48.999996.
        // Neighboring triangle winding must not alter the shared seam.
        let a=Vec2::new(66.75,49.);let b=Vec2::new(67.,49.);
        let c=Vec2::new(66.75,49.25);let d=Vec2::new(67.,48.75);
        let edge=|poly:Vec<Vec2>|poly.into_iter().find(|q|q.y==49.&&q.x>66.75&&q.x<67.).expect("actual clipped edge");
        let seam=edge(split_cherry_triangle([a,b,c],true));
        assert_eq!(seam,edge(split_cherry_triangle([b,a,d],true)));
        assert_eq!(seam,edge(split_cherry_triangle([a,b,c],false)));
        assert_eq!(seam,edge(split_cherry_triangle([b,a,d],false)));
        let mut carved=0.;
        for z in 40..56 {for x in 48..68 {
            let p=IVec2::new(x,z);
            let Some((b,block))=raw_basin(p) else {continue;};
            assert_eq!(b,1);
            if block==7 {
                // Every point of the complete WATER_21 central rectangle,
                // not just each cell center, remains inside the new water.
                for dz in 0..=4 {for dx in 0..=4 {
                    assert!(cherry_distance(x as f32+dx as f32/4.,z as f32+dz as f32/4.)<0.);
                }}
                continue;
            }
            let area=|poly:&[Vec2]|(1..poly.len().saturating_sub(1)).map(|i|
                (poly[i]-poly[0]).perp_dot(poly[i+1]-poly[0]).abs()*0.5).sum::<f32>();
            let mut total=0.;
            for j in 0..4 {for i in 0..4 {
                let a=p.as_vec2()+Vec2::new(i as f32/4.,j as f32/4.);
                let b=a+Vec2::new(0.,0.25);let c=a+Vec2::splat(0.25);let d=a+Vec2::new(0.25,0.);
                for t in [[a,b,c],[a,c,d]] {
                    let wet=split_cherry_triangle(t,true);let dry=split_cherry_triangle(t,false);
                    assert!((area(&wet)+area(&dry)-0.03125).abs()<1e-5);
                    total+=area(&wet)+area(&dry);carved+=area(&dry);
                    for q in wet.iter().chain(dry.iter()) {
                        assert!(q.x>=p.x as f32 && q.x<=p.x as f32+1.);
                        assert!(q.y>=p.y as f32 && q.y<=p.y as f32+1.);
                    }
                }
            }}
            assert!((total-1.).abs()<1e-4);
        }}
        assert!(carved>12. && carved<100.,"a genuine substantial rounded bank, not a renamed rectangle");
        let span=|x:f32|(0..=560).filter(|j|cherry_distance(x,41.+*j as f32/40.)<0.).count();
        assert!(span(64.)>span(52.)+30,"fuller cherry-end must differ from tapered handle-end");
        for &(x,z) in CHERRY_PERENNIALS.iter().chain(CHERRY_SEDGE.iter()).chain(CHERRY_PEBBLES.iter()) {
            // Source collision receipt: entire outer bank is WALL,
            // excluding the central $07 movement rectangle and two
            // approach FLOOR halves above row 42.
            assert!((49..=66).contains(&x)&&(42..=54).contains(&z));
            assert!(!(52..64).contains(&x)||!(44..52).contains(&z));
            assert!(raw_basin(IVec2::new(x,z)).is_none_or(|(b,raw)|b==1&&raw!=7));
            let radius=if CHERRY_PERENNIALS.contains(&(x,z)){0.35}else{0.30};
            for dx in [-radius,radius] {for dz in [-radius,radius] {
                assert!(cherry_distance(x as f32+0.5+dx,z as f32+0.5+dz)>0.,"perennial footprint {x},{z} must be dry");
            }}
        }
        // Raw presentation and shader use the same map-registered curve.
        let shader=include_str!("../voxel_surface.wesl");
        assert!(shader.contains("let center=48.3+0.40*u+0.14*sin(3.14159265*u)") && shader.contains("let exponent=1.6+0.72*clamp((u+0.55)/1.1,0.0,1.0)"));
    }

    #[test]
    fn north_pool_residual_shelf_is_removed_without_erasing_native_water_or_dry_support() {
        use bevy::prelude::{Handle,UVec2,Vec2};
        let frame=VisualWorldFrame {
            map_id:MAP.into(),grid_origin:IVec2::new(48,14),grid_size:UVec2::new(2,1),tile_size:Vec2::splat(8.),
            tiles:vec![
                VisualTile{column:0,row:0,source:VisualTileSource{tileset_id:"park".into(),metatile_id:8,subtile_column:0,subtile_row:2,tile_index:0x15},priority:false,texture:Handle::default(),animation_frames:None},
                VisualTile{column:1,row:0,source:VisualTileSource{tileset_id:"park".into(),metatile_id:8,subtile_column:1,subtile_row:2,tile_index:0x14},priority:false,texture:Handle::default(),animation_frames:None},
            ],..Default::default()
        };
        let cells=frame.tiles.iter().collect::<Vec<_>>();
        let g=GridGeometry{width:2,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        let mut mesh=TerrainMeshData{footing_heights:vec![2.,-0.96],authored_cells:vec![Some(NORTH_POOL_LANDSCAPE);2],..Default::default()};
        let bank=[Vec3::new(9.,0.,1.),Vec3::new(9.,4.,6.),Vec3::new(14.,4.,6.)];
        append_cherry_triangle(&mut mesh.solid,bank,[[0.44,0.38,0.29,1.];3],[[88049.,-20014.];3]);
        append_cherry_triangle(&mut mesh.solid,bank.map(|p|p-Vec3::X*8.),[[0.44,0.38,0.29,1.];3],[[88048.,-20014.];3]);
        append_formal_pool(&mut mesh.solid,[8.,16.,0.,8.],-0.96,IVec2::new(49,14));
        // A real authored dry-facing stone facet meets this wet cell's
        // edge; it has its own reserved paver/stone UV, not old terrain.
        let new_face=[Vec3::new(8.,-0.96,1.),Vec3::new(8.,2.,1.),Vec3::new(8.,2.,5.)];
        append_cherry_triangle(&mut mesh.solid,new_face,[[0.44,0.43,0.36,1.];3],[north_pool::FACADE_UV;3]);
        finish_north_pool_relics(&mut mesh,&frame,&cells,&g);
        assert_eq!(mesh.footing_heights,[2.,-0.96]);
        assert_eq!(&mesh.solid.indices[..3],&[3,4,5]);
        assert_eq!(mesh.solid.indices.len(),12);
        assert!(mesh.solid.uvs[6..10].iter().all(|v|v[0]>54000.));
        assert!(mesh.solid.indices[9..].iter().all(|&i|mesh.solid.uvs[i as usize]==north_pool::FACADE_UV));
    }

    #[test]
    fn sculpture_fit_keeps_each_optical_role_and_relative_geometry() {
        let mut mesh=TerrainMeshData::default();
        for role in 1..=3 {
            let a=Vec3::new(1.,role as f32,1.);
            append_cherry_triangle(&mut mesh.solid,[a,a+Vec3::X,a+Vec3::Z],
                [[0.70,0.20,0.10,1.];3],[sculpture_tag(role);3]);
        }
        fit_sculpture(&mut mesh,Some(3.),8.);
        for (i,role) in (1..=3).enumerate() {
            assert_eq!(mesh.solid.uvs[i*3],[86610.+role as f32,0.]);
            assert!((mesh.solid.positions[i*3][1]-(2.8+i as f32)).abs()<1e-5);
        }
    }

    #[test]
    fn cherry_rail_marker_is_not_mineral_relic_and_seats_to_measured_plaza() {
        let mut mesh=TerrainMeshData::default();
        let g=GridGeometry{width:1,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        let p=[Vec3::new(1.,-1.04,1.),Vec3::new(1.,6.24,1.),Vec3::new(1.6,6.24,1.)];
        append_cherry_triangle(&mut mesh.solid,p,[[0.25,0.20,0.10,1.];3],[CHERRY_RAIL_TAG;3]);
        remove_cherry_relics(&mut mesh.solid,&[true],&g,false);
        assert_eq!(mesh.solid.indices,[0,1,2]);
        fit_cherry_rail(&mut mesh,Some(3.5),8.);
        assert!(mesh.solid.uvs.iter().all(|&uv|uv==[0.;2]));
        assert!((mesh.solid.positions[1][1]-(3.5+6.24)).abs()<1e-5);
        assert!(mesh.solid.positions[0][1]<3.5);
    }

    #[test]
    fn cherry_rail_and_post_width_stay_on_dry_wall_outline() {
        use bevy::prelude::Vec2;
        for [a,b] in super::super::minnesota_route_art::CHERRY_RAILS {
            let a=Vec2::from_array(a)+Vec2::new(52.,44.);
            let b=Vec2::from_array(b)+Vec2::new(52.,44.);
            for j in 0..=200 {
                let point=a.lerp(b,j as f32/200.);
                for dx in [-0.11,0.11] {for dz in [-0.11,0.11] {
                    let p=point+Vec2::new(dx,dz);
                    assert!((48.0..68.0).contains(&p.x)&&(42.0..56.0).contains(&p.y));
                    assert!(raw_basin(p.floor().as_ivec2()).is_none(),"rail entered raw water glyph");
                    assert!(p.x<49.||p.x>67.||p.y>=55.);
                }}
            }
        }
    }

    #[test]
    fn cherry_border_keeps_same_contour_when_water_freezes() {
        let g=GridGeometry{width:1,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        // Partial wet WALL tile at the curved western bank. No planted prop
        // at this seed; both representations must fill the same exact mask.
        let p=IVec2::new(50,44);
        let mut warm=SurfaceMeshData::default();let mut cold=SurfaceMeshData::default();
        cherry_cell(&mut warm,p,[0.,8.,0.,8.],-0.96,true,false,false,&g,[50,44]);
        cherry_cell(&mut cold,p,[0.,8.,0.,8.],-0.96,true,true,true,&g,[50,44]);
        assert_eq!(warm.positions,cold.positions);
        assert_eq!(warm.indices,cold.indices);
        assert!(warm.positions.iter().all(|q|q[0]>=0. && q[0]<=8. && q[2]>=0. && q[2]<=8. && q[1]>=-0.96 && q[1]<=0.25));
        assert!(warm.uvs.iter().any(|v|v[0]>54000.) && cold.uvs.iter().any(|v|v[0]>90000.));
        let area=|m:&SurfaceMeshData|m.indices.chunks_exact(3).map(|t|{
            let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(m.positions[i as usize]));
            (b-a).cross(c-a).y.abs()*0.5
        }).sum::<f32>();
        assert!((area(&warm)-64.).abs()<0.01 && (area(&cold)-64.).abs()<0.01);
    }

    #[test]
    fn cherry_relic_cleanup_keeps_landmark_and_public_lane_faces() {
        let g=GridGeometry{width:2,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        let mut surface=SurfaceMeshData::default();
        let bank=[Vec3::new(1.,0.,1.),Vec3::new(1.,4.,6.),Vec3::new(6.,4.,6.)];
        append_cherry_triangle(&mut surface,bank,[[0.3,0.32,0.2,1.];3],[[88049.,-20044.];3]);
        append_cherry_triangle(&mut surface,bank.map(|p|p+Vec3::X*8.),[[0.3,0.32,0.2,1.];3],[[88049.,-20044.];3]);
        append_cherry_triangle(&mut surface,bank,[[0.7,0.7,0.7,1.];3],[SCULPTURE;3]);
        remove_cherry_relics(&mut surface,&[true,false],&g,false);
        assert_eq!(surface.indices,[3,4,5,6,7,8]);
    }

    #[test]
    fn cherry_reservation_does_not_consume_promenade_or_conflicting_source_owner() {
        use bevy::prelude::{Handle,UVec2,Vec2};
        let source=|b:u16,x:u8,z:u8,glyph:u16|VisualTileSource{tileset_id:"mn_river_park".into(),metatile_id:b,subtile_column:x,subtile_row:z,tile_index:glyph};
        let tile=|column,row,source|VisualTile{column,row,source,priority:false,texture:Handle::default(),animation_frames:None};
        let frame=VisualWorldFrame{
            map_id:MAP.into(),grid_origin:IVec2::new(48,40),grid_size:UVec2::new(20,16),tile_size:Vec2::splat(8.),
            tiles:vec![
                tile(0,0,source(0x43,0,0,0)), // real FLOOR approach
                tile(0,2,source(0x43,0,2,0x23)), // blocked hoop course
                tile(4,4,source(7,0,0,0x14)), // actual core water
                tile(0,4,source(0x41,0,0,0x15)), // outer side bank
                tile(5,4,source(7,1,0,0x16)), // changed glyph, reject
            ],..Default::default()
        };
        let cells=frame.tiles.iter().collect::<Vec<_>>();
        let mut mesh=TerrainMeshData{authored_cells:vec![None,None,None,Some("preserved"),None],footing_heights:vec![2.;5],..Default::default()};
        let mut claims=vec![false;5];let no=vec![false;5];
        claim_cherry_landscape(&mut mesh,&frame,&cells,&mut claims,&no,&no,&no);
        assert_eq!(claims,[false,true,true,false,false]);
        assert_eq!(mesh.authored_cells,[None,Some(CHERRY_LANDSCAPE),Some(CHERRY_LANDSCAPE),Some("preserved"),None]);
        assert_eq!(mesh.footing_heights,[2.;5]);
        let mut shapes=vec![crate::profile::CellShape::Water;5];resolve_cherry_profiles(&frame,&cells,&mut shapes);
        assert_eq!(shapes,[crate::profile::CellShape::Water,crate::profile::CellShape::Flat,crate::profile::CellShape::Flat,crate::profile::CellShape::Flat,crate::profile::CellShape::Water]);
    }

    #[test]
    fn formal_pool_optics_contour_covers_exact_native_wet_dry_boundary_without_internal_edges() {
        use std::collections::BTreeSet;
        // Read the actual WESL contour, rather than maintaining a second,
        // independently guessed copy of the basin in this test. Each pair
        // is a source-cell corner. Expand its axis-aligned segments into
        // unit edges and compare against the raw wet-cell mask.
        let shader = include_str!("../voxel_surface.wesl");
        let edge = |a: (i32, i32), b: (i32, i32)| if a < b { (a,b) } else { (b,a) };
        for (basin, label) in [(0, "FORMAL_NORTH_BOUNDARY"), (1, "FORMAL_SOUTH_BOUNDARY")] {
            let corners=if basin==0{24}else{12};
            let rows = shader.split_once(&format!("const {label}:")).unwrap().1
                .split_once(&format!("= array<vec2<f32>,{corners}>(")).unwrap().1
                .split_once(");").unwrap().0;
            let points = rows.split("vec2<f32>(").skip(1).map(|part| {
                let pair = part.split_once(')').unwrap().0.split_once(',').unwrap();
                let x = pair.0.trim().parse::<f32>().unwrap();
                let z = pair.1.trim().parse::<f32>().unwrap();
                assert_eq!(x.fract(),0.);
                assert_eq!(z.fract(),0.);
                (x as i32,z as i32)
            }).collect::<Vec<_>>();
            assert_eq!(points.len(),corners);
            let mut contour = BTreeSet::new();
            for (&a,&b) in points.iter().zip(points.iter().cycle().skip(1)) {
                assert!(a!=b && (a.0==b.0 || a.1==b.1));
                let step=((b.0-a.0).signum(),(b.1-a.1).signum());
                let mut q=a;
                while q!=b {
                    let next=(q.0+step.0,q.1+step.1);
                    assert!(contour.insert(edge(q,next)),"duplicate contour segment");
                    q=next;
                }
            }
            let wet=|x,z| if basin==0 {
                north_pool::native(IVec2::new(x,z)).is_some_and(|(_,_,r)|r.water())
            }else{
                raw_basin(IVec2::new(x,z)).is_some_and(|(owner,_)|owner==basin)
            };
            let mut actual=BTreeSet::new();
            for z in 12..56 {
                for x in 48..68 {
                    if !wet(x,z) {continue;}
                    for ((nx,nz),a,b) in [
                        ((x,z-1),(x,z),(x+1,z)),
                        ((x+1,z),(x+1,z),(x+1,z+1)),
                        ((x,z+1),(x+1,z+1),(x,z+1)),
                        ((x-1,z),(x,z+1),(x,z)),
                    ] {
                        if !wet(nx,nz) {actual.insert(edge(a,b));}
                    }
                }
            }
            assert_eq!(contour,actual,"shader must see precisely the real wet/dry contour");
            // The signed-free distance to a true finite boundary is
            // continuous at both former artificial x52/x64 seams.
            let distance=|x:f32,z:f32| points.iter().zip(points.iter().cycle().skip(1))
                .map(|(&(ax,az),&(bx,bz))| {
                    let a=bevy::prelude::Vec2::new(ax as f32,az as f32);
                    let b=bevy::prelude::Vec2::new(bx as f32,bz as f32);
                    let segment=b-a;
                    let delta=bevy::prelude::Vec2::new(x,z)-a;
                    (delta-segment*(delta.dot(segment)/segment.length_squared()).clamp(0.,1.)).length()
                }).fold(f32::INFINITY,f32::min);
            // At z=28 the old x52/x64 pseudo-edges lie inside actual
            // uninterrupted Surf water. At z=22 they are now correctly
            // genuine edges of the two native FLOOR piers.
            let z=if basin==0 {28.} else {48.};
            if basin==0 {
                for x in [52.,64.] {
                    assert_eq!(distance(x,22.),0.,"real native pier has a shoreline");
                    assert!((distance(x-0.01,22.)-distance(x+0.01,22.)).abs()<0.021);
                }
            }
            for x in [52.,64.] {
                assert!((distance(x-0.01,z)-distance(x+0.01,z)).abs()<0.021);
                assert!(distance(x,z)>2.9,"former internal seam is not shoreline");
            }
        }
    }

    #[test]
    fn cropped_native_park_keeps_actual_static_or_projected_water_without_plaza_samples() {
        use bevy::prelude::{Handle, UVec2, Vec2};
        let frame = VisualWorldFrame {
            map_id: MAP.into(),
            grid_origin: IVec2::new(52, 16),
            grid_size: UVec2::new(2, 2),
            tile_size: Vec2::splat(8.),
            tiles: (0..4)
                .map(|i| VisualTile {
                    column: i % 2,
                    row: i / 2,
                    priority: false,
                    texture: Handle::default(),
                    animation_frames: None,
                    source: VisualTileSource {
                        tileset_id: "johto".into(),
                        metatile_id: 0x35,
                        subtile_column: (i % 2) as u8,
                        subtile_row: (i / 2) as u8,
                        tile_index: 0x14,
                    },
                })
                .collect(),
            ..Default::default()
        };
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        let g = GridGeometry {
            width: 2,
            height: 2,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = TerrainMeshData {
            footing_heights: vec![-16.; 4],
            ..Default::default()
        };
        finish(&mut mesh, &frame, &cells, &g);
        assert!(mesh.textured.indices.is_empty());
        assert_eq!(
            mesh.solid
                .uvs
                .iter()
                .filter(|uv| uv[0] >= FORMAL_UV[0]
                    && uv[1] >= FORMAL_UV[1]
                    && uv[1] < FORMAL_UV[1] + 100.)
                .count(),
            16
        );
        assert_eq!(mesh.animated_textured.indices.len(), 0);
        assert!(
            mesh.footing_heights
                .iter()
                .all(|y| (*y + 0.96).abs() < 0.00001)
        );
        assert!(
            mesh.solid
                .positions
                .iter()
                .zip(&mesh.solid.uvs)
                .filter(|(_, uv)| uv[0] >= FORMAL_UV[0]
                    && uv[1] >= FORMAL_UV[1]
                    && uv[1] < FORMAL_UV[1] + 100.)
                .all(|(p, _)| (p[1] + 0.96).abs() < 0.00001)
        );
        assert_eq!(mesh.solid.uvs[0], [54052., -53984.]);
        assert_eq!(mesh.solid.uvs[2], mesh.solid.uvs[0].map(|v| v + 1.));
        // Exact dry hoop course does not acquire water even if an unrelated
        // projected source happened to reuse the same glyph.
        let mut t = frame.tiles[0].clone();
        t.column = 0;
        t.row = 18;
        assert_eq!(basin(&frame, &t), None);
    }

    #[test]
    fn exact_park_basin_source_only_authorizes_native_water_glyphs_in_two_footprints() {
        let frame = VisualWorldFrame {
            map_id: MAP.into(),
            ..Default::default()
        };
        let mut t = super::super::tests::frame(
            1,
            1,
            vec![super::super::tests::source_with_tile(7, 0, 0, 0x14)],
        )
        .tiles
        .remove(0);
        t.source = VisualTileSource {
            tileset_id: "park".into(),
            metatile_id: 0x41,
            subtile_column: 1,
            subtile_row: 0,
            tile_index: 0x14,
        };
        t.column = 49;
        t.row = 24;
        assert_eq!(basin(&frame, &t), None); // obsolete blocked wing
        t.source.metatile_id = 7;
        assert_eq!(basin(&frame, &t), Some(0)); // true current native WATER_21
        t.row = 20;
        assert_eq!(basin(&frame, &t), None); // current dry FLOOR pier
        t.source.metatile_id = 0x41;
        t.row = 45;
        assert_eq!(basin(&frame, &t), Some(1));
        t.source.tile_index = 0x15;
        assert_eq!(basin(&frame, &t), None);
        t.source.tile_index = 0x14;
        t.column = 47;
        assert_eq!(basin(&frame, &t), None);
    }
}
