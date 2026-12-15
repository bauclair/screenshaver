float maker_isf_ripple_height(vec2 cell) { return maker_isf_feedback_clamped(cell).r; }

vec2 maker_isf_feedback_step(vec2 cell, vec2 pixel, float tick, bool reset) {
    float period = max(1.0, floor(RIPPLE_INTERVAL + 0.5));
    float angle = 2.399963 * mod(floor(tick / period), 4096.0);
    vec2 center = vec2(0.5) + 0.25 * vec2(cos(angle), sin(angle));
    vec2 delta = pixel / maker_isf_feedback_size - center;
    float impulse = (reset || mod(tick, period) == 0.0)
        ? RIPPLE_STRENGTH * exp(-dot(delta, delta) / (RIPPLE_WIDTH * RIPPLE_WIDTH))
        : 0.0;
    if (reset) return vec2(impulse, 0.0);
    vec2 state = maker_isf_feedback_read(cell);
    float laplacian = maker_isf_ripple_height(cell + vec2(1, 0))
                    + maker_isf_ripple_height(cell - vec2(1, 0))
                    + maker_isf_ripple_height(cell + vec2(0, 1))
                    + maker_isf_ripple_height(cell - vec2(0, 1)) - 4.0 * state.x;
    float velocity = RIPPLE_DAMPING * (state.y + RIPPLE_SPEED * RIPPLE_SPEED * laplacian);
    return vec2(clamp(state.x + velocity + impulse, -2.0, 2.0), velocity);
}
