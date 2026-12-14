vec4 vortexRaster(vec2 pixel) {
    if (any(greaterThanEqual(pixel, vec2(128.0)))) return vec4(0.0);
    vec2 point = pixel * (2.0 / 128.0) - 1.0;
    float glow = 0.0;
#ifdef MAKER_VORTEX_STAMP
    vec3 stamp = vec3(0.0);
#else
    float activity = 0.0;
#endif
    for (int member = 0; member < VORTEX_COUNT; ++member) {
        float index = float(member);
        vec4 particle = vortexRead(vec2(mod(index, 32.0), floor(index / 32.0)));
        vec2 offset = point - particle.xy;
#ifdef MAKER_VORTEX_STAMP
        vec2 uv = offset / (2.0 * VORTEX_SIZE) + 0.5;
        if (any(lessThan(uv, vec2(0.0))) || any(greaterThan(uv, vec2(1.0)))) continue;
        vec3 sampleColor = clamp(vortexStamp(uv), 0.0, 1.0);
        stamp = max(stamp, sampleColor);
        glow = max(glow, max(sampleColor.r, max(sampleColor.g, sampleColor.b)));
#else
        float distanceSquared = dot(offset, offset);
        float footprint = 1.0 - smoothstep(0.0, VORTEX_SIZE * VORTEX_SIZE, distanceSquared);
        glow += footprint;
        activity += footprint * min(length(particle.zw) * 2.2, 1.0);
#endif
    }
#ifdef MAKER_VORTEX_STAMP
    return vec4(stamp, glow);
#else
    return vec4(0.0, activity / max(glow, 0.0001), 0.0, 1.0 - exp(-1.8 * glow));
#endif
}
