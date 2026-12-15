vec4 makerFishSprite(vec2 p) {
    float body = length((p - vec2(0.12, 0.0)) / vec2(0.70, 0.31));
    float tailWidth = max(0.015, 0.92 * (-p.x - 0.48));
    float tail = max(abs(p.y) / tailWidth, abs(p.x + 0.75) / 0.24);
    float alpha = 1.0 - smoothstep(0.76, 1.0, min(body, tail));
    vec3 scales = mix(vec3(0.13, 0.42, 0.57), vec3(0.80, 0.94, 0.98),
                      1.0 - smoothstep(-0.26, 0.27, p.y));
    float eye = 1.0 - smoothstep(0.044, 0.085, length(p - vec2(0.53, 0.085)));
    return vec4(mix(scales, vec3(0.025, 0.056, 0.10), eye) * alpha, alpha);
}
