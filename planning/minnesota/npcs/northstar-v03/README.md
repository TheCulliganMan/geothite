# Northstar battle portraits

These [drawings](portraits) use the same 56×56 grid and palette
format as [Cast](../northstar-v02/BUILD.md). A dot is transparent. Each
other character is a base-36 palette index.

Josie shares one camera pose across all of her team variants. This set also
updates Reed, Casey, Varel, the Camper, the Picnicker and the Schoolboy.
The Minneapolis riders use their existing cyclist drawings. This set
also includes the Ice Agent and the [Bug Catcher](portraits/mn_portrait_bug_catcher.json).
The latter carries a survey net in all of his [walking poses](../../../../crates/crystal-render-api/src/northstar_cast/bug_catcher.rs).
See the [cast ledger](CAST.md) for the current field and battle bindings.
The Fisher and Swimmer retain their Cast drawings with native pupil
corrections. Ivar holds a ball in his raised hand. These three revisions
come directly from the original Northstar grids.

[Cole](portraits/mn_portrait_juggler.json), the Route 4 Juggler, performs
in a blue and gold fair jacket. His 16×16 walking poses show him carrying
the red ball. The 2D client draws his [hair and expression](../../../../crates/crystal-render-api/src/northstar_cast/heads.rs)
and [jacket and footwork](../../../../crates/crystal-render-api/src/northstar_cast/outfits.rs)
after matching the original field sheet. The older Cast reference sheet
and pixel grids document the archived pack.

The graphical and painted clients recognize the original artwork by its
pixels, palette and transparency. They load the new portraits in memory.
The archived Cast and Friend sources still reproduce their original packs.

## Art references

The built-in image generator used the following prompts for the reference
art. The game uses the indexed drawings, with faces, hands, equipment and
outlines refined on the native grid.

### Bug Catcher

```text
Design an original pixel sprite of Kit, a young Minnesota butterfly surveyor for the Northstar handheld RPG, shown as a single full-body battle character. No existing game character. A rich warm tawny-brown skin tone, friendly grin, bright black pupils and bold brows visible, tousled chestnut dark brown curls showing beneath a distinctive backwards vermilion-red baseball cap with golden strap. Vivid teal park volunteer vest over warm cream rolled-up sleeves, brass buttons, bright golden-yellow field satchel across the chest resting at his hip with a strap, slate blue cuffed hiking pants and russet hiking boots. Excited poised athletic stance turned 3/4 toward the viewer's left. Torso upright, one hand at his satchel, opposite hand confidently grasping a long straight wooden insect net handle like a hiking pole to the LEFT of his body. At upper LEFT above that fist reaching slightly above his cap, a very obvious large OVAL rimmed bug net with a loose pear-shaped gossamer pale blue net bag sagging to one side of the hoop. Separate the net from his face. Strong asymmetric clean silhouette. No other props or animals, no motion swishes, no ground/shadow. Transparent background, the entire sprite takes up a square. Authentic low-res native 56 by 56 grid pixel design as for a 1990s 16-bit handheld adventure at 16x nearest-neighbor enlargement, around 3.2 heads tall, large expressive face 12 logical pixels across, clear outline of deep dark navy 1 pixel thick. Crisp clean staircase edges, strong flat cel-shaded pixel clusters, two shade tones per fabric, absolutely no gradients, soft shadows, antialiasing, shiny vector effects or fine detail. No letters.
```

### Josie

```text
Use case: stylized-concept
Asset type: ONE full body battle sprite for an original Minnesota handheld RPG. Transparent background.
Draw JOSIE, an upbeat young female trail photographer. Original lively anime pixel art. A tousled chin-length golden blonde bob with beautiful chunky swept side bangs and flipped-out locks, warm amber shadows, small teal snap hair clip, clear large teal eyes with dark lashes and bright glints, a confident open delighted grin. She wears a vivid burnt orange open outdoors puffer vest over a cream short sleeve shirt, charcoal navy hiking shorts, a small cinnamon trail backpack, cream ankle socks and chunky brown hiking sneakers with orange laces. Signature prop: she presents a large recognisable dark navy retro camera with prominent round glinting aqua glass lens, silver highlights and a black neck strap, held in BOTH hands at CHEST HEIGHT just to viewer LEFT of her face. Camera does NOT cover her face. She leans energetically into her next shot, facing to the viewer's LEFT in a 3/4 view, feet wide apart, near knee bent, both boots firmly planted.
Art direction: authentic extremely LOW RESOLUTION pixel sprite. Single clean silhouette. As if drawn on a 56x56 pixel canvas then blown up nearest neighbor. EXACTLY 3 heads tall, a big expressive head and short compact legs. Bold continuous midnight indigo one pixel outline, big square visible pixels, readable forms, flat cel shading with two or three tones per color. Top-left light. Simple broad clusters, no stray pixels, no gradients, no realistic lighting, no anti-aliasing, no dithering, no soft textures. Center her full body in a square, fill 86 percent of height. Clear space around hair and boots. No platform, no ground, no shadows, no text, no effects, no other characters.
```

### Story and route trainers

```text
Use case: stylized-concept
Asset type: a single transparent sprite ATLAS for an original Minnesota outdoors handheld RPG. Strict landscape 3:2 sheet. EXACTLY SIX different fully visible full-body human trainer battle sprites in TWO ROWS of THREE with identical invisible SQUARE cells. Each person including props stands centered in their cell, fills 80 percent cell height, with plenty of clear padding. Transparent background with no shadows, scenery, effects, text, borders or dividers. No other people or creatures.
Art direction: Beautiful iconic Japanese 16-bit sprite art, as if drawn by hand with just 50 PIXELS HEIGHT per figure, nearest-neighbor upscaled, very LOW RESOLUTION distinct chunky pixels. Compact anatomy, 3 heads tall with slightly oversized heads. Bold unique expressive faces, beautiful large clear anime eyes with dark pupils and strong eyebrows, confident dynamic stances angled toward viewer LEFT. Strong continuous midnight indigo 1 pixel outlines, graphic negative space, flat cel shading in very simple warm lights and cool shadows, two tones per fabric. No gradients, noise, blur, antialiasing, busy details or micro pixels.
Top row, left to right:
1. REED. Stocky heavyset adult male explorer rival with a round belly, peach skin, messy auburn hair with a cowlick, chin stubble, one eyebrow raised in a smug smirk. Burgundy short-sleeved open overshirt over ivory T-shirt, baggy charcoal trousers, hiking sneakers. Confidently checks a cream folded trail map with one green stripe in one hand, other hand on hip.
2. CASEY. Heroic young adult champion, warm tan skin, swept back copper red hair, determined blue eyes, confident half grin. Dramatically flaring red cape lined with golden orange, single gold clasp over fitted dark navy high collar tunic and trousers, dark boots. Extends a closed gloved fist towards the viewer, cape billowing behind him. Broad stance.
3. VAREL. Athletic adult woman coach with a midnight teal short swept bob, piercing blue eyes, cream puff sleeve shirt under dark teal tailored vest with gold trim, matching shorts, cream knee socks and oxblood laceup boots. Blowing a big yellow referee whistle on a cord, signals go with her other arm pointed straight out.
Bottom row, left to right:
4. Camper. Energetic boy, tousled brown hair with lime green backwards baseball cap, moss eyes and cheeky grin. Lime vest over a white T-shirt, khaki shorts, green hiking boots. Huge dark green hiking backpack. Lunges forwards gripping the straps, ready to go.
5. Picnicker. Cheery girl saluting with her free hand, chestnut high ponytail, green scout cap and forest green short sleeved scout dress with white collar, white knee socks, brown walking shoes, holding a simple woven brown picnic basket at her hip with bright red gingham cloth draped over it.
6. Schoolboy. Serious boy with deep brown skin, big honey eyes, fluffy tousled dark plum hair, purple school blazer with gold buttons, white shirt, bright yellow necktie, tan shorts, white socks and brown loafers. Carries a single big leather brown school satchel at his side, other arm raises a fist in a confident challenge.
```

### Cole

```text
Isolated single full-body pixel sprite for an original Minnesota State Fair juggler in a handheld RPG. A cheerful athletic adult male entertainer with medium brown skin, short dark brown tapered hair with a lively little curly forelock, eyebrows raised over bright clear expressive eyes and a big friendly confident smiling grin. Bare head and visible hair. Crisp cobalt-blue varsity jacket with ivory white sleeves, gold striped athletic ribbing at collar and cuffs and waist, golden star patch over heart, white T-shirt, everyday dark charcoal indigo jeans and blue-and-white low-top lace-up sneakers. Show him in a dynamic balanced showman pose performing a perfect three-ball cascade. Exactly three separate small shiny colorful solid juggling balls spaced clearly in an arch across the picture above his palms: one golden yellow lower left just above his open hand, one bright blue high left near head height, one coral red over his other hand to the right at shoulder level. Whole face visible; the balls do not overlap his body. He faces slightly left, looking at the balls. Both hands catching, palms up and elbows bent. Wide athletic planted stance, one knee bent slightly, feet in opposite directions. Lively expressive manga trainer character silhouette. Strong faithful 1990s 16-bit JRPG battle sprite pixel art: drawn as if on an actual 56 x 56 logical pixel grid and nearest neighbor scaled up. About three and a half heads tall, visible adult face, simple and iconic, bold 1-pixel deep midnight ink outlines, controlled stair-steps and big blocky square pixel clusters, very limited palette with flat cel highlights and deep shadows; no gradients, antialias, blur, high-res details, typography, motion trails, other objects, cast shadow, scenery or ground. Transparent background. Square composition, fit whole figure and exactly three floating juggling balls large in frame.
```
