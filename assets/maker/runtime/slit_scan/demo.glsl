void mainImage(out vec4 color, in vec2 pixel) {
    vec2 p = (pixel - 0.5*iResolution.xy) / max(iResolution.y,1.0);
    float radius = length(p);
    float angle = atan(p.y, p.x + 1e-7);
    float phase = 7.0*(angle - 0.29*iTime);
    float curve = 0.26 + 0.106*cos(phase) + 0.020*cos(2.0*phase + 0.45);
    float aa = max(0.004, 1.4 / max(iResolution.y,1.0));
    float core = 1.0-smoothstep(0.0, aa, abs(radius - curve));
    float echo = 1.0-smoothstep(0.0, aa, abs(radius - curve - 0.029));
    color = vec4(core*vec3(0.26,0.85,1.0) + echo*vec3(0.62,0.18,0.43), 1.0);
}
