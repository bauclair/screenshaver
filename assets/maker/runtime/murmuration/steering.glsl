vec3 unit(vec3 v) { return v / max(length(v), 1e-6); }

void flockSteer(int member, int count, float time, float dt, out vec4 nextPosition, out vec4 nextVelocity) {
    vec3 position = flockPosition(member);
    vec3 velocity = flockVelocity(member);
    float distances[7];
    int nearest[7];
    for (int k = 0; k < 7; ++k) {
        distances[k] = 1e20;
        nearest[k] = 0;
    }

    vec3 separation = vec3(0.0);
    vec3 center = vec3(0.0);
    for (int i = 0; i < count; ++i) {
        vec3 other = flockPosition(i);
        center += other;
        if (i == member) continue;
        vec3 offset = other - position;
        float d2 = dot(offset, offset);
        if (d2 < 0.0484) {
            float d = sqrt(d2);
            separation -= offset / max(d, 1e-5) * (1.0 - d / 0.22);
        }
        if (d2 >= distances[6]) continue;
        for (int k = 0; k < 7; ++k) {
            if (d2 < distances[k]) {
                for (int j = 6; j > k; --j) {
                    distances[j] = distances[j-1];
                    nearest[j] = nearest[j-1];
                }
                distances[k] = d2;
                nearest[k] = i;
                break;
            }
        }
    }
    center /= float(count);

    vec3 alignment = vec3(0.0), cohesion = vec3(0.0);
    for (int k = 0; k < 7; ++k) {
        alignment += flockVelocity(nearest[k]);
        cohesion += flockPosition(nearest[k]) - position;
    }
    vec3 heading = unit(velocity);
    vec3 steering = 2.7 * (unit(alignment) - heading)
                  + 1.1 * cohesion / 7.0 + 2.1 * separation;
    // Vary the side and strength of a localized push between passes.
    float phase = mod(time, 7.0);
    float side = mod(floor(time / 7.0), 2.0) < 0.5 ? 1.0 : -1.0;
    vec3 relative = position - center;
    float impulse = smoothstep(0.0, 0.45, phase) * (1.0 - smoothstep(0.6, 1.3, phase));
    float edge = smoothstep(0.35, 0.8, relative.z * side)
               * smoothstep(-0.15, 0.55, relative.x);
    steering += vec3(-0.2, 0.65, -side) * (2.7 * impulse * edge);
    // Keep the flock in view with a soft boundary and coherent low-frequency motion.
    float home = smoothstep(0.9, 2.8, length(center));
    steering -= unit(center) * home * 1.5;
    steering -= unit(relative) * smoothstep(1.6, 2.7, length(relative)) * 0.9;
    steering += 0.24 * sin(1.3 * position.yzx + time * vec3(0.61, 0.43, -0.53));
    steering -= heading * dot(heading, steering);
    steering *= min(1.0, 2.8 / max(length(steering), 1e-5));
    vec3 newHeading = unit(heading + dt * steering);
    float speed = mix(length(velocity), 0.92, 1.0 - exp(-2.3 * dt));
    vec3 newVelocity = newHeading * speed;
    nextPosition = vec4(position + newVelocity * dt, 1.0);
    nextVelocity = vec4(newVelocity, clamp(dot(steering, vec3(-heading.z, 0.0, heading.x)), -1.0, 1.0));
}
