// Two 16-bit values packed into a standard RGBA8 ISF target.
// Sample exact texel centers before decoding. Interpolate decoded values.
vec2 maker_isf_feedback_read(vec2 cell) {
    vec2 uv = (cell + 0.5) / maker_isf_feedback_size;
    vec4 bytes = floor(IMG_NORM_PIXEL(makerIsfFeedback, uv) * 255.0 + 0.5);
    return (bytes.rg * 256.0 + bytes.ba) / 65535.0 * maker_isf_feedback_span
           + maker_isf_feedback_min;
}
vec4 maker_isf_feedback_pack(vec2 value) {
    vec2 code = floor(clamp((value - maker_isf_feedback_min) /
        maker_isf_feedback_span, 0.0, 1.0) * 65535.0 + 0.5);
    vec2 hi = floor(code / 256.0);
    return vec4(hi, code - 256.0 * hi) / 255.0;
}
vec2 maker_isf_feedback_clamped(vec2 cell) {
    return maker_isf_feedback_read(clamp(cell, 0.0, maker_isf_feedback_size - 1.0));
}
vec2 maker_isf_feedback_sample(vec2 position) {
    vec2 uv = position * vec2(RENDERSIZE.y / max(RENDERSIZE.x, 1.0), 1.0) + 0.5;
    vec2 grid = clamp(uv * maker_isf_feedback_size - 0.5, 0.0, maker_isf_feedback_size - 1.0);
    vec2 a = floor(grid);
    vec2 b = min(a + 1.0, maker_isf_feedback_size - 1.0);
    vec2 f = fract(grid);
    return mix(mix(maker_isf_feedback_read(a), maker_isf_feedback_read(vec2(b.x, a.y)), f.x),
               mix(maker_isf_feedback_read(vec2(a.x, b.y)), maker_isf_feedback_read(b), f.x), f.y);
}

vec2 maker_isf_feedback_step(vec2 cell, vec2 pixel, float tick, bool reset);
float maker_isf_feedback_tick(float time) { return floor(max(time, 0.0) * 30.0 + 0.0001); }
vec4 maker_isf_feedback_update(vec2 pixel) {
    vec2 cell = floor(pixel);
    float tick = maker_isf_feedback_tick(TIME);
    bool reset = FRAMEINDEX == 0;
    if (!reset && tick <= maker_isf_feedback_tick(TIME - max(TIMEDELTA, 0.0))) {
        vec2 uv = (cell + 0.5) / maker_isf_feedback_size;
        return IMG_NORM_PIXEL(makerIsfFeedback, uv);
    }
    return maker_isf_feedback_pack(maker_isf_feedback_step(cell, pixel, tick, reset));
}
