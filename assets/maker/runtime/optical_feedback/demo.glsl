void mainImage(out vec4 color, in vec2 pixel) {
    vec2 p = (pixel - 0.5*iResolution.xy) / max(iResolution.y,1.0);
    float t = mod(iTime, 62.831853) * 0.4;
    vec3 rgb = vec3(0.0);
    for (int i=0; i<3; ++i) {
        float n = float(i);
        vec2 center = vec2(0.12 + 0.09*n + 0.036*cos(t+n),
                           0.045 + 0.029*n + 0.014*sin(t+n*1.7));
        vec2 q = p - center;
        float ring = exp(-abs(length(q) - 0.021 - 0.004*n)*245.0);
        float hot = exp(-dot(q,q)*1800.0);
        vec3 tint = 0.57 + 0.43*cos(vec3(0.0,2.1,4.2) + n*1.85 + 0.25*t);
        rgb += tint * (0.68*ring + 0.37*hot);
    }
    color = vec4(clamp(rgb,0.0,1.0),1.0);
}
