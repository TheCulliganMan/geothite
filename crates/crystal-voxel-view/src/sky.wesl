import bevy_pbr::render::{
    forward_io::{Vertex,decompress_vertex},
    mesh_functions,
    view_transformations::position_world_to_clip,
    mesh_view_bindings,
};

struct SkyMaterial {
    center: vec4<f32>,
    zenith: vec4<f32>,
    horizon: vec4<f32>,
    cloud: vec4<f32>,
    sun: vec4<f32>,
    parameters: vec4<f32>,
    skyline: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> sky: SkyMaterial;

struct SkyVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
}
@vertex
fn vertex(input:Vertex) -> SkyVertexOutput {
    let decoded=decompress_vertex(input,input.instance_index);
    let from_local=mesh_functions::get_world_from_local(input.instance_index);
    let world=mesh_functions::mesh_position_local_to_world(from_local,vec4<f32>(decoded.position,1.0));
    var out:SkyVertexOutput;
    out.world_position=world;
    out.position=position_world_to_clip(world.xyz);
    // Reverse-Z clear depth. Hardware early depth testing rejects this
    // background behind every opaque surface, even beyond the old sphere.
    out.position.z=0.0;
    return out;
}
fn sky_elapsed() -> f32 {
    return mesh_view_bindings::globals.time*0.003*(1.0-sky.parameters.x);
}

fn hash(p: vec3<f32>) -> f32 {
    let q = fract(p * vec3<f32>(0.1031, 0.11369, 0.13787));
    let r = q + vec3<f32>(dot(q, q.yzx + vec3<f32>(19.19)));
    return fract((r.x + r.y) * r.z);
}
fn noise(p: vec3<f32>) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    let u = f * f * (vec3<f32>(3.0) - 2.0 * f);
    return mix(mix(mix(hash(cell), hash(cell + vec3<f32>(1.0,0.0,0.0)),u.x),
        mix(hash(cell+vec3<f32>(0.0,1.0,0.0)),hash(cell+vec3<f32>(1.0,1.0,0.0)),u.x),u.y),
        mix(mix(hash(cell+vec3<f32>(0.0,0.0,1.0)),hash(cell+vec3<f32>(1.0,0.0,1.0)),u.x),
        mix(hash(cell+vec3<f32>(0.0,1.0,1.0)),hash(cell+vec3<f32>(1.0,1.0,1.0)),u.x),u.y),u.z);
}
// A horizontal deck intersected in world direction. Four corners per octave
// leave room for a separate layer of cirrus within the original hash budget.
fn sheet_noise(p: vec2<f32>) -> f32 {
    let cell = vec3<f32>(floor(p), 17.0);
    let f = fract(p);
    let u = f * f * (vec2<f32>(3.0) - 2.0 * f);
    return mix(
        mix(hash(cell), hash(cell + vec3<f32>(1.0, 0.0, 0.0)), u.x),
        mix(hash(cell + vec3<f32>(0.0, 1.0, 0.0)), hash(cell + vec3<f32>(1.0, 1.0, 0.0)), u.x),
        u.y);
}

fn northern_lights(ray: vec3<f32>) -> vec3<f32> {
    // A 25-second fold cycle fits the wrapped hour. The second bank curves
    // away from the first instead of repeating its crest across the dome.
    let phase = sky_elapsed() * 83.775804;
    let u = dot(ray.xz, vec2<f32>(0.86, 0.51));
    let v = dot(ray.xz, vec2<f32>(-0.51, 0.86));
    let wave = sin(5.0 * u + phase);
    let drift = sin(13.0 * u - phase + 2.0 * v);
    // Put a low green hem just above the ridges as well as the high
    // violet fold. It remains visible from the walking-height orbit.
    let h = ray.y - (0.088 + 0.046 * wave + 0.022 * drift);
    let fold = u + 0.042 * drift + 0.018 * sin(18.0 * v + phase);
    let silk = 0.76 + 0.16 * sin(66.0 * fold + phase) + 0.08 * sin(179.0 * fold);
    let veil = smoothstep(-0.024, 0.008, h) * (1.0 - smoothstep(0.0, 0.37 * silk, h));
    let hem = 1.0 - smoothstep(0.0, 0.042, abs(h - 0.012));
    let echo = ray.y - (0.235 + 0.085 * sin(6.0 * v - phase) + 0.048 * drift);
    let halo = smoothstep(-0.033, 0.016, echo) * (1.0 - smoothstep(0.0, 0.22, echo));
    let tint = mix(vec3<f32>(0.018, 0.39, 0.236), vec3<f32>(0.115, 0.043, 0.24),
        smoothstep(0.04, 0.235, h));
    return silk * (veil * tint + hem * vec3<f32>(0.018, 0.066, 0.017)
        + halo * vec3<f32>(0.032, 0.055, 0.145));
}

fn northern_stars(ray: vec3<f32>) -> vec3<f32> {
    let grid = ray * 158.0;
    let cell = floor(grid);
    let seed = hash(cell);
    // Keep the whole disc inside its cell. A star cannot become a half-dot
    // on crossing a grid boundary, even near the poles.
    let jitter = vec3<f32>(hash(cell + vec3<f32>(11.0)), hash(cell + vec3<f32>(29.0)),
        hash(cell + vec3<f32>(47.0)));
    let d = length(fract(grid) - (vec3<f32>(0.33) + jitter * 0.34));
    let strong = smoothstep(0.978, 1.0, seed);
    let point = 1.0 - smoothstep(0.05, 0.21 + strong * 0.10, d);
    let star = point * smoothstep(0.86, 1.0, seed) * (0.38 + 0.52 * strong);
    return mix(vec3<f32>(0.56, 0.77, 1.0), vec3<f32>(1.0, 0.87, 0.67), jitter.y) * star;
}

// Low-frequency volume with a sharper, warped scalloped fringe. Separate
// heights give the banks parallax in angular space instead of flat airbrushed
// noise. The density gradient toward the actual sun forms self-shadowing.
// Sample the large folds of the same cloud for both the light and
// the eye. Rotate the lobes away from the axes of the main updraft.
fn cloud_mass(q: vec2<f32>) -> vec3<f32> {
    let across=vec2<f32>(-q.y,q.x);
    let trunk=sheet_noise(q*0.942+across*0.335);
    let lobes=sheet_noise(q*1.65-across*1.47+vec2<f32>(9.3,-12.4));
    let fringe=sheet_noise(q*2.66+across*4.66+vec2<f32>(-3.2,7.6));
    return vec3<f32>(trunk*0.55+lobes*0.30+fringe*0.15,lobes,fringe);
}

fn cloud_volume(p: vec2<f32>, light: vec2<f32>, overcast: f32,
    height: f32, threshold: f32, direct: f32, night: f32) -> vec4<f32> {
    let warp=vec2<f32>(sheet_noise(p*0.55+vec2<f32>(17.3,9.4)),
        sheet_noise(p*0.61+vec2<f32>(-6.8,24.1)));
    let q=p+(warp-vec2<f32>(0.5))*0.88;
    let mass=cloud_mass(q);
    let shade_probe=cloud_mass(q+light*0.24).x;

    // Resolve two smaller rolls on the lit edge in place of warping
    // the shadow sample a second time. A soft skirt surrounds the denser
    // painted body. The underside stays cool even in full sun.
    let across=vec2<f32>(-q.y,q.x);
    let roll=sheet_noise(q*9.65-across*4.71+vec2<f32>(1.3,18.7));
    let floss=sheet_noise(q*8.27+across*18.16+vec2<f32>(15.8,-3.7));
    let detail=(roll-0.5)*0.093+(floss-0.5)*0.043;
    let density=mass.x+detail-threshold+overcast*0.24;
    let skirt=smoothstep(-0.022,0.13,density);
    let form=smoothstep(0.013,0.055,density);
    let opacity=(0.35*skirt+0.65*form)*(0.91-0.24*night);
    let scatter=smoothstep(-0.105,0.085,mass.x-shade_probe+detail*0.53);
    let pocket=smoothstep(0.21,0.82,mass.y*0.52+mass.z*0.34+roll*0.14);
    let rim=(1.0-smoothstep(0.022,0.10,density))*scatter;
    let under=mix(sky.horizon.rgb*0.64,sky.cloud.rgb*vec3<f32>(0.37,0.46,0.65),0.64);
    let lit=sky.cloud.rgb*(0.74+0.30*scatter*direct+0.11*pocket);
    let exposure=height*0.27+0.34*scatter*direct+0.32*pocket;
    let band=smoothstep(0.39,0.51,exposure);
    let body=mix(under,lit,clamp(mix(exposure,band,0.41*direct),0.0,1.0));
    let silver=sky.cloud.rgb*rim*(0.19*direct+0.05);
    return vec4<f32>(body+silver,opacity);
}

// Keep the open prairie, city profiles and Superior sightlines clear.
// The inland river valleys have low relief but a substantial tree canopy.
fn woodland_weight() -> f32 {
    let city = dot(sky.skyline, vec4<f32>(1.0));
    return (1.0 - city) * (1.0 - sky.cloud.w) * (1.0 - sky.center.z)
        * smoothstep(0.12, 0.24, sky.center.w);
}

fn northstar(ray: vec3<f32>) -> vec3<f32> {
    // Keep the light, aurora and star field in their actual sky directions.
    let h = ray.y + sky.parameters.w * (1.0 - smoothstep(0.0, 0.55, ray.y));
    let horizon = sky.horizon.rgb;
    // The overhead camera sees the underside of the dome at the map edge.
    // Leave the actual horizon color there. No cloud samples below the horizon.
    if h <= 0.0 {
        return horizon;
    }
    let snow = sky.horizon.w;
    let sky_bits=u32(floor(max(0.0,sky.sun.w-1.0)/2.0));
    let storm=clamp(sky.sun.w-1.0-f32(sky_bits)*2.0,0.0,1.0);
    let aurora=(sky_bits&1u)!=0u;
    let direct = 1.0 - storm * 0.94;
    let shore = sky.cloud.w;
    let twilight = sky.zenith.w;
    let night = sky.parameters.y;
    let day = sky.parameters.z;
    let light = max(0.0, dot(ray, sky.sun.xyz));
    let to_light = smoothstep(-0.46, 0.84, dot(ray.xz, sky.sun.xz));
    let altitude = smoothstep(0.0, 0.78, h);
    let gradient = pow(altitude, 0.53);
    let haze = smoothstep(0.0, 0.11, h) * (1.0 - smoothstep(0.11, 0.5, h));
    let blue = mix(sky.zenith.rgb * vec3<f32>(0.61, 0.79, 1.0),
        mix(horizon, sky.cloud.rgb, 0.22), storm * 0.78);
    var color = mix(horizon, blue, gradient);
    // A rose belt opposite the light, a warm low bow facing it. Cold routes
    // soften the contrast and lake vapor lifts only the first few degrees.
    let rose = mix(vec3<f32>(0.132, 0.036, 0.155), vec3<f32>(0.38, 0.128, 0.032), to_light);
    color += direct * haze * ((1.0 - twilight) * day * vec3<f32>(-0.054, 0.026, 0.071)
        + twilight * rose);
    // Keep a cooler upper sky above the low sun. The belt of warm light
    // narrows as the sun drops and is extinguished under a storm deck.
    let belt = direct * twilight * (1.0 - night);
    let woodland = woodland_weight();
    let low_air = woodland * belt * (1.0 - pow(to_light, 5.0))
        * (1.0 - smoothstep(0.08, 0.34, h));
    color = mix(color, mix(blue, sky.cloud.rgb, 0.32), 0.52 * low_air);
    let shade = mix(vec3<f32>(0.21,0.19,0.39), blue, 0.42);
    color = mix(color, shade, belt * smoothstep(0.075, 0.55, h) * 0.78);
    color += vec3<f32>(0.32, 0.125, 0.014) * belt * pow(to_light, 5.0)
        * (1.0 - smoothstep(0.015, 0.13, h));
    color = mix(color, sky.cloud.rgb, (0.14 + 0.36 * gradient) * snow * smoothstep(0.0, 0.25, h));
    color += mix(vec3<f32>(0.018, 0.049, 0.117), vec3<f32>(0.46, 0.28, 0.103), day)
        * direct * pow(light, 18.0) * smoothstep(0.0, 0.19, h);
    color += night * haze * vec3<f32>(0.004, 0.020, 0.041);

    // The celestial disc and high lights lie behind the stratified cloud
    // deck. Its thin edges transmit light while its body occludes the stars.
    let disc = smoothstep(0.99933, 0.99956, light);
    let cut = smoothstep(0.99938, 0.99960,
        dot(ray, normalize(sky.sun.xyz + vec3<f32>(0.022, 0.003, 0.013))));
    color += direct * disc * mix(vec3<f32>(0.79, 0.87, 1.0) * (1.0 - cut), vec3<f32>(1.5, 1.32, 0.95), day);
    if night > 0.0 && ray.y > 0.018 {
        color += direct * direct * northern_stars(ray) * night * smoothstep(0.018, 0.115, ray.y);
        if aurora && ray.y < 0.65 {
            color += direct * direct * northern_lights(ray) * night * night * smoothstep(0.018, 0.08, ray.y);
        }
    }
    if h <= 0.012 {
        return color;
    }
    // Two volumetric banks and a finer cirrus veil. Their intersections with
    // horizontal planes move at different speeds and preserve direction-space
    // continuity at the wrapped clock and all camera rotations.
    let angle=sky_elapsed()*0.58177642;
    let wind=vec2<f32>(sin(angle),cos(angle)-1.0);
    let unit=sky.sun.xz/max(length(sky.sun.xz),0.001);
    // Flatten the change in sampling distance near the horizon. Otherwise
    // successive cloud banks compress into stripes behind the trees.
    let plane=ray.xz/mix(h+0.105, sqrt(h*h+0.0625)+0.06, woodland);
    let high=plane*2.36+wind*1.44;
    // Curve the high wisps across the wind rather than stretching
    // long parallel streaks toward the camera at cardinal bearings.
    let strands=vec2<f32>(dot(high,vec2<f32>(1.52,0.68)),
        dot(high,vec2<f32>(-1.87,4.16))+0.86*sin(high.x*1.83+high.y*0.93));
    let cirrus=sheet_noise(strands+vec2<f32>(11.1,5.6));
    let cirrus_mask=smoothstep(0.54,0.89,cirrus)*smoothstep(0.10,0.41,h);
    color=mix(color,sky.cloud.rgb, cirrus_mask*(0.12-0.075*night)*(1.0-0.62*storm));
    let upper=cloud_volume(plane*1.82+wind*2.7+vec2<f32>(23.3,-6.5),
        unit,storm,0.82,0.59,direct,night);
    let near_cloud=cloud_volume(plane*1.07+wind*4.4,unit,storm,0.24,0.52,direct,night);
    let depth_fade=smoothstep(0.018+0.112*woodland,0.16+0.18*woodland,h);
    let distance_tint=mix(sky.horizon.rgb,sky.cloud.rgb,0.32);
    color=mix(color,mix(distance_tint,upper.rgb,depth_fade),
        upper.a*depth_fade*(0.51+0.14*storm));
    color=mix(color,mix(distance_tint,near_cloud.rgb,depth_fade),
        near_cloud.a*depth_fade);
    let mist_front=(sky_bits&2u)!=0u;
    let damp=select(0.0,0.36,mist_front);
    let mist=min(0.95,0.37*shore+0.14*snow+0.20*storm+damp)
        *smoothstep(0.012,0.052,h)*(1.0-smoothstep(0.08,0.26,h))
        *(0.65+0.35*cirrus);
    return mix(color,mix(sky.horizon.rgb,sky.cloud.rgb,0.45),mist);
}

// Distant Minnesotan terrain, in world-angle coordinates. The terrain is
// dry below an inland sightline and open water below a Superior sightline.
// Low-frequency glacial ridges are broken by smaller shoulders and a
// filtered, irregular treeline, rather than two giant flat color bands.
fn ridge_field(q:vec2<f32>)->f32 {
    let land=sheet_noise(q);
    let folds=sheet_noise(q*2.91+vec2<f32>(7.1,-3.6));
    let fine=sheet_noise(q*8.4+vec2<f32>(-21.4,11.2));
    return land*0.64+folds*0.27+fine*0.09;
}
// Whole revolutions have an integral number of trees. The crowded, shorter
// row fills the gaps between the crowns on the forward ridge.
fn treeline(lane: f32, seed: f32, forest: f32) -> f32 {
    let cell = floor(lane);
    let size = hash(vec3<f32>(cell, seed, 9.0));
    let offset = 0.37 + hash(vec3<f32>(cell, 8.1, seed)) * 0.26;
    let flank = abs(fract(lane) - offset) / (0.20 + 0.16 * size);
    let pine = max(0.0, 1.0 - flank);
    let broad = max(0.0, 1.0 - flank * flank);
    let compact = mix(pine, pine * pine, 0.45 * size);
    let crown = mix(broad, compact, forest * (0.62 + 0.38 * size));
    return crown * (0.21 + 0.79 * size) * mix(0.006, 0.015, forest);
}

// Project the bottom of the dome onto a distant plain. Using only the
// azimuth here would stretch every dot at the skyline all the way down.
fn lowland(ray: vec3<f32>, depth: f32, forest: f32, snow: f32,
    ground: vec3<f32>, day: f32) -> vec3<f32> {
    let p = ray.xz * (2.1 / (0.24 + depth));
    let fold = sheet_noise(p + vec2<f32>(4.1, -2.3));
    let q = p * 1.86 + vec2<f32>(fold * 0.61, fold * 0.09);
    let grove = sheet_noise(q);
    let leaves = sheet_noise(q * 6.3);
    let edges = smoothstep(0.53, 0.78, grove + (leaves - 0.5) * 0.21);
    let shade = mix(edges, 0.56 * grove + 0.44 * edges, forest);
    let light = mix(vec3<f32>(1.37, 1.16, 0.89), vec3<f32>(1.11, 1.18, 1.09), forest);
    let timber = mix(vec3<f32>(0.61, 0.77, 0.65), vec3<f32>(0.45, 0.62, 0.74), snow);
    let meadow = mix(light, vec3<f32>(1.15, 1.17, 1.21), snow);
    let paint = mix(meadow, timber, shade * mix(0.64, 0.86, forest));
    let modulation = paint * (0.81 + 0.28 * fold + 0.06 * leaves);
    return ground * mix(vec3<f32>(1.0), modulation, smoothstep(0.0, 0.24, depth) * (0.43 + 0.57 * day));
}

fn lake_horizon(dir: vec2<f32>, depth: f32, facing: f32, ridges: vec3<f32>,
    near_land: vec3<f32>, far_land: vec3<f32>, day: f32, pixel: f32) -> vec3<f32> {
    // Cross the ripples along the horizon, with less contrast at a distance.
    // Two offsets trace a closed loop through the wrapped renderer clock.
    let phase = sky_elapsed() * 23.2710567;
    let drift = vec2<f32>(sin(phase), cos(phase));
    let bank = noise(vec3<f32>(dir * 17.3 + drift * 0.38, depth * 83.0 + drift.y * 0.51));
    let lines = noise(vec3<f32>(dir * 52.0 + drift * 0.85, depth * 231.0 - drift.x * 0.65));
    let fine = 1.0 - smoothstep(0.002, 0.006, pixel);
    let wave = (bank - 0.5) * 0.83 + (lines - 0.5) * fine;
    let sample_height = depth + wave * (0.009 + depth * 0.24);
    let spread = 0.002 + 1.5 * pixel + 0.17 * depth;
    let land = mix(near_land, far_land, smoothstep(ridges.x - spread, ridges.y + spread, sample_height));
    let sky_weight = smoothstep(ridges.z - spread, ridges.z + spread, sample_height);
    let reflected = mix(land, sky.horizon.rgb, sky_weight);
    let water = mix(vec3<f32>(0.003, 0.008, 0.022), vec3<f32>(0.070, 0.195, 0.295), day);
    let fresnel = 0.72 - 0.47 * smoothstep(0.0, 0.32, depth);
    var result = mix(water, reflected, fresnel) * (1.0 + 0.16 * wave);
    let bits = u32(floor(max(0.0, sky.sun.w - 1.0) / 2.0));
    let clear = 1.0 - 0.94 * clamp(sky.sun.w - 1.0 - f32(bits) * 2.0, 0.0, 1.0);
    let glint = smoothstep(0.055, 0.61, wave) * smoothstep(0.0, 0.038, depth);
    let path = pow(max(0.0, facing), 36.0) * clear * (0.18 + 0.82 * sky.zenith.w);
    let glint_color = mix(vec3<f32>(0.035,0.067,0.13),vec3<f32>(0.93,0.56,0.20),day);
    result += glint_color * path * (glint * 0.73 + 0.075) * sky_weight;
    if (bits & 1u) != 0u && sky.parameters.y > 0.0 && depth < 0.6 {
        let reflected_ray = normalize(vec3<f32>(dir.x, sample_height + wave * 0.026, dir.y));
        result += northern_lights(reflected_ray) * sky.parameters.y * clear * clear
            * (0.18 + 0.18 * glint) * sky_weight * (1.0 - smoothstep(0.28, 0.6, depth));
    }
    return result;
}

// Long tilted ledges seen end-on. The abrupt face looks inland and
// the gentle shoulder runs down the other side toward Lake Superior.
// Round off the crest before breaking its profile with the forest.
fn lava_ridge(azimuth: f32, peak: f32, back: f32, front: f32) -> f32 {
    let dx = azimuth - peak;
    let span = select(back, front, dx > 0.0);
    let x = dx / span;
    let flank = clamp(1.085 - sqrt(x * x + 0.0073), 0.0, 1.0);
    return mix(flank, smoothstep(0.0, 1.0, flank), 0.34);
}

fn sawtooth_ridges(dir: vec2<f32>, folds: vec3<f32>) -> vec3<f32> {
    // The azimuth seam faces open water, well beyond the last headland.
    let angle = atan2(dir.y, -dir.x);
    let a = angle + 0.13 * (folds.x - 0.5) + 0.034 * (folds.y - 0.5);
    let north = max(0.79 * lava_ridge(a, -1.82, 0.48, 0.21),
        lava_ridge(a, -1.19, 0.68, 0.26));
    let west = max(0.66 * lava_ridge(a, -0.63, 0.47, 0.22),
        0.93 * lava_ridge(a, 0.07, 0.72, 0.38));
    let south = max(lava_ridge(a, 0.57, 0.20, 0.63),
        0.75 * lava_ridge(a, 1.23, 0.28, 0.59));
    let far = max(north, max(west, south));
    let headland = max(lava_ridge(a, -0.92, 0.74, 0.22),
        0.91 * lava_ridge(a, 0.92, 0.32, 0.77));
    let saddle = max(0.75 * lava_ridge(a, -0.31, 0.49, 0.33),
        0.62 * lava_ridge(a, 0.38, 0.21, 0.53));
    let mid = max(headland, saddle);
    let near = max(lava_ridge(a, -1.44, 0.71, 0.32), lava_ridge(a, 0.16, 0.24, 0.58));
    return vec3<f32>(0.017 + 0.034 * near + 0.041 * folds.z,
        0.038 + 0.076 * mid + 0.041 * folds.y,
        0.059 + 0.099 * far + 0.052 * folds.x);
}

// One band of distant roofs, behind the near ridge. Integer block counts
// and wrapped seeds keep the silhouette continuous across the azimuth seam.
fn city_roofs(turn: f32, h: f32, edge: f32, air: vec3<f32>, base: vec3<f32>) -> vec3<f32> {
    let weights = sky.skyline.xyz;
    let amount = dot(weights, vec3<f32>(1.0));
    if amount <= 0.0 || h > 0.137 { return base; }
    let lane = turn * 132.0;
    let lot = fract(lane);
    let seed = floor(lane);
    let size = hash(vec3<f32>(seed, 9.2, 1.8));
    let side = abs(lot - 0.5);
    let width = 0.26 + 0.23 * hash(vec3<f32>(seed, 2.4, 5.1));
    let cluster = max(0.0, cos(turn * 18.849556 + 0.48));
    let scale = dot(weights, vec3<f32>(0.096, 0.061, 0.038)) / amount;
    let roof = 0.022 + scale * (0.18 + 0.82 * size) * (0.40 + 0.60 * cluster);
    let crown = 0.010 * step(0.71, size) * (1.0 - smoothstep(0.12, 0.19, side));
    let coverage = (1.0 - smoothstep(width - 0.05, width + 0.05, side))
        * (1.0 - smoothstep(roof + crown - edge, roof + crown + edge, h));
    let face = mix(vec3<f32>(0.38, 0.48, 0.57), vec3<f32>(0.59, 0.64, 0.68), size);
    let shade = mix(0.79, 1.0, smoothstep(0.22, 0.29, lot));
    let facade = air * face * shade;
    return mix(base, facade, coverage * amount * 0.88);
}

fn distant_shore(ray: vec3<f32>, sky_color: vec3<f32>) -> vec3<f32> {
    let highlands = sky.center.z;
    let relief = sky.center.w;
    let height = ray.y + sky.parameters.w;
    let pixel = max(fwidth(height), 0.0001);
    let edge = clamp(pixel * 0.77, 0.00055, 0.006);
    if height > 0.17 + 0.095 * highlands { return sky_color; }
    let day = sky.parameters.z;
    let dir = ray.xz / max(length(ray.xz), 0.001);
    let lakeward = dot(dir, vec2<f32>(0.941, 0.338));
    let coast = smoothstep(-0.14, 0.42, lakeward);
    let shore = sky.cloud.w * mix(1.0, coast, highlands);
    let open_lake = highlands * smoothstep(0.32, 0.85, lakeward);
    let q = vec2<f32>(dot(dir,vec2<f32>(3.1,7.7)),dot(dir,vec2<f32>(-7.8,3.5)));
    let r0 = ridge_field(q * 0.69 + vec2<f32>(19.3,9.2));
    let r1 = ridge_field(q * 1.12 + vec2<f32>(5.2,-14.9));
    let r2 = ridge_field(q * 1.45 + vec2<f32>(-8.4,7.7));
    let forest = smoothstep(0.12, 0.62, relief);
    let turn = fract(atan2(dir.y, dir.x) / 6.283185307 + 1.0);
    let filter_width = 1.0 - smoothstep(0.003, 0.011, pixel);
    // Vary the density with the folds in the land. Tree placement
    // remains periodic through the north seam during an orbit.
    let lane = 460.0 * turn + 1.83 * r1 + 0.75 * r2;
    let pines = max(treeline(lane, 17.0, forest),
        0.71 * treeline(turn * 705.0 - 1.42 * r2, 21.4, forest)) * filter_width;
    let stand = smoothstep(0.22, 0.71, r2);
    var ridges = vec3<f32>(0.001 + (0.004 + 0.023 * relief) * r2,
        0.005 + relief * (0.004 + 0.048 * r1),
        0.009 + relief * (0.009 + 0.081 * r0));
    if highlands > 0.0 {
        let ridge = sawtooth_ridges(dir, vec3<f32>(r0, r1, r2));
        ridges = mix(ridges, ridge, highlands * (1.0 - smoothstep(-0.15, 0.60, lakeward)));
        ridges *= 1.0 - open_lake;
    }
    let firs = pines * (1.0 - open_lake);
    let town = dot(sky.skyline, vec4<f32>(1.0));
    let woodland = woodland_weight();
    let woods = dot(sky.skyline, vec4<f32>(0.22, 0.36, 0.64, 1.0))
        + woodland * (0.85 - 0.35 * forest);
    let grove = woods * (0.010 + 0.021 * r1 + 0.008 * stand);
    let nearline = ridges.x + grove + firs * (0.33 + 0.67 * stand + 1.6 * woods);
    // Stagger the crowns across the river so the two banks don't echo
    // each other as the camera turns.
    let far_trees = treeline(turn * 823.0 + 2.1 * r0, 31.7, forest) * woodland * filter_width;
    let midline = max(nearline + 0.001, ridges.y + firs * 0.27 + woods * (0.025 + 0.036 * r0)
        + far_trees);
    let farline = max(midline + 0.001, ridges.z + firs * highlands * 0.12 + woods * (0.040 + 0.047 * r1)
        + 0.38 * far_trees);

    let facing = dot(dir, sky.sun.xz / max(length(sky.sun.xz), 0.001));
    let snow = sky.horizon.w;
    let field = mix(vec3<f32>(0.15,0.202,0.075), vec3<f32>(0.043,0.114,0.094), forest);
    let canopy = mix(field, vec3<f32>(0.034,0.124,0.105), woodland);
    let hills = mix(canopy, vec3<f32>(0.28,0.39,0.50), snow * (0.92 - 0.34 * forest));
    let blue_hour = mix(vec3<f32>(0.004,0.009,0.019), vec3<f32>(0.032,0.044,0.095), sky.zenith.w);
    let light = day * (1.0 - 0.53 * sky.zenith.w);
    let ground = mix(blue_hour, hills, light) * (0.94 - 0.13 * facing);
    let warmth = max(facing, 0.0) * sky.zenith.w * day;
    let air = mix(sky.horizon.rgb, sky.zenith.rgb, woodland * day * (0.58 - 0.34 * warmth));
    // Thin valley haze at the feet of the hills. The nearest silhouette
    // is still beyond the last physical grove and its distance fog.
    let fold = smoothstep(0.012, 0.071, farline - height);
    let haze = day * forest * (0.06 + 0.058 * fold);
    let distant = mix(ground, air, 0.41 + 0.21 * warmth + 0.075 * fold);
    // Pools of light track the actual hillside, including in the
    // lake reflection. Fade them into blue air below the skyline.
    let crest = vec2<f32>(q.x * 3.14 - q.y * 1.32, q.x * 1.32 + q.y * 3.14);
    let ravine = sheet_noise(crest + vec2<f32>(height * 13.0, -height * 22.0));
    let exposure = 0.68 * ravine + 0.32 * r1;
    let sunlit = day * smoothstep(0.36, 0.71, exposure);
    let slope = mix(ground * 0.92, ground * vec3<f32>(1.31,1.19,1.08), sunlit);
    let middle = mix(slope, air, 0.19 + 0.12 * warmth + haze);
    let base = slope * (0.86 + 0.18 * r2);
    let vapor = 1.0 - smoothstep(0.0, 0.025, abs(height));
    let close = mix(base, air, haze * (1.0 - 0.26 * r2) + 0.11 * day * vapor);
    // Seen across the valley, the lowest band of spruce dissolves into
    // the same blue air as the finite ground mesh. Let it dip down at
    // the gullies. A hard switch to the dry plain at height zero made
    // an unbroken green line hover above the last real trees.
    let inland = highlands * (1.0 - coast) + woodland;
    let valley = height + 0.041 * (r2 - 0.46) + 0.009 * (ravine - 0.5);
    let basin = mix(blue_hour, vec3<f32>(0.156, 0.285, 0.344), light)
        + vec3<f32>(0.11, 0.052, 0.024) * sky.zenith.w * day;
    let mist = mix(basin, air, 0.22 * snow + 0.06 * day * ravine);
    let spruce = mix(mist, close, smoothstep(-0.018, 0.046, valley));
    var hills_color = mix(distant, sky_color, smoothstep(farline - edge, farline + edge, height));
    hills_color = mix(middle, hills_color, smoothstep(midline - edge, midline + edge, height));
    if town > 0.0 {
        hills_color = city_roofs(turn, height, edge, air, hills_color);
    }
    hills_color = mix(mix(close, spruce, inland), hills_color,
        smoothstep(nearline - edge, nearline + edge, height));
    // Across open Superior the last two bands dissolve into cool air.
    hills_color = mix(hills_color, sky_color, open_lake * 0.98);
    let join = edge + 0.026 * inland;
    if height >= join { return hills_color; }
    let depth = max(-height, 0.0);
    var lower = close;
    if shore < 1.0 { lower = lowland(ray, depth, forest, snow, ground, day); }
    if shore > 0.0 {
        let lake = lake_horizon(dir, depth, facing, vec3<f32>(nearline, midline, farline),
            close, distant, day, pixel);
        lower = mix(lower, lake, shore);
    }
    lower = mix(lower, spruce, inland * (1.0 - smoothstep(0.065, 0.21, depth)));
    return mix(lower, hills_color, smoothstep(-join, join, height));
}

@fragment
fn fragment(in: SkyVertexOutput) -> @location(0) vec4<f32> {
    let ray = normalize(in.world_position.xyz - mesh_view_bindings::view.world_position.xyz);
    if sky.sun.w > 0.5 {
        let landscape = distant_shore(ray, northstar(ray));
        // Only the arena supplies palette fades. Apply them after all sky
        // light, including the moon and stars, at the source flash strength.
        let darkened = landscape * (1.0 - sky.center.x);
        return vec4<f32>(mix(darkened, vec3<f32>(1.0), sky.center.y), 1.0);
    }
    let summit = sky.parameters.w;
    // At the summit the camera looks down into the lower atmosphere. Continue
    // the gradient and cloud layers there instead of a single clear-color fill.
    let elevation = max(ray.y + summit * 0.24, 0.0);
    let gradient = pow(smoothstep(0.0, 0.85, elevation), 0.55);
    var color = mix(sky.horizon.rgb, sky.zenith.rgb, gradient);
    // Broad haze near the horizon, fading into a deep, clean zenith.
    let alignment = max(dot(ray, sky.sun.xyz), 0.0);
    let glow = pow(alignment, 24.0) * sky.parameters.z;
    color += vec3<f32>(0.42, 0.23, 0.08) * glow * (1.0 - gradient * 0.65);
    // Direction-space clouds are seamless around the dome. Slow wind changes
    // presentation only; three octaves keep the WebGL shader inexpensive.
    var clouds = 0.0;
    // Below this elevation the authored cloud mask is exactly zero. Avoid
    // three octaves (24 corner hashes) where none can contribute.
    if elevation > 0.015 {
        let p = ray * vec3<f32>(5.0, 9.0, 5.0) + vec3<f32>(sky_elapsed(), 0.0, sky_elapsed() * 0.4);
        let field = noise(p)*0.57 + noise(p*2.03)*0.29 + noise(p*4.07)*0.14;
        clouds = smoothstep(0.51, 0.72, field) * smoothstep(0.015, 0.16, elevation);
        let cloud_shading = 0.78 + 0.22 * smoothstep(0.45, 0.8, field);
        color = mix(color, sky.cloud.rgb * cloud_shading, clouds * 0.82);
    }
    if summit > 0.5 {
        let wisps = noise(ray * vec3<f32>(9.0, 28.0, 9.0)
            + vec3<f32>(sky_elapsed() * 0.5, 7.0, 0.0));
        let veil = smoothstep(0.49, 0.73, wisps)
            * (1.0 - smoothstep(-0.45, 0.12, ray.y));
        color = mix(color, sky.cloud.rgb * 0.86, veil * 0.35);
    }
    // Sparse fixed stars, with brighter stars slightly larger. Their world
    // directions stay stable under camera movement, yaw, and midnight wrap.
    // Daylight and the lower horizon have exactly zero star contribution.
    if sky.parameters.y > 0.0 && elevation > 0.01 && clouds < 1.0 {
    let star_grid = ray * 380.0;
    let star_cell = floor(star_grid);
    let seed = hash(star_cell);
    let offset = vec3<f32>(hash(star_cell+vec3<f32>(11.0)),hash(star_cell+vec3<f32>(29.0)),hash(star_cell+vec3<f32>(47.0)));
    let distance = length(fract(star_grid)-offset);
    let star = (1.0-smoothstep(0.08,0.30,distance)) * step(0.982,seed);
    color += mix(vec3<f32>(0.58,0.72,1.0),vec3<f32>(1.0,0.91,0.72),hash(star_cell+vec3<f32>(71.0)))
        * star * sky.parameters.y * smoothstep(0.01,0.18,elevation) * (1.0-clouds);
    }
    // The same direction as the scene light grounds the sun/moon in the sky.
    let disc = smoothstep(0.99970,0.99986,alignment) * (1.0-clouds);
    let moon_cut = smoothstep(0.99970,0.99986,
        dot(ray,normalize(sky.sun.xyz + vec3<f32>(0.013,0.0,0.009))));
    let visible_disc = disc * mix(1.0-moon_cut,1.0,sky.parameters.z);
    let disc_color = mix(vec3<f32>(0.65,0.76,1.0),vec3<f32>(1.0,0.90,0.65),sky.parameters.z);
    color += disc_color * visible_disc * mix(0.65,1.8,sky.parameters.z);
    return vec4<f32>(color,1.0);
}
