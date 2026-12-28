//! Seasonal taxonomy is selected before weather. The original prairie
//! painter chooses clear oak/maple by this movement-square hash; both views
//! can render the same native crown without independently inventing species.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OrchardTree { Oak, Maple }

/// Exact original classic/Guide movement-square variation, independent of
/// camera, snow, day/night and terrain projection.
pub fn orchard(x:i32,y:i32)->OrchardTree {
    let n=(x as u32).wrapping_mul(0x9e37_79b9)^(y as u32).wrapping_mul(0x85eb_ca6b);
    let seed=(n^(n>>16)).wrapping_mul(0x7feb_352d)>>16;
    if seed&2==0 {OrchardTree::Oak}else{OrchardTree::Maple}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route2_orchard_retains_original_clear_crown_selector() {
        let mut total=[0;2];
        for y in 0..44 {
            for x in 0..60 {
                let seed=(x as u32).wrapping_mul(0x9e37_79b9)
                    ^(y as u32).wrapping_mul(0x85eb_ca6b);
                let seed=(seed^(seed>>16)).wrapping_mul(0x7feb_352d)>>16;
                let k=orchard(x,y);
                assert_eq!(k,if seed&2==0{OrchardTree::Oak}else{OrchardTree::Maple});
                total[usize::from(k==OrchardTree::Maple)]+=1;
            }
        }
        assert!(total.into_iter().all(|n|n>1000));
    }
}
