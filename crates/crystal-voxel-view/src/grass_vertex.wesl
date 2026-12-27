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
@if(PREPASS_PIPELINE)
import bevy_pbr::prepass::io::{Vertex, UncompressedVertex, VertexOutput, decompress_vertex};
@else
import bevy_pbr::render::forward_io::{Vertex, UncompressedVertex, VertexOutput, decompress_vertex};

@if(PREPASS_PIPELINE)
@group(0) @binding(1) var<uniform> prepass_globals: Globals;

struct GrassUniform {
    contact: vec4<f32>, // world X/Z, radius, signed spring amplitude
    height_scale: vec4<f32>,
    wind: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(111) var<uniform> grass: GrassUniform;

// Fair wheel role & packed suspension coordinates are generated from the
// actual authored GLB and native source site. The same hour-wrapped GPU
// clock drives every camera/shadow/depth pass. Sixty seconds per turn
// divides the hour exactly, so the moving wheel never jumps at rollover.
fn fair_ride(uv: vec2<f32>) -> bool {
    return uv.x >= 86499.5 && uv.x < 86503.5;
}
fn fair_rotor(uv: vec2<f32>) -> bool {
    return uv.x >= 86499.5 && uv.x < 86501.5;
}
fn fair_turn(p: vec2<f32>, seconds: f32) -> vec2<f32> {
    let a = seconds * 0.1047197551;
    let c = cos(a);
    let s = sin(a);
    return vec2<f32>(c*p.x-s*p.y,s*p.x+c*p.y);
}
fn fair_wheel_delta(code: f32, seconds: f32) -> vec2<f32> {
    // Integer packed 12-bit components, 1/16 native pixel precision.
    let bits = u32(code);
    let p = vec2<f32>(f32(bits & 4095u),f32(bits >> 12u)) * 0.0625 - vec2<f32>(128.0);
    return fair_turn(p,seconds) - p;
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

fn grass_position(world: vec4<f32>, uv: vec2<f32>, world_scale: f32, frame_delta: f32) -> vec4<f32> {
    var point = world;
@if(PREPASS_PIPELINE)
    let time = prepass_globals.time;
@else
    let time = mesh_view_bindings::globals.time;
    if fair_ride(uv) && grass.wind.w > 0.0 {
        // Rotor vertices store their own centered position. Every cabin
        // vertex instead stores the same axle displacement, so the cabins
        // remain level and their normals do not rotate with the spokes.
        point = vec4<f32>(point.xy + fair_wheel_delta(uv.y,time-frame_delta) * world_scale,point.zw);
    }
    if abs(uv.x - 86400.0) < 0.5 && uv.y > 0.0 && grass.wind.w > 0.0 {
        // Each mooring has one phase. Lift hull, spars and sail as one rigid
        // object, even across terrain batches. Both periods (4.5 and 3.2 s)
        // divide the clock's hour. The full heave stays inside the boot stripe.
        let t = time - frame_delta;
        let swell = 0.036 * sin(uv.y - t * 1.3962634);
        let ripple = 0.011 * sin(2.0 * uv.y + t * 1.9634954);
        point.y += (swell + ripple) * world_scale / grass.wind.z;
    }
    if (abs(uv.x - 86300.0) < 0.5 || abs(uv.x - 86600.0) < 0.5)
        && uv.y > 0.0 && grass.wind.w > 0.0 {
        // Trunks/roots carry zero flex. Understory amplitude is authored
        // above the plant's own root, including merged steep-bank reeds.
        let bend = native_leaf_wind(world, time-frame_delta) * uv.y * world_scale;
        point.x += bend.x;
        point.z += bend.y;
    }
    if abs(uv.x - 84000.0) < 0.5 {
        // Walking views keep the trainer's upper body clear. Retained battle
        // scenery supplies its own source-height normalization, unchanged.
        let scale = select(0.45, grass.height_scale.x, grass.height_scale.x > 0.0);
        let height = max(uv.y, 0.0);
        // UV.y is height above the blade root in mesh space. Floors and roots
        // retain their exact elevation; forward, depth and shadow passes agree.
        point.y -= height * world_scale * (1.0 - scale);
        if grass.wind.w > 0.0 && height > 0.0 {
            let wind = native_leaf_wind(world,time-frame_delta) * (height * scale * world_scale * 0.15);
            point.x += wind.x;
            point.z += wind.y;
        }
        if grass.contact.z > 0.0 {
            let delta = point.xz - grass.contact.xy;
            let distance = length(delta);
            let influence = 1.0 - smoothstep(0.0, grass.contact.z, distance);
            let direction = delta / max(distance, 0.25);
            let bend = height * scale * 0.22 * influence * grass.contact.w;
            point.x += direction.x * bend;
            point.z += direction.y * bend;
            point.y -= abs(bend) * 0.18;
        }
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
    return point;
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

@if(VERTEX_NORMALS && VERTEX_UVS_A && (!PREPASS_PIPELINE || NORMAL_PREPASS_OR_DEFERRED_PREPASS)) {
    if fair_rotor(vertex.uv) && grass.wind.w > 0.0 {
@if(PREPASS_PIPELINE)
        let ride_time = prepass_globals.time;
@else
        let ride_time = mesh_view_bindings::globals.time;
        out.world_normal = normalize(vec3<f32>(fair_turn(out.world_normal.xy,ride_time),out.world_normal.z));
    }
}
@if(VERTEX_POSITIONS)
    out.world_position = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));
@if(VERTEX_POSITIONS && VERTEX_UVS_A) {
    out.world_position = grass_position(out.world_position, vertex.uv, length(world_from_local[1].xyz), 0.0);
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

    out.previous_world_position = mesh_functions::mesh_position_local_to_world(
        prev_model,
        vec4<f32>(prev_vertex.position, 1.0)
    );
@if(VERTEX_UVS_A) {
    out.previous_world_position = grass_position(out.previous_world_position,
        prev_vertex.uv, length(prev_model[1].xyz), prepass_globals.delta_time);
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
