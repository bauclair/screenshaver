void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    ivec2 size = ivec2(iResolution.xy);
    ivec2 coord = ivec2(fragCoord);
    int index = coord.x + coord.y * size.x;
    ivec2 tiles = flockTiles(iResolution.xy);
    int groups = flockGroups();
    if (index >= tiles.x * tiles.y * groups || size.x * size.y < 2 * FLOCK_COUNT) {
        fragColor = vec4(0.0);
        return;
    }
    int tile = index / groups;
    int first = (index % groups) * 64;
    vec2 low = vec2(tile % tiles.x, tile / tiles.x) * 32.0;
    vec2 high = low + 32.0;
    uvec4 bits = uvec4(0u);
    for (int local = 0; local < 64; ++local) {
        int member = first + local;
        if (member >= FLOCK_COUNT) break;
        vec4 raw = texelFetch(iChannel0, flockAddress(member, size.x), 0);
        vec4 projected = flockProject(raw.xyz, iResolution.xy);
        // A rotated sprite quad fits in a circle of sqrt(2) times its radius.
        float radius = projected.z * 1.415;
        vec2 nearest = clamp(projected.xy, low, high);
        vec2 delta = projected.xy - nearest;
        if (dot(delta, delta) <= radius * radius) bits[local / 16] |= 1u << uint(local % 16);
    }
    fragColor = vec4(bits);
}
