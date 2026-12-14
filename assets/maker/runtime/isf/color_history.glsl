vec3 maker_isf_history_sample(vec2 p) {
    vec2 uv = p * vec2(RENDERSIZE.y / max(RENDERSIZE.x, 1.0), 1.0) + 0.5;
    uv = clamp(uv, 0.0, 1.0);
    return IMG_NORM_PIXEL(makerIsfHistory, uv).rgb;
}

vec3 maker_isf_history_step(vec2 uv);

vec4 maker_isf_history_update(vec2 pixel) {
    vec2 uv = pixel / max(RENDERSIZE, vec2(1.0));
    float now = floor(max(TIME, 0.0) * 30.0 + 0.0001);
    float before = floor(max(TIME - max(TIMEDELTA, 0.0), 0.0) * 30.0 + 0.0001);
    if (FRAMEINDEX != 0 && now <= before) {
        return vec4(IMG_NORM_PIXEL(makerIsfHistory, uv).rgb, 1.0);
    }
    return vec4(maker_isf_history_step(uv), 1.0);
}
