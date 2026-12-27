import bevy_pbr::render::{forward_io::VertexOutput};

struct SkyMaterial {
    center: vec4<f32>,
    zenith: vec4<f32>,
    horizon: vec4<f32>,
    cloud: vec4<f32>,
    sun: vec4<f32>,
    parameters: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> sky: SkyMaterial;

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
    let phase = sky.parameters.x * 83.775804;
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

fn northstar(ray: vec3<f32>) -> vec3<f32> {
    // Continue the low, wind-driven cloud bank down to the distant lake.
    // Keep the light, aurora and star field in their actual sky directions.
    let h = ray.y + sky.parameters.w * (1.0 - smoothstep(0.0, 0.55, ray.y));
    let horizon = sky.horizon.rgb;
    // The overhead camera sees the underside of the dome at the map edge.
    // Leave the real fog color there. No cloud samples below the horizon.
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
    color += direct * haze * ((1.0 - twilight) * day * vec3<f32>(-0.054, 0.026, 0.071)
        + twilight * mix(vec3<f32>(0.096, 0.022, 0.112), vec3<f32>(0.32, 0.112, 0.025), to_light));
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
    // Circular advection has equal position and velocity at both ends of
    // elapsed_secs_wrapped(). It also stays perfectly still at reduced motion.
    let angle = sky.parameters.x * 0.58177642;
    let wind = vec2<f32>(sin(angle), cos(angle) - 1.0) * 5.0;
    let plane = ray.xz / (0.32 + h);
    let p = plane * 2.2 + wind;
    let base = sheet_noise(p);
    let middle = sheet_noise(p * 2.17 + vec2<f32>(7.3, 12.8));
    let detail = sheet_noise(p * 4.33 + vec2<f32>(-9.0, 3.5));
    let fine = sheet_noise(p * 9.6 + vec2<f32>(12.4, -8.2));
    let plume = base * 0.51 + middle * 0.27 + detail * 0.15 + fine * 0.07;
    let strands = plane * vec2<f32>(3.61, 24.0) + wind * 0.53 + vec2<f32>(0.0, base + 1.3 * middle);
    let streak = sheet_noise(strands);
    let field = plume + 0.034 * haze + 0.124 * snow + 0.32 * storm - 0.052 * night
        + shore * (0.24 * (0.49 - h) + 0.11 * (streak - 0.5));
    let depth = smoothstep(0.47, 0.72, field);
    let bank = smoothstep(0.495, 0.601, field) * smoothstep(0.012, 0.131 + 0.024 * shore, h);
    let rim = 1.0 - smoothstep(0.01, 0.085, abs(field - 0.56));
    let cirrus = smoothstep(0.54, 0.88, streak) * smoothstep(0.12, 0.43, h);
    color = mix(color, sky.cloud.rgb, cirrus * (0.117 - 0.071 * night));

    let silver = (0.085 + 0.135 * to_light) * rim;
    let pearl = sky.cloud.rgb * (1.0 + silver);
    let shade = mix(blue * 0.76, horizon, 0.32) + sky.cloud.rgb * 0.18;
    let billow = smoothstep(0.32, 0.93, middle + detail * 0.41 + fine * 0.14 - depth * 0.36);
    let body = mix(shade, pearl, (0.17 + 0.43 * billow + 0.29 * rim) * (1.0 - 0.32 * snow));
    color = mix(color, body, bank * (0.97 - 0.36 * night + 0.23 * storm * night));
    let mist = min(1.0, 0.62 * shore + 0.29 * snow + 0.24 * storm) * smoothstep(0.012, 0.063, h)
        * (1.0 - smoothstep(0.065, 0.24, h)) * (0.57 + 0.43 * streak);
    return mix(color, mix(horizon, sky.cloud.rgb, 0.57), mist);
}

// Two low ridges on the far side of the lake. They live on the world-space
// sky dome, so turning the camera reveals the rest of the same shoreline.
// The planar slopes and windbreak silhouettes stay fixed as the clouds drift.
fn distant_shore(ray: vec3<f32>, sky_color: vec3<f32>) -> vec3<f32> {
    let shore = sky.cloud.w;
    let relief = sky.center.w;
    let height = ray.y + sky.parameters.w;
    if height > 0.30 {
        return sky_color;
    }
    let day = sky.parameters.z * (1.0 - 0.78 * sky.zenith.w);
    let dir = ray.xz / max(length(ray.xz), 0.001);
    let band = vec2<f32>(dot(dir, vec2<f32>(2.1, 4.9)), dot(dir, vec2<f32>(-6.0, 2.6)));
    let far_line = 0.014 + relief * (0.022 + 0.066 * sheet_noise(band) + 0.017 * sheet_noise(band * 2.5));
    let slope = 0.004 + relief * (0.005 + 0.039 * sheet_noise(band * 1.67 + vec2<f32>(15.7, 2.4)));
    let streak = sheet_noise(band * 7.7);
    let pine = abs(fract((dir.x + 0.37 * dir.y) * 208.0) - 0.5) * 0.016;
    let near_line = slope + 0.007 * streak + pine * (0.29 + 0.71 * hash(vec3<f32>(floor(dir * 116.0), 6.0)));
    let air = sky.horizon.rgb + vec3<f32>(0.009, 0.020, 0.037) * sky.parameters.y;
    let far_color = mix(air * 0.71, vec3<f32>(0.293, 0.456, 0.485), day);
    let near_color = mix(air * vec3<f32>(0.29, 0.38, 0.45),
        vec3<f32>(0.111, 0.254, 0.241) * (0.94 + 0.14 * streak), day);
    let sky_blue = mix(sky_color, vec3<f32>(0.212, 0.565, 0.84), day * 0.52);
    let upper = mix(sky_blue, sky_color, smoothstep(0.17, 0.30, height));
    let shoulder = 0.007 + relief * (0.007 + 0.054 * sheet_noise(band * 1.31 + vec2<f32>(8.5, 4.7)));
    let mist = mix(far_color, upper, smoothstep(far_line - 0.002, far_line + 0.002, height));
    let bluff = mix(mix(near_color, far_color, 0.49), mist, smoothstep(shoulder - 0.001, shoulder + 0.001, height));
    let frost = sky.horizon.w * day;
    let pasture = 1.0 - smoothstep(0.15, 0.58, relief);
    let land = mix(near_color, vec3<f32>(0.25, 0.32, 0.14), day * pasture);
    let leaves = mix(land, vec3<f32>(0.43, 0.55, 0.62), frost * 0.58);
    let trees = mix(leaves, far_color, 0.34 * (1.0 - smoothstep(-0.009, 0.028, height)));
    let hills = mix(trees, bluff, smoothstep(near_line - 0.001, near_line + 0.001, height));
    let lake = mix(sky.horizon.rgb * 0.53, vec3<f32>(0.197, 0.37, 0.592), day);
    let ripple = sheet_noise(dir * 29.0 + vec2<f32>(0., height * 480.0));
    let reflected = mix(lake, far_color, 0.47 * smoothstep(-0.18, 0.0, height))
        + vec3<f32>((ripple - 0.4) * 0.057 * day);
    let woods = mix(trees, sky.horizon.rgb, 0.24 * smoothstep(0.0, 0.2, -height));
    return mix(mix(woods, reflected, shore), hills, smoothstep(-0.014, -0.009, height));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let ray = normalize(in.world_position.xyz - sky.center.xyz);
    if sky.sun.w > 0.5 {
        return vec4<f32>(distant_shore(ray, northstar(ray)), 1.0);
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
        let p = ray * vec3<f32>(5.0, 9.0, 5.0) + vec3<f32>(sky.parameters.x, 0.0, sky.parameters.x * 0.4);
        let field = noise(p)*0.57 + noise(p*2.03)*0.29 + noise(p*4.07)*0.14;
        clouds = smoothstep(0.51, 0.72, field) * smoothstep(0.015, 0.16, elevation);
        let cloud_shading = 0.78 + 0.22 * smoothstep(0.45, 0.8, field);
        color = mix(color, sky.cloud.rgb * cloud_shading, clouds * 0.82);
    }
    if summit > 0.5 {
        let wisps = noise(ray * vec3<f32>(9.0, 28.0, 9.0)
            + vec3<f32>(sky.parameters.x * 0.5, 7.0, 0.0));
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
