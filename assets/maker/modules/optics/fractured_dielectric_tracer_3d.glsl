float maker_fracture_ID_shell(vec3 position) {
    return FIELD_EXPRESSION;
}

vec3 maker_fracture_ID_background(vec3 direction) {
    return max(ENVIRONMENT_EXPRESSION, vec3(0.0));
}

// Exact distance to a finite circular slab, expressed in its local coordinates.
float maker_fracture_ID_disk(vec3 p, vec3 normal, float depth, float radius, float halfGap) {
    float plane = dot(p, normal) - depth;
    float radial = length(p - (plane + depth) * normal);
    vec2 q = vec2(radial - radius, abs(plane) - halfGap);
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0);
}

float maker_fracture_ID_gap(vec3 p, vec3 axis, float epsilon) {
    if (u_nID_gap <= 0.0) return 1e6;
    float halfGap = max(0.5 * u_nID_gap, 4.0 * epsilon);
    float radius = max(0.02, u_nID_fracture_radius);
    float first = maker_fracture_ID_disk(p, axis, u_nID_fracture_offset, radius, halfGap);
    if (u_nID_planes < 1.5) return first;
    vec3 secondAxis = normalize(vec3(-axis.y, axis.x, 0.45));
    return min(first, maker_fracture_ID_disk(p, secondAxis, -u_nID_fracture_offset, radius, halfGap));
}

float maker_fracture_ID_medium(vec3 p, vec3 axis, float epsilon) {
    return max(maker_fracture_ID_shell(p), -maker_fracture_ID_gap(p, axis, epsilon));
}

vec3 maker_fracture_ID_normal(vec3 p, vec3 axis, float epsilon, vec3 fallback) {
    vec2 e = vec2(epsilon, 0.0);
    vec3 gradient = vec3(
        maker_fracture_ID_medium(p + e.xyy, axis, epsilon) - maker_fracture_ID_medium(p - e.xyy, axis, epsilon),
        maker_fracture_ID_medium(p + e.yxy, axis, epsilon) - maker_fracture_ID_medium(p - e.yxy, axis, epsilon),
        maker_fracture_ID_medium(p + e.yyx, axis, epsilon) - maker_fracture_ID_medium(p - e.yyx, axis, epsilon));
    float norm = dot(gradient, gradient);
    return norm > 1e-12 ? gradient * inversesqrt(norm) : fallback;
}

vec3 maker_fracture_ID_render(vec2 uv) {
    vec3 origin = vec3(0.0, 0.0, u_nID_camera_z);
    vec3 direction = normalize(vec3(uv * 1.4, 1.0));
    float angle = radians(u_nID_fracture_angle);
    vec3 axis = normalize(vec3(cos(angle), sin(angle), 0.68));
    float epsilon = clamp(u_nID_epsilon, 0.0005, 0.01);
    float ior = clamp(u_nID_ior, 1.0, 2.4);
    vec3 extinction = max(u_nID_absorption, 0.0) * (1.0 - clamp(u_nID_tint, 0.0, 1.0));
    vec3 result = vec3(0.0);
    vec3 throughput = vec3(1.0);
    float remaining = clamp(u_nID_max_distance, 2.0, 40.0);
    bool hasBranch = false;
    vec3 branchOrigin = origin, branchDirection = direction, branchWeight = vec3(0.0);
    float branchRemaining = 0.0;

    for(int pathIndex = 0; pathIndex < 2; ++pathIndex) {
        if (pathIndex == 1) {
            if (!hasBranch) break;
            origin = branchOrigin;
            direction = branchDirection;
            throughput = branchWeight;
            remaining = branchRemaining;
        }
        for(int hitIndex = 0; hitIndex < 8; ++hitIndex) {
            if (remaining <= epsilon || max(max(throughput.r, throughput.g), throughput.b) < 0.004) break;
            bool inside = maker_fracture_ID_medium(origin, axis, epsilon) < 0.0;
            float t = 0.0;
            bool hit = false;
            for(int stepIndex = 0; stepIndex < 40; ++stepIndex) {
                float distance = abs(maker_fracture_ID_medium(origin + t * direction, axis, epsilon));
                if (distance <= epsilon) {
                    hit = true;
                    break;
                }
                float advance = max(0.75 * distance, 0.5 * epsilon);
                if (t + advance > remaining) break;
                t += advance;
            }
            if (!hit) {
                if (maker_fracture_ID_shell(origin) > epsilon)
                    result += throughput * maker_fracture_ID_background(direction);
                break;
            }

            vec3 p = origin + t * direction;
            remaining -= t + 3.0 * epsilon;
            if (inside) throughput *= exp(-extinction * t);
            bool crack = -maker_fracture_ID_gap(p, axis, epsilon) > maker_fracture_ID_shell(p);
            vec3 geometric = maker_fracture_ID_normal(p, axis, epsilon, -direction);
            if (dot(geometric, direction) > 0.0) geometric = -geometric;
            vec3 blend = sin(p.yzx * 29.0 + p.zxy * 17.0);
            blend -= geometric * dot(blend, geometric);
            vec3 normal = crack ? normalize(geometric + clamp(u_nID_normal_blend, 0.0, 0.35) * blend) : geometric;
            if (dot(normal, direction) >= 0.0) normal = geometric;

            float eta = inside ? ior : 1.0 / ior;
            vec3 transmitted = refract(direction, normal, eta);
            vec3 reflected = reflect(direction, normal);
            if (dot(reflected, geometric) <= 0.0
                || (dot(transmitted, transmitted) > 1e-8 && dot(transmitted, geometric) >= 0.0)) {
                normal = geometric;
                reflected = reflect(direction, normal);
                transmitted = refract(direction, normal, eta);
            }
            if (dot(transmitted, transmitted) < 1e-8) {
                direction = reflected;
                origin = p + geometric * (3.0 * epsilon);
                continue;
            }

            float ratio = (ior - 1.0) / (ior + 1.0);
            float normalReflectance = ratio * ratio;
            // For glass-to-air, use the transmitted angle near the critical angle.
            float cosine = inside ? abs(dot(transmitted, normal)) : abs(dot(direction, normal));
            float fresnel = normalReflectance + (1.0 - normalReflectance)
                * pow(1.0 - clamp(cosine, 0.0, 1.0), 5.0);
            if (abs(ior - 1.0) < 1e-5) fresnel = 0.0;
            if (!crack && !inside) {
                result += throughput * fresnel * maker_fracture_ID_background(reflected);
            } else if (crack && !hasBranch && fresnel > 0.004) {
                hasBranch = true;
                branchOrigin = p + geometric * (3.0 * epsilon);
                branchDirection = reflected;
                branchWeight = throughput * fresnel;
                branchRemaining = remaining;
            }
            throughput *= 1.0 - fresnel;
            direction = normalize(transmitted);
            origin = p - geometric * (3.0 * epsilon);
            if (!crack && inside) {
                result += throughput * maker_fracture_ID_background(direction);
                break;
            }
        }
    }
    return result;
}
