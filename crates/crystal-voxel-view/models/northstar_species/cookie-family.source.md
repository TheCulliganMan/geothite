# Original Doughlin / Crumcone / Pailbaron native cookie models
Verified original private 225 source SHA256
6329d61a8855031edd28429e3e1606ce9f6b8c2d3eb089cc5faaaede1630ea4f.
MN_195 DOUGHLIN runtime446, 8in 7.5lb; MN_196 CRUMCONE runtime447,
28in 44lb; MN_197 PAILBARON runtime448, 54in 135lb. Original game
identity, types, stats, palette and physical dimensions unchanged.
Real chocolate-chip dough creature, actual hollow folded paper cone
and open pail, continuous inward-return rolled top, original cooked
cookie count and authentic physically shaped chocolate chip indentations,
riveted pail bail, articulated cookie palms. Existing palette weights
(white/light/dark/black) are native; Studio material only preview.

## Narrow integration
Copy output/cookie-family.json to crates/crystal-voxel-view/models/northstar_species/cookie-family.json.
Add COOKIES Asset LazyLock and matches!("doughlin" | "crumcone" | "pailbaron")
selection in regional_mesh/starter_sculpts.rs. Existing dynamic ant
eye/jaw attachment keys apply. Replace original regional_mesh/festival.rs::cookies
geometry with:

```rust
fn cookies(m: &mut Model, name: &str) {
    let cone = name != "doughlin";
    let pail = name == "pailbaron";
    if cone {
        let z = if pail { 32 } else { 25 };
        m.eye_joints(HEAD, 43, 6);
        m.jaw([0, 35, z - 1]);
    } else {
        m.eye_joints(HEAD, 57, 6);
        m.jaw([0, 49, 26]);
    }
    for (s, _, tip, _) in SIDES {
        m.hinge(tip, [s * 30, 37, 1]);
    }
    super::starter_sculpts::append(m, name);
}
```

Exact original native eye, jaw and cookie palm pivots. Original CREST
cookie count includes two lower lip cookies on Crumcone and Pailbaron,
two main cookies in early and middle and five top cookies adult. Native
default arm/foot/crest joints unchanged, authoritative Model::finish
normalize original source bounds. Raw rest contact y=0, no game logic.
 
## Verification
blender -b -t 3 --python-exit-code 1 -P build-cookie-family.py
Actual evaluated geometry; all parts closed manifold without topology
gaps, positive winding, finite unit normals, normalized native pigments,
nondegenerate faces, native triangle formula, source verts ≤16,500.
Six real Studio images. Native executable not run cloud-side; desktop
focused native normal/shiny, crest cookie bob, arm and tip palm, mouth
and eye tests, no full campaign.

Final quality refinement: raised individually closed chocolate morsels
on the front/back of each actual cookie (same CREST owner), rather than
indentation-only dots. Pail/ cone face mask is shallower and physically
attached to paper shell; adult front toe pads still y0, slightly forward
to reveal original feet. All motion pivots unchanged; final counts
in validation.json are <16,500.

## Pailbaron source identity follow-up

Original packed adult has a wide dark brow immediately under its rolled
rim, white mischievous grin, two broad dark-centered cookies carried as
hands and rough baked cookies above. The old source had dot-mouth and
beadlike eyes with partly buried hands. Actual recessed rolled rim and
beveled face now have inked edge, broader articulated grin, actual forward
solid hand cookies rooted in extended arms, and crisp baked cookie rim
pigments. Actual closed palm/arm intersections improved 34/31 to 65/66.
Exact full, head/eye and floor bounds retain all existing pivots and
16,094 vertices. Other two stages remain exact. Direct geometry guard
covers ink, grin, hand roots and source bounds. Source CPU preview is
not native gameplay verification.
