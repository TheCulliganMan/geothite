import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var scene_sampler: sampler;
struct TiltShift {
    band: vec4<f32>, lens: vec4<f32>, entry: vec4<f32>, entry_rows: array<vec4<f32>, 36>,
    black_cells: array<vec4<u32>, 3>, trainer_cells: array<vec4<u32>, 3>,
    trainer_pixels: vec4<u32>, trainer_palette: array<vec4<f32>, 4>,
}
@group(0) @binding(2) var<uniform> settings: TiltShift;
@if(WORLD_DEPTH)
@group(0) @binding(3) var world_depth: texture_depth_2d;

@if(WORLD_DEPTH)
fn contour(pixel: vec2<i32>, last: vec2<i32>, z: f32) -> f32 {
    // Inverse depth is affine on a plane. Opposite differences cancel on
    // oblique paths and roofs. Positive curvature inks the *near* side only.
    let left = textureLoad(world_depth, max(pixel - vec2<i32>(1, 0), vec2<i32>(0)), 0);
    let right = textureLoad(world_depth, min(pixel + vec2<i32>(1, 0), last), 0);
    let up = textureLoad(world_depth, max(pixel - vec2<i32>(0, 1), vec2<i32>(0)), 0);
    let down = textureLoad(world_depth, min(pixel + vec2<i32>(0, 1), last), 0);
    let gap = vec4<f32>(1.0) - vec4<f32>(left, right, up, down) / max(z, 0.000001);
    let turn = max(gap.x + gap.y, gap.z + gap.w);
    // Fine sprays, railings and little strands of hair have two exposed
    // sides in one pixel. Don't let ink consume the whole shape.
    let fine = max(min(gap.x, gap.y), min(gap.z, gap.w));
    let stroke = smoothstep(0.012, 0.060, turn) * (1.0 - 0.78 * smoothstep(0.01, 0.08, fine));
    let scale = smoothstep(0.28, 0.96, z * settings.lens.x);
    return stroke * mix(0.18, 0.68, scale) * settings.lens.w;
}

fn aperture(progress: f32, limit: f32) -> f32 {
    let t = clamp(progress, 0.0, 1.0);
    return limit * t * t * (2.0 - t);
}

fn disc_coverage(radius: f32, d2: f32) -> f32 {
    let inner = max(0.0, radius - 0.55);
    let outer = radius + 0.55;
    return 1.0 - smoothstep(inner * inner, outer * outer, d2);
}

fn focus(uv: vec2<f32>) -> vec4<f32> {
    let center = textureSampleLevel(scene, scene_sampler, uv, 0.0);
    let band = settings.band;
    let lens = settings.lens;
    if band.w == 0.0 && lens.w == 0.0 { return center; }
    let size = vec2<i32>(textureDimensions(scene));
    let last = size - vec2<i32>(1);
    let pixel = clamp(vec2<i32>(uv * vec2<f32>(size)), vec2<i32>(0), last);
    var offset = uv.y - band.x;
    var z = 0.0;
@if(WORLD_DEPTH) {
    z = textureLoad(world_depth, pixel, 0);
    // Reverse Z reaches zero at infinity. Keep that limit for the sky so
    // defocused treetops can cross the skyline instead of ending in a cutout.
    offset = offset * lens.y + (z * lens.x - 1.0) * lens.z;
}
    let reach = select(band.y, band.z, offset > 0.0);
    let edge = select(band.x, 1.0 - band.x, offset > 0.0);
    let rate = 1.0 / max(0.16, edge - reach);
    let progress = (abs(offset) - reach) * rate;
    // Zero slope as focus gives way to a small, round aperture. Keep a
    // longer transition in front of the trainer for nearby interactables.
    let limit = band.w * select(1.0, 0.88, offset > 0.0);
    let radius = aperture(progress, limit);
    var color = center.rgb;
@if(WORLD_DEPTH) {
    if z > 0.0 && lens.w > 0.0 && radius < 1.75 {
        let weight = contour(pixel, last, z) * (1.0 - smoothstep(0.35, 1.75, radius));
        // Studio pigment is dark plum. Darken existing paint only, keeping
        // eye ink black and bright, self-lit details free of a dark fringe.
        let ink = min(color, vec3<f32>(0.022, 0.011, 0.036) + color * 0.085);
        let light = max(color.r, max(color.g, color.b));
        color = mix(color, ink, weight * (1.0 - smoothstep(0.93, 1.45, light)));
    }
}
    if radius <= 0.45 { return vec4<f32>(color, center.a); }

    // Integrate a soft-edged disc on the pixel lattice. Every sample has
    // its own depth and color, so even a subpixel tap cannot bilinearly
    // mix an in-focus roof into the distant woods. No jitter or history.
    let outer = radius + 0.55;
    let extent = min(6, i32(floor(outer)));
    let side = select(-rate, rate, offset > 0.0);
    let slope = vec2<f32>(lens.y / f32(size.y), lens.x * lens.z) * side;
    var sum = color;
    var total = 1.0;
    for (var y = -extent; y <= extent; y += 1) {
        for (var x = -extent; x <= extent; x += 1) {
            let d2 = f32(x * x + y * y);
            if d2 == 0.0 || d2 >= outer * outer { continue; }
            let tap = clamp(pixel + vec2<i32>(x, y), vec2<i32>(0), last);
            var weight = disc_coverage(radius, d2);
@if(WORLD_DEPTH) {
            let other = textureLoad(world_depth, tap, 0);
            let nearest = max(z, other);
            let separation = abs(other - z) / max(0.000001, nearest);
            if separation > 0.035 {
                // Two out-of-focus branches should blur across their shared
                // edge. Admit only the overlap of their discs on this side
                // of the focal plane. A sharp neighbor has no such overlap.
                let delta = vec2<f32>(f32(tap.y - pixel.y), other - z);
                let neighbor = aperture(progress + dot(delta, slope), limit);
                let shared_radius = min(radius, neighbor);
                // Relative separation becomes extreme at the horizon even
                // when both samples lie several focal distances away. In
                // that case use the nearer depth relative to the player.
                let horizon = 1.0 - smoothstep(0.22, 0.53, nearest * lens.x);
                let related = 1.0 - smoothstep(0.44, 0.70, separation);
                let overlap = smoothstep(0.62, 1.65, shared_radius) * max(related, horizon);
                let layer = 1.0 - smoothstep(0.035, 0.16, separation);
                weight = max(weight * layer, overlap * disc_coverage(shared_radius, d2));
                if weight == 0.0 { continue; }
            }
}
            sum += textureLoad(scene, tap, 0).rgb * weight;
            total += weight;
        }
    }
    return vec4<f32>(sum / total, center.a);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    if settings.entry.z == 0.0 { return focus(in.uv); }
    var shifted = in;
    let row = min(u32(in.uv.y * 144.0), 143u);
    shifted.uv.x = fract(in.uv.x - settings.entry_rows[row / 4u][row % 4u] / 160.0);
    let cell_xy = min(vec2<u32>(shifted.uv * vec2<f32>(20.0, 18.0) + vec2<f32>(0.00001)), vec2<u32>(19u, 17u));
    let cell = cell_xy.y * 20u + cell_xy.x;
    let word = cell / 32u;
    let bit = 1u << (cell % 32u);
    if (settings.black_cells[word / 4u][word % 4u] & bit) != 0u {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    // Trainer artwork keeps native square pixels, centered in the full view.
    let size = vec2<f32>(textureDimensions(scene));
    // Snap arithmetic noise at exact native-pixel boundaries consistently.
    let trainer_pixel = (shifted.uv - vec2<f32>(0.5)) * vec2<f32>(size.x / size.y * 144.0, 144.0)
        + vec2<f32>(80.0001, 72.0001);
    let trainer_xy = min(vec2<u32>(max(trainer_pixel, vec2<f32>(0.0)) / 8.0), vec2<u32>(19u, 17u));
    let trainer_cell = trainer_xy.y * 20u + trainer_xy.x;
    let trainer_word = trainer_cell / 32u;
    if all(trainer_pixel >= vec2<f32>(0.0)) && all(trainer_pixel < vec2<f32>(160.0, 144.0))
        && (settings.trainer_cells[trainer_word / 4u][trainer_word % 4u] & (1u << (trainer_cell % 32u))) != 0u {
        let pixel_xy = min(vec2<u32>(trainer_pixel), vec2<u32>(159u, 143u)) % vec2<u32>(8u);
        let pixel = pixel_xy.y * 8u + pixel_xy.x;
        let index = (settings.trainer_pixels[pixel / 16u] >> ((pixel % 16u) * 2u)) & 3u;
        return settings.trainer_palette[index];
    }
    let color = focus(shifted.uv);
    return vec4<f32>(mix(color.rgb * (1.0 - settings.entry.x), vec3<f32>(1.0), settings.entry.y), color.a);
}
