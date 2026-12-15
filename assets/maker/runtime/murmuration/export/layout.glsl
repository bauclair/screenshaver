ivec2 flockAddress(int index, int width) {
    return ivec2(index % width, index / width);
}

int flockGroups() { return (FLOCK_COUNT + 63) / 64; }

ivec2 flockTiles(vec2 size) { return (ivec2(size) + 31) / 32; }

vec3 flockView(vec3 p) {
    float a = radians(FLOCK_YAW);
    float c = cos(a), s = sin(a);
    vec3 r = vec3(c*p.x+s*p.z,p.y,-s*p.x+c*p.z);
    return vec3(r.x,0.966*r.y-0.259*r.z,0.259*r.y+0.966*r.z);
}

vec4 flockProject(vec3 position, vec2 size) {
    vec3 p = flockView(position);
    float perspective = 6.5 / max(2.0, 6.5 + p.z);
    float radius = FLOCK_RADIUS * (FLOCK_CUSTOM_SHAPE == 0 && FLOCK_APPEARANCE == 0 ? 1.0 : 1.875);
    float scale = perspective * 0.175 * size.y;
    vec2 center = 0.5 * size + p.xy * scale;
    if (flock_gravity != 0) {
        center = 0.5 * size * (1.0 + 0.53 * p.xy);
    }
    return vec4(center, radius * scale,
                clamp(0.8 - p.z * 0.13, 0.34, 1.0));
}
