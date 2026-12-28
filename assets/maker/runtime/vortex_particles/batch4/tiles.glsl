// Each texel describes 64 particle IDs for one 8x8-pixel raster tile.
// Four 16-bit masks are exactly representable in RGBA32F.
void mainImage(out vec4 color, in vec2 pixel) {
    int groups = (VORTEX_COUNT + 63) / 64;
    ivec2 cell = ivec2(pixel);
    int bank = cell.x % groups;
    vec2 lo = vec2(cell.x / groups, cell.y) * 0.125 - 1.0;
    vec2 hi = lo + 0.125;
    float margin = VORTEX_SIZE + 0.0001;
    uvec4 bits = uvec4(0u);
    for (int k = 0; k < 64; ++k) {
        int member = bank * 64 + k;
        if (member >= VORTEX_COUNT) break;
        vec2 p = texelFetch(iChannel0, ivec2(member % 32, member / 32), 0).xy;
        if (any(lessThan(p + margin, lo)) || any(greaterThan(p - margin, hi))) continue;
        bits[k / 16] |= 1u << uint(k % 16);
    }
    color = vec4(bits);
}
