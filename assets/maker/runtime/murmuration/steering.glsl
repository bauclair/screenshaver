vec3 unit(vec3 v) { return v / max(length(v), 1e-6); }

void fishSchoolSteer(int member, int count, float time, float dt,
                     out vec4 nextPosition, out vec4 nextVelocity) {
    vec3 position = flockPosition(member);
    vec3 velocity = flockVelocity(member);
    vec3 center = vec3(0.0), alignment = vec3(0.0);
    vec3 cohesion = vec3(0.0), separation = vec3(0.0);
    float neighbors = 0.0;
    float radiusSquared = flock_fish_perception * flock_fish_perception;
    for (int i = 0; i < count; ++i) {
        vec3 neighbor = flockPosition(i);
        center += neighbor;
        if (i == member) continue;
        vec3 offset = neighbor - position;
        float d2 = dot(offset, offset);
        if (d2 >= radiusSquared) continue;
        alignment += flockVelocity(i);
        cohesion += offset;
        neighbors += 1.0;
        if (d2 < 0.0324) {
            float d = sqrt(d2);
            separation -= offset / max(d, 1e-5) * (1.0 - d / 0.18);
        }
    }
    center /= float(count);
    vec3 toCenter = center - position;
    vec3 heading = length(velocity) > 1e-5 ? unit(velocity) : vec3(1.0, 0.0, 0.0);
    vec3 steering = cohesion / max(neighbors, 1.0) + 1.8 * separation;
    if (neighbors > 0.0 && dot(alignment, alignment) > 1e-8) {
        steering += 1.55 * (unit(alignment) - heading);
    }
    // Global milling is gentle inside the school and bounded at its edge.
    steering += flock_fish_milling * cross(vec3(0.0, 1.0, 0.0), toCenter)
                / max(0.85, length(toCenter));
    steering += toCenter * (0.33 + smoothstep(0.8, 2.0, length(toCenter)));
    steering -= 1.1 * center * smoothstep(0.65, 2.0, length(center));
    steering.y -= 0.85 * position.y;
    steering += 0.11 * sin(position.zxy * 1.7 + vec3(0.28, 0.31, -0.33) * time);
    steering *= min(1.0, 3.2 / max(length(steering), 1e-5));

    vec3 next = velocity + steering * dt;
    next.y *= pow(0.95, 60.0 * dt);
    float cruise = mix(length(next), 0.78, 1.0 - exp(-2.0 * dt));
    next = (length(next) > 1e-5 ? unit(next) : heading) * clamp(cruise, 0.25, 1.1);
    nextPosition = vec4(position + next * dt, 1.0);
    nextVelocity = vec4(next, clamp(dot(steering, vec3(-heading.z, 0.0, heading.x)), -1.0, 1.0));
}

float gravityRandom(inout uint seed) {
    seed = seed * 1664525u + 1013904223u;
    return float(seed >> 8u) / 16777216.0;
}

void gravityInitialState(int member, out vec4 position, out vec4 velocity) {
    uint seed = uint(member) * 2654435761u + uint(flock_gravity_seed) + 3256u;
    float angle = 6.2831853 * gravityRandom(seed);
    float radius = mix(0.38, 1.8, sqrt(gravityRandom(seed)));
    float tilt = mix(-1.45, 1.45, gravityRandom(seed));
    float eccentricity = mix(0.65, 1.03, gravityRandom(seed));
    vec3 radial = vec3(cos(angle), sin(angle) * sin(tilt), sin(angle) * cos(tilt));
    vec3 tangent = vec3(-sin(angle), cos(angle) * sin(tilt), cos(angle) * cos(tilt));
    float inverse = inversesqrt(radius * radius + flock_gravity_softening * flock_gravity_softening);
    float circularSpeed = radius * sqrt(flock_gravity_strength * inverse * inverse * inverse);
    position = vec4(flock_gravity_center + radius * radial, 1.0);
    velocity = vec4(tangent * circularSpeed * eccentricity, 0.0);
}

void gravitySteer(int member, float time, out vec4 nextPosition, out vec4 nextVelocity) {
    vec4 initialPosition, initialVelocity;
    gravityInitialState(member, initialPosition, initialVelocity);
    vec3 position = initialPosition.xyz;
    vec3 velocity = initialVelocity.xyz;

    // Cosine time retraces the exact same trajectory on the return leg.
    // Each sample starts from the seed, so errors cannot accumulate across loops.
    float phase = fract(time / flock_gravity_loop);
    float trajectoryTime = 1.25 * (1.0 - cos(6.2831853 * phase));
    const float stepSize = 1.0 / 120.0;
    int steps = min(int(ceil(trajectoryTime / stepSize)), 300);
    float softSquared = flock_gravity_softening * flock_gravity_softening;
    for (int i = 0; i < steps; ++i) {
        float stepTime = min(stepSize, max(trajectoryTime - float(i) * stepSize, 0.0));
        vec3 towardCenter = flock_gravity_center - position;
        float inverse = inversesqrt(dot(towardCenter, towardCenter) + softSquared);
        velocity += towardCenter * (flock_gravity_strength * inverse * inverse * inverse * stepTime);
        position += velocity * stepTime;
    }
    // Point gravity preserves orbital angular momentum. Close the cloud with
    // a shared envelope so every orbit meets the attractor at the turnaround.
    float distanceScale = clamp(1.0 - trajectoryTime / 2.5, 0.0, 1.0);
    nextPosition = vec4(mix(flock_gravity_center, position, distanceScale), 1.0);
    // Preserve the sprite orientation when the path reverses.
    nextVelocity = vec4(velocity, 0.0);
}

void flockSteer(int member, int count, float time, float dt, out vec4 nextPosition, out vec4 nextVelocity) {
    if (flock_gravity != 0) {
        gravitySteer(member, time, nextPosition, nextVelocity);
        return;
    }
    if (flock_fish_school != 0) {
        fishSchoolSteer(member, count, time, dt, nextPosition, nextVelocity);
        return;
    }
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
