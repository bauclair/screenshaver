// A damped wave on a bounded grid. Red stores signed height and green velocity.
float rippleHeight(ivec2 cell, ivec2 size) {
    return texelFetch(iChannel0, clamp(cell, ivec2(0), size - 1), 0).r;
}

void mainImage(out vec4 color, in vec2 pixel) {
    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(256));
    ivec2 cell = ivec2(pixel);
    color = vec4(0.0, 0.0, 0.0, 1.0);
    if (any(greaterThanEqual(cell, size))) return;

    int period = max(1, int(RIPPLE_INTERVAL + 0.5));
    int tick = makerFeedbackTick();
    int drop = tick / period;
    float angle = 2.399963 * float(drop % 4096);
    vec2 center = vec2(0.5) + 0.25 * vec2(cos(angle), sin(angle));
    vec2 delta = (pixel - center * vec2(size)) / float(min(size.x, size.y));
    float impulse = (iFrame == 0 || (makerFeedbackTickAdvanced() && tick % period == 0))
        ? RIPPLE_STRENGTH * exp(-dot(delta, delta) / (RIPPLE_WIDTH * RIPPLE_WIDTH))
        : 0.0;

    if (iFrame == 0) {
        color.rg = vec2(impulse, 0.0);
        return;
    }

    vec2 state = texelFetch(iChannel0, cell, 0).rg;
    float laplacian = rippleHeight(cell + ivec2(1, 0), size)
                    + rippleHeight(cell - ivec2(1, 0), size)
                    + rippleHeight(cell + ivec2(0, 1), size)
                    + rippleHeight(cell - ivec2(0, 1), size) - 4.0 * state.x;
    // The largest allowed speed keeps the coefficient below the 2D CFL limit.
    float dt = makerFeedbackStep();
    float velocity = pow(RIPPLE_DAMPING, dt) * (state.y + dt * RIPPLE_SPEED * RIPPLE_SPEED * laplacian);
    color.rg = vec2(clamp(state.x + dt * velocity + impulse, -2.0, 2.0), velocity);
}
