# Northstar signature furnishings

Four original Blender-authored full-volume models. These are not tile textures, pre-rendered scenery, or imported stock assets. They are independent editable meshes with real rounded trim, material groups, individual keys and resonators, carved drawer fittings, a pendulum and dial, and upholstered seating.

`tools/build-northstar-signature-interiors.py` builds the editable `.blend`, individual GLBs, a studio review render and the canonical runtime `.mesh.json` assets. Run from repository root:

```powershell
blender -b --threads 4 --python tools/build-northstar-signature-interiors.py -- target/northstar-signatures
```

The static asset adapter uses the existing `Model::parse` + `append_fitted` with compressed runtime assets and exact native collision/block ownership in `northstar_room_relief`. The Gothic organ, clock and actual reading nooks are in Captain Nell's mansion; the modern sofa is in the expanded Link Club lobby. An authored floor underlay replaces the old miniature beneath the fitted complete model, but camera clipping retains the native source drawing. The build products under `target/` are review-only; runtime materials remain stylized and receive the game's actual source-local lighting.

## Modern clinical and Link suite

`tools/build-northstar-clinic-suite.py` produces the five distinct modern Northstar instruments: a recessed six-slot healing station, shaped crimson service counter, dual partner exchange, twin-sided score gallery, and gold-ring time archive. All 19 installed Minnesota clinics have exact individual native source bank, dimensions, and original machine/counter coordinates validated before either model is placed. The enlarged Link Club wings use the actual original expansion display footprints; the original network protocol console, platform, seating, and player/peer positions remain unchanged. The same service counter is used in the lobby network desk. The previous rounded lounge seat remains in the waiting bay. Clinical variants preserve their local source wall and floor palettes rather than repainting all lobbies uniformly.

```powershell
blender -b --threads 4 --python tools/build-northstar-clinic-suite.py -- target/northstar-clinic-suite
```
