// Use the full bounds for sampling and a scissor for clipping. Scrolling a
// partially visible device must not stretch the remaining part of its image.
@group(0) @binding(0) var pixels: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;
@group(0) @binding(2) var<uniform> bounds: vec4<f32>;

@vertex
fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let corner = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fragment(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = (pos.xy - bounds.xy) / bounds.zw;
    let color = textureSample(pixels, linear_sampler, uv);
    return vec4<f32>(color.rgb * color.a, 1.0);
}
