//! Irregular powder line on the real two named segmented observatory domes.
pub(super) fn depth(column:i32,radial_height:i32,existing_panel:i32)->i32 {
    if column.abs()>=24 || radial_height<=7 { return 0; }
    let scallop=[0,1,1,2,1,0,0][(column+26).div_euclid(3).rem_euclid(7)as usize];
    (radial_height*2/5+scallop).clamp(0,(existing_panel-3).max(0))
}
#[cfg(test)]mod tests{
    #[test] fn powder_follows_curved_crown_and_leaves_lower_panels_exposed(){
        use super::depth;
        let mut total=0;
        for x in -26i32..=26 {
            let dome=(26*26-x*x).isqrt();let height=1+dome*9/10;
            let cap=depth(x,dome,height);
            assert!(cap>=0 && cap<=height);
            if x.abs()>=24{assert_eq!(cap,0);}else{assert!(cap>0);assert!(height-cap>=3);}
            total+=cap;
        }
        assert!((360..540).contains(&total));
        assert!(depth(0,26,24)>depth(21,15,14));
    }
}
