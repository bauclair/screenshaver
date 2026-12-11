float textBlockBounce(float t, float seed) {
    float leg = floor(t);
    float f = fract(t);
    float a = fract(sin(leg * 17.13 + seed * 3.57) * 43758.5453);
    // Warp each leg without moving its endpoints or reversing inside it.
    f += (a - 0.5) * 1.15 * f * (1.0 - f);
    return mix(f, 1.0 - f, mod(leg, 2.0)) * 2.0 - 1.0;
}

// A horizon and two studio light panels evaluated in reflection space.
vec3 textBlockChrome(vec3 normal, float roughness) {
    vec3 reflected = reflect(vec3(0.0, 0.0, -1.0), normal);
    float r = clamp(roughness, 0.0, 1.0);
    float blur = mix(0.025, 0.47, r * r);
    float sky = smoothstep(-blur, blur, reflected.y + 0.08);
    vec3 color = mix(vec3(0.085, 0.075, 0.067), vec3(0.49, 0.58, 0.71), sky);
    float stripe = 1.0 - smoothstep(0.035, 0.035 + blur,
                                     abs(reflected.y + 0.20 + 0.13 * reflected.x));
    float panel = 1.0 - smoothstep(0.045, 0.045 + blur,
                                    abs(reflected.x + 0.48 - 0.17 * reflected.y));
    color += mix(0.84, 0.32, r) * (stripe * vec3(1.0, 0.92, 0.78)
                                  + 0.8 * panel * vec3(0.79, 0.89, 1.0));
    return clamp(color, 0.0, 1.0);
}
