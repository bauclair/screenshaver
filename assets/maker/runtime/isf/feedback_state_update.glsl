vec4 maker_isf_state_update(vec2 pixel) {
    float plane = step(maker_isf_state_size, pixel.x);
    vec2 cell = floor(pixel - vec2(plane * maker_isf_state_size, 0.0));
    float tick = floor(TIME * 60.0 + 0.0001);
    float previousTick = floor(max(0.0, TIME - TIMEDELTA) * 60.0 + 0.0001);
    bool reset = FRAMEINDEX == 0;
    if (!reset && tick <= previousTick) return maker_isf_state_read_plane(cell, plane);

    vec4 state;
    maker_isf_state_step(state, cell + 0.5, tick / 60.0,
                         clamp(tick - previousTick, 1.0, 2.0), reset);
    state /= maker_isf_state_range;
    return maker_isf_state_encode(plane == 0.0 ? state.rg : state.ba);
}
