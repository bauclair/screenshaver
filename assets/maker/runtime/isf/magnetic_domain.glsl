float maker_isf_magnetic_at(vec2 cell) {
    return 2.0 * maker_isf_feedback_clamped(cell).r - 1.0;
}

vec2 maker_isf_feedback_step(vec2 cell, vec2 pixel, float tick, bool reset) {
    vec2 p = pixel / maker_isf_feedback_size;
    if (reset) {
        vec2 warp = p + 0.09 * sin(7.0 * p.yx + vec2(0.1, 1.8));
        float seed = sin(52.0 * warp.x + 4.5 * sin(15.0 * warp.y))
                   + 0.67 * cos(58.0 * warp.y - 4.0 * cos(10.0 * warp.x));
        return vec2(0.5 + 0.17 * seed, 0.0);
    }

    vec2 state = maker_isf_feedback_read(cell);
    float m = 2.0 * state.r - 1.0;
    vec2 slope = vec2(0.0);
    float nearby = 0.0, remote = 0.0;
    float cornerReach = max(1.0, floor(0.7071 * MAGNETIC_REACH + 0.5));
    for (int i = 0; i < 4; ++i) {
        vec2 cardinal = i == 0 ? vec2(1, 0) : i == 1 ? vec2(-1, 0)
                      : i == 2 ? vec2(0, 1) : vec2(0, -1);
        vec2 diagonal = i == 0 ? vec2(1, 1) : i == 1 ? vec2(-1, -1)
                      : i == 2 ? vec2(-1, 1) : vec2(1, -1);
        float neighbor = maker_isf_magnetic_at(cell + cardinal);
        nearby += neighbor;
        slope += neighbor * cardinal;
        remote += maker_isf_magnetic_at(cell + MAGNETIC_REACH * cardinal);
        remote += maker_isf_magnetic_at(cell + cornerReach * diagonal);
    }
    nearby *= 0.25;
    remote *= 0.125;
    float phase = 6.2831853 * mod(tick / 30.0, 120.0) / 120.0;
    float sweep = sin(phase * 6.0 + p.x * 5.3 + 1.5 * sin(phase * 3.0 + p.y * 4.1));
    float field = 0.095 * MAGNETIC_BIAS + 0.095 * MAGNETIC_SWEEP * sweep;
    float drive = 0.34 * (nearby - m) + 0.22 * m * (1.0 - m*m) - 0.25 * remote + field;
    float wall = smoothstep(0.15, 0.95, length(slope)) * min(1.0, abs(drive) * 13.0);
    return vec2(0.5 + 0.5 * clamp(m + drive, -1.0, 1.0), mix(state.g, wall, 0.18));
}
