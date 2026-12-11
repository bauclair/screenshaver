vec3 chamberSample(sampler2D image, vec2 uv) {
    if (any(lessThan(uv, vec2(0.0))) || any(greaterThan(uv, vec2(1.0)))) return vec3(0.0);
    ivec2 size = textureSize(image, 0);
    vec2 p = clamp(uv * vec2(size) - 0.5, vec2(0.0), vec2(size - 1));
    ivec2 a = ivec2(p), b = min(a + 1, size - 1);
    vec2 f = fract(p);
    return mix(mix(texelFetch(image, a, 0).rgb, texelFetch(image, ivec2(b.x,a.y), 0).rgb, f.x),
               mix(texelFetch(image, ivec2(a.x,b.y), 0).rgb, texelFetch(image, b, 0).rgb, f.x), f.y);
}

vec3 chamberHue(vec3 rgb, float angle) {
    const vec3 axis = vec3(0.577350269);
    float c = cos(angle), s = sin(angle);
    return max(vec3(0.0), rgb*c + cross(axis,rgb)*s + axis*dot(axis,rgb)*(1.0-c));
}

void mainImage(out vec4 color, in vec2 pixel) {
    vec2 uv = pixel / max(iResolution.xy, vec2(1.0));
    vec2 aspect = vec2(iResolution.x / max(iResolution.y, 1.0), 1.0);
    vec2 p = (uv - 0.5) * aspect;
    float radius = length(p);
    float angle = abs(p.x) < 0.000001 ? sign(p.y)*1.570796327 : atan(p.y,p.x);
    float sector = 6.283185307 / CHAMBER_MIRRORS;
    float folded = CHAMBER_MIRRORS < 1.5 ? angle
                 : abs(mod(angle + 0.5*sector, sector) - 0.5*sector);
    vec2 sourcePoint = radius * vec2(cos(folded), sin(folded));
    vec3 emitter = clamp(chamberSample(iChannel0, sourcePoint/aspect + 0.5), 0.0, 1.0);
    // Suppress a dim background so the echoes do not accumulate into a flat wash.
    emitter = max(vec3(0.0), (emitter - 0.025) / 0.975);

    float dt = makerFeedbackStep();
    float turn = radians(CHAMBER_TWIST) * dt;
    vec2 previous = mat2(cos(turn), sin(turn), -sin(turn), cos(turn)) * p / pow(CHAMBER_ZOOM, dt);
    vec3 echo = iFrame == 0 ? vec3(0.0) : chamberSample(iChannel1, previous/aspect + 0.5);
    echo = chamberHue(echo, radians(CHAMBER_HUE) * dt) * pow(CHAMBER_RETENTION, dt);
    vec3 injection = 1.0 - pow(1.0 - clamp(emitter * CHAMBER_GAIN, 0.0, 0.98), vec3(dt));
    color = vec4(clamp(echo + injection * (1.0 - echo), 0.0, 1.0), 1.0);
}
