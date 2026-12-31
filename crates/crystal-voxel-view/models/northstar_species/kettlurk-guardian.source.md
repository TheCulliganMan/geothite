# Original Northstar F045 Kettlurk waterfall guardian redesign

Authorized native Northstar 2603 Crystalpack source `gfx/pokemon/kettlurk/front.png` SHA-256 `a737f91146f468ebef2f867743abfdcdfa910126457bc4d95bb68cef52d6941b`; `back.png` SHA `83fb2c7c2cdcb5c92cf5dd33d5df293f2ce1bbd7b43e917c2258f278e8c60bd4`; `normal.gbcpal` SHA `fbfade1dd11f4bfa79bb7445d1662e9bb1492679b3af734c703987eb4cb234e4`. Exact original four native inks (white, cyan 12/25/29, indigo 7/7/20, ink).

Rejected native a741f143 image had blue rounded segmented muscles and invisible central silhouette. The new authoring uses crossed sculptural water-sheet arcs around true negative space, broad continuous white foam and indigo channels on front/rear, raised thin spiral foam sheets, swept sharply forked crown, angular mask with visible animated eyes, narrow elongated hooked arms and grounded flared water feet. Existing arm / hand / crest / foot pivots unchanged; native gaze retained at y91, flattened slanted eye socket with active pupil/blink owners, no white circular sclera, narrow brows. Source mesh exactly 28 closed parts / 16,048 vertices / 31,984 triangles. Mid-vortex clear each arc exceeds 7.45 native x units. Height 123 native units, canonical runtime scale unchanged. Offline closed manifold edge count, unit normals and native weight sums passed; no runtime special palette or shader. Blender studio proxies for native animated gaze are added after editable save. Source-only, native capture pending. Rebuild: Blender 4.5 `-b --threads 4 --python tools/build-northstar-kettlurk.py -- target/kettlurk-redesign-ominous-final`.

Final art-direction refinement: backward-raked forked crests, sharper pointed mask and spectral eye slits, oblique asymmetric vortex of flattened cross-section water sheets, irregular longitudinal edge profiles, and tapered low feet. No vertex growth.

Native ab55 critique pass: ground support is retained verbatim. Enlarged both shoulder/forearm cross sections and spatially widened webbed palms, with six anchored, individually fanned longer claw profiles. Angular hood thickened vertically with a dark indigo forehead and white glacial divider; larger white animated eye slits retained at native eye line. Original pigment inks only; dominant pure white increased from ~12 to ~34% of authored vertices, body and arms keep 29–33% dominant cyan and 32–33% indigo; hands intentionally carry 49% white breaker pigment. Existing projected torso gaps at 0/45/90 degrees and original joint IDs unchanged. 41 parts / 15080 verts / 29996 triangles; manifold and nondegenerate with nearest connected source part distance <=0.74 source units. Native acceptance requires the exact paired battle captures. Source preview: target/kettlurk-forceful-done.

User art direction: Kettlurk is a living wave with horns. Replace the separated oval helmet interpretation with a horned curled lip extended directly into the crest; an actual broad white surf crest (63.8 wide by 39.5 high), curved rear breaker, uneven shoulder surf lobes and two flowing low tongues (31x31x21+), broad native splashing supports. No change to native rig, eye line, original four palette inks, canonical scale, animation, source 2D, or 41-part budget. Both feet retain exact y=0 contact. Source native projected torso openings at 0/45/90 are preserved, nearest part links under 0.84 source units, closed and nondegenerate. Acceptance remains genuine native battle rendering and native animated attachment tests, not studio imagery alone.

Radical breaking-wave form: cambered folded sheet cross sections rather than inflated circular tubes; the horned face is now a wide low crest curling down over an open trough, not an oval enclosed helmet. Four separate actual raised foam seams follow the two flowing surfaces and use the original white ink. Hanging surges swell and taper; the bottom is an overflowing double tidal pool with shallow supports hidden under large fluid sails. All original joint labels and animations remain; 45 closed parts / 15,768 vertices / 31,356 triangles, side silhouette .72 of crown height, 5-slice openings 7+ at side and 8+ at 45, exact sole y=0. Artist source proof target/kettlurk-breaking-wave-delivery; exact native animation and paired render acceptance pending.

## d684 native visual revision
Actual native d684 held frame 45 still had rounded shoulders, armored elbow shapes and muscular feet. The primary and return currents retain their original continuous centerline frames and four authentic pigments, but a smooth end-gated shear opens the actual hollow water body from every angle; thinner, wider flowing arms overlap the extended swept palm instead of isolated curved armor. Broad spilling water tongues join shallow planted support, and a smooth ground clamp preserves y=0 without the original eleven zero-normal vertices. Exact existing 53 parts / 16,360 vertices, all joint labels and horn/eye records unchanged. No new effects or generic material changes: Kettlurk-only water roughness and arm pigment transfer softened while white foam retains authored geometry and native synchronized UV phases. Source projected openings at +45 and 90 grow from min 0 to min 9; original source threshold strengthened to 9, primary adjacent normal dot .795, all six loft abrupt count 39 (old 52, previous threshold60). Source manifold/positive volume/normal and silhouette checks pass. Source studio front, rear, oblique and sides, genuine native recapture pending.

## Thin-cambered surf revision (528359a8 base)
Rebuilt the actual primary and return loft cross-sections from rounded tubes into thin curved water sheets: across four measured rings the main minor:major diameter ratio drops from 0.73-0.78 to 0.21-0.23, return 0.56-0.64 to 0.28-0.33, cascade arm 0.23-0.26 to 0.12-0.15. Six hooked tendril tips remain physically connected; the arms are long flowing ribbons rather than biceps, crown foam is thinner and swept twin indigo horns flare backward with the original head. All 47 parts/16,484 vertices/32,780 triangles and joint names/order retained; projected gap tests remain intact in five angles, 0.76 min primary adjacent normal dot, one abrupt ring normal, grounded y=0. Palette transfer preserves stronger flowing cyan/white crest from approved 2D inks. Actual 8-view CPU source proof only; native animated and contextual battle appearance must still be reviewed.

## Deep-rooted breaker revision (a475d80b base)
The actual native 2fc5ef27 held capture still showed two thin coil-like humanoid currents rather than the requested living wave. The main crest now has a deep asymmetric curling mass (94.8 x 112.0 x 77.4 authored units), with a smaller return wall (61.8 x 79.0 x 25.2) defining genuine hollow space. Broad crest-rooted foam, flowing thin side sheets, shallower grounded water feet and conforming indigo surface channels replace the exposed pretzel silhouette; the mask and swept paired horns retain the source eye and joint placements. All 47 part/joint labels, per-part vertex and index counts, 16,484 vertices and 32,780 triangles retained. Final exported mesh passed finite positions, unit normals, all pigment components in [0,1] with implicit fourth ink, closed two-face edges, nondegenerate triangles, positive volume and connected 47/47 part AABB graph at 0.8 units. The existing native test now guards depth and rooted breaker geometry rather than requiring a razor-thin body, while retaining narrow articulated curtain expectations. Source CPU neutral and exact sampled attack body/arm rig pose are available; these are not native battle captures and the attack preview freezes expression and does not model native shader or camera. Native test and actual captured play validation remain outstanding.

### Sculpted surf-lip follow-up
Replaced the uniform crest ribbon with a thicker, irregular whitewater crest connected to the hood and a lower flaring pool at ground level. Four existing body eddies have sculpted unequal scallops and variable physical relief that intersects the underlying water; no extra floating particles. The forehead now rises into asymmetrically folded foam continuously descending onto the wave rim; the source cap contacts it at 0.68 authored units and the neck contact is 0.25. The native liquid pigment transfer preserves the localized white foam (24–25% white-dominant main body, 33–34% cyan, deep indigo elsewhere) rather than whitening the entire water body. Exact source shapes/inks of all horns, eyes, claws and braced feet remain byte-identical; all 47 parts and 16,484 vertices / 32,780 triangles manifold and connected. New focused native assertions cover face contact, lower crest clearance and all four eddy contacts, source UV foam distribution. CPU neutral and sampled attack body/arm studio previews only; native image review remains necessary.

### Upright crowned breaker and shallow wash (0787 visual review)

Actual native 0787 controlled Beetynamo pairing (fixture encounter, not a natural encounter or validated arena) exposed a smooth coiled ring and nearly hidden swept horn silhouette. The new sculpt drops the upper foam shelf from 115.52 to 108.90 units and widens/raises both pronged crowns above it, with actual mask-root intersections. Each primary horn has 194/212 vertices above the top foam shelf versus 50/100; both forks now show 118/91 vertices above it instead of zero. The asymmetric main slope carries continuous longitudinal grooves, bends away from the return current, then physically thins into the existing water apron: its mean cross-section diameter at ring 29 is 18.77 rather than 29.40. Individual whitewater teeth retain the actual foam/face and primary-current contacts. The previously failing preimage last-half height guard (71.67 vs required <70) now passes by lowering the real descending current. No guard was relaxed.

All 47 part/owner identities, 16,484 vertices and 32,780 triangles remain; 13 modified manifold parts, 34 entirely unchanged including all face/gaze, arm/finger, leg and foot records. The full physical envelope matches within 0.00002 authored units, and native normalization shifts anchors by less than 0.0000001. All previous silhouette/opening, UV/whitewater, smooth-ring, crest, gaze and support source tests pass, with new true closed-root intersection, crown exposure and lower diameter guards. CPU neutral source comparator only: the upper wave remains a stylized hollow curve by design, with stronger asymmetry and a thinner wash; native opposing-camera idle/action/return must be captured before claiming visual acceptance.

### Exact344 native mirrored battle critique follow-up

The exact344 mirrored idle/action/return showed the crown small and the
sweeping sides compressed against a circular opening. The new source
raises the actual mask crest to 119.33 above the 107.38 shoulder foam,
with two swept horns at 129.55/133.01 and both broader divergent forks
above the mask. Shaped shoulder trajectories and opposite transport
twists expose wider articulated water curtains rather than an edge-on
sheet. A diagonal inner return current breaks the regular circular
aperture without closing the existing visible opening. Each of the
six actual webbed digits is now rooted using the deployed parent
surface normal; the previously disconnected right outer finger
has genuine closed-volume overlap. All six retain exact native
parent-phase UV and arc-length continuity. The original raw foot
geometry, rig hinge locations / identities, and owner order are intact;
the intentional larger crown/arm envelope changes native normalization.
No generic camera, scale, material or other species change.

All seven direct exact source guards pass, including original five
view silhouette and aperture thresholds, real loft normal continuity,
water UV motion, four-ink coverage and exact local floor supports.
The exact current 47 closed parts / 16,484 vertices / 32,780 triangles
remain. CPU paired neutral five-angle comparison is not gameplay
acceptance: the body remains a stylized hollow breaker and native
idle/action/return review is required.

### Exact9a5 native silhouette feedback: outer hanging waterfall arms

The exact9a5 mirrored native proof showed the improved horned face,
but the two arms still wrapped inward over the dark body aperture.
The revised source takes each shoulder first out laterally, then down
and away from the torso in a long continuous hanging cascade. The real
water-web palm is wider and carries three distinct broadened droplets;
each digit root remains inside its own animated palm. From both true
side projections, actual arm source vertices outside the body slice at
y25..65 increase from 0/8 to 99/129. At 30 degrees the separation
increases from 400/110 to 493/349; opposite 30 remains 514/256.
Original raw shoulder and finger owner hinges, crown, body aperture,
and exact floor/feet are unchanged. The genuinely broader outside arms
change the overall fitting envelope, with new raw bounds explicitly
guarded instead of bypassing the original silhouette tests.

All 47 parts and 16,484 vertices remain, 12 modified manifold records
and 35 entirely unchanged. All original projection/opening, crest
shape, water UV and loft normal continuity assertions pass. Each of
the six physical digit roots has 51..65 actual closed-volume palm
hits in its first 97 vertices; the source guard requires more than 45.
This is a CPU source geometry comparison, not native gameplay or
motion approval. Native opposing-camera idle, action, return and
rig-motion budget must be repeated.

### Exact ec3 native review: asymmetric lower breaker and broad crown

The exact ec3 outward-arm native comparison still disclosed a circular
body around the central hole. The new continuous geometric deformation
shears the existing inner current toward the lower centre and widens it
into a diagonal sheet; the lower part folds back in depth toward the
main water. The main breaker now drops through a shallow, skewed wash
instead of curling evenly around the opening. The actual projected
lower opening at source y=41 has narrowed from 38.0 to 20.1 front,
40.8 to 23.4 at 30 degrees and 9.7 to 5.6 from both side views. The
upper five height/view opening and body-width tests remain unchanged;
the additional low-aperture guard rejects the original circular hole.
The earlier rerouted-curve attempt was discarded because its actual
normals folded through themselves. The adopted smooth deformation has
only one primary ring-neighbor normal below 0.8, none below 0.75, and
no abrupt inner ring normals. Its distinct flattened return ratios
are now explicitly narrow-guarded at the actual four bearing rings.

The larger real head crest and broadened paired swept horns/forks have
actual closed volume contact with the original mask: horn roots
158/143 and fork roots 126/122. Both large hanging exterior arms and
all their raw hinge/part/foot data remain byte-identical. Their original
oblique and side projection minimums pass, with pure side visible
outside-body arm vertices 134 and 129. Upper foam still intersects
the main wave at 475 vertices; all original color, UV and motion-skin
source guards pass. New measured raw maximum y 133.6138 (previous
133.01256), same raw x/z extents and exact raw floor. This intentional
crown shape changes normalized bounds/anchors slightly, not global
scaling or the camera.

13 changed manifold records, 34 exactly unchanged, 47 parts and
16,484 vertices / 32,780 triangles. Exact source guards all pass,
including the new projected lower aperture. CPU source preview shows
a more asymmetric lower wash but the upper aperture remains a
stylized hollow curl, as in the original sprite. Native idle/action/
return and fit must be reviewed before visual acceptance.

## Native c57 structural wave revision

Actual c57 native oblique battle still showed a circular loop and tiny
crown. Replace the lower foam ribbon with a continuous triangular deep
crashing apron physically penetrating both the main and inner current.
At source y41 the front opening closes and the other front oblique
openings narrow sharply; the characteristic higher opening remains.
Larger angular profile and spectral eye slit, dark crown bevel with
cyan and pale edges, and lower mask top leave both horns visibly separate.
All outer hanging hands, fingers, planted foot surfaces and authored
raw hinges are unchanged. Overall raw envelope remains within 0.00001.
Actual source CPU render is not a native acceptance receipt.

## Spectral living-water presentation

The skinned body remains depth-writing: AlphaMode::Blend on a single mesh
of overlapping authored closed lofts would self-sort and cover the eyes.
Only Kettlurk receives the stronger native 128x64 periodic albedo, roughness,
and emitted caustic texture (eight mip levels). The real water albedo row
moves over a much broader tonal range, the crest stays pale, the authored
eye and horn rows are protected, and the upward-authored crash apron UV
runs downward into the pool. Real diffuse transmission is 0.39 without
screen-space refraction. Three separate skin-weighted render-only spray
emitters originate on the actual upper crest and two lower wash vertices.
Four short clear cyan/white droplets per emitter are depth tested with
no depth writes or new solid geometry, collision, shadow, move clip, or
contact bounds. The native source palette flash and reduced-motion setting
hide these droplets; other species' existing fire and vapor paths remain
unchanged. Actual native battle motion is still the artistic acceptance gate.

## Separate fluid support silhouette

Keep the exact planted support vertices and bone anchors, but lower the
already existing foot-owned current shapes into shallower sloping wash.
Actual foot/return sheet overlap increases, upper shin-like geometry
shrinks, and the two flat pools gain a broken pale froth edge and darker
moving interior. Mid shoulder water sheet physically thins instead of
reading as an opaque bicep; the contact root and broad distal palm/finger
geometry remain exact. All crown, body, hands, and source 2D remain
unchanged; native whole/body/eye/floor extents and rig anchors unchanged.

## Reciprocal native-capture refinement and synchronized editable source (a1f84ff7 lineage)

Actual prior native reciprocal capture established correct opponent-facing gaze and legal Bubblebeam motion, but the side water sheets were too solid and the luminous eye too round. The approved source revision reduces primary midspan opposing-ring thickness to 72.3–72.4% of the immutable a1f84ff7 baseline, the exposed inner sheet to 73.7%, while preserving exact grounded support, crown height, full raw envelope, authored root/crest Y coordinates, owners and pigments. The narrower spectral eye remains anchored; the existing horn/fork tips diverge 4–5 source units with unchanged roots and heights. The material and 2D identity are unchanged. Source eight-angle comparisons are not native render approval.

The runtime compact remains SHA-256 `7bf1a6e483bbbc1b4ce76ed15c158f07ab7b8f7cfdfbef556570c32bbbb4acfe` (canonical decoded SHA `44ba50e755f2aed63fc39db0db2cffdeb7c06ca63d2329597c441f6e64d4978b`), 47 closed source parts, 16,484 vertices, 32,780 triangles. Reproducible Blender 4.5.17 LTS (build `2f5ec98689b8`) mesh-only generation uses `--background --factory-startup --threads 2 --python tools/build-northstar-kettlurk.py -- <output> <output> --mesh-only`; explicit `math.fsum` stabilizes the original crown centroid quantization and the editable mesh uses exact frozen oriented runtime triangles, not a later quad tessellation. The synchronized `.blend` SHA-256 is `f1a53b09334004694c7ef78cbeda5dac401f66a6424692b72c4f7e89430c59f5`. Actual independent background reopen verified all 47 part/owner records, material and identity transforms, exact oriented triangles, max position discrepancy 0.000005956 source units and pigment discrepancy 0.00000002977, within the original 0.00003/0.000001 guards. Canonical compact receipt `fe4ba106a358788ca0254d86f2511f74f21ff3752050a4e8d74258496c2570a4`; editable reopen receipt `a5594c4a7677e8484d7925c1656bcbed62da22cdabb8078ab7771542b88b9aad`. Offline adjudication `4800d25169ce0843036785e792340c267bcb40333772e1cbd496a34df402482a` confirms all three actual child processes exited 0, exact tool identity and semantic version; original outer guard retained HOLD solely because it expected the version string without the `LTS` suffix. Both earlier failed attempts remain separate evidence. Fresh native rig/geometry/framing/action and reciprocal visual tests remain required for this revised sculpt before promotion.
