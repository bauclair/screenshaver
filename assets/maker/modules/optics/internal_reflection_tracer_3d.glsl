// Bounded Whitted-style transport with a single continued internal path.
float maker_glass_ID_distance(vec3 position) {
    return FIELD_EXPRESSION;
}

vec3 maker_glass_ID_environment(vec3 direction) {
    return max(ENVIRONMENT_EXPRESSION, vec3(0.0));
}

float maker_glass_ID_edge(vec3 position) {
    return abs(EDGE_EXPRESSION);
}

vec3 maker_glass_ID_normal(vec3 p, float epsilon, vec3 fallback) {
    vec2 e = vec2(epsilon, 0.0);
    vec3 gradient = vec3(
        maker_glass_ID_distance(p + e.xyy) - maker_glass_ID_distance(p - e.xyy),
        maker_glass_ID_distance(p + e.yxy) - maker_glass_ID_distance(p - e.yxy),
        maker_glass_ID_distance(p + e.yyx) - maker_glass_ID_distance(p - e.yyx)
    );
    float gradientSquared = dot(gradient, gradient);
    return gradientSquared > 1e-12 ? gradient * inversesqrt(gradientSquared) : fallback;
}

float maker_glass_ID_fresnel(float cosine, float ior) {
    float ratio = (ior - 1.0) / (ior + 1.0);
    float normalReflectance = ratio * ratio;
    return normalReflectance + (1.0 - normalReflectance) * pow(1.0 - clamp(cosine, 0.0, 1.0), 5.0);
}

bool maker_glass_ID_march(vec3 origin, vec3 direction, float limit, float epsilon,
                          int stepLimit, bool sampleEdge, out float distance, out float edgeEnergy) {
    distance = 0.0;
    edgeEnergy = 0.0;
    float width = max(u_nID_edge_width, 0.001);
    for(int stepIndex = 0; stepIndex < 48; ++stepIndex) {
        if (stepIndex >= stepLimit) break;
        vec3 position = origin + direction * distance;
        float separation = abs(maker_glass_ID_distance(position));
        if (separation <= epsilon) return true;
        float advance = max(separation * 0.7, epsilon);
        if (distance + advance > limit) break;
        if (sampleEdge) {
            float edgeDistance = maker_glass_ID_edge(position + direction * (advance * 0.5));
            edgeEnergy += exp(-edgeDistance / width) * advance;
        }
        distance += advance;
    }
    return false;
}

vec3 maker_glass_ID_render(vec2 uv) {
    vec3 origin = vec3(0.0, 0.0, u_nID_camera_z);
    vec3 direction = normalize(vec3(uv, 1.0));
    float epsilon = clamp(u_nID_epsilon, 0.0005, 0.02);
    float distanceLimit = clamp(u_nID_max_distance, 2.0, 40.0);
    float ior = clamp(u_nID_ior, 1.0, 2.4);
    int bounceLimit = int(clamp(floor(u_nID_bounces + 0.5), 1.0, 6.0));
    vec3 extinction = max(u_nID_absorption, 0.0) * (vec3(1.0) - clamp(u_nID_tint, 0.0, 1.0));
    float distance;
    float edgeEnergy;
    vec3 radiance = vec3(0.0);
    vec3 throughput = vec3(1.0);
    float remaining = distanceLimit;

    // An outside camera gets a reflected environment ray plus one transmitted path.
    if (maker_glass_ID_distance(origin) >= 0.0) {
        if (!maker_glass_ID_march(origin, direction, remaining, epsilon, 48, false, distance, edgeEnergy))
            return maker_glass_ID_environment(direction);
        vec3 hit = origin + direction * distance;
        vec3 normal = maker_glass_ID_normal(hit, 2.0 * epsilon, -direction);
        if (dot(normal, direction) > 0.0) normal = -normal;
        float fresnel = maker_glass_ID_fresnel(-dot(normal, direction), ior);
        vec3 transmitted = refract(direction, normal, 1.0 / ior);
        if (dot(transmitted, transmitted) < 1e-8)
            return maker_glass_ID_environment(reflect(direction, normal));
        radiance = fresnel * maker_glass_ID_environment(reflect(direction, normal));
        throughput *= 1.0 - fresnel;
        direction = normalize(transmitted);
        origin = hit - normal * (3.0 * epsilon);
        remaining -= distance + 3.0 * epsilon;
    }

    // At each interior hit, accumulate the outgoing transmission and follow only
    // the reflected branch. Total internal reflection keeps the entire branch.
    for(int bounce = 0; bounce < 6; ++bounce) {
        if (bounce >= bounceLimit || remaining <= epsilon
            || max(max(throughput.r, throughput.g), throughput.b) < 0.003) break;
        bool hitBoundary = maker_glass_ID_march(origin, direction, remaining, epsilon, 32,
            HAS_EDGE && u_nID_edge_strength > 0.0, distance, edgeEnergy);
        radiance += throughput * exp(-extinction * (0.5 * distance))
            * max(u_nID_edge_color, vec3(0.0)) * max(u_nID_edge_strength, 0.0) * edgeEnergy;
        if (!hitBoundary) break;
        throughput *= exp(-extinction * distance);
        vec3 hit = origin + direction * distance;
        vec3 outward = maker_glass_ID_normal(hit, 2.0 * epsilon, direction);
        if (dot(outward, direction) < 0.0) outward = -outward;
        vec3 exitDirection = refract(direction, -outward, ior);
        if (dot(exitDirection, exitDirection) >= 1e-8) {
            float fresnel = maker_glass_ID_fresnel(dot(outward, direction), ior);
            radiance += throughput * (1.0 - fresnel) * maker_glass_ID_environment(normalize(exitDirection));
            throughput *= fresnel;
        }
        direction = normalize(reflect(direction, outward));
        origin = hit - outward * (3.0 * epsilon);
        remaining -= distance + 3.0 * epsilon;
    }

    return radiance;
}
