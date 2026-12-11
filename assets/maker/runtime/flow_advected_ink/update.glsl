// Two pigments transported by a periodic, divergence-free flow.
vec2 inkVelocity(vec2 p, float time) {
    vec2 q = 6.2831853 * p;
    float a = q.x + 0.7 * sin(time * 0.43);
    float b = q.y - time * 0.29;
    float c = 2.0 * q.x + q.y + time * 0.31;
    return vec2(sin(a) * cos(b), -cos(a) * sin(b))
         + INK_SWIRL * 0.32 * vec2(cos(c), -2.0 * cos(c));
}

vec2 inkRead(vec2 p, ivec2 size) {
    vec2 cell = fract(p) * vec2(size) - 0.5;
    ivec2 a = (ivec2(floor(cell)) + size) % size;
    ivec2 b = (a + 1) % size;
    vec2 f = fract(cell);
    return mix(mix(texelFetch(iChannel0, a, 0).rg,
                   texelFetch(iChannel0, ivec2(b.x, a.y), 0).rg, f.x),
               mix(texelFetch(iChannel0, ivec2(a.x, b.y), 0).rg,
                   texelFetch(iChannel0, b, 0).rg, f.x), f.y);
}

float inkEmitter(vec2 p, vec2 center, float angle, float width) {
    vec2 d = fract(p - center + 0.5) - 0.5;
    vec2 axis = vec2(cos(angle), sin(angle));
    vec2 q = vec2(dot(d, axis) * 0.45, dot(d, vec2(-axis.y, axis.x)));
    return exp(-dot(q, q) / (width * width));
}

void mainImage(out vec4 color, in vec2 pixel) {
    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(256));
    color = vec4(0.0, 0.0, 0.0, 1.0);
    if (any(greaterThanEqual(ivec2(pixel), size))) return;

    vec2 p = pixel / vec2(size);
    float dt = makerFeedbackStep();
    float time = makerFeedbackTime(30.0, 65536.0);
    float phase = (time + INK_PHASE) * 0.8;
    vec2 first = vec2(0.5) + 0.23 * vec2(cos(phase), sin(phase * 1.3));
    vec2 second = vec2(0.5) - 0.24 * vec2(sin(phase * 0.8), cos(phase));
    vec2 pigment = vec2(inkEmitter(p, first, phase, INK_WIDTH),
                        inkEmitter(p, second, -phase, INK_WIDTH));
    if (iFrame == 0) {
        color.rg = 0.75 * pigment;
        return;
    }

    float stepSize = INK_SPEED * 0.012 * dt;
    vec2 midpoint = p - 0.5 * stepSize * inkVelocity(p, time + INK_PHASE);
    vec2 departure = p - stepSize * inkVelocity(midpoint, time + INK_PHASE);
    color.rg = clamp(pow(INK_RETENTION, dt) * inkRead(departure, size) + 0.14 * dt * pigment, 0.0, 1.0);
}
