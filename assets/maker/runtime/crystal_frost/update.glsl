// R: ice coverage, G: available vapor, B: recent deposition.
float frostHash(ivec2 p) {
    uint x = uint(p.x) * 1597334677u ^ uint(p.y) * 3812015801u;
    x = (x ^ (x >> 16u)) * 2246822519u;
    return float(x >> 8u) / 16777216.0;
}

vec2 frostSeed(int i) {
    if (i == 0) return vec2(0.0);
    float angle = float(i) * 2.39996323 + 0.25;
    return vec2(cos(angle), sin(angle)) * 0.27;
}

// Six main axes feed repeating diagonal side branches.
float frostBranch(vec2 p, float orientation) {
    vec2 d = vec2(cos(orientation), sin(orientation));
    vec2 q = vec2(dot(p, d), dot(p, vec2(-d.y, d.x)));
    float angle = abs(q.x) < 0.000001 ? sign(q.y) * 1.570796327 : atan(q.y, q.x);
    float sector = floor(angle / 1.0471975512 + 0.5) * 1.0471975512;
    vec2 axis = vec2(cos(sector), sin(sector));
    float along = max(0.0, dot(q, axis));
    float across = abs(dot(q, vec2(-axis.y, axis.x)));
    float branch = abs(fract((along - 0.72 * across) / FROST_SPACING + 0.5) - 0.5) * FROST_SPACING;
    float mainRib = 1.0 - smoothstep(0.004, 0.013, across);
    float sideRib = (1.0 - smoothstep(0.003, 0.009, branch))
                  * (1.0 - smoothstep(0.055, 0.095, across))
                  * smoothstep(0.025, 0.062, along);
    return max(mainRib, sideRib * 0.78);
}

void mainImage(out vec4 color, in vec2 pixel) {
    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(192));
    ivec2 cell = ivec2(pixel);
    color = vec4(0.0);
    if (any(greaterThanEqual(cell, size))) return;
    vec2 p = pixel / vec2(size) - 0.5;
    vec2 offset = p;
    float minimum = dot(offset, offset);
    int crystal = 0;
    for (int i = 1; i < FROST_SEEDS; ++i) {
        vec2 candidate = p - frostSeed(i);
        float d = dot(candidate, candidate);
        if (d < minimum) {
            minimum = d;
            offset = candidate;
            crystal = i;
        }
    }
    float grain = frostHash(cell);
    if (iFrame == 0) {
        float nucleus = minimum < 0.00011 ? 1.0 : 0.0;
        color = vec4(nucleus, 0.68 + 0.3 * grain, nucleus, 1.0);
        return;
    }

    vec3 state = texelFetch(iChannel0, cell, 0).rgb;
    float front = 0.0;
    float vaporSum = 0.0;
    for (int y = -1; y <= 1; ++y) {
        for (int x = -1; x <= 1; ++x) {
            if (x == 0 && y == 0) continue;
            ivec2 neighbor = clamp(cell + ivec2(x,y), ivec2(0), size - 1);
            vec2 sampleState = texelFetch(iChannel0, neighbor, 0).rg;
            front = max(front, sampleState.r * (x != 0 && y != 0 ? 0.87 : 1.0));
            vaporSum += sampleState.g;
        }
    }

    float dt = makerFeedbackStep();
    float affinity = frostBranch(offset, float(crystal) * 0.39 + 0.16);
    float outward = 1.0 - smoothstep(0.22, 0.43, sqrt(minimum));
    float supply = clamp(state.g + dt * (0.12 * (vaporSum / 8.0 - state.g)
                                      + 0.006 * (0.76 - state.g)), 0.0, 1.0);
    float rate = FROST_SPEED * (0.55 + 0.45 * grain) * outward;
    float advance = dt * rate * affinity * smoothstep(0.12, 0.62, front)
                  * supply * (1.0 - state.r);
    float ice = min(1.0, state.r + advance);
    float sparkle = max(state.b * pow(0.985, dt), min(1.0, 16.0 * advance));
    color = vec4(ice, max(0.0, supply - advance * 0.8), sparkle, 1.0);
}
