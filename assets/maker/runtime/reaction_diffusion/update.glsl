// Gray–Scott concentrations U and V. The active grid occupies the lower
// left of the feedback texture, keeping the stencil cost bounded at 4K.
ivec2 rdGrid(ivec2 dimensions) {
    return clamp(dimensions, ivec2(1), ivec2(256));
}

uint rdHash(uvec2 p) {
    uint n = p.x * 1664525u + p.y * 1013904223u + RD_SEED * 747796405u;
    n = (n ^ (n >> 16u)) * 2246822519u;
    return n ^ (n >> 13u);
}

vec2 rdRead(ivec2 pixel, ivec2 size) {
    return texelFetch(iChannel0, clamp(pixel, ivec2(0), size - 1), 0).rg;
}

void mainImage(out vec4 color, in vec2 pixel) {
    ivec2 cell = ivec2(pixel);
    ivec2 size = rdGrid(ivec2(iResolution.xy));
    color = vec4(0.0, 0.0, 0.0, 1.0);
    if (any(greaterThanEqual(cell, size))) return;

    if (iFrame == 0) {
        vec2 region = (vec2(cell) + 0.5) / vec2(size) * 8.0;
        uint h = rdHash(uvec2(floor(region)));
        vec2 offset = vec2(float(h & 255u), float((h >> 8u) & 255u)) / 255.0;
        float radius = 0.10 + 0.10 * float((h >> 16u) & 255u) / 255.0;
        float seed = 1.0 - smoothstep(radius, radius + 0.035,
                                     length(fract(region) - (0.25 + 0.5 * offset)));
        color.rg = mix(vec2(1.0, 0.0), vec2(0.50, 0.26), seed);
        return;
    }

    vec2 uv = rdRead(cell, size);
    vec2 laplacian = 0.25 * (
        rdRead(cell + ivec2(1, 0), size) + rdRead(cell - ivec2(1, 0), size) +
        rdRead(cell + ivec2(0, 1), size) + rdRead(cell - ivec2(0, 1), size)
    ) - uv;
    float reaction = uv.x * uv.y * uv.y;
    vec2 delta = vec2(0.64, 0.32) * laplacian +
        vec2(-reaction + RD_FEED * (1.0 - uv.x), reaction - (RD_FEED + RD_KILL) * uv.y);
    color.rg = clamp(uv + makerFeedbackStep() * RD_STEP * delta, 0.0, 1.0);
}
