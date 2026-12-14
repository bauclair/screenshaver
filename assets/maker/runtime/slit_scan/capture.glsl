// State occupies a bounded rectangle at the origin of the history buffer.
vec2 maker_slit_grid(vec2 extent) {
    return max(vec2(1.0), min(extent, vec2(256.0, 120.0)));
}

#ifdef MAKER_ISF_SLIT_SCAN
vec3 maker_slit_source(vec2 uv) { return IMG_NORM_PIXEL(makerIsfEmitter, uv).rgb; }
vec3 maker_slit_previous(vec2 uv) { return IMG_NORM_PIXEL(makerIsfHistory, uv).rgb; }
#else
vec3 maker_slit_source(vec2 uv) { return texture(iChannel0, uv).rgb; }
vec3 maker_slit_previous(vec2 uv) { return texture(iChannel1, uv).rgb; }
#endif

vec4 maker_slit_update(vec2 pixel, vec2 size, float time, float delta, bool firstFrame) {
    vec2 grid = maker_slit_grid(size);
    vec2 cell = floor(pixel);
    if (any(greaterThanEqual(cell,grid))) return vec4(0.0);

    float rate = max(1.0,grid.y-1.0)/SLIT_HISTORY;
    float now = floor(max(0.0,time)*rate+0.0001);
    float before = floor(max(0.0,time-max(0.0,delta))*rate+0.0001);
    float shift = firstFrame ? 1.0 : clamp(now-before,0.0,grid.y);
    if (cell.y >= shift) {
        if (firstFrame) return vec4(0.0);
        vec2 uv = (cell + vec2(0.5,0.5-shift))/size;
        return vec4(maker_slit_previous(uv),1.0);
    }

    float angle=radians(SLIT_ANGLE);
    vec2 axis = vec2(cos(angle),sin(angle));
    vec2 perpendicular = vec2(-axis.y,axis.x);
    float along = 1.08*((cell.x+0.5)/grid.x-0.5);
    vec2 p = along*axis + SLIT_OFFSET*perpendicular;
    vec2 aspect = vec2(size.y/max(size.x,1.0),1.0);
    vec2 center = 0.5 + p*aspect;
    vec2 halfWidth = 0.5*perpendicular*SLIT_WIDTH*aspect;
    vec3 light = vec3(0.0);
    for (int tap=-1;tap<=1;++tap) {
        vec2 uv = center+float(tap)*halfWidth;
        if (all(greaterThanEqual(uv,vec2(0.0))) && all(lessThanEqual(uv,vec2(1.0)))) {
            light = max(light,maker_slit_source(uv));
        }
    }
    return vec4(clamp(light,0.0,1.0),1.0);
}

#ifdef MAKER_ISF_SLIT_SCAN
vec4 maker_isf_history_update(vec2 pixel) {
    return maker_slit_update(pixel,RENDERSIZE,TIME,TIMEDELTA,FRAMEINDEX==0);
}
#else
void mainImage(out vec4 color, in vec2 pixel) {
    color = maker_slit_update(pixel,iResolution.xy,iTime,iTimeDelta,iFrame==0);
}
#endif
