float maker_isf_rd_random(vec2 cell, float salt) {
    vec3 p = fract(vec3(cell, salt) * vec3(0.1031, 0.1030, 0.0973)
                  + vec3(RD_SEED_LO, RD_SEED_HI, RD_SEED_LO + RD_SEED_HI) / 256.0);
    p += dot(p, p.yzx + 19.19);
    return fract((p.x + p.y) * p.z);
}
vec2 maker_isf_feedback_step(vec2 cell, vec2 pixel, float tick, bool reset) {
    if (reset) {
        vec2 region = pixel / maker_isf_feedback_size * 8.0;
        vec2 tile = floor(region);
        vec2 offset = vec2(maker_isf_rd_random(tile, 1.0), maker_isf_rd_random(tile, 2.0));
        float radius = 0.10 + 0.10 * maker_isf_rd_random(tile, 3.0);
        float seed = 1.0 - smoothstep(radius, radius + 0.035,
                                     length(fract(region) - (0.25 + 0.5 * offset)));
        return mix(vec2(1.0, 0.0), vec2(0.50, 0.26), seed);
    }
    vec2 uv = maker_isf_feedback_read(cell);
    vec2 laplacian = 0.25 * (
        maker_isf_feedback_clamped(cell + vec2(1, 0)) + maker_isf_feedback_clamped(cell - vec2(1, 0)) +
        maker_isf_feedback_clamped(cell + vec2(0, 1)) + maker_isf_feedback_clamped(cell - vec2(0, 1))) - uv;
    float reaction = uv.x * uv.y * uv.y;
    vec2 delta = vec2(0.64, 0.32) * laplacian +
        vec2(-reaction + RD_FEED * (1.0 - uv.x), reaction - (RD_FEED + RD_KILL) * uv.y);
    return clamp(uv + RD_STEP * delta, 0.0, 1.0);
}
