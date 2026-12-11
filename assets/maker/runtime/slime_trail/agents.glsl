float slimeRandom(vec2 p) {
    uvec2 bits = uvec2(p);
    uint n = bits.x * 747796405u + bits.y * 2891336453u + SLIME_SEED;
    n = (n ^ (n >> 16u)) * 2246822519u;
    return float(n >> 8u) / 16777216.0;
}
float slimeSense(vec2 uv) {
    ivec2 size = clamp(textureSize(iChannel1, 0), ivec2(1), ivec2(128));
    vec2 field = texelFetch(iChannel1, ivec2(fract(uv) * vec2(size)), 0).rg;
    // Faint trails attract. Dense trails and recently crowded cells repel.
    return field.r * (1.0 - 1.9 * field.r) - 0.85 * field.g;
}
vec2 slimeDirection(float angle) {
    return vec2(cos(angle), sin(angle));
}
void mainImage(out vec4 color, in vec2 pixel) {
    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(128));
    ivec2 cell = ivec2(pixel);
    color = vec4(0.0);
    if (any(greaterThanEqual(cell, size))) return;
    int index = cell.x + size.x * cell.y;
    if (index >= 64) return;
    float id = float(index);
    if (iFrame == 0) {
        vec2 lattice = vec2(float(index % 8), float(index / 8));
        vec2 jitter = vec2(slimeRandom(vec2(id, 1.0)), slimeRandom(vec2(id, 2.0)));
        color = vec4((lattice + 0.15 + 0.7 * jitter) / 8.0,
                     6.2831853 * slimeRandom(vec2(id, 3.0)), 1.0);
        return;
    }
    // Restart one agent at a time on a seeded schedule so persistent loops
    // always have a supply of explorers. The trail field keeps its history.
    float dt = makerFeedbackStep();
    int tick = makerFeedbackTick();
    if (makerFeedbackTickAdvanced() && tick > 0 && (tick - 1) % 9 == 0 && ((tick - 1) / 9) % 64 == index) {
        float epoch = float(((tick - 1) / 576) % 65536);
        vec2 uv = vec2(slimeRandom(vec2(id + 64.0, epoch + 1.0)),
                       slimeRandom(vec2(id + 128.0, epoch + 1.0)));
        float heading = 6.2831853 * slimeRandom(vec2(id + 192.0, epoch + 1.0));
        color = vec4(uv, heading, 1.0);
        return;
    }
    vec3 agent = texelFetch(iChannel0, cell, 0).xyz;
    float angle = agent.z;
    float ahead = slimeSense(agent.xy + SLIME_SENSOR * slimeDirection(angle));
    float left = slimeSense(agent.xy + SLIME_SENSOR * slimeDirection(angle + 0.65));
    float right = slimeSense(agent.xy + SLIME_SENSOR * slimeDirection(angle - 0.65));
    float steer = max(left, right) > ahead + 0.0001 ? sign(left - right) : 0.0;
    float jitter = 2.0 * slimeRandom(vec2(id, float(tick % 65536))) - 1.0;
    angle = mod(angle + dt * (SLIME_TURN * steer + 0.12 * jitter), 6.2831853);
    color = vec4(fract(agent.xy + dt * SLIME_SPEED * slimeDirection(angle)), angle, 1.0);
}
