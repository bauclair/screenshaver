// R stores signed magnetization encoded in [0,1]. G tracks wall activity.
float magneticAt(ivec2 cell, ivec2 size) {
    return 2.0 * texelFetch(iChannel0, clamp(cell, ivec2(0), size - 1), 0).r - 1.0;
}

void mainImage(out vec4 color, in vec2 pixel) {
    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(192));
    ivec2 cell = ivec2(pixel);
    color = vec4(0.0);
    if (any(greaterThanEqual(cell, size))) return;
    vec2 p = pixel / vec2(size);
    if (iFrame == 0) {
        vec2 warp = p + 0.09 * sin(7.0 * p.yx + vec2(0.1, 1.8));
        float seed = sin(52.0 * warp.x + 4.5 * sin(15.0 * warp.y))
                   + 0.67 * cos(58.0 * warp.y - 4.0 * cos(10.0 * warp.x));
        color = vec4(0.5 + 0.17 * seed, 0.0, 0.0, 1.0);
        return;
    }

    vec3 state = texelFetch(iChannel0, cell, 0).rgb;
    float m = 2.0 * state.r - 1.0;
    vec2 slope = vec2(0.0);
    float nearby = 0.0;
    float remote = 0.0;
    const ivec2 cardinal[4] = ivec2[4](ivec2(1,0), ivec2(-1,0), ivec2(0,1), ivec2(0,-1));
    const ivec2 diagonal[4] = ivec2[4](ivec2(1,1), ivec2(-1,-1), ivec2(-1,1), ivec2(1,-1));
    int reach = MAGNETIC_REACH;
    int cornerReach = max(1, int(round(0.7071 * float(reach))));
    for (int i = 0; i < 4; ++i) {
        float neighbor = magneticAt(cell + cardinal[i], size);
        nearby += neighbor;
        slope += neighbor * vec2(cardinal[i]);
        remote += magneticAt(cell + reach * cardinal[i], size);
        remote += magneticAt(cell + cornerReach * diagonal[i], size);
    }
    nearby *= 0.25;
    remote *= 0.125;
    // Local alignment and distant opposition keep the domains from coarsening
    // into a single pole. A slowly moving field shifts their boundaries.
    float time = makerFeedbackTime(60.0, 120.0);
    float phase = 6.2831853 * time / 120.0;
    float sweep = sin(phase * 6.0 + p.x * 5.3 + 1.5 * sin(phase * 3.0 + p.y * 4.1));
    float field = 0.095 * MAGNETIC_BIAS + 0.095 * MAGNETIC_SWEEP * sweep;
    float drive = 0.34 * (nearby - m) + 0.22 * m * (1.0 - m*m) - 0.25 * remote + field;
    float dt = makerFeedbackStep();
    float next = clamp(m + dt * drive, -1.0, 1.0);
    float wall = smoothstep(0.15, 0.95, length(slope)) * min(1.0, abs(drive) * 13.0);
    color = vec4(0.5 + 0.5 * next, mix(state.g, wall, 1.0 - pow(0.82, dt)), 0.0, 1.0);
}
