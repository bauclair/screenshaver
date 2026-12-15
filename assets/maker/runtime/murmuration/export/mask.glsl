vec4 maker_sample_exported_flock(vec2 p) {
    ivec2 size = ivec2(u_resolution);
    ivec2 tiles = flockTiles(u_resolution);
    int groups = flockGroups();
    if (size.x * size.y < max(2 * FLOCK_COUNT, tiles.x * tiles.y * groups)) return vec4(0.0);
    vec2 pixel = p * u_resolution.y + 0.5 * u_resolution;
    if (any(lessThan(pixel, vec2(0.0))) || any(greaterThanEqual(pixel, u_resolution))) return vec4(0.0);
    ivec2 tile = ivec2(pixel) / 32;
    int offset = (tile.y * tiles.x + tile.x) * groups;
    vec4 coverage = vec4(0.0);
    for (int group = 0; group < groups; ++group) {
        uvec4 words = uvec4(texelFetch(iChannel1, flockAddress(offset + group, size.x), 0));
        if (all(equal(words, uvec4(0u)))) continue;
        for (int chunk = 0; chunk < 4; ++chunk) {
            uint bits = words[chunk];
            for (int bit = 0; bit < 16 && bits != 0u; ++bit, bits >>= 1u) {
                if ((bits & 1u) == 0u) continue;
                int member = group * 64 + chunk * 16 + bit;
                vec4 projected = flockProject(texelFetch(iChannel0, flockAddress(member, size.x), 0).xyz, u_resolution);
                vec2 local = (pixel - projected.xy) / max(projected.z, 1e-6);
                if (dot(local, local) > 2.0) continue;
                float d = length(local);
                if (FLOCK_APPEARANCE != 0 || FLOCK_CUSTOM_SHAPE != 0) {
                    vec4 motion = texelFetch(iChannel0, flockAddress(member + FLOCK_COUNT, size.x), 0);
                    vec2 forward = flockView(motion.xyz).xy;
                    forward = length(forward) > 1e-5 ? normalize(forward) : vec2(1.0, 0.0);
                    local = vec2(dot(local, forward), dot(local, vec2(-forward.y, forward.x)));
#if FLOCK_CUSTOM_SHAPE == 1
                    if (any(greaterThan(abs(local), vec2(1.0)))) continue;
                    vec2 square = vec2(min(u_resolution.x, u_resolution.y)) / u_resolution;
                    vec3 rgb = textureLod(iChannel2, 0.5 + 0.5 * local * square, 0.0).rgb;
                    coverage = max(coverage, vec4(rgb, dot(rgb, vec3(0.2126, 0.7152, 0.0722))) * projected.w);
                    continue;
#endif
                    if (FLOCK_APPEARANCE == 2) {
                        coverage = max(coverage, makerFishSprite(local) * projected.w);
                        continue;
                    }
                    float wing = abs(local.y);
                    float sweep = local.x + 0.65 * wing + 0.25 * motion.w * local.y;
                    float body = length(local / vec2(0.75, 0.14));
                    float wings = max(wing / 0.88, abs(sweep) / (0.23 - 0.12 * min(wing, 1.0)));
                    d = min(body, wings);
                }
                coverage = max(coverage, vec4((1.0 - smoothstep(0.72, 1.0, d)) * projected.w));
            }
        }
    }
    return coverage;
}
