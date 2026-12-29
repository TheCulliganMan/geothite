# Original Totlit / Casserogre — native tater-tot hotdish models
Verified original private 225-source SHA256
6329d61a8855031edd28429e3e1606ce9f6b8c2d3eb089cc5faaaede1630ea4f.
MN_077 TOTLIT runtime328, 7in 9lb; MN_078 CASSEROGRE runtime329,
46in 138lb. Native original identity, typing, stats, palettes and
physical game dimensions unchanged. Actual coarse crisp potato surface
relief, warm baked ridges, original six adult crown/back tots,
roasted crust and molten yellow filling, strong articulated ogre
forelimbs/knuckles and broad planted crisp toes. No unrelated costume,
tool or non-native food-container silhouette. Native pigment weights
from original palette bank; Studio material only preview.

## Native integration
Copy output/hotdish-family.json to crates/crystal-voxel-view/models/northstar_species/hotdish-family.json.
Add HOTDISH Asset LazyLock and matches!("totlit" | "casserogre") selection
in regional_mesh/starter_sculpts.rs. Existing ant native attachment keys
eye/lid/focus/edge/brow/jaw apply. Replace regional_mesh/festival.rs::hotdish
geometry with:

```rust
fn hotdish(m: &mut Model, name: &str) {
    let large = name == "casserogre";
    m.eye_joints(HEAD, 56, 6);
    m.jaw(if large { [0, 50, 30] } else { [0, 48, 23] });
    if large {
        for (s, _, tip, _) in SIDES {
            m.hinge(tip, [s * 36, 37, 8]);
            let brow = if s < 0 {
                crate::regional_species::LEFT_BROW
            } else {
                crate::regional_species::RIGHT_BROW
            };
            m.hinge(brow, [s * 12, 64, 34]);
        }
    }
    super::starter_sculpts::append(m, name);
}
```

Exact original eye/jaw and adult tip/brow pivots. Totlit uses default
native tip, both retain default crest, arm and foot pivots. Existing
HEAD ownership of baked side ridges and teeth, CREST adult tots,
TIP knuckle segments. Native Model::finish authoritative normalization,
source rest y=0. No game logic changes.

## Verification
blender -b -t 3 --python-exit-code 1 -P build-hotdish-family.py
All parts real evaluated Blender closed manifold geometry, edges two,
positive winding, nondegenerate triangles, topology contract, unit normals,
normalized native pigments, source vertex cap ≤16,500. Four actual
Studio views. Native game executable not run on cloud; desktop focused
normal/shiny, blink/jaw/brow/tip, baked crown motion and walking. No
full campaign.

## Casserogre source identity refinement

The original packed adult shows heavily burnt angular crust clusters,
bright cream highlights, large mouth and broad hanging limbs. The prior
neutral evaluated source was largely golden and round. Revised sculpt
carries jagged toasted surface patches, rough relief on six crown tots
and arms, widened jaw with longer seated teeth, extended lower forelimb.
All 45 adult parts retain original joint owners, actual native whole,
head/eye and floor bounds, 14,080 vertices and 27,980 triangles. Totlit
decoded source exact unchanged. Direct root and bounds guard checks
actual mesh intersection. Source CPU comparison is not native gameplay.

Actual e410 native lead-side review showed the prior dense high-frequency
crust reads as popcorn. Adult source repaints baked relief into coherent
large rust/gold planes and merges the top two pairs of original crown
sections through real interpenetrating closed surfaces. Lower crown
and six side masses are physically embedded into the head/body rather
than disconnected-looking nuggets. Original eyes, mouth, tooth geometry,
limb motion and feet remain. Native follow-up required; CPU comparison
is solely evaluated source geometry.
