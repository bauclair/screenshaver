float slimeTrail(ivec2 p, ivec2 size) {
    return texelFetch(iChannel1, (p + size) % size, 0).r;
}
void mainImage(out vec4 color, in vec2 pixel) {
    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(128));
    ivec2 cell = ivec2(pixel);
    color = vec4(0.0, 0.0, 0.0, 1.0);
    if (any(greaterThanEqual(cell, size))) return;
    float dt = makerFeedbackStep();
    float trail = 0.0;
    float traffic = 0.0;
    if (iFrame != 0) {
        vec2 previous = texelFetch(iChannel1, cell, 0).rg;
        float center = previous.r;
        traffic = pow(0.90, dt) * previous.g;
        float neighbor = 0.25 * (slimeTrail(cell + ivec2(1, 0), size)
                               + slimeTrail(cell - ivec2(1, 0), size)
                               + slimeTrail(cell + ivec2(0, 1), size)
                               + slimeTrail(cell - ivec2(0, 1), size));
        trail = pow(SLIME_RETENTION, dt) * mix(center, neighbor, SLIME_DIFFUSION * dt);
    }
    vec2 uv = pixel / vec2(size);
    float radius = 1.75 / float(min(size.x, size.y));
    float deposit = 0.0;
    float visits = 0.0;
    int count = min(64, size.x * size.y);
    for (int index = 0; index < count; ++index) {
        vec2 agent = texelFetch(iChannel0, ivec2(index % size.x, index / size.x), 0).xy;
        vec2 delta = abs(fract(uv - agent + 0.5) - 0.5);
        float distanceSquared = dot(delta, delta);
        float footprint = 1.0 - smoothstep(0.0, radius * radius, distanceSquared);
        deposit = max(deposit, footprint);
        visits += footprint;
    }
    color.r = clamp(trail + 0.32 * dt * deposit, 0.0, 1.0);
    color.g = min(1.0, traffic + 0.11 * dt * visits);
}
