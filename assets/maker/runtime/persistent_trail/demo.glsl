void mainImage(out vec4 color, in vec2 pixel) {
    vec2 p = (pixel - 0.5 * iResolution.xy) / max(iResolution.y, 1.0);
    float t = iTime * 1.5;
    vec3 light = vec3(0.0);
    for (int i = 0; i < 3; ++i) {
        float phase = 2.0943951 * float(i);
        vec2 head = vec2(0.29 * sin(t + phase), 0.25 * sin(1.7 * t - phase));
        vec3 pigment = 0.58 + 0.42 * cos(phase + vec3(0.0, 2.1, 4.2));
        vec2 delta = p - head;
        light += pigment * exp(-dot(delta, delta) * 8500.0);
    }
    color = vec4(min(light, 1.0), 1.0);
}
