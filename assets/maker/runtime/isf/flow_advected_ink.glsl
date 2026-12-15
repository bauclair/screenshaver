// Two pigments transported by a periodic, divergence-free flow.
vec2 inkVelocity(vec2 p, float time) {
    vec2 q = 6.2831853 * p;
    float a = q.x + 0.7 * sin(time * 0.43);
    float b = q.y - time * 0.29;
    float c = 2.0 * q.x + q.y + time * 0.31;
    return vec2(sin(a) * cos(b), -cos(a) * sin(b))
         + INK_SWIRL * 0.32 * vec2(cos(c), -2.0 * cos(c));
}

vec2 inkRead(vec2 p) {
    vec2 grid = fract(p) * maker_isf_feedback_size - 0.5;
    vec2 a = mod(floor(grid), maker_isf_feedback_size);
    vec2 b = mod(a + 1.0, maker_isf_feedback_size);
    vec2 f = fract(grid);
    return mix(mix(maker_isf_feedback_read(a), maker_isf_feedback_read(vec2(b.x, a.y)), f.x),
               mix(maker_isf_feedback_read(vec2(a.x, b.y)), maker_isf_feedback_read(b), f.x), f.y);
}

float inkEmitter(vec2 p, vec2 center, float angle, float width) {
    vec2 d = fract(p - center + 0.5) - 0.5;
    vec2 axis = vec2(cos(angle), sin(angle));
    vec2 q = vec2(dot(d, axis) * 0.45, dot(d, vec2(-axis.y, axis.x)));
    return exp(-dot(q, q) / (width * width));
}

vec2 maker_isf_feedback_step(vec2 cell, vec2 pixel, float tick, bool reset) {
    vec2 p = pixel / maker_isf_feedback_size;
    float time = mod(tick / 30.0, 65536.0);
    float phase = (time + INK_PHASE) * 0.8;
    vec2 first = vec2(0.5) + 0.23 * vec2(cos(phase), sin(phase * 1.3));
    vec2 second = vec2(0.5) - 0.24 * vec2(sin(phase * 0.8), cos(phase));
    vec2 pigment = vec2(inkEmitter(p, first, phase, INK_WIDTH),
                        inkEmitter(p, second, -phase, INK_WIDTH));
    if (reset) return 0.75 * pigment;
    float stepSize = INK_SPEED * 0.012;
    vec2 midpoint = p - 0.5 * stepSize * inkVelocity(p, time + INK_PHASE);
    vec2 departure = p - stepSize * inkVelocity(midpoint, time + INK_PHASE);
    return clamp(INK_RETENTION * inkRead(departure) + 0.14 * pigment, 0.0, 1.0);
}
