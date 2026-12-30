// What trails an enchanted blade, drawn by the graphics card: no pictures.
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
fn colour(element: u32, heat: f32) -> vec3<f32> {
    var c = array(vec3(0.62, 0.02, 0.00), vec3(1.00, 0.09, 0.00), vec3(1.00, 0.30, 0.01), vec3(1.00, 0.72, 0.14));
    switch element {
        case 1u: { c = array(vec3(0.01, 0.12, 0.02), vec3(0.03, 0.28, 0.03), vec3(0.12, 0.52, 0.04), vec3(0.55, 0.90, 0.14)); }
        case 2u: { c = array(vec3(0.00, 0.08, 0.50), vec3(0.01, 0.22, 0.85), vec3(0.06, 0.50, 1.00), vec3(0.80, 0.95, 1.00)); }
        case 3u: { c = array(vec3(0.13, 0.05, 0.02), vec3(0.32, 0.13, 0.04), vec3(0.58, 0.28, 0.08), vec3(1.00, 0.62, 0.16)); }
        case 4u: { c = array(vec3(1.00, 0.42, 0.02), vec3(1.00, 0.62, 0.08), vec3(1.00, 0.82, 0.30), vec3(1.00, 0.97, 0.80)); }
        // The other way round: a bright rim around the black.
        case 5u: { c = array(vec3(0.75, 0.22, 1.00), vec3(0.30, 0.04, 0.62), vec3(0.08, 0.01, 0.22), vec3(0.015, 0.0, 0.05)); }
        case 6u: { c = array(vec3(0.02, 0.36, 0.30), vec3(0.04, 0.58, 0.46), vec3(0.25, 0.85, 0.72), vec3(0.85, 1.00, 0.95)); }
        default: {}
    }
    let warm = mix(c[0], c[1], smoothstep(0.27, 0.33, heat));
    let hot = mix(warm, c[2], smoothstep(0.50, 0.56, heat));
    return mix(hot, c[3], smoothstep(0.76, 0.82, heat));
}
/// A sickle: 1 on the line of the blade, 0 at its borders.
fn sickle(u: f32, v: f32, inner: f32, outer: f32) -> f32 {
    let edge = v - 0.58;
    let wide = smoothstep(0.0, 0.16, u) * smoothstep(0.0, 0.05, 1.0 - u) * smoothstep(0.0, 0.5, u);
    return select(1.0 - edge / outer, 1.0 + edge / mix(0.16, inner, wide), edge < 0.0);
}

/// Tongues run back along the cut and away from it. Shadow smokes like that too.
fn burning(u: f32, v: f32, k: f32, seed: f32, wall: bool, fine: f32) -> f32 {
    let flow = vec2(u * 15.0 * fine + v * 2.5 + k * 6.0, v * 2.2 - k * 8.0) + vec2(seed * 3.7, seed * 1.3);
    let tongues = cloud(flow) * 0.62 + cloud(flow * 2.3 + 11.0) * 0.38;
    if wall {
        // Hot at the foot, ragged at the top.
        return (0.92 - v * 1.15 + (tongues - 0.5) * 2.2 * (0.25 + v)) * smoothstep(0.0, 0.35, v);
    }
    // The edge of the cut is bright; from it the fire licks outwards.
    return sickle(u, v, 0.50, 0.40) + (tongues - 0.5) * 1.5;
}
/// Leaves in rows, over a thin green edge.
fn leaves(u: f32, v: f32, seed: f32, wall: bool) -> f32 {
    var best = select(sickle(u, v, 0.22, 0.10) * 0.55, 0.0, wall);
    for (var row = 0; row < 2; row++) {
        let r = f32(row);
        let p = vec2(u * 12.0 + r * 0.5, v * select(2.6, 1.7, wall) + r * 0.45);
        let cell = floor(p);
        let luck = chance(cell + vec2(seed, r * 17.0 + 3.0));
        let a = 0.9 + (luck - 0.5) * 1.6;
        let q = p - cell - 0.5;
        let l = vec2(q.x * cos(a) + q.y * sin(a), q.y * cos(a) - q.x * sin(a));
        let half_width = 0.24 * (1.0 - 4.4 * l.x * l.x);
        let body = 1.0 - abs(l.y) / max(half_width, 0.001);
        if half_width > 0.0 && body > 0.0 && luck > 0.18 {
            // A dark rim, a light rib.
            let rib = step(abs(l.y), 0.025) * 0.4;
            best = max(best, 0.22 + min(body, 0.45) * 0.9 + rib + 0.16 * luck);
        }
    }
    let near = select(smoothstep(0.12, 0.35, v), 1.0 - smoothstep(0.55, 0.95, v), wall);
    return best * near;
}
/// A wave: stripes that run with the cut, foam where it breaks.
fn wave(u: f32, v: f32, k: f32, seed: f32, wall: bool) -> f32 {
    let swell = 0.05 * sin(u * 21.0 - k * 16.0 + seed) + 0.09 * (cloud(vec2(u * 13.0 - k * 9.0, seed)) - 0.5);
    let crest = select(0.86, 0.72 * smoothstep(0.0, 0.35, u), wall) + swell;
    if v > crest {
        return 0.0;
    }
    let stripes = cloud(vec2(u * 5.0 - k * 6.0 + seed, v * 13.0 + 2.0 * sin(u * 6.0)));
    let foam = 1.0 - smoothstep(0.05, 0.13 + 0.07 * stripes, crest - v);
    let foot = select(smoothstep(0.10 + 0.22 * (1.0 - u), 0.50, v), smoothstep(0.0, 0.25, v), wall);
    return max((0.30 + 0.42 * stripes) * foot, foam);
}
/// Plates of rock with glowing cracks, and jagged teeth.
fn rock(u: f32, v: f32, seed: f32, wall: bool) -> f32 {
    let p = vec2(u * select(13.0, 10.0, wall), v * 3.2) + seed;
    let tooth = floor(p.x);
    let side = abs(fract(p.x) - 0.5) * 2.0;
    let luck = chance(vec2(tooth, seed));
    let top = select(0.66 + 0.34 * luck, 0.45 + 0.55 * luck, wall) * (1.0 - side * select(0.32, 0.85, wall));
    let low = select(0.24 + 0.16 * luck, 0.0, wall);
    if v > top || v < low {
        return 0.0;
    }
    let row = floor(p.y + luck * 3.0 + side * 0.4);
    let crack = min(1.0 - side, abs(fract(p.y + luck * 3.0 + side * 0.4) - 0.5) * 2.0);
    let plate = 0.25 + 0.34 * chance(vec2(tooth, row)) + select(0.0, 0.13, fract(p.x) > 0.5);
    return select(plate, 0.95, crack < 0.13 && !wall);
}
/// A clean bright edge, rays shoot out of it.
fn rays(u: f32, v: f32, k: f32, seed: f32, wall: bool) -> f32 {
    let p = u * 34.0 + seed;
    let luck = chance(vec2(floor(p), seed));
    let side = abs(fract(p) - 0.5) * 2.0;
    let long = luck * (0.4 + 0.6 * smoothstep(0.0, 0.3, k));
    if wall {
        return (1.0 - v / max(long, 0.05)) * (1.0 - side) * 1.3 * smoothstep(0.0, 0.2, v);
    }
    let ray = (1.0 - (v - 0.58) / (0.10 + 0.32 * long)) * (1.0 - side) * step(0.58, v);
    let glow = max(sickle(u, v, 0.42, 0.10), 0.0);
    return max(glow * glow * 1.05, ray);
}
/// Thin streaks, more air than anything else.
fn gust(u: f32, v: f32, k: f32, seed: f32, wall: bool) -> f32 {
    let bend = v + 0.05 * sin(u * 7.0 + seed);
    let line = cloud(vec2(u * 2.6 - k * 7.0 + seed, bend * 24.0));
    let fine = cloud(vec2(u * 4.0 - k * 10.0, bend * 47.0 + seed));
    let streak = smoothstep(0.52, 0.95, line * 0.72 + fine * 0.45);
    if wall {
        return streak * (1.0 - v) * 1.3 * smoothstep(0.0, 0.2, v);
    }
    let blade = 1.0 - smoothstep(0.0, 0.05, abs(v - 0.72));
    return max(streak * smoothstep(0.15, 0.5, v) * smoothstep(1.0, 0.85, v), blade * 0.9);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let tag = get_tag(in.instance_index);
    let k = f32(tag & 0xfffu) / 4095.0;
    let seed = f32((tag >> 12u) & 0xffu);
    let wall = ((tag >> 20u) & 1u) == 1u;
    let element = (tag >> 21u) & 7u;
    let u = in.uv.x;
    let v = in.uv.y;

    // The blade is through in a third of the time; the rest dies behind it.
    let head = 1.12 * (1.0 - pow(1.0 - min(k / 0.36, 1.0), 2.0));
    let behind = head - u;
    let front = smoothstep(0.0, 0.05, behind);
    let left = 1.0 - smoothstep(0.0, 0.55, k - 0.30 - 0.22 * u);
    let ends = smoothstep(0.0, 0.16, u) * smoothstep(0.0, 0.05, 1.0 - u);

    var shape: f32;
    switch element {
        case 1u: { shape = leaves(u, v, seed, wall); }
        case 2u: { shape = wave(u, v, k, seed, wall); }
        case 3u: { shape = rock(u, v, seed, wall); }
        case 4u: { shape = rays(u, v, k, seed, wall); }
        case 5u: { shape = burning(u, v, k * 0.6, seed, wall, 0.6); }
        case 6u: { shape = gust(u, v, k, seed, wall); }
        default: { shape = burning(u, v, k, seed, wall, 1.0); }
    }
    // Right behind the blade it burns hottest.
    let glow = 0.35 * (1.0 - smoothstep(0.0, 0.22, behind)) * (1.0 - smoothstep(0.30, 0.5, k));
    let burns = element == 0u || element == 5u;
    // Fire and shadow burn out; the others fall apart in patches.
    let patches = cloud(vec2(u * 16.0, v * 6.0) + seed);
    let whole = smoothstep(0.0, 0.12, left * 1.12 - patches);
    let fading = (shape * (0.45 + 0.55 * left) - (1.0 - left) * 0.75) * 0.80 + select(0.0, glow, element == 0u);
    let heat = clamp(select(shape * whole, fading, burns), 0.0, 1.0);
    let cover = smoothstep(0.14, 0.20, heat) * front * ends;
    if cover < 0.01 {
        discard;
    }
    // Brighter than white where it is hot, as in `burst`.
    var color = vec4(colour(element, heat) * (1.1 + 1.5 * heat), 1.0);
@if(TONEMAP_IN_SHADER)
    color = tone_mapping(color, view_bindings::view.color_grading);
    // Premultiplied: the hot part covers, the rest also lets the ground shine through.
    return vec4(color.rgb * cover, cover * mix(0.70, 1.0, heat));
}
