float flockRandom(inout uint seed) {
    seed = seed * 1664525u + 1013904223u;
    return float(seed >> 8u) / 16777216.0;
}

vec4 flockInitialState(int member, bool velocity) {
    uint seed = uint(member) * 2654435761u + FLOCK_SEED + 3256u;
    float x = flockRandom(seed) + flockRandom(seed) - 1.0;
    float y = flockRandom(seed) + flockRandom(seed) - 1.0;
    float z = flockRandom(seed) + flockRandom(seed) - 1.0;
    if (velocity) return vec4(0.92, 0.12*y, 0.12*z, 0.0);
    return vec4(1.5*x-1.15, 0.48*y, 0.95*z, 1.0);
}

void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    int width = int(iResolution.x);
    ivec2 coord = ivec2(fragCoord);
    int index = coord.x + coord.y * width;
    if (index >= 2 * FLOCK_COUNT || width * int(iResolution.y) < 2 * FLOCK_COUNT) {
        fragColor = vec4(0.0);
        return;
    }
    bool velocity = index >= FLOCK_COUNT;
    int member = index % FLOCK_COUNT;
    vec4 previous = texelFetch(iChannel0, flockAddress(member, width), 0);
    if (flock_gravity == 0 && (iFrame == 0 || previous.w < 0.5)) {
        fragColor = flockInitialState(member, velocity);
        return;
    }
    vec4 nextPosition, nextVelocity;
    if (flock_gravity != 0 && iFrame == 0) {
        gravityInitialState(member, nextPosition, nextVelocity);
        fragColor = velocity ? nextVelocity : nextPosition;
        return;
    }
    flockSteer(member, FLOCK_COUNT, iTime * FLOCK_SPEED, clamp(iTimeDelta, 0.0, 0.05 * makerFeedbackStep()) * FLOCK_SPEED, nextPosition, nextVelocity);
    fragColor = velocity ? nextVelocity : nextPosition;
}
