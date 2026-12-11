void mainImage(out vec4 color, in vec2 pixel) {
    ivec2 cell = ivec2(pixel);
    vec3 source = texelFetch(iChannel0, cell, 0).rgb;
    vec3 light = clamp((source - TRAIL_BLACK) / (1.0 - TRAIL_BLACK), 0.0, 1.0);
    vec3 history = iFrame == 0 ? vec3(0.0) : texelFetch(iChannel1, cell, 0).rgb;
    // Peak hold preserves narrow strokes without brightening stationary pixels.
    color = vec4(max(light, pow(TRAIL_RETENTION, makerFeedbackStep()) * history), 1.0);
}
