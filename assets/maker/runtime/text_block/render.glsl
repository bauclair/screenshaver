vec4 TEXT_RENDER(vec2 pixel,
                     float speed, float depth, float scale, float seed, vec3 tint,
                     float finish, float roughness, float patternScale) {
    float time = u_time * clamp(speed, 0.0, 3.0);
    float yaw = 0.63 * sin(time * 1.17 + 0.4);
    float pitch = 0.41 * sin(time * 0.83 + 0.9);
    float cy = cos(yaw), sy = sin(yaw), cp = cos(pitch), sp = sin(pitch);
    mat3 rotation = mat3(cy, 0, -sy, 0, 1, 0, sy, 0, cy)
                  * mat3(1, 0, 0, 0, cp, sp, 0, -sp, cp);
    vec3 size = vec3(float(TEXT_WIDTH), 48.0, clamp(depth, 0.5, 5.0) * (48.0 / 7.0));
    vec3 halfSize = 0.5 * size;
    vec2 aspect = vec2(u_resolution.x / max(u_resolution.y, 1.0), 1.0);
    vec2 extent = abs(rotation[0].xy) * halfSize.x
                + abs(rotation[1].xy) * halfSize.y
                + abs(rotation[2].xy) * halfSize.z;
    float cell = min((0.022 * 7.0 / 48.0) * clamp(scale, 0.25, 2.0), min(0.35 * aspect.x / extent.x, 0.30 / extent.y));
    vec2 travel = max(0.5 * aspect - cell * extent - 0.012, vec2(0.0));
    float ratio = 0.30 + 0.13 * fract(seed * 0.173 + 0.38);
    vec2 center = travel * vec2(textBlockBounce(time * ratio + 0.21, seed),
                               textBlockBounce(time * 0.53 + 0.67, seed + 19.0));
    if (any(greaterThan(abs(pixel - center), cell * extent))) return vec4(0.0);

#ifdef MAKER_ISF_TEXT_BLOCK
    mat3 inverseRotation = mat3(rotation[0].x, rotation[1].x, rotation[2].x,
                                rotation[0].y, rotation[1].y, rotation[2].y,
                                rotation[0].z, rotation[1].z, rotation[2].z);
#else
    mat3 inverseRotation = transpose(rotation);
#endif
    vec3 origin = inverseRotation * vec3((pixel - center) / cell, 2048.0) + halfSize;
    vec3 ray = inverseRotation * vec3(0, 0, -1);
    // Regularize exactly parallel directions for the slab intersection.
    vec3 signRay = mix(vec3(-1.0), vec3(1.0), step(vec3(0.0), ray));
    ray = signRay * max(abs(ray), vec3(0.000001));
    vec3 t0 = -origin / ray;
    vec3 t1 = (size - origin) / ray;
    vec3 entry = min(t0, t1), exitTimes = max(t0, t1);
    float t = max(entry.x, max(entry.y, entry.z));
    float end = min(exitTimes.x, min(exitTimes.y, exitTimes.z));
    if (t >= end) return vec4(0.0);
    vec3 axis = t == entry.x ? vec3(1,0,0) : (t == entry.y ? vec3(0,1,0) : vec3(0,0,1));
    vec3 normal = -axis * signRay;

    // Step across the X/Y glyph grid inside the extrusion slab.
    for (int iteration = 0; iteration < 72; ++iteration) {
        vec3 here = origin + (t + 0.001) * ray;
        ivec2 tile = ivec2(clamp(floor(here.xy), vec2(0.0), size.xy - 1.0));
        int bit = tile.y * TEXT_WIDTH + tile.x;
#ifdef MAKER_ISF_TEXT_BLOCK
        float word = TEXT_MASK(floor(float(bit) / 16.0));
        if (mod(floor(word / exp2(mod(float(bit), 16.0))), 2.0) >= 1.0) {
#else
        uint bits = TEXT_MASK[bit / 32];
        if (((bits >> uint(bit % 32)) & 1u) != 0u) {
#endif
            vec3 n = rotation * normal;
            vec3 model = (here - halfSize) * (clamp(patternScale, 0.1, 12.0) / 48.0);
            vec4 surface = TEXT_SURFACE(model, finish >= 0.5 ? vec3(1.0) : tint);
            if (finish >= 0.5) {
                return vec4(textBlockChrome(n, roughness) * surface.rgb * surface.a, surface.a);
            }
            vec3 light = normalize(vec3(-0.55, 0.65, 1.0));
            float diffuse = max(0.0, dot(n, light));
            float highlight = pow(max(0.0, dot(n, normalize(light + vec3(0,0,1)))), 14.0);
            return vec4(min(surface.rgb * (0.24 + 0.76 * diffuse) + vec3(0.32 * highlight), 1.0) * surface.a, surface.a);
        }
        vec2 edge = (vec2(tile) + step(vec2(0.0), ray.xy) - origin.xy) / ray.xy;
        t = min(edge.x, edge.y);
        if (t >= end) break;
        normal = edge.x <= edge.y ? vec3(-signRay.x,0,0) : vec3(0,-signRay.y,0);
    }
    return vec4(0.0);
}
