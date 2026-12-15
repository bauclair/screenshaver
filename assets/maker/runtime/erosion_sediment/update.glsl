// R: terrain height, G: surface water, B: suspended sediment, A: bedrock.
float erosionFlux(vec3 from, vec3 to) {
    return min(0.24 * from.g, 0.3 * max(0.0, from.r + from.g - to.r - to.g));
}

float erosionInitial(vec2 p) {
    float t = EROSION_SEED;
    float valley = abs(p.y - 0.20 * sin(8.0 * p.x + t));
    float ridge = 1.0 - abs(sin(15.0 * p.x + 8.0 * p.y + t));
    float detail = sin(42.0 * p.x + sin(31.0 * p.y + t)) * cos(37.0 * p.y - t);
    return clamp(0.10 + 0.44 * smoothstep(0.01, 0.44, valley)
                 + 0.19 * ridge + 0.045 * detail + 0.12 * (p.x + 0.5), 0.0, 1.0);
}

void mainImage(out vec4 color, in vec2 pixel) {
    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(192));
    ivec2 cell = ivec2(pixel);
    color = vec4(0.0);
    if (any(greaterThanEqual(cell, size))) return;
    vec2 uv = pixel / vec2(size);
    if (iFrame == 0) {
        float height = erosionInitial(uv - 0.5);
        color = vec4(height, 0.0, 0.0, max(0.04, height - 0.24));
        return;
    }

    vec4 state = texelFetch(iChannel0, cell, 0);
    float dt = makerFeedbackStep();
    float water = state.g;
    float sediment = state.b;
    float throughput = 0.0;
    const ivec2 offsets[4] = ivec2[4](ivec2(-1,0), ivec2(1,0), ivec2(0,-1), ivec2(0,1));
    for (int i = 0; i < 4; ++i) {
        ivec2 neighbor = cell + offsets[i];
        if (any(lessThan(neighbor, ivec2(0))) || any(greaterThanEqual(neighbor, size))) {
            // Water and suspended sediment can leave the terrain at its edges.
            water -= 0.12 * dt * state.g;
            sediment -= 0.12 * dt * state.b;
            continue;
        }
        vec3 next = texelFetch(iChannel0, neighbor, 0).rgb;
        float outgoing = erosionFlux(state.rgb, next);
        float incoming = erosionFlux(next, state.rgb);
        water += dt * (incoming - outgoing);
        sediment += dt * (incoming * next.b / max(next.g, 0.00001)
                  - outgoing * state.b / max(state.g, 0.00001));
        throughput += outgoing;
    }

    float time = makerFeedbackTime(60.0, 512.0);
    float rain = EROSION_RAIN * (0.55 + 0.45 * sin(19.0 * uv.x + 13.0 * uv.y - time));
    water = clamp((water + dt * rain) * pow(1.0 - EROSION_EVAPORATION, dt), 0.0, 0.25);
    sediment = max(sediment, 0.0);
    float capacity = 0.85 * throughput;
    float dissolve = min(max(0.0, state.r - state.a),
                         dt * EROSION_STRENGTH * max(0.0, capacity - sediment));
    float deposit = min(max(0.0, 1.0 - state.r),
                        dt * EROSION_DEPOSITION * max(0.0, sediment - capacity));
    color = vec4(state.r - dissolve + deposit, water, sediment + dissolve - deposit, state.a);
}
