// Preserve the standard Bevy vertex paths for animated terrain and scenery.
import bevy_pbr::render::{
    mesh_bindings::mesh,
    mesh_functions,
    skinning,
    morph::{morph_position, morph_normal, morph_tangent},
    view_transformations::position_world_to_clip,
};

// Camera/sky globals occupy binding 11 in forward views, but binding 1
// in depth/shadow prepass views. Wind must use the same clock in every pass.
@if(PREPASS_PIPELINE)
import bevy_render::globals::Globals;
@else
import bevy_pbr::render::mesh_view_bindings;
@if(PREPASS_PIPELINE && VOXEL_DISTANT)
import bevy_pbr::render::mesh_view_bindings;
@if(PREPASS_PIPELINE)
import bevy_pbr::prepass::io::{Vertex, UncompressedVertex, VertexOutput, decompress_vertex};
@else
import bevy_pbr::render::forward_io::{Vertex, UncompressedVertex, VertexOutput, decompress_vertex};

@if(PREPASS_PIPELINE)
@group(0) @binding(1) var<uniform> prepass_globals: Globals;

struct GrassTrail {
    bounds: vec4<f32>,
    segments: array<vec4<f32>, 8>,
    response: array<vec4<f32>, 8>,
}
struct GrassUniform {
    trail: GrassTrail,
    height_scale: vec4<f32>,
    wind: vec4<f32>,
    wake: vec4<f32>,
    motion: vec4<f32>,
    canopy: array<vec4<f32>, 8>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(111) var<uniform> grass: GrassUniform;

// Fair wheel role & packed suspension coordinates are generated from the
// actual authored GLB and native source site. The same hour-wrapped GPU
// clock drives every camera/shadow/depth pass. Sixty seconds per turn
// divides the hour exactly, so the moving wheel never jumps at rollover.
fn fair_ride(uv: vec2<f32>) -> bool {
    return uv.x >= 86499.5 && uv.x < 86503.5;
}
fn mill_rotor(uv: vec2<f32>) -> bool {
    return abs(uv.x - 86749.0) < 0.5 || abs(uv.x - 86756.5) < 1.0;
}
// The hall's gauge rests in the red sector until the keeper opens the
// sluice. Preserve the reading with motion disabled and in depth passes.
fn workbench_axis(uv: vec2<f32>) -> bool {
    return (grass.motion.x > 0.5 && abs(uv.x - 86759.0) < 0.5)
        || (abs(grass.motion.x) > 0.5 && abs(uv.x - 86762.0) < 0.5);
}
fn workbench_angle(uv: vec2<f32>, seconds: f32) -> f32 {
    return select(-0.785398163 * seconds, -2.069, uv.x > 86761.5);
}
fn drive_wheel_angle(seconds: f32) -> f32 {
    return 0.314159265 * seconds;
}

fn mill_angle(uv: vec2<f32>, seconds: f32) -> f32 {
    // The co-op pinion shares the twelve-second drive below. Its twenty-
    // tooth mate turns in the opposite direction, with no independent gust.
    if uv.x > 86756.5 {
        return drive_wheel_angle(seconds);
    }
    if uv.x > 86755.5 {
        // The linen sails at Moorhead take twenty seconds per turn. Two
        // gentle gusts pass in that time. Both terms loop on the hour.
        return seconds * 0.314159265 + 0.147 * sin(seconds * 0.628318531);
    }
    // Two loaded buckets pass the Grand Rapids sluice each second.
    return -0.523598776 * seconds;
}
fn mill_spray(code: f32, seconds: f32) -> vec2<f32> {
    // All vertices in one bead occupy the same 2.25px band. Recycle at
    // the water surface, accelerating downward past the wheel.
    let p = axle_lever(code);
    let band = round((13.0 - p.y) / 2.25);
    let start = band / 14.0;
    let t = fract(start + seconds * 1.25);
    let x = 21.0 * (t - start) - 10.0 * (t*t - start*start);
    let y = 31.5 * (start - t * (0.61 + 0.39*t));
    return vec2<f32>(x, y);
}
fn fair_rotor(uv: vec2<f32>) -> bool {
    return uv.x >= 86499.5 && uv.x < 86501.5;
}
fn axle_turn(p: vec2<f32>, a: f32) -> vec2<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec2<f32>(c*p.x-s*p.y,s*p.x+c*p.y);
}
fn axle_lever(code: f32) -> vec2<f32> {
    // Integer packed 12-bit components, 1/16 native pixel precision.
    let bits = u32(code);
    return vec2<f32>(f32(bits & 4095u),f32(bits >> 12u)) * 0.0625 - vec2<f32>(128.0);
}
fn axle_delta(code: f32, angle: f32) -> vec2<f32> {
    let p = axle_lever(code);
    return axle_turn(p,angle) - p;
}

// Signed distance along Rillbow's flight. The two ends meet below
// the surface, where the return stroke is hidden by the water.
fn rillbow_flight(code: f32, seconds: f32) -> f32 {
    let phase = f32(u32(-16.0 - code) >> 18u) / 23.0;
    return clamp((fract(seconds / 6.0 + phase + 0.5) - 0.5) * 9.0, -1.0, 1.0);
}

fn rillbow_pitch(flight: f32) -> f32 {
    return -0.87 * atan(3.4 * flight);
}

// Pipboom keeps weighing itself. Two opposite hops per six seconds, with
// the same take-off, contact and spring response for creature, pan and hand.
fn exchange_scale(uv: vec2<f32>, seconds: f32) -> vec2<f32> {
    let cycle = fract(seconds / 6.0) * 6.0;
    let t = fract(cycle / 3.0) * 3.0;
    let dir = select(1.0, -1.0, cycle >= 3.0);
    let flight = clamp(t / 0.48, 0.0, 1.0);
    let arc = 4.0 * flight * (1.0 - flight);
    let elapsed = max(t - 0.48, 0.0);
    let rebound = exp(-6.4 * elapsed) * sin(24.0 * elapsed);
    let unloaded = smoothstep(0.0, 0.14, t) * (1.0 - smoothstep(0.42, 0.525, t));
    let pan = 0.33 * unloaded - 0.28 * rebound;
    if uv.x > 86745.5 {
        return vec2<f32>(0.0, pan);
    }
    if uv.x > 86744.5 {
        return axle_delta(uv.y, 1.27 * unloaded - 0.95 * rebound);
    }
    let p = axle_lever(uv.y);
    let preload = smoothstep(2.72, 2.926, t) * (1.0 - smoothstep(2.926, 3.0, t));
    let lift = (0.051 * arc - 0.11 * preload - 0.119 * rebound
        + 0.016 * sin(t * 4.1887902)) * min(max(p.y, 0.0), 4.9);
    let lean = dir * (0.091 * arc - 0.046 * rebound);
    var d = axle_turn(p, lean) - p;
    d.x += 3.1 * (1.0 + dir * (2.0 * flight - 1.0));
    d.y += 3.78 * arc + lift + pan;
    if uv.x > 86744.1 {
        d.x += dir * (0.26 * arc - 0.49 * rebound) * smoothstep(6.1, 9.3, p.y);
    }
    return d;
}

// Native XZ drives share a vertex path in the color pass and the prepass.
fn running_machine(uv: vec2<f32>) -> bool {
    return (grass.motion.x > 0.5 && abs(uv.x - 86710.5) < 1.0)
        || (grass.wind.w > 0.0 && (abs(uv.x - 86747.5) < 1.0 || abs(uv.x - 86764.0) < 1.5))
        || (grass.motion.z > 0.0 && abs(uv.x - 86731.5) < 2.0);
}
fn drive_angle(uv: vec2<f32>, seconds: f32) -> f32 {
    if abs(uv.x - 86765.0) < 0.5 {
        // Three cups at the Weather Study. A light gust every four seconds
        // eases the rotor through each lap without breaking the hourly wrap.
        return seconds * 2.094395102 + 0.126 * sin(seconds * 1.570796327);
    }
    if abs(uv.x - 86764.0) < 0.5 {
        // The battery locomotive and all three cars share a twelve-second lap.
        // Increasing angle in the Blender XY plane is decreasing in world XZ.
        return seconds * -0.523598776;
    }
    if abs(uv.x - 86763.0) < 0.5 {
        // The radio workshop's balanced scanner makes one sweep in six seconds.
        return seconds * 1.047197551;
    }
    if uv.x >= 86746.5 {
        // Thirty-second scan of the open water southeast of Mille Lacs.
        // Dwell at each end before returning across the lake.
        return 0.41 * (2.0 * smoothstep(-0.86, 0.86, sin(seconds * 0.20943951)) - 1.0);
    }
    if uv.x >= 86729.5 {
        // Split Rock's 72-tooth ring meshes with two 12-tooth pinions.
        return seconds * grass.motion.z * select(1.0, -6.0, uv.x > 86732.5);
    }
    // 15 and 40 rpm, integral revolutions at the one-hour clock wrap.
    return seconds * select(1.570796327, -4.188790205, uv.x > 86710.5);
}

// The swimmer moves along its lane with a parent transform. Fold each fin
// about its own socket in local space before that turn. Integral cycles per
// hour preserve the stroke at the engine clock wrap.
fn resident_joint(uv: vec2<f32>) -> bool {
    return (grass.motion.y > 0.5 && uv.x >= 86712.0 && uv.x < 86724.0)
        || (grass.wind.w > 0.0 && (abs(uv.x - 86752.0) < 0.5 || abs(uv.x - 86755.0) < 0.5));
}

fn joint_angle(uv: vec2<f32>, seconds: f32) -> f32 {
    if uv.x > 86754.5 {
        // Long still looks interspersed with two quick turns on the roost.
        let t = seconds * 0.523598776;
        let left = smoothstep(0.19, 0.35, sin(t));
        let right = smoothstep(0.46, 0.69, -sin(t + 0.48));
        return 0.58 * left - 0.69 * right + 0.029 * sin(4.0 * t);
    }
    if uv.x > 86751.5 {
        // Two quick nods with room to watch the street between them.
        let t = seconds * 0.785398163;
        let first = max(0.0, cos(t - 1.0));
        let second = max(0.0, cos(t - 1.63));
        return 0.047 * sin(t * 3.0) + 0.159 * pow(first, 42.0) + 0.122 * pow(second, 51.0);
    }
    let rates = vec4<f32>(6.28318531, 8.37758041, 4.18879020, 7.85398163);
    let beat = rates[u32(uv.x - 86712.0) % 4u] * seconds + fract(uv.x) * 16.0;
    if uv.x < 86716.0 {
        return 0.184 * sin(beat) + 0.027 * sin(beat * 2.0 - 0.7);
    }
    return select(-0.195, 0.195, uv.x >= 86720.0) * sin(beat * 0.5 + 1.1);
}

fn joint_delta(uv: vec2<f32>, angle: f32) -> vec3<f32> {
    let bits = u32(uv.y);
    let arm = vec2<f32>(f32(bits & 4095u), f32(bits >> 12u)) / 32.0 - vec2<f32>(64.0);
    let d = axle_turn(arm, angle) - arm;
    return select(vec3<f32>(d.x, 0.0, d.y), vec3<f32>(0.0, d),
        uv.x >= 86716.0 && uv.x < 86754.5);
}

// One traveling wind field for adjacent blades, shrubs, sedges and crowns.
// All periods divide the engine's hourly wrap, and the source-space
// phase follows a retained/connected map instead of drifting with camera.
fn native_leaf_wind(world: vec4<f32>, t: f32) -> vec2<f32> {
    let map = world.xz * grass.wind.z + grass.wind.xy;
    let plume = dot(map, vec2<f32>(0.29, -0.23)) - t * 0.523598776;
    let wave = dot(map, vec2<f32>(0.48, 0.27)) - t * 1.570796327;
    let gust = 0.58 + 0.42 * sin(plume);
    let bend = (0.62 * sin(wave) + 0.21 * sin(wave*2.0+plume) + 0.17) * gust;
    let rustle = 0.30 * cos(wave+0.6) + 0.11 * sin(plume);
    return vec2<f32>(bend, rustle*gust) * grass.wind.w;
}

// One f32 step per tip weight. The unshifted crown tag belongs to
// evergreen needles, bark, fruit, flower petals and snow.
fn seasonal_leaf(u: f32) -> bool {
    return u >= 86300.0625 && u <= 86300.4296875;
}

fn leaf_code(u: f32) -> u32 {
    return u32(round((u - 86300.0) * 128.0)) - 8u;
}

// Paint the exposed, brighter leaves first. The shaded folds hold green
// for longer. Keep in sync with foliage/calendar.rs for arena scenery.
fn leaf_color(rgba: vec4<f32>, code: u32) -> vec4<f32> {
    let ink = grass.canopy[code / 6u];
    if ink.w == 0.0 {
        return rgba;
    }
    let light = clamp(dot(rgba.rgb, vec3<f32>(0.08, 0.87, 0.05)) * 1.63, 0.03, 1.0);
    let spring = ink.w < 0.0;
    let warmth = select(0.42 + 0.84 * light, 1.0, spring);
    var hue = ink.rgb * vec3<f32>(1.0, warmth, 0.8 + 0.2 * light);
    if !spring {
        let red = clamp(ink.r - ink.g, 0.0, 1.0);
        let rim = clamp((light - 0.46) / 0.54, 0.0, 1.0);
        hue += vec3<f32>(0.12, 0.37, 0.026) * red * rim * rim;
    }
    let dyed = hue * (0.078 + light * 0.922)
        + vec3<f32>(0.012, 0.003, 0.016) * (1.0 - light);
    let amount = smoothstep(0.0, 0.68, abs(ink.w) - (1.0 - light) * 0.31)
        * select(0.97, 0.50, spring);
    return vec4<f32>(mix(rgba.rgb, min(dyed, vec3<f32>(1.0)), amount), rgba.a);
}

// XY is the slope in world XZ, Z is compression under the sole. Sample
// undeformed positions so a gust can't carry the footprint across the field.
fn grass_pressure(xz: vec2<f32>, root_y: f32, height: f32) -> vec3<f32> {
    let bounds = grass.trail.bounds;
    if any(xz < bounds.xy) || any(xz > bounds.zw) {
        return vec3<f32>(0.0);
    }
    var sum = vec3<f32>(0.0);
    var total = 0.0;
    var peak = 0.0;
    for (var i = 0u; i < 8u; i++) {
        let response = grass.trail.response[i];
        if response.z == 0.0 { break; }
        let path = grass.trail.segments[i];
        let stride = (path.zw - path.xy) * response.z;
        let offset = (xz - path.xy) * response.z;
        let len2 = max(dot(stride, stride), 0.000001);
        let t = clamp(dot(offset, stride) / len2, 0.0, 1.0);
        let delta = offset - t * stride;
        let d2 = dot(delta, delta);
        let level = abs(root_y - response.w) * response.z;
        if d2 >= 1.0 || level >= 0.48 { continue; }

        // Fan out to either side, carrying the center blades forward under
        // the foot. Never pull them backward as the foot leaves the patch.
        let forward = stride * inverseSqrt(len2);
        let side = delta - forward * dot(delta, forward);
        let spread = side * inverseSqrt(0.036 + dot(side, side));
        let falloff = (1.0 - smoothstep(0.12, 1.0, sqrt(d2)))
            * (1.0 - smoothstep(0.16, 0.48, level));
        let force = falloff * mix(response.x, response.y, t);
        // A running trainer has a wider reach than a walking neighbor.
        // Scale each bend by its own footprint before blending overlaps.
        let tip = smoothstep(0.0, 1.0, height * response.z);
        let sweep = (1.40 * spread + forward * (1.08 - 0.58 * dot(spread, spread)))
            * (0.54 + 0.46 * tip);
        let press = (1.0 - smoothstep(0.01, 0.29, d2)) * max(force, 0.0);

        // Blend directions at corners without multiplying the pressure when
        // two consecutive segments touch the same blade.
        let weight = force * force;
        sum += vec3<f32>(sweep * sign(force), press) * weight;
        total += weight;
        peak = max(peak, abs(force));
    }
    return vec3<f32>(sum.xy * peak, sum.z) / max(total, 0.00001);
}

struct GrassVertex {
    point: vec4<f32>,
    tilt: vec3<f32>,
}

// Rotate from vertical to the bent stem. Applying the same rotation to the
// wind-swept blade and its normal keeps the lit fold attached as it rises.
fn tilt_blade(v: vec3<f32>, tilt: vec3<f32>) -> vec3<f32> {
    let along = dot(v.xz, tilt.xz);
    let lateral = v.xz + tilt.xz * (v.y - along / (1.0 + tilt.y));
    return vec3<f32>(lateral.x, v.y * tilt.y - along, lateral.y);
}

// Boats, rides and workshop mechanisms use separate tags from grass and
// crowns. Keep their motion out of the vegetation path in every pass.
fn moving_prop(u: f32) -> bool {
    return abs(u - 86400.0) < 0.5 || (u >= 86499.5 && u < 86503.5)
        || (u >= 86709.5 && u < 86766.5);
}

fn prop_position(world: vec4<f32>, uv: vec2<f32>, world_scale: f32, time: f32, frame_delta: f32) -> vec4<f32> {
    var point = world;
    if fair_ride(uv) && grass.wind.w > 0.0 {
        // Rotor vertices store their own centered position. Every cabin
        // vertex instead stores the same axle displacement, so the cabins
        // remain level and their normals do not rotate with the spokes.
        point = vec4<f32>(point.xy + axle_delta(uv.y,(time-frame_delta)*0.1047197551) * world_scale,point.zw);
    }
    if running_machine(uv) {
        let d = axle_delta(uv.y, drive_angle(uv, time-frame_delta)) * world_scale;
        point.x += d.x;
        point.z += d.y;
    }
    if workbench_axis(uv) {
        let delta = axle_delta(uv.y, workbench_angle(uv, time - frame_delta));
        point = vec4<f32>(point.xy + delta * (world_scale * 0.25), point.zw);
    }
    if abs(uv.x - 86761.0) < 0.5 && abs(grass.motion.x) > 0.5 {
        point.y += uv.y * world_scale;
    }
    let fittings = u32(abs(grass.motion.w));
    if abs(uv.x - 86760.0) < 0.5 && (fittings & 2u) != 0u {
        // Slip the disc inside its opaque paper sleeve after collection.
        point.z -= uv.y * world_scale;
    }
    if abs(uv.x - 86758.0) < 0.5 && (fittings & 1u) != 0u {
        // The rope ends in an opaque cuff over the center of the pail.
        // In still mode the first drop hangs from its lip.
        let second = uv.y < 0.0;
        var drop = select(0.94, 0.0, second);
        if grass.motion.w > 0.5 {
            let t = fract((time - frame_delta) * 0.25 - select(0.0, 0.198, second));
            let fall = clamp((t - 0.115) * 8.0, 0.0, 1.0);
            let distance = 0.936 * smoothstep(0.0, 0.115, t) + 10.962 * fall * fall;
            drop = select(distance, 0.0, fall >= 1.0);
        }
        point.y -= drop * abs(uv.y) * world_scale;
    }
    if grass.motion.y > 0.5 && uv.x >= 86726.0 && uv.x < 86727.0 {
        let start = fract(uv.x);
        let age = fract(start + (time - frame_delta) * 0.333333333);
        let drift = sin(age * 12.5663706 + start * 6.2831853);
        point.y += (age - start) * 9.6 * (-uv.y) * world_scale;
        point.x += drift * 0.28 * (-uv.y) * world_scale;
    }
    if abs(uv.x - 86400.0) < 0.5 && uv.y > 0.0 && grass.wind.z > 0.0 && grass.wind.w > 0.0 {
        // Each mooring has one phase. Lift hull, spars and sail as one rigid
        // object, even across terrain batches. Both periods (4.5 and 3.2 s)
        // divide the clock's hour. The full heave stays inside the boot stripe.
        let t = time - frame_delta;
        let swell = 0.036 * sin(uv.y - t * 1.3962634);
        let ripple = 0.011 * sin(2.0 * uv.y + t * 1.9634954);
        point.y += (swell + ripple) * world_scale / grass.wind.z;
    }
    if grass.wind.z > 0.0 && grass.wind.w > 0.0 {
        let pixel = world_scale / (8.0 * grass.wind.z);
        // Red River's horizontal slot takes up the lateral throw of
        // the crank. Home is top dead center. All parts stop together.
        if abs(uv.x - 86766.0) < 0.5 {
            let angle = drive_wheel_angle(time - frame_delta);
            point.y += (cos(angle) - 1.0) * uv.y * pixel;
        }
        if mill_rotor(uv) {
            let delta = axle_delta(uv.y, mill_angle(uv, time - frame_delta));
            point = vec4<f32>(point.xy + delta * pixel, point.zw);
        }
        if uv.x > 86752.5 && uv.x < 86754.5 {
            let t = time - frame_delta;
            let u = uv.y;
            let breeze = pixel * grass.wind.w * (0.77 + 0.23 * sin(1.047197551 * t));
            if uv.x < 86753.5 {
                // Floats and knots travel together between two fixed posts.
                let net = breeze * sin(3.141592654 * u);
                let wave = 6.8 * u - 2.094395102 * t;
                point.z += net * (0.32 * sin(wave) + 0.059 * cos(wave * 2.0));
                point.y += net * 0.15 * cos(wave);
            } else {
                // All quilt layers share the top dowel and the same rolling hem.
                let hem = breeze * u * u;
                let wave = 2.617993878 * t - 3.2 * u;
                point.z += hem * (0.47 * sin(wave) + 0.11 * sin(wave * 2.0 + 0.39));
                point.y += hem * (0.13 - 0.13 * cos(wave * 2.0));
            }
        }
        if abs(uv.x - 86751.0) < 0.5 {
            let delta = mill_spray(uv.y, time - frame_delta);
            point = vec4<f32>(point.xy + delta * pixel, point.zw);
        }
    }
    if abs(uv.x - 86745.0) < 1.5 && grass.wind.z > 0.0 && grass.wind.w > 0.0 {
        let pixel = world_scale / (8.0 * grass.wind.z);
        let hop = exchange_scale(uv, time - frame_delta) * pixel;
        point = vec4<f32>(point.xy + hop, point.zw);
    }
    if abs(uv.x - 86742.0) < 0.5 && grass.wind.z > 0.0 && grass.wind.w > 0.0 {
        // The pennant shares its fly coordinate with the sewn compass.
        // Keep the hoist pinned to the mast and delay the leeward tips.
        let t = time - frame_delta;
        let fly = clamp(uv.y, 0.0, 1.0);
        let unit = world_scale / grass.wind.z;
        let roll = fly * 7.55 - t * 4.188790205;
        let flutter = fly * 13.77 - t * 7.853981634;
        let wind = grass.wind.w * (0.74 + 0.26 * sin(t * 1.570796327));
        let wave = unit * fly * wind;
        point.z += wave * (0.157 * sin(roll) + 0.057 * sin(flutter));
        point.y += wave * (0.081 * cos(roll) + 0.042 * sin(flutter));
        point.x -= wave * 0.043 * cos(roll * 2.0);
    }
    if abs(uv.x - 86740.0) < 0.5 && grass.wind.z > 0.0 && grass.wind.w > 0.0 {
        // Eddies shift as a whole, with a small travelling ridge. Keep the
        // footprint inside the quarter-pixel margin measured at placement.
        let t = time - frame_delta;
        let u = world_scale / grass.wind.z;
        let pulse = uv.y + t * 1.396263402;
        point.x += u * 0.024 * sin(pulse);
        point.z += u * 0.016 * cos(uv.y - t * 1.570796327);
        let east = world.x * grass.wind.z + grass.wind.x;
        point.y += u * 0.005 * sin(pulse + east * 2.3);
    }
    return point;
}

fn grass_position(world: vec4<f32>, uv: vec2<f32>, world_scale: f32, frame_delta: f32) -> GrassVertex {
    var tilt = vec3<f32>(0.0, 1.0, 0.0);
    // Ordinary texture coordinates and static palette faces need no motion
    // uniforms. The same fast path covers depth, shadows and previous poses.
    if uv.x < 83999.5 || uv.x >= 86766.5 {
        return GrassVertex(world, tilt);
    }
@if(PREPASS_PIPELINE)
    let time = prepass_globals.time;
@else
    let time = mesh_view_bindings::globals.time;
    // The palette's common nonpositive finish tags are rigid. Positive
    // values on the same material are the authored bobbing hulls.
    if abs(uv.x - 86400.0) < 0.5 && uv.y <= 0.0 {
        return GrassVertex(world, tilt);
    }
    if moving_prop(uv.x) {
        return GrassVertex(prop_position(world, uv, world_scale, time, frame_delta), tilt);
    }
    var point = world;
    let water_plant = abs(uv.x - 86100.0) < 0.5 && uv.y < 128.0;
    if water_plant && grass.wind.z > 0.0 && grass.wind.w > 0.0 {
        let t = time - frame_delta;
        let delta = world.xz - grass.wake.xy;
        let distance = length(delta);
        let radius = max(grass.wake.z, 0.01);
        let contact = grass.wake.w * (1.0 - smoothstep(0.2, 2.7, distance / radius));
        let direction = delta / max(radius * 0.44, distance);
        if uv.y <= -16.0 {
            let unit = world_scale / grass.wind.z;
            let lever = u32(-16.0 - uv.y);
            let arm = vec2<f32>(f32(lever & 511u), f32((lever >> 9u) & 511u)) / 256.0 - vec2<f32>(1.0);
            let jump = rillbow_flight(uv.y, t);
            let delta = axle_turn(arm, rillbow_pitch(jump)) - arm;
            point.x += unit * (delta.x + 0.68 * jump);
            point.y += unit * (delta.y + 0.17 - 1.52 * jump * jump);
        } else if uv.y < -0.5 && uv.y >= -7.29 {
            // A whole pad, flower and bud share phase. Let the shallow
            // passing wake rock the near side first without submerging it.
            let unit = world_scale / grass.wind.z;
            let chop = sin(uv.y + t * 1.396263402);
            let roll = sin(uv.y * 2.0 - t * 2.094395102);
            let ring = sin(3.1 * distance / radius - t * 3.141592654);
            let swell = (0.005 * chop + 0.002 * roll) * grass.wind.w;
            let shift = vec2<f32>(0.006 * roll, 0.004 * chop)
                + direction * contact * (0.011 + 0.005 * ring);
            point.x += shift.x * unit;
            point.z += shift.y * unit;
            point.y += (swell + 0.008 * contact * (1.0 + ring)) * unit;
        } else if uv.y > 0.0 {
            let sway = native_leaf_wind(world,t) + 0.87 * contact * direction;
            point.x += sway.x * uv.y * world_scale;
            point.z += sway.y * uv.y * world_scale;
        }
    }
    if (abs(uv.x - 86300.0) < 0.5 || abs(uv.x - 86600.0) < 0.5)
        && uv.y > 0.0 && grass.wind.w > 0.0 {
        // Trunks/roots carry zero flex. Understory amplitude is authored
        // above the plant's own root, including merged steep-bank reeds.
        let bend = native_leaf_wind(world, time-frame_delta) * uv.y * world_scale;
        point.x += bend.x;
        point.z += bend.y;
        if seasonal_leaf(uv.x) && grass.wind.z > 0.0 {
            let code = leaf_code(uv.x);
            let species = code / 6u;
            let loose = f32(code % 6u) * 0.2;
            // Long willow strands sweep in arcs, flat-stalked aspen leaves
            // flick upwards. Both are carried by the limb's slower bend.
            let aspen = species == 3u;
            let willow = species == 6u;
            let rate = select(select(6.283185307, 3.141592654, willow), 12.566370614, aspen);
            let loc = world.xz * grass.wind.z + grass.wind.xy;
            let wave = dot(loc, vec2<f32>(6.44, -4.18)) + world.y * grass.wind.z * 4.9
                + (time - frame_delta) * rate;
            let amplitude = loose * grass.wind.w / grass.wind.z;
            if willow {
                // Nearby petioles share a slow pendulum. At the end of
                // the sweep the tips lift with the arc of the strand.
                let sway = sin(dot(loc, vec2<f32>(0.62, -0.41))
                    - (time - frame_delta) * 0.7853981634);
                let travel = loose * amplitude * sway;
                point.x += travel * 0.097;
                point.z += travel * 0.041;
                point.y += abs(travel) * abs(sway) * 0.011;
            }
            point.x += sin(wave) * 0.011 * amplitude;
            point.y += cos(wave) * select(0.004, 0.012, aspen) * amplitude;
        }
    }
    if abs(uv.x - 84000.0) < 0.5 {
        // Walking views keep the trainer's upper body clear. Retained battle
        // scenery supplies its own source-height normalization, unchanged.
        let scale = select(0.45, grass.height_scale.x, grass.height_scale.x > 0.0);
        let height = max(uv.y, 0.0);
        // UV.y is height above the blade root in mesh space. Floors and roots
        // retain their exact elevation; forward, depth and shadow passes agree.
        point.y -= height * world_scale * (1.0 - scale);
        let rise = height * scale * world_scale;
        // The wind flexes the tip more than the stem.
        let flex = smoothstep(0.0, 1.35, height * grass.wind.z);
        var sweep = vec2<f32>(0.0);
        if grass.wind.w > 0.0 && height > 0.0 {
            sweep = native_leaf_wind(world, time-frame_delta) * (0.036 + 0.137 * flex);
        }
        if grass.trail.response[0].z > 0.0 && rise > 0.0 {
            let full_height = height * world_scale;
            let brush = grass_pressure(world.xz, world.y - full_height, full_height);
            if any(brush != vec3<f32>(0.0)) {
                tilt = normalize(vec3<f32>(brush.x, 1.0, brush.y));
                // Let the wind return smoothly as the sole lifts. Rotation
                // preserves length even when the grass bends downwind.
                sweep *= 1.0 - 0.82 * brush.z;
                let stem = vec3<f32>(sweep.x, 1.0 - 0.5 * dot(sweep, sweep), sweep.y);
                let bent = tilt_blade(stem, tilt);
                point.x += bent.x * rise;
                point.z += bent.z * rise;
                point.y -= (1.0 - bent.y + 0.24 * brush.z) * rise;
                return GrassVertex(point, tilt);
            }
        }
        point.x += sweep.x * rise;
        point.z += sweep.y * rise;
        point.y -= 0.5 * dot(sweep, sweep) * rise;
    }
    if abs(uv.x - 86000.0) < 0.5 || abs(uv.x - 86200.0) < 0.5 {
        if grass.wind.z > 0.0 {
            // Native outdoor blossoms join the same moving breeze and
            // reduced-motion hold. Legacy non-Northstar retains its clock.
            if grass.wind.w > 0.0 {
                let bend = native_leaf_wind(world,time-frame_delta)
                    * max(uv.y,0.0) * world_scale * 0.12;
                point.x += bend.x;
                point.z += bend.y;
            }
        } else {
            let t = grass.height_scale.y;
            let phase = (world.x + grass.height_scale.z) * 0.045
                + (world.z + grass.height_scale.w) * 0.031;
            let gust = pow(max(0.0, sin(t * 0.29)), 4.0);
            let bend = max(uv.y, 0.0) * world_scale
                * (0.055 * sin(t * 1.7 + phase) + 0.035 * gust);
            point.x += bend;
            point.z += bend * 0.45;
        }
    }
    return GrassVertex(point, tilt);
}

@if(MORPH_TARGETS)
/// The instance_index parameter must match vertex_in.instance_index. This is a work around for a wgpu dx12 bug.
/// See https://github.com/gfx-rs/naga/issues/2416
fn morph_vertex(vertex_in: UncompressedVertex, instance_index: u32) -> UncompressedVertex {
    var vertex = vertex_in;
    let first_vertex = mesh[instance_index].first_vertex_index;
    let vertex_index = vertex.index - first_vertex;
    let morph_descriptor_index = mesh[instance_index].morph_descriptor_index;

    let weight_count = bevy_pbr::render::morph::layer_count(morph_descriptor_index);
    for (var i: u32 = 0u; i < weight_count; i ++) {
        let weight = bevy_pbr::render::morph::weight_at(i, morph_descriptor_index);
        if weight == 0.0 {
            continue;
        }
        vertex.position += weight * morph_position(vertex_index, i, morph_descriptor_index);
        @if(VERTEX_NORMALS)
        vertex.normal += weight * morph_normal(vertex_index, i, morph_descriptor_index);
        @if(VERTEX_TANGENTS)
        vertex.tangent += vec4(weight * morph_tangent(vertex_index, i, morph_descriptor_index), 0.0);
    }
    return vertex;
}

@if(MORPH_TARGETS)
/// Returns the morphed position of the given vertex from the previous frame.
///
/// This function is used for motion vector calculation, and, as such, it doesn't
/// bother morphing the normals and tangents.
///
/// The instance_index parameter must match vertex_in.instance_index. This is a work around for a wgpu dx12 bug.
/// See https://github.com/gfx-rs/naga/issues/2416
fn morph_prev_vertex(vertex_in: UncompressedVertex, instance_index: u32) -> UncompressedVertex {
    var vertex = vertex_in;
    let first_vertex = mesh[instance_index].first_vertex_index;
    let vertex_index = vertex.index - first_vertex;
    let morph_descriptor_index  = mesh[instance_index].morph_descriptor_index;
    let weight_count = bevy_pbr::render::morph::layer_count(morph_descriptor_index);
    for (var i: u32 = 0u; i < weight_count; i ++) {
        let weight = bevy_pbr::render::morph::prev_weight_at(i, morph_descriptor_index);
        if weight == 0.0 {
            continue;
        }
        vertex.position += weight * morph_position(vertex_index, i, morph_descriptor_index);
        // Don't bother morphing normals and tangents; we don't need them for
        // motion vector calculation.
    }
    return vertex;
}

@vertex
fn vertex(vertex_no_morph: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let uncompressed_vertex_no_morph = decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);
@if(MORPH_TARGETS)
    var vertex = morph_vertex(uncompressed_vertex_no_morph, vertex_no_morph.instance_index);
@else
    var vertex = uncompressed_vertex_no_morph;

@if(VERTEX_POSITIONS && VERTEX_UVS_A && !VOXEL_MODEL) {
    if vertex.uv.x >= 86712.0 && vertex.uv.x < 86755.5 && resident_joint(vertex.uv) {
@if(PREPASS_PIPELINE)
        let seconds = prepass_globals.time;
@else
        let seconds = mesh_view_bindings::globals.time;
        let angle = joint_angle(vertex.uv, seconds);
        vertex.position += joint_delta(vertex.uv, angle);
@if(VERTEX_NORMALS) {
        let n = vertex.normal;
        let tail = axle_turn(n.xz, angle);
        vertex.normal = select(vec3<f32>(tail.x, n.y, tail.y),
            vec3<f32>(n.x, axle_turn(n.yz, angle)), vertex.uv.x >= 86716.0 && vertex.uv.x < 86754.5);
}
    }
}
    let mesh_world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);

@if(SKINNED)
    // Use vertex_no_morph.instance_index instead of vertex.instance_index to work around a wgpu dx12 bug.
    // See https://github.com/gfx-rs/naga/issues/2416 .
    var world_from_local = skinning::skin_model(
        vertex.joint_indices,
        vertex.joint_weights,
        vertex_no_morph.instance_index
    );
@else
    var world_from_local = mesh_world_from_local;

@if(VERTEX_NORMALS && SKINNED && (!PREPASS_PIPELINE || NORMAL_PREPASS_OR_DEFERRED_PREPASS))
    out.world_normal = skinning::skin_normals(world_from_local, vertex.normal);
@if(VERTEX_NORMALS && !SKINNED && (!PREPASS_PIPELINE || NORMAL_PREPASS_OR_DEFERRED_PREPASS))
    out.world_normal = mesh_functions::mesh_normal_local_to_world(
        vertex.normal,
        // Use vertex_no_morph.instance_index instead of vertex.instance_index to work around a wgpu dx12 bug.
        // See https://github.com/gfx-rs/naga/issues/2416
        vertex_no_morph.instance_index
    );

@if(VERTEX_NORMALS && VERTEX_UVS_A && !VOXEL_MODEL && (!PREPASS_PIPELINE || NORMAL_PREPASS_OR_DEFERRED_PREPASS)) {
    if abs(vertex.uv.x - 86100.0) < 0.5 && vertex.uv.y <= -16.0 && grass.wind.z > 0.0 && grass.wind.w > 0.0 {
@if(PREPASS_PIPELINE)
        let seconds = prepass_globals.time;
@else
        let seconds = mesh_view_bindings::globals.time;
        let pitch = rillbow_pitch(rillbow_flight(vertex.uv.y, seconds));
        out.world_normal = vec3<f32>(axle_turn(out.world_normal.xy, pitch), out.world_normal.z);
    }
    if vertex.uv.x >= 86499.5 && vertex.uv.x < 86766.5 {
    let instrument = workbench_axis(vertex.uv);
    if instrument || ((fair_rotor(vertex.uv) || mill_rotor(vertex.uv)) && grass.wind.w > 0.0) {
@if(PREPASS_PIPELINE)
        let ride_time = prepass_globals.time;
@else
        let ride_time = mesh_view_bindings::globals.time;
        let outdoor = select(ride_time * 0.1047197551, mill_angle(vertex.uv, ride_time), mill_rotor(vertex.uv));
        let angle = select(outdoor, workbench_angle(vertex.uv, ride_time), instrument);
        out.world_normal = normalize(vec3<f32>(axle_turn(out.world_normal.xy, angle), out.world_normal.z));
    }
    if running_machine(vertex.uv) {
@if(PREPASS_PIPELINE)
        let motor_time = prepass_globals.time;
@else
        let motor_time = mesh_view_bindings::globals.time;
        let xz = axle_turn(out.world_normal.xz, drive_angle(vertex.uv, motor_time));
        out.world_normal = normalize(vec3<f32>(xz.x, out.world_normal.y, xz.y));
    }
    }
}
@if(VERTEX_POSITIONS)
    out.world_position = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));
@if(VERTEX_POSITIONS && VERTEX_UVS_A && !VOXEL_MODEL) {
    let posed = grass_position(out.world_position, vertex.uv, length(world_from_local[1].xyz), 0.0);
    out.world_position = posed.point;
@if(VERTEX_NORMALS && (!PREPASS_PIPELINE || NORMAL_PREPASS_OR_DEFERRED_PREPASS)) {
    if posed.tilt.y < 1.0 {
        out.world_normal = tilt_blade(out.world_normal, posed.tilt);
    }
}
}
@if(VERTEX_POSITIONS)
    out.position = position_world_to_clip(out.world_position.xyz);
@if(PREPASS_PIPELINE && UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
}

@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;

@if(VERTEX_TANGENTS && (!PREPASS_PIPELINE || NORMAL_PREPASS_OR_DEFERRED_PREPASS))
    out.world_tangent = mesh_functions::mesh_tangent_local_to_world(
        world_from_local,
        vertex.tangent,
        // Use vertex_no_morph.instance_index instead of vertex.instance_index to work around a wgpu dx12 bug.
        // See https://github.com/gfx-rs/naga/issues/2416
        vertex_no_morph.instance_index
    );

@if(VERTEX_COLORS)
    out.color = vertex.color;
@if(VOXEL_DISTANT) {
    let pivot = vertex.position - vec3<f32>(vertex.uv, 0.0);
    let center = (world_from_local * vec4<f32>(pivot, 1.0)).xyz;
    let x = world_from_local[0].xyz;
    let y = world_from_local[1].xyz;
    let z = world_from_local[2].xyz;
    let eye = select(mesh_view_bindings::view.world_position - center,
        mesh_view_bindings::view.world_from_view[2].xyz, mesh_view_bindings::view.clip_from_view[3].w > 0.5);
    let ray = normalize(vec3<f32>(dot(x,eye)/dot(x,x),dot(y,eye)/dot(y,y),dot(z,eye)/dot(z,z)));
    let front = normalize(vec3<f32>(ray.x, max(ray.y,0.001), ray.z));
    let right = normalize(select(vec3<f32>(front.z,0.0,-front.x),
        vec3<f32>(1.0,0.0,0.0), front.y > 0.999999));
    let local = pivot + right*vertex.uv.x + cross(front,right)*vertex.uv.y;
    out.world_position = world_from_local * vec4<f32>(local,1.0);
    out.position = position_world_to_clip(out.world_position.xyz);
@if(PREPASS_PIPELINE) {
    // Shadow views choose the light-facing capture independently of the eye.
    let p = front.xz / dot(abs(front),vec3<f32>(1.0));
    let frame = round(vec2<f32>(p.x+p.y,p.x-p.y)*4.0+4.0);
    out.uv = (frame + sign(vertex.uv)*0.5+0.5)/vec2<f32>(9.0,18.0);
}
@else {
    out.uv = sign(vertex.uv);
    out.world_normal = front;
    out.color = vec4<f32>(normalize(x).xz, length((world_from_local * vec4<f32>(front,0.0)).xyz)*abs(vertex.uv.x),1.0);
}
}
@if(VERTEX_COLORS && VERTEX_UVS_A && !PREPASS_PIPELINE && !VOXEL_MODEL) {
    if seasonal_leaf(vertex.uv.x) {
        out.color = leaf_color(vertex.color, leaf_code(vertex.uv.x));
    }
}

@if(PREPASS_PIPELINE && MOTION_VECTOR_PREPASS) {

    // Take morph targets into account.
@if(MORPH_TARGETS && HAS_PREVIOUS_MORPH)
    let prev_vertex = morph_prev_vertex(uncompressed_vertex_no_morph, vertex_no_morph.instance_index);
@elif(MORPH_TARGETS)
    let prev_vertex = uncompressed_vertex_no_morph;
@else   // MORPH_TARGETS
    let prev_vertex = uncompressed_vertex_no_morph;

    // Take skinning into account.
@if(SKINNED && HAS_PREVIOUS_SKIN)
    let prev_model = skinning::skin_prev_model(
        prev_vertex.joint_indices,
        prev_vertex.joint_weights,
        vertex_no_morph.instance_index
    );
@elif(SKINNED)
    // Use vertex_no_morph.instance_index instead of prev_vertex.instance_index to work around a wgpu dx12 bug.
    // See https://github.com/gfx-rs/naga/issues/2416
    let prev_model = mesh_functions::get_previous_world_from_local(vertex_no_morph.instance_index);
@else   // SKINNED
    // Use vertex_no_morph.instance_index instead of prev_vertex.instance_index to work around a wgpu dx12 bug.
    // See https://github.com/gfx-rs/naga/issues/2416
    let prev_model = mesh_functions::get_previous_world_from_local(vertex_no_morph.instance_index);

    var previous_local = prev_vertex.position;
@if(VERTEX_UVS_A && !VOXEL_MODEL) {
    if resident_joint(prev_vertex.uv) {
        let old_time = prepass_globals.time - prepass_globals.delta_time;
        previous_local += joint_delta(prev_vertex.uv, joint_angle(prev_vertex.uv, old_time));
    }
}
    out.previous_world_position = mesh_functions::mesh_position_local_to_world(
        prev_model,
        vec4<f32>(previous_local, 1.0)
    );
@if(VERTEX_UVS_A && !VOXEL_MODEL) {
    out.previous_world_position = grass_position(out.previous_world_position,
        prev_vertex.uv, length(prev_model[1].xyz), prepass_globals.delta_time).point;
}
}

@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    // Use vertex_no_morph.instance_index instead of vertex.instance_index to work around a wgpu dx12 bug.
    // See https://github.com/gfx-rs/naga/issues/2416
    out.instance_index = vertex_no_morph.instance_index;

@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(
        vertex_no_morph.instance_index, mesh_world_from_local[3]);

    return out;
}
