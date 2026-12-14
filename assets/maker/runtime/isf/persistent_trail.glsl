vec3 maker_isf_history_step(vec2 uv) {
    vec3 source = IMG_NORM_PIXEL(makerIsfEmitter, uv).rgb;
    vec3 light = clamp((source - TRAIL_BLACK) / (1.0 - TRAIL_BLACK), 0.0, 1.0);
    vec3 history = FRAMEINDEX == 0 ? vec3(0.0) : IMG_NORM_PIXEL(makerIsfHistory, uv).rgb;
    // Quantized targets need an explicit decay step to avoid stuck pixels.
    history = floor(history * TRAIL_RETENTION * 255.0) / 255.0;
    return max(light, history);
}
