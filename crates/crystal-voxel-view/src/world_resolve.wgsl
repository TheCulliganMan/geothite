// Separable Catmull-Rom reconstruction. Combine the central pair of weights
// into a hardware linear sample and omit the four tiny corner terms. Normalize
// the remaining weights to keep flat fields flat. Clamp-to-edge at the horizon.
@group(0) @binding(0) var field: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;

@fragment
fn fragment(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(field));
    let p = uv * size - 0.5;
    let f = fract(p);
    let base = floor(p) + 0.5;
    let g = 1.0 - f;
    let left = -0.5 * f * g * g;
    let right = -0.5 * g * f * f;
    let middle = 1.0 - left - right;
    let center = (base + (f - 2.0 * right + left) / middle) / size;
    let lo = (base - 1.0) / size;
    let hi = (base + 2.0) / size;
    let a = textureSampleLevel(field, linear_sampler, center, 0.0);
    let b = textureSampleLevel(field, linear_sampler, vec2<f32>(lo.x, center.y), 0.0);
    let c = textureSampleLevel(field, linear_sampler, vec2<f32>(hi.x, center.y), 0.0);
    let d = textureSampleLevel(field, linear_sampler, vec2<f32>(center.x, lo.y), 0.0);
    let e = textureSampleLevel(field, linear_sampler, vec2<f32>(center.x, hi.y), 0.0);
    let weights = vec4<f32>(left.x, right.x, left.y, right.y) * middle.yyxx;
    let total = middle.x * middle.y + dot(weights, vec4<f32>(1.0));
    let detail = (b - a) * weights.x + (c - a) * weights.y
        + (d - a) * weights.z + (e - a) * weights.w;
    // Bound ringing near very bright windows and thin dark silhouettes.
    return vec4<f32>(a.rgb + clamp(detail.rgb / total, vec3<f32>(-0.045), vec3<f32>(0.045)), a.a);
}
