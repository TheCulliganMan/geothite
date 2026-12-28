# Native overhead World Guide (future 3D publication)

This is a developer-only capture path, not a change to the game renderer or
current 2D release. The existing native location-tester can generate the
registered, north-up orthographic terrain of one complete source map. It uses
real native 3D geometry and the same RTC/model/terrain inputs as gameplay.
Transient actors (including the fixture player), precipitation particles and
distance fog are removed from this plan view. Guide pins and its separate
classic actor layer retain the exact original walk-tile coordinates.

The native camera accepts only a full grid at source origin (0,0), exactly two
8-pixel subtiles per walk tile. Its isolated GPU target is exactly 16×16 output
pixels per authored walk tile. No scale, perspective warp, 2D fallback, or
screenshot-window clipping enters the artifact. A successful capture writes
a paired `.guide.json` receipt containing source map, complete grid, projection,
RTC, snow cover and dimensions. The renderer leaves all gameplay and saves
untouched.

## Inspect representative native images first

Use the candidate's existing location-tester build, hosted pack, and **fresh
Guide manifest exported from that same source commit**. Invoke the existing
native renderer explicitly:

```text
render_at_location --pack PACK --map MnWinona --view 3d --guide-overview --date 2026-07-01 --hour 12 --screenshot WINONA.png
```

For complete representative Guide views, run the native capture coordinator
using the actual candidate source commit and existing Pillow environment:

```text
python tools/native-3d-guide.py --manifest GUIDE/manifest.json --pack PACK --exe RENDERER --source COMMIT --cache CACHE --output PROBE --probe winona --probe room-mnleaguehalloffame --probe rainy-river-icefields --probe route-11
```

The probe captures each required weather/time sample from the Guide manifest.
Inspect all images at native size: whole map extent, north-up orientation,
recognized buildings/walls/landmark silhouettes, frozen and open water
surfaces, night visibility, consistent corridor and source section seam
registration. Compare pins against the original 2D map and reject any
navigation-bearing seam offset, blank area or missing geometry. The 2D
Guide's image must never masquerade as a 3D probe. A probe produces only
`overview3d-probe.json`, which the public Guide does not load.

After representative native proof is accepted, explicitly invoke the same
coordinator with `--capture-all` instead of `--probe`. It resumes only against
matching source, native renderer hash, hosted pack hash, dimensions and clock
receipts. Each composite places the **unresized** native section images at
their existing Guide tile offsets. Out-of-map margins stay transparent.
The complete coordinator requires every map, every source section and every
existing day/night/snow period, rather than a hand-selected gallery.

The final `overview3d.json` is created atomically only with complete coverage.
Production staging requires explicit `NORTHSTAR_MAP_3D=1` to include the
future 3D artifacts, and rechecks exact Guide identity, source coverage,
dimensions and hashes. The normal 2D staging path ignores this sidecar. The
browser's 3D control is unavailable unless the complete current-release
sidecar matches the 2D Guide; selecting it preserves existing navigation,
weather/time choices, habitat coordinates and inspection links.

A partial or stale native artifact is never published. No full campaign play
or player save is involved.
