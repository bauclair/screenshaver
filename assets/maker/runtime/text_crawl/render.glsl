#ifdef MAKER_ISF_TEXT_CRAWL
vec2 maker_crawl_row_pair(int glyph, ivec2 pos) {
    if (pos.y < 0 || pos.y >= 24) return vec2(0.0);
    float word = maker_crawl_font_word(float(glyph*24+pos.y));
    vec2 columns = vec2(float(pos.x), float(pos.x + 1));
    vec2 valid = step(0.0, columns) * (1.0 - step(24.0, columns));
    return mod(floor(word / exp2(clamp(columns, 0.0, 23.0))), 2.0) * valid;
}

float maker_crawl_glyph(int glyph, vec2 uv) {
    vec2 at = uv * 24.0 - 0.5;
    ivec2 p = ivec2(floor(at));
    vec2 f = fract(at);
    vec2 first = maker_crawl_row_pair(glyph, p);
    vec2 second = maker_crawl_row_pair(glyph, p + ivec2(0, 1));
    return mix(mix(first.x, first.y, f.x), mix(second.x, second.y, f.x), f.y);
}
#else
float maker_crawl_texel(int glyph, ivec2 pos) {
    if (any(lessThan(pos,ivec2(0))) || any(greaterThanEqual(pos,ivec2(24)))) return 0.0;
    uint word = maker_crawl_font[glyph*24+pos.y];
    return float((word>>uint(pos.x))&1u);
}

float maker_crawl_glyph(int glyph, vec2 uv) {
    vec2 at = uv*24.0-0.5;
    ivec2 p = ivec2(floor(at));
    vec2 f = fract(at);
    return mix(mix(maker_crawl_texel(glyph,p),maker_crawl_texel(glyph,p+ivec2(1,0)),f.x),
               mix(maker_crawl_texel(glyph,p+ivec2(0,1)),maker_crawl_texel(glyph,p+ivec2(1,1)),f.x),f.y);
}

#endif

// x/y are column and row in text space; z/w are opacity and projection scale.
vec4 maker_crawl_coordinates(vec2 position, float time, int lines, float speed,
        float width, float perspective, float horizon, float hold, float playback) {
    vec2 resolution = max(u_resolution,vec2(1.0));
    float height = clamp(horizon,0.45,0.96);
    float y = (position.y+0.5)/height;
    const float fadeEnd = 0.78;
    if (y<0.0 || y>=fadeEnd) return vec4(0.0);
    float scale = 1.0-y;
    float focal = 9.0/max(perspective,0.1);
    float depth = focal*y/scale;
    float travel = float(lines)+focal*fadeEnd/(1.0-fadeEnd);
    float lineRate = max(speed,0.01);
    float clock = max(0.0,time)*lineRate;
    if (playback<0.5) clock = mod(clock,travel+max(hold,0.0)*lineRate);
    float row = clock-depth;
    if (row<0.0 || row>=float(lines)) return vec4(0.0);
    float horizontal = width*(resolution.x/resolution.y)*scale;
    float column = 32.0*(position.x/max(horizontal,0.001)+0.5);
    if (column<0.0 || column>=32.0) return vec4(0.0);
    float fade = smoothstep(0.0,0.025,y)*(1.0-smoothstep(0.53,fadeEnd,y));
    return vec4(column,row,fade,scale);
}
