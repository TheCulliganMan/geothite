# Native 3D roster: next three art repairs (2026-12-27)

**Decision:** Do not alter the 225-asset roster simply because the latest battle framing is still being tuned. These three shapes are actual authored failures independently of stage composition. Repair in ranked order, with targeted native front/back player/opponent and attack/hit receipts. No full campaign pass.

![Exact current source and actual native battle crops, with prior source-studio evidence](priority-three-evidence.png)

## Evidence scope

This sheet compares actual **a1a719735bfed37c6bdd078f4854f9bd69aff440** native 1024×576 battle screenshots (nearest-neighbor enlarged crops, not new poses) against the exact original 56×56 front and 48×48 rear native portraits from the authenticated 2603 pack used by that render. The Musketunge columns instead apply the exact effective runtime palette `[32767,32457,20713,0]` from `northstar_pike_palette.rs` and `northstar_palette_repair.rs` to the same original indices. This is the reviewed vibrant cyan/violet, not the shipped grey historical bank; **do not revert Musketunge to the obsolete grey palette**. The source-studio images at right for Barbelisk and Musketunge predate this capture and show the actual authored Blender surfaces, **without** runtime face components, lighting, or motion; Verdigrim's right image is accepted v4 2D art, not a 3D render. No prior Verdigrim source-studio render was located.

| Native crop | Screenshot SHA-256 |
|---|---|
| `battle-verdigrim.png` | `d7fec27d938b911a32924375568f36179e574ecc5113e884527c98a0f2123446` |
| `battle-barbelisk.png` | `3b10dc276e0328e960d7d5a4aec8d67c74086b8130f779f69b8bf6e930918bee` |
| `battle-musketunge.png` | `14ea5d213a35a7a69325ec129cc51ae53a5d880116c57f7b72aa45553fdbf38d` |

The captures are from the earlier a1a gorge/stage/camera, not the newer under-verification battle presentation. The failures below are corroborated by actual source shapes and are not claims about the latest stage, exposure, or relative size. The source budget receipt for a1a is green; topology alone is not approval of visual anatomy.

## 1. Verdigrim — legendary silhouette, highest priority

**Observed failure:** the accepted 2D wolf has an imposing vertical chest, tall ears, angular brow, projecting canine muzzle, gigantic connected shoulder lobes, enormous three-knuckle forepaws, and a broad heavy tail that turns down at its end. The native rear-quarter view reads much more like a rotund boar/toy bulldog: a long horizontal torso, balloon shoulder, small head low at the front, narrow bent legs and circular shoe-pads, flat skinny tail. Its smooth two-color gradients also erase the original irregular crust on copper seams. This is particularly damaging because Verdigrim is designed as Kettlurk's visually equivalent regional guardian, not an incidental route encounter.

**Source constraint:** `sprites/mn-f145/DESIGN.md` explicitly accepts v4 *rounded float copper lobes on a massive wolf*, smooth copper high points, green weathering crust; do not return to rejected spiky/fur or dragon/feline revisions. The actual generator `tools/build-northstar-verdigrim.py` has 19 components / 16,300 authored vertices; `hull` is z -61..60, `shoulder` is a wide oval with radius 17, `skull` and `muzzle` slope forward/down, `paw` is a rounded elliptical loft, `tail` has a relatively thin rearward stock and narrow tip. `oxide()` blurs broad pigment surfaces. Native `copper_wolf()` in `regional_mesh/mammals/woods.rs` adds existing head, jaw, eyes, brows, ears and tail attachments.

**Repair:** reblock upright high withers, compact flank, raised expressive skull with visible long canine muzzle/nose/white eyes, strong tall ears and deep front chest. Preserve the huge rounded float-copper mass, but use more connected lobe transitions, pronounced mineral knuckle channels and flat weight-bearing forepaws rather than round discs. Thick, heavy downward tail silhouette should look capable of physically sealing the documented channel. Sculpt broad, irregular oxidized crust borders across green and copper, with selective exposed copper glints and source-matching high points, not noisy simulated fur or chrome. Keep real compact head and four-leg anatomical pivots, original palette/height/identity, ≤16.5k authored vertices. Recheck three-quarter silhouette against v4 and require native stationary/contact gait, attack, recoil plus camera fit.

## 2. Barbelisk — mineral cartographer reduced to plush fish

**Observed failure:** the 2D Scutlet evolution is an elongated, armored lake sturgeon/dragon with long flattened rostrum, fine sensing barbels, irregular triangular elevated dorsal/lateral armor and unmistakably unequal hooked heterocercal tail. Native a1a has a bland sausage body, row of round tire-like dorsal bumps, oversized oval paddle flipper, soft pebble side armor and two leaf-shaped tail lobes. The actual prior sturgeon studio preview independently exhibits the same rounded silhouette, proving this is not simply the bad battle angle. The original four-barbel and palette identities do survive and should be retained.

**Source constraint:** `POKEDEX.md` MN_F084 specifies five contour-like scute rows and tactile survey barbels. `tools/build-northstar-sturgeon.py` / `sturgeon-family.json` author 28 adult parts / 15,850 vertices. `keel()` creates elliptical tapering cylinders; `lateral_plate()` produces rounded separate knobs; `curve()` forms elliptical flipper/fluke sections. Native `regional_mesh/aquatic/fish.rs::sturgeon` supplies eyes/jaw/gills and the true caudal pivots. Existing `native_sturgeon_sculpts_keep_four_barbels_and_unequal_animated_tail` validates four barbels, 5 adult dorsal scutes, 2 fin and 2 tail owners but doesn't measure contour artistry.

**Repair:** integrated angular ridges swept rearward over a slender tapered trunk; make true raised tapered scute plates (real edge bevel, sculpted patterned transitions), thinner broad pointed fins and sharply legible unequal upper/lower tail membrane with deep cleft and ray grooves. Keep four tactile barbels as slender flexible roots, not thick teeth; keep flattened expressive snout. Make actual contrast of original white/cyan/dark contour bands readable under native light rather than painting arbitrary stripes. Scutlet stays a simpler juvenile; preserve its existing distinct anatomy. Keep physical fish length, current water/hover/fin/jaw/caudal ownership and normal/shiny pigments. ≤16.5k per stage; same native swim/attack/contact lanes and a real front/rear view before approval.

## 3. Musketunge — oversized ribbed balloons suppress face and steel identity

**Observed failure:** the effective current cyan/violet 2D portrait has broad pressure muzzle, concentrated dark crown and prominent expressive eye, muscular pike shape with a compact pressure-gill shoulder and triangular stiffened fins. The older actual native battle view instead resembles a long skinny spear nose beside round inflated ribs and bulb fins; from its rear-quarter side the face disappears. The prior actual authored Blender studio (mesh only) independently shows the overly long tapered smooth nose and giant overlapping round rib shells. Captured cyan/violet matches the effective palette; **color is not the defect**. Native runtime adds the responsive eyes/jaw that the source-only studio lacks.

**Source constraint:** `POKEDEX.md` MN_F123 specifies living pressure gill chambers and a broad native water-launching muzzle, no held weapon/costume, final Water/Steel. `tools/build-northstar-pike-family.py` authors the 10-part body/head/tail/fin geometry (6,416 vertices); `musketunge-carapace.json` adds 10 older closed rib/pressure/fin meshes (7,620); `regional_mesh/aquatic/fish.rs::musketunge/append_musketunge_carapace` appends them and adds 8 pressure-mouth rings, native jaw/eye/fin/caudal pivots. Current `musketunge_has_two_ribbed_pressure_chambers_open_muzzle_and_recoil_fins` requires the functional anatomy but doesn't test face visibility.

**Repair:** reduce the generic torpedo beak and round chamber balloon girth; sculpt the broad flattened muscular muzzle, visible eye/brow on both front quarters, strong lower jaw, and two embedded swept gill-pressure shoulder housings with rib flutes/vents distinct from a tire. Make native steel fin planes thin and swept rather than rounded paddles, preserving articulated recoil fins. Keep underlying real pike family evolution anatomy, original vibrant four inks, normal/shiny and source height/length; do not add any weapon or replacement palette. Retain living mouth/gill and native recoil/swim rig; ≤16.5k authored vertices. Require actual opponent-front and player-rear view where face/mouth still read and all native bounds/skin regressions pass.

## Not nominated yet

- **Valorythm:** source shows four conductor/electrode palms and big arc crown; current rear-only crop masks their front-facing detail. Existing source verifies exact gold discs. Request a readable native front view before condemning the model.
- **Whitewhirl and Pinit:** prior a1a pixel coverage is too small to diagnose fine anatomy (new scale/camera being validated separately). Do not infer missing geometry from those tiny crops.
- **Barricant:** a1a rear-side view is a recognizable six-legged violet ant with a gold abdomen, close to its original. Lower priority than the three above.

## Approval gate

For each candidate show paired authoritative front and rear native 2D art beside real 3D native captures at the current command composition, separate from editable Blender studio evidence. Verify all skin owners, attachments and actual motion/clip envelope, original palette and IDs, physical footing/attack origin and source vertex ceiling. Do not claim game-native acceptance from an offline source studio or a green topology count alone.
