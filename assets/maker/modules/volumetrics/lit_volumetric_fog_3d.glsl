float maker_lit_fog_ID_density(vec3 position) {
    return clamp(DENSITY_EXPRESSION, 0.0, 16.0);
}

float maker_lit_fog_ID_occluder(vec3 position) {
    return OCCLUDER_EXPRESSION;
}

float maker_lit_fog_ID_light(vec3 position, vec3 toLight, float extinction, int samples) {
    if (samples == 0) return 1.0;
    float distance = clamp(u_nID_shadow_distance, 0.0, 20.0);
    if (distance <= 0.0) return 1.0;
    if (HAS_OCCLUDER) {
        float travelled = 0.0;
        for(int stepIndex = 0; stepIndex < 12; ++stepIndex) {
            if (travelled >= distance) break;
            float clearance = maker_lit_fog_ID_occluder(position + toLight * travelled);
            if (clearance <= 0.002) return 0.0;
            travelled += max(clearance * 0.8, 0.001);
        }
    }
    float stepSize = distance / float(samples);
    float opticalDepth = 0.0;
    for(int sampleIndex = 0; sampleIndex < 6; ++sampleIndex) {
        if (sampleIndex >= samples) break;
        opticalDepth += maker_lit_fog_ID_density(position + toLight * ((float(sampleIndex) + 0.5) * stepSize));
    }
    return exp(-min(opticalDepth * extinction * stepSize, 80.0));
}

void maker_lit_fog_ID_integrate(vec3 origin, vec3 ray, vec3 toLight, vec3 lightColor,
                              float stopDistance, out vec3 fogLight, out float transmittance) {
    fogLight = vec3(0.0);
    transmittance = 1.0;
    float extent = clamp(u_nID_distance, 0.0, 40.0);
    if (stopDistance >= 0.0) extent = min(extent, stopDistance);
    float lengthSquared = dot(ray, ray);
    if (extent <= 0.0 || lengthSquared <= 1e-10) return;
    vec3 direction = ray * inversesqrt(lengthSquared);
    float lightLengthSquared = dot(toLight, toLight);
    vec3 lightDirection = lightLengthSquared > 1e-10
        ? toLight * inversesqrt(lightLengthSquared) : vec3(0.0, 1.0, 0.0);
    float anisotropy = clamp(u_nID_anisotropy, -0.8, 0.8);
    float cosine = clamp(dot(direction, lightDirection), -1.0, 1.0);
    float phaseDenominator = max(1.0 + anisotropy * anisotropy - 2.0 * anisotropy * cosine, 0.04);
    // Henyey–Greenstein scaled so an isotropic medium has unit response.
    float phase = (1.0 - anisotropy * anisotropy) / (phaseDenominator * sqrt(phaseDenominator));
    float extinction = clamp(u_nID_extinction, 0.0, 6.0);
    float ambient = clamp(u_nID_ambient, 0.0, 1.0);
    float albedo = clamp(u_nID_albedo, 0.0, 1.0);
    vec3 incident = max(lightColor, vec3(0.0)) * clamp(u_nID_light_gain, 0.0, 8.0);
    int samples = int(clamp(floor(u_nID_samples + 0.5), 4.0, 24.0));
    int shadowSamples = int(clamp(floor(u_nID_shadow_samples + 0.5), 0.0, 6.0));
    float stepSize = extent / float(samples);

    for(int stepIndex = 0; stepIndex < 24; ++stepIndex) {
        if (stepIndex >= samples || transmittance < 0.002) break;
        vec3 position = origin + direction * ((float(stepIndex) + 0.5) * stepSize);
        float opacity = 1.0 - exp(-min(maker_lit_fog_ID_density(position) * extinction * stepSize, 80.0));
        if (opacity <= 0.0) continue;
        float visibility = maker_lit_fog_ID_light(position, lightDirection, extinction, shadowSamples);
        fogLight += transmittance * opacity * albedo * incident * (ambient + phase * visibility);
        transmittance *= 1.0 - opacity;
    }
}
