// Fire that trails a blade, drawn by the graphics card: no pictures.
//
// uv.x runs along the cut, from where it starts to where it ends; uv.y across
// it, from the hero outwards or from the ground up. The mesh tag says how far
// the cut is, which one it is and which of the two shapes (see `flame.rs`).
import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_functions::get_tag,
};
@if(TONEMAP_IN_SHADER) import bevy_pbr::render::mesh_view_bindings as view_bindings;
@if(TONEMAP_IN_SHADER) import bevy_core_pipeline::tonemapping::tone_mapping;

fn chance(cell: vec2<f32>) -> f32 {
    let p = fract(cell * vec2(0.1031, 0.1130));
    let q = p + dot(p, p.yx + 33.33);
    return fract((q.x + q.y) * q.x * 7.13);
}
fn cloud(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    let low = mix(chance(cell), chance(cell + vec2(1.0, 0.0)), w.x);
    let high = mix(chance(cell + vec2(0.0, 1.0)), chance(cell + vec2(1.0, 1.0)), w.x);
    return mix(low, high, w.y);
}
/// Few flat colours with soft borders, like everything else in this world.
fn fire(heat: f32) -> vec3<f32> {
    var c = vec3(0.62, 0.02, 0.00);
    c = mix(c, vec3(1.00, 0.09, 0.00), smoothstep(0.27, 0.33, heat));
    c = mix(c, vec3(1.00, 0.30, 0.01), smoothstep(0.50, 0.56, heat));
    c = mix(c, vec3(1.00, 0.72, 0.14), smoothstep(0.76, 0.82, heat));
    return c;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let tag = get_tag(in.instance_index);
    let k = f32(tag & 0xfffu) / 4095.0;
    let seed = f32((tag >> 12u) & 0xffu);
    let wall = ((tag >> 20u) & 1u) == 1u;
    let u = in.uv.x;
    let v = in.uv.y;

    // The blade is through in a third of the time; the fire dies behind it.
    let head = 1.12 * (1.0 - pow(1.0 - min(k / 0.36, 1.0), 2.0));
    let behind = head - u;
    let front = smoothstep(0.0, 0.05, behind);
    let left = 1.0 - smoothstep(0.0, 0.55, k - 0.30 - 0.22 * u);
    let ends = smoothstep(0.0, 0.16, u) * smoothstep(0.0, 0.05, 1.0 - u);

    // Tongues run back along the cut and away from it.
    let flow = vec2(u * 15.0 + v * 2.5 + k * 6.0, v * 2.2 - k * 8.0) + vec2(seed * 3.7, seed * 1.3);
    let tongues = cloud(flow) * 0.62 + cloud(flow * 2.3 + 11.0) * 0.38;

    var shape: f32;
    if wall {
        // Hot at the foot, ragged at the top.
        shape = 0.92 - v * 1.15 + (tongues - 0.5) * 2.2 * (0.25 + v);
        shape *= smoothstep(0.0, 0.35, v);
    } else {
        // The edge of the cut is bright; from it the fire licks outwards.
        let edge = v - 0.58;
        let inside = 1.0 + edge / mix(0.16, 0.50, ends * smoothstep(0.0, 0.5, u));
        let outside = 1.0 - edge / 0.40;
        shape = select(outside, inside, edge < 0.0) + (tongues - 0.5) * 1.5;
    }
    // Right behind the blade it burns hottest.
    let glow = 0.35 * (1.0 - smoothstep(0.0, 0.22, behind)) * (1.0 - smoothstep(0.30, 0.5, k));
    let heat = clamp((shape * (0.45 + 0.55 * left) - (1.0 - left) * 0.75) * 0.80 + glow, 0.0, 1.0);
    let cover = smoothstep(0.14, 0.20, heat) * front * ends;
    if cover < 0.01 {
        discard;
    }
    // Brighter than white where it is hot, as in `burst`.
    var color = vec4(fire(heat) * (1.1 + 1.5 * heat), 1.0);
@if(TONEMAP_IN_SHADER)
    color = tone_mapping(color, view_bindings::view.color_grading);
    // Premultiplied: the hot part covers, the rest also lets the ground shine through.
    return vec4(color.rgb * cover, cover * mix(0.70, 1.0, heat));
}
