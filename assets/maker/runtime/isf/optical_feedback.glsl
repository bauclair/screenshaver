bool maker_isf_chamber_inside(vec2 uv) {
    return all(greaterThanEqual(uv, vec2(0.0))) && all(lessThanEqual(uv, vec2(1.0)));
}

vec3 maker_isf_chamber_hue(vec3 rgb, float angle) {
    const vec3 axis = vec3(0.577350269);
    float c = cos(angle), s = sin(angle);
    return max(vec3(0.0), rgb*c + cross(axis,rgb)*s + axis*dot(axis,rgb)*(1.0-c));
}

vec3 maker_isf_history_step(vec2 uv) {
    vec2 aspect = vec2(RENDERSIZE.x / max(RENDERSIZE.y, 1.0), 1.0);
    vec2 p = (uv - 0.5) * aspect;
    float radius = length(p);
    float angle = abs(p.x) < 0.000001 ? sign(p.y)*1.570796327 : atan(p.y,p.x);
    float sector = 6.283185307 / CHAMBER_MIRRORS;
    float folded = CHAMBER_MIRRORS < 1.5 ? angle
                 : abs(mod(angle + 0.5*sector, sector) - 0.5*sector);
    vec2 sourceUv = radius * vec2(cos(folded), sin(folded)) / aspect + 0.5;
    vec3 emitter = maker_isf_chamber_inside(sourceUv) ? IMG_NORM_PIXEL(makerIsfEmitter, sourceUv).rgb : vec3(0.0);
    emitter = clamp((emitter - 0.025) / 0.975, 0.0, 1.0);

    float turn = radians(CHAMBER_TWIST);
    vec2 previous = mat2(cos(turn), sin(turn), -sin(turn), cos(turn)) * p / CHAMBER_ZOOM;
    vec2 oldUv = previous / aspect + 0.5;
    vec3 echo = FRAMEINDEX != 0 && maker_isf_chamber_inside(oldUv)
              ? IMG_NORM_PIXEL(makerIsfHistory, oldUv).rgb : vec3(0.0);
    echo = maker_isf_chamber_hue(echo, radians(CHAMBER_HUE)) * CHAMBER_RETENTION;
    echo = floor(clamp(echo, 0.0, 1.0) * 255.0) / 255.0;
    vec3 injection = clamp(emitter * CHAMBER_GAIN, 0.0, 0.98);
    return clamp(echo + injection * (1.0 - echo), 0.0, 1.0);
}
