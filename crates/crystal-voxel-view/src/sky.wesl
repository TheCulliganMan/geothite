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
fn cloud_mass(p: vec2<f32>) -> vec3<f32> {
    let warp = vec2<f32>(sheet_noise(p*0.55+vec2<f32>(17.3,9.4)),
        sheet_noise(p*0.61+vec2<f32>(-6.8,24.1)));
    let q=p+(warp-vec2<f32>(0.5))*0.58;
    let trunk=sheet_noise(q);
    let lobes=sheet_noise(q*2.21+vec2<f32>(9.3,-12.4));
    let fringe=sheet_noise(q*5.37+vec2<f32>(-3.2,7.6));
    return vec3<f32>(trunk*0.55+lobes*0.30+fringe*0.15,lobes,fringe);
}

fn cloud_volume(p: vec2<f32>, light: vec2<f32>, overcast: f32,
    height: f32, threshold: f32, direct: f32, night: f32) -> vec4<f32> {
    let mass=cloud_mass(p);
    let density=mass.x-threshold+overcast*0.24;
    let opacity=1.0-exp(-max(0.0,density)*10.0);
    let shade_probe=cloud_mass(p+light*0.27).x;
    let scatter=smoothstep(-0.14,0.12,mass.x-shade_probe);
    let pocket=smoothstep(0.18,0.84,mass.y*0.68+mass.z*0.32);
    // The lofted rim catches directional light; the thicker underside
    // takes diffuse blue-gray illumination through the whole cloud body.
    let rim=(1.0-smoothstep(0.02,0.16,abs(density)))*scatter;
    let under=mix(sky.horizon.rgb*0.69,sky.cloud.rgb*vec3<f32>(0.39,0.48,0.60),0.64);
    let lit=sky.cloud.rgb*(0.74+0.30*scatter*direct+0.11*pocket);
    let body=mix(under,lit,clamp(height*0.27+0.34*scatter*direct+0.32*pocket,0.0,1.0));
    let silver=sky.cloud.rgb*rim*(0.22*direct+0.06);
    return vec4<f32>(body+silver,opacity*(0.89-0.20*night));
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
    // Two volumetric banks and a finer cirrus veil. Their intersections with
    // horizontal planes move at different speeds and preserve direction-space
    // continuity at the wrapped clock and all camera rotations.
    let angle=sky_elapsed()*0.58177642;
    let wind=vec2<f32>(sin(angle),cos(angle)-1.0);
    let unit=sky.sun.xz/max(length(sky.sun.xz),0.001);
    let plane=ray.xz/max(0.115,h+0.105);
    let high=plane*2.36+wind*1.44;
    let strands=high*vec2<f32>(2.2,13.8)+vec2<f32>(11.1,5.6);
    let cirrus=sheet_noise(strands);
    let cirrus_mask=smoothstep(0.54,0.89,cirrus)*smoothstep(0.10,0.41,h);
    color=mix(color,sky.cloud.rgb, cirrus_mask*(0.12-0.075*night)*(1.0-0.62*storm));
    let upper=cloud_volume(plane*1.82+wind*2.7+vec2<f32>(23.3,-6.5),
        unit,storm,0.82,0.59,direct,night);
    let near_cloud=cloud_volume(plane*1.07+wind*4.4,unit,storm,0.24,0.52,direct,night);
    let depth_fade=smoothstep(0.018,0.16,h);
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
fn treeline(dir:vec2<f32>,density:f32)->f32 {
    let turn=fract(atan2(dir.y,dir.x)/6.283185307+1.0);
    let lane=turn*270.0;
    let cell=floor(lane);
    let seed=hash(vec3<f32>(cell,17.0,9.0));
    let offset=0.29+hash(vec3<f32>(cell,8.1,12.4))*0.42;
    let crown=pow(max(0.0,1.0-abs(fract(lane)-offset)*2.24),1.65);
    let taper=smoothstep(0.14,0.8,seed);
    return crown*taper*(0.003+0.006*density);
}
fn distant_shore(ray: vec3<f32>, sky_color: vec3<f32>) -> vec3<f32> {
    let shore=sky.cloud.w;
    let relief=sky.center.w;
    let height=ray.y+sky.parameters.w;
    let edge=clamp(fwidth(height)*0.85,0.0008,0.004);
    if height>0.19{return sky_color;}
    let day=sky.parameters.z*(1.0-0.73*sky.zenith.w);
    let night=sky.parameters.y;
    let dir=ray.xz/max(length(ray.xz),0.001);
    let q=vec2<f32>(dot(dir,vec2<f32>(3.1,7.7)),dot(dir,vec2<f32>(-7.8,3.5)));
    let r0=ridge_field(q*0.69+vec2<f32>(19.3,9.2));
    let r1=ridge_field(q*1.12+vec2<f32>(5.2,-14.9));
    let r2=ridge_field(q*1.45+vec2<f32>(-8.4,7.7));
    let texture=sheet_noise(q*17.3);
    let forest=smoothstep(0.12,0.62,relief);
    let farline=0.008+relief*(0.011+0.032*r0);
    let midline=0.004+relief*(0.008+0.022*r1);
    let nearline=0.002+relief*(0.005+0.014*r2)+treeline(dir,forest);
    // Far geometry approaches the true fog palette; each nearer ridge gains
    // mineral/foliage color and a slightly directional relief shadow.
    let air=sky.horizon.rgb;
    let sun=0.52+0.48*dot(dir,sky.sun.xz/max(length(sky.sun.xz),0.001));
    let illumination=0.76+0.23*sun;
    let cold=sky.horizon.w*day;
    let field=mix(vec3<f32>(0.115,0.165,0.070),vec3<f32>(0.064,0.133,0.112),forest);
    let hills=mix(field,vec3<f32>(0.29,0.39,0.44),cold*0.58);
    let daylight=mix(vec3<f32>(0.21,0.27,0.30),hills,day);
    let pigment=daylight*illumination*(0.81+0.24*texture);
    let night_dark=vec3<f32>(0.28,0.36,0.49);
    let ground=mix(pigment,air*night_dark,night*0.95);
    let distant=mix(ground,air,0.79+0.08*shore);
    let middle=mix(ground,air,0.60+0.06*shore);
    let close=mix(ground,air,0.30+0.07*shore);
    // Analytic edge antialiasing keeps fine crowns in place during a walking
    // camera orbit rather than making the horizon crawl.
    var hills_color=mix(distant,sky_color,smoothstep(farline-edge,farline+edge,height));
    hills_color=mix(middle,hills_color,smoothstep(midline-edge,midline+edge,height));
    hills_color=mix(close,hills_color,smoothstep(nearline-edge,nearline+edge,height));
    // The lake reflects its distant shore but not the fictitious land under
    // the camera. Low, broken horizontal wave bands at the water horizon.
    let sheen=sheet_noise(dir*17.4+vec2<f32>(height*121.0,3.7));
    let water=mix(air*0.40,vec3<f32>(0.105,0.28,0.43),day);
    let reflected=mix(water,distant,0.36*smoothstep(-0.12,0.0,height))
        +vec3<f32>((sheen-0.5)*0.028*day);
    let lower=mix(close,reflected,shore);
    return mix(lower,hills_color,smoothstep(-0.008-edge,-0.003+edge,height));
}

@fragment
fn fragment(in: SkyVertexOutput) -> @location(0) vec4<f32> {
    let ray = normalize(in.world_position.xyz - mesh_view_bindings::view.world_position.xyz);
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
