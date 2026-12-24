# Minnesota outdoor weather

The field, camera and fishing share the six-hour forecast in
`crates/crystal-core/src/northstar/weather.rs`. Rain and thunderstorms account
for 3% of forecast rolls from spring through fall. In winter, 2% of rolls
bring snow and another 3% bring flurries.

The field also gets one 90-second local shower per hour with 12-second fades.
These showers follow the saved or synchronized clock, including at midnight.
In winter the brief showers fall as flakes. Only regional snowfall settles on
the ground. Battle moves can override the outdoor precipitation.

## Connected landscapes

The prairie sees a front first. It reaches Superior four hours later. Snow
cover appears across the connected field on the first snowfall and lasts
until three dry six-hour fronts have passed the eastern shore. A fresh snow
front extends that interval. The same forecast history determines cover on
Continue, so the field needs no extra save data or random draws.

Grand Marais, Route 13, the Boundary Waters and the preserve share that
cover. Winter tileset names identify source artwork. They no longer lock
a trail into permanent snow. The field uses the same cover for the current
map, visible neighbors, tree crowns, roofs, ground and short-lived tracks.
Native ice puzzles keep their ice. The weather overlay leaves lake navigation,
collision, progression and encounter tables alone.

## Local image fixture

The ignored `regional_snow::native_snow_views` fixture in `crystal-bevy`
uses `MN_BADGE_TRAILS_PACK` and an ignored `NORTHSTAR_SNOW_DIR`. It takes
native 2D sprite composites at the same Grand Marais camera, checks Continue
and the Route 13 crossing, and produces selected Guide day and night previews.
On Route 10 it frames both sides of the old snow line in one image and
checks for matching ground, rock and open water on each side.
The test uses the standalone and fullscreen-scaling features without voxel-view.
The sprite compositor samples the actual textures without GPU rotation.
