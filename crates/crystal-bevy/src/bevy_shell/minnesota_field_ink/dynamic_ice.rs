//! Quiet, translucent lake ice. A pair of sparse fracture systems is
//! sampled at world-space pixels, without random state or tile-local noise.
//! Native authored ice courses and fishing holes retain their existing art.
/// Authenticated Gunflint, North Shore, Border Pines and Rainy River old outdoor slip ponds thaw with the RTC and now
/// have natural outdoor ice permission when frozen. These two imported
/// legacy glyphs still rendered a different turquoise lake in snow. Keep
/// other authored ice art (especially indoor puzzles) on its existing path.
pub(super) fn legacy_seasonal_source(
    name:&str,bank:&str,layout:&[u8],palette:&[u8],block:u16,glyph:u8,x:usize,y:usize,raw:&str,
    indices:&[u8;64],
)->bool {
    let authorized=match (name,bank){
        ("MnR17C00R00"|"MnR17C00R01","mn_winter_border_pines")=>matches!(block,0x3e|0x76|0x77|0x7a|0x7e),
        ("MnR12C00R00","mn_winter_gunflint")=>matches!(block,0x3e|0x78|0x7a|0x7b),
        ("MnR13C00R00","mn_outdoor_winter_stairs")=>block==0x85,
        ("MnR13C00R01","mn_winter_north_shore")=>matches!(block,0xbd|0xbe),
        ("MnRainyRiverIcefields","mn_winter_outdoor")=>block==0x3e,
        _=>false,
    };
    if !authorized||raw!="ICE"
        ||x>=4||y>=4||palette.get(glyph as usize)!=Some(&11){return false;}
    let recipe=match (bank,block){
        (_,0x3e)|("mn_outdoor_winter_stairs",0x85)=>[228,229,228,229,229,228,229,228,228,229,228,229,229,228,229,228],
        ("mn_winter_border_pines",0x76)=>[230,231,230,231,234,235,234,235,224,225,228,229,225,224,229,228],
        ("mn_winter_border_pines",0x77)=>[228,229,230,231,229,228,234,235,224,225,230,231,225,224,234,235],
        ("mn_winter_border_pines",0x7a)=>[230,231,230,231,234,235,234,235,228,229,224,225,229,228,225,224],
        ("mn_winter_border_pines",0x7e)=>[230,231,228,229,234,235,229,228,230,231,255,96,234,235,97,98],
        ("mn_winter_gunflint",0x78)=>[228,229,224,225,229,228,225,224,230,231,224,225,234,235,225,224],
        ("mn_winter_gunflint",0x7a)=>[228,229,228,229,229,228,229,228,230,231,230,231,234,235,234,235],
        ("mn_winter_gunflint",0x7b)=>[84,85,228,229,86,87,229,228,230,231,230,231,234,235,234,235],
        ("mn_winter_north_shore",0xbd)=>[228,229,230,231,229,228,234,235,228,229,230,231,229,228,234,235],
        ("mn_winter_north_shore",0xbe)=>[228,229,230,231,229,228,234,235,224,225,224,225,225,224,225,224],
        _=>return false,
    };
    let mask=match glyph{
        0xe4=>*b"1111221211122121112212111221211222121122212112221211222121122212",
        0xe5=>*b"1122212112221211222121112212111121211111121111122111112211111221",
        _=>return false,
    }.map(|v|v-b'0');
    layout.get(usize::from(block)*16..usize::from(block)*16+16)==Some(recipe.as_slice())
        && recipe[y*4+x]==glyph && mask==*indices
}

pub(super) fn palette(night: bool) -> [[u8; 3]; 4] {
    if night {
        [
            [91, 119, 163],
            [118, 145, 185],
            [61, 91, 137],
            [42, 70, 114],
        ]
    } else {
        [
            [187, 222, 237],
            [218, 241, 248],
            [131, 179, 207],
            [73, 133, 172],
        ]
    }
}

fn hash(a: i32, b: i32, seed: u32) -> u32 {
    let mut n = (a as u32)
        .wrapping_mul(0x9e37_79b9)
        .wrapping_add((b as u32).wrapping_mul(0x85eb_ca6b))
        .wrapping_add(seed);
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb_352d);
    n ^ (n >> 15)
}

/// Signed distance from irregular oblique pressure fractures. Endpoints are
/// shared by neighboring spans, so no 8px or 16px repetition is possible.
fn course(a: i32, b: i32, pitch: i32, span: i32, seed: u32, secondary: bool) -> u8 {
    let line = a.div_euclid(pitch);
    let segment = b.div_euclid(span);
    let t = b.rem_euclid(span);
    let offset = |s| (hash(line, s, seed) % 39) as i32 - 19;
    // Nearest fracture stays well inside its pitch strip (±19 px).
    let x0 = pitch / 2 + offset(segment);
    let x1 = pitch / 2 + offset(segment + 1);
    if secondary && hash(line, segment, seed ^ 0x6e74_82b1) % 5 < 2 {
        return 0;
    }
    let d = a.rem_euclid(pitch) - (x0 * (span - t) + x1 * t).div_euclid(span);
    if d == 0 {
        2
    } else if d == -1 || d == -2 && t % 11 < 5 {
        1
    } else {
        0
    }
}

pub(super) fn ink(x: i32, y: i32) -> u8 {
    // Fractures run in different oblique directions and intersect
    // occasionally, rather than repeating on a regular diagonal hatch.
    let primary = course(x + y.div_euclid(3), y, 101, 54, 0x17c2_a64d, false);
    let secondary = course(y - x.div_euclid(2), x, 149, 71, 0x74d1_365f, true);
    primary.max(secondary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dynamic_ice_is_pale_blue_and_not_snow() {
        for night in [false, true] {
            let [base, rim, seam, shore] = palette(night);
            assert!(base[2] - base[0] >= 49);
            assert!(rim[2] >= base[2] && rim[0] > base[0]);
            assert!(seam[0] < base[0] && shore[0] < seam[0]);
        }
    }

    #[test]
    fn pressure_fractures_are_sparse_continuous_and_not_metatile_repetitions() {
        let area = 512 * 512;
        let mut counts = [0; 4];
        for y in 0..512 {
            for x in 0..512 {
                let index = ink(x, y);
                counts[usize::from(index)] += 1;
                if index == 2 {
                    assert!(
                        (-2..=2).any(|dx| ink(x + dx, y + 1) == 2
                            || ink(x + 1, y + dx) == 2
                            || ink(x - 1, y + dx) == 2
                            || ink(x + dx, y - 1) == 2),
                        "isolated crack pixel {x},{y}"
                    );
                }
            }
        }
        assert!(counts[0] > area * 93 / 100, "ice is too busy: {counts:?}");
        assert!(counts[2] > area / 200, "no readable fractures");
        let differs = (0..64)
            .flat_map(|y| (0..64).map(move |x| (x, y)))
            .filter(|&(x, y)| ink(x, y) != ink(x + 16, y))
            .count();
        assert!(differs > 50);
    }

    #[test]
    fn route_sections_share_one_world_pixel_phase() {
        use super::super::world_art_south::chart_origin;
        let west = chart_origin("MnR20C00R00");
        let east = chart_origin("MnR20C01R00");
        let south = chart_origin("MnR20C00R01");
        assert_eq!(east[0] * 8 - west[0] * 8, 1024);
        assert_eq!(south[1] * 8 - west[1] * 8, 768);
        // The neighboring section's own sample equals the continuation of
        // the prior section with the same world coordinate.
        for y in 0..64 {
            assert_eq!(ink(east[0] * 8, y), ink(west[0] * 8 + 1024, y));
        }
    }
}

#[cfg(test)]
#[test]
fn r17_authentic_seasonal_ice_requires_actual_native_source_and_excludes_permanent_puzzles(){
    let mut layout=vec![0;0x3f0];layout[0x3e0..0x3f0].copy_from_slice(&[228,229,228,229,229,228,229,228,228,229,228,229,229,228,229,228]);
    let mut palette=[0;256];palette[228]=11;
    let mask=b"1111221211122121112212111221211222121122212112221211222121122212".map(|v|v-b'0');
    assert!(legacy_seasonal_source("MnR17C00R00","mn_winter_border_pines",&layout,&palette,0x3e,228,0,0,"ICE",&mask));
    assert!(!legacy_seasonal_source("MnVoyageursIce","mn_winter_border_pines",&layout,&palette,0x3e,228,0,0,"ICE",&mask));
    assert!(!legacy_seasonal_source("MnR17C00R00","mn_winter_border_pines",&layout,&palette,0x3e,228,0,0,"FLOOR",&mask));
    layout[0x3e1]=228;assert!(!legacy_seasonal_source("MnR17C00R00","mn_winter_border_pines",&layout,&palette,0x3e,228,0,0,"ICE",&mask));
}


#[cfg(test)]
#[test]
fn late_northern_legacy_ice_authenticates_seasonal_source_only(){
    let mut layout=vec![0;256*16];
    let mut palette=[0;256];palette[228]=11;palette[229]=11;
    let mask=b"1111221211122121112212111221211222121122212112221211222121122212".map(|v|v-b'0');
    let solid=[228,229,228,229,229,228,229,228,228,229,228,229,229,228,229,228];
    for (name,bank,b,recipe) in [
        ("MnR12C00R00","mn_winter_gunflint",0x3e,solid),
        ("MnR13C00R00","mn_outdoor_winter_stairs",0x85,solid),
        ("MnR13C00R01","mn_winter_north_shore",0xbd,[228,229,230,231,229,228,234,235,228,229,230,231,229,228,234,235]),
        ("MnRainyRiverIcefields","mn_winter_outdoor",0x3e,solid),
    ]{
        let n=usize::from(b)*16;layout[n..n+16].copy_from_slice(&recipe);
        assert!(legacy_seasonal_source(name,bank,&layout,&palette,b,228,0,0,"ICE",&mask));
        assert!(!legacy_seasonal_source(name,bank,&layout,&palette,b,228,0,0,"WATER",&mask));
        assert!(!legacy_seasonal_source("MnVoyageursIce",bank,&layout,&palette,b,228,0,0,"ICE",&mask));
        layout[n+1]=0;
        assert!(!legacy_seasonal_source(name,bank,&layout,&palette,b,228,0,0,"ICE",&mask));
    }
}

/// Irregular current-polished river ice margin, confined to the frozen side
/// of the original movement cell. The first 1–3 pixels are dark translucent
/// edge ice, followed by a narrow broken frost crest and short hairline seam.
/// The centre (distance >= 6) never acquires a false open-water cue.
pub(super) fn river_fringe(along:i32,line:i32,distance:i32,side:usize)->Option<u8> {
    let segment=along.div_euclid(9);let t=along.rem_euclid(9);
    let point=|i:i32| (hash(i,line,0x4b31_21a5 ^ (side as u32%2))%4) as i32;
    let width=(point(segment)*(9-t)+point(segment+1)*t+4)/9;
    let grain=hash(along,line,0x1744_873d)%11;
    if distance<width && (distance==0 || grain<9) {Some(3)}
    else if distance==width && grain<9 {Some(1)}
    else if distance==width+1 && grain<4 {Some(1)}
    else if distance==width+2 && grain<5 {Some(2)}
    else {None}
}

#[cfg(test)]
#[test]
fn river_fringe_varies_while_preserving_each_cell_center() {
    let mut counts=[0usize;4];let mut widths=std::collections::BTreeSet::new();
    for along in 0..256 {let mut dark=0;
        for d in 0..16 {if let Some(ink)=river_fringe(along,256,d,0){assert!(d<6);counts[ink as usize]+=1;dark+=usize::from(ink==3);}}
        widths.insert(dark);
    }
    assert!(widths.len()>=3 && counts[1]>200 && counts[2]>50 && counts[3]>100);
    assert!((0..256).all(|a|river_fringe(a,512,7,0).is_none()));
}
