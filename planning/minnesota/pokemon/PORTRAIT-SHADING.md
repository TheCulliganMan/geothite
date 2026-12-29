# Minnesota battle portrait shading and framing

The visual review covered the normal front and back portraits of all 225
active species in Lake Country v02. Numbers in the table refer to that
edition. Zizalith is now [regional number 100](pokedex-order.json)
and retains the same source ID, MN_015.
Of 450 views, 42 fronts and 74 backs received ink or framing changes.
The remaining 334 keep their original rendering.

| Views changed | Species | Details and framing |
| --- | --- | --- |
| Back | 001 Pouchid | Leaf folds under the hood |
| Back | 004 Kindlit, 005 Rimepelt | Ruff against the shoulders |
| Both | 007 Birchit, 009 Voyagear | Cheek against the neck, shoulder against the body |
| Back | 008 Portabeau | Jaw above the pack flap |
| Back | 013 Tapduck, 019 Rustlebee | Head against the breast, abdomen below the wings |
| Both | 025 Crispip | Curve of the apple where it meets the leaves |
| Back | 026 Cidermaw | Lower fruit between the leaves |
| Both | 031 Tesslarv, 044 Trilume, 045 Panoplite, 046 Siphlet | Overlapping plates and shell rims |
| Back | 032 Mothosaic | Eye between the antennae and the lower wing panels |
| Both | 033 Pinglet | Underside of the paddle and flank |
| Back | 034 Paddarray | Eye above the shoulder, paddle and lower fin |
| Both | 035 Hushiss, 036 Castanake | Inside of each bend in the coils |
| Back | 049 Bankmaw | Ridges around the lower shoulder |
| Both | 051 Pipboom, 052 Boomruff, 053 Prairondo | Breast, inflated sacs and folded fan feathers |
| Back | 063 Barricant | Rounded abdomen and the bend of the hind legs |
| Both | 070 Zapsap, 071 Tapacitor, 072 Beetynamo | Leaf folds and the turn from the root into the limbs |
| Front | 073 Chorip, 074 Choirbog | Lower curves of the inflated throat sacs |
| Back | 075 Pothollow, 080 Stackajack | Lower curve of the basin and the next layer of the stack |
| Both | 088 Crumcone, 089 Pailbaron | Paper fold and shadow under the pail rim |
| Back | 091 Pufflare, 092 Popummel | Pale creases between kernels |
| Both | 106 Reedraft | Grain clusters above crossing leaves |
| Both | 107 Zizalith | [Solid amber breast, continuous teal back and four folded leaves](../../../art/minnesota-studio/Zizalith.png) |
| Front | 108 Loobit | Lower arc of the breast |
| Back | 111 Leechimp, 112 Leechurge | Next body segment and the stripe around the shoulder |
| Back | 116 Trapnack, 117 Jiglet, 118 Trollure | Overlapping shell plates, fins and the turn of the tail |
| Back | 120 Pikeling | Gill below the cheek |
| Both | 128 Hatchit | Side of the wood grain |
| Both | 130 Hissip | Overlap of neck, shell and foreleg |
| Front | 131 Crosspout | Elbow against the belly |
| Both | 132 Contrakett | Flexible neck, shell vents, splayed paddles and the raised snorkel |
| Back | 134 Burroot | Root shoulders below the leaf fan |
| Both | 135 Wadebud, 136 Rakehorn | Ear folds, antler forks and shoulder ridge |
| Back | 137 Marshrack, 138 Crookit, 139 Crookveil | Neck ridge and overlapping tails |
| Both | 140 Velvawn, 141 Shedstag | Neck over the chest and flank |
| Back | 143 Bandrake, 144 Fortigard | Contact between stones and the lower curve of the polished inset |
| Back | 147 Tugget, 148 Lakernaut | Hull and shoulder plates below the stack |
| Back | 149 Cinderfin, 150 Brinebraze | Lower tail fork and overlapping flank plates |
| Both | 151 Mitwist, 152 Mispair, 153 Shawlter | Palm and thumb above the straight cuff |
| Both | 159 Cindore, 160 Pelletor, 161 Mesablast | Stone facets, recessed furnace seams and vents |
| Back | 164 Canalarm | Cheeks over the neck |
| Both | 181 Knotlet, 182 Lasserp, 183 Knotitan | Eyes, rope crossings, lasso and the open loops around Knotitan's body |
| Back | 184 Taconib | Lower edges of the overlapping bands |
| Both | 185 Pelletank, 186 Taconarch | Rounded ore plates and armor bevels |
| Back | 218 Wrigglet, 219 Pupump, 220 Mosquitan | Body segments, folded wing cases and abdomen |

## Art direction

The rounded shadows on Berryboo and the narrow highlights on Goalossus
give two useful references for working in four inks. The mittens keep a
large area of plain fabric around each eye. Each shell plate catches light
along its own edge. The roots keep their leaf veins and the open space
through Beetynamo's body. Jotlet and its evolutions keep their broad,
flat paper faces because the folds already separate the sheets.

Knotitan's raised head and loop arms occupy 53 rows in the front frame.
The rear view looks over its shoulder, with the braided neck and the eye
above the main windings. Contrakett spreads its feet under a low shell
and lifts its snorkel in the back view. Both keep their original palettes.

Sixteen other back views move the original upper silhouette up by 8–12
pixels. Newly drawn pixels continue the anatomy down to the lower edge.
For example, Mothosaic shows the next two wing panels and Pailbaron
shows more of the curved pail. The existing pixel grid stays square.

## Where the changes live

The shared [portrait renderer](../../../crates/crystal-assets/src/sprite_mask/shading.rs)
uses native ink layers for [56 × 56 fronts](../../../crates/crystal-assets/src/sprite_mask/shading/fronts.rs)
and [48 × 48 backs](../../../crates/crystal-assets/src/sprite_mask/shading/backs.rs).
It matches the species and a CRC32 of the original palette indices. A different
drawing, including an updated source selected for the web Pokédex, skips the
layer if its pixels differ. Sparse edits keep the source transparency.
When an outline moves, a dash marks clear space and digits mark opaque ink,
including white eyes and glints. The game applies normal or shiny colors
afterwards. The external pack, original source sheets, palettes and save
identity stay unchanged.

Zizalith also has a [16 × 16 walking cycle](../../../art/minnesota-studio/Zizalith-steps.png).
The [native poses](../../../crates/crystal-assets/src/minnesota_mini_art.rs)
match the registered overworld bank. Its front, back and side views have
a solid rice hull in both palettes, with a rest and two alternating steps.
The party icon uses the same artwork. Custom banks keep their own pixels.
