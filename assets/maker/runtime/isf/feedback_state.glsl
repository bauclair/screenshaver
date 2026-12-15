#define MAKER_ISF_FEEDBACK_STATE 1
#define iChannel0 makerIsfState
#ifdef GL_ES
precision highp float;
#endif

const float maker_isf_state_size = 192.0;

// Two planes in one persistent target keep both halves on the same frame.
vec4 maker_isf_state_read_plane(vec2 cell, float plane) {
    vec2 uv = (cell + vec2(0.5 + plane * maker_isf_state_size, 0.5))
            / vec2(2.0 * maker_isf_state_size, maker_isf_state_size);
    return IMG_NORM_PIXEL(makerIsfState, uv);
}

vec2 maker_isf_state_decode(vec4 packedValue) {
    vec4 bytes = floor(packedValue * 255.0 + 0.5);
    return (256.0 * bytes.rb + bytes.ga) / 65535.0;
}

vec4 maker_isf_state_encode(vec2 value) {
    vec2 word = floor(clamp(value, 0.0, 1.0) * 65535.0 + 0.5);
    vec2 hi = floor(word / 256.0);
    vec2 lo = word - 256.0 * hi;
    return vec4(hi.x, lo.x, hi.y, lo.y) / 255.0;
}

vec4 maker_isf_state_read(vec2 cell) {
    return vec4(maker_isf_state_decode(maker_isf_state_read_plane(cell, 0.0)),
                maker_isf_state_decode(maker_isf_state_read_plane(cell, 1.0)))
         * maker_isf_state_range;
}

vec3 maker_isf_state_sample(vec2 uv) {
    vec2 grid = clamp(uv * maker_isf_state_size - 0.5, 0.0, maker_isf_state_size - 1.0);
    vec2 a = floor(grid);
    vec2 b = min(a + 1.0, maker_isf_state_size - 1.0);
    vec2 f = fract(grid);
    return mix(mix(maker_isf_state_read(a).rgb, maker_isf_state_read(vec2(b.x,a.y)).rgb, f.x),
               mix(maker_isf_state_read(vec2(a.x,b.y)).rgb, maker_isf_state_read(b).rgb, f.x), f.y);
}

float maker_isf_state_hash(ivec2 cell) {
    // Keep large event indices out of the trigonometric argument on ES hosts.
    vec2 p = fract(vec2(cell) * vec2(0.1031, 0.11369));
    p += dot(p, p.yx + 19.19);
    return fract((p.x + p.y) * p.x);
}

ivec2 maker_isf_state_neighbor(int index) {
    if (index == 0) return ivec2(-1, 0);
    if (index == 1) return ivec2(1, 0);
    if (index == 2) return ivec2(0, -1);
    return ivec2(0, 1);
}
