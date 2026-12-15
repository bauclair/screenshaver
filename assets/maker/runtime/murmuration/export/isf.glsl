// Four 32x32 planes: position high/low and velocity high/low.
// Positions use +/-8 and velocities +/-2. Position alpha marks initialized state.
vec4 maker_isf_flock_read(int member, float plane) {
    float index = float(member);
    vec2 uv = (vec2(mod(index, 32.0) + plane * 32.0, floor(index / 32.0)) + 0.5)
              / vec2(128.0, 32.0);
    return IMG_NORM_PIXEL(makerFlockState, uv);
}
vec4 maker_isf_flock_unpack(int member, bool velocity) {
    float plane = velocity ? 2.0 : 0.0;
    vec4 hi = maker_isf_flock_read(member, plane);
    vec4 lo = maker_isf_flock_read(member, plane + 1.0);
    vec4 code = floor(hi * 255.0 + 0.5) * 256.0 + floor(lo * 255.0 + 0.5);
    vec4 value = code / 65535.0 * 2.0 - 1.0;
    if (velocity) return vec4(value.xyz * 2.0, value.w);
    return vec4(value.xyz * 8.0, hi.a);
}
vec3 maker_isf_flock_position(int member) { return maker_isf_flock_unpack(member, false).xyz; }
vec3 maker_isf_flock_velocity(int member) { return maker_isf_flock_unpack(member, true).xyz; }

// The GLSL ES 1.00 port of flockSteer is emitted here.
vec3 maker_isf_flock_unit(vec3 v) { return v / max(length(v), 1e-6); }

#if FLOCK_FISH == 1
void fishSchoolSteer(int member, int count, float time, float dt,
                     out vec4 nextPosition, out vec4 nextVelocity) {
    vec3 position = maker_isf_flock_position(member);
    vec3 velocity = maker_isf_flock_velocity(member);
    vec3 center = vec3(0.0), alignment = vec3(0.0);
    vec3 cohesion = vec3(0.0), separation = vec3(0.0);
    float neighbors = 0.0;
    float radiusSquared = flock_fish_perception * flock_fish_perception;
    for (int i = 0; i < FLOCK_COUNT; ++i) {
        vec3 neighbor = maker_isf_flock_position(i);
        center += neighbor;
        if (i == member) continue;
        vec3 offset = neighbor - position;
        float d2 = dot(offset, offset);
        if (d2 >= radiusSquared) continue;
        alignment += maker_isf_flock_velocity(i);
        cohesion += offset;
        neighbors += 1.0;
        if (d2 < 0.0324) {
            float d = sqrt(d2);
            separation -= offset / max(d, 1e-5) * (1.0 - d / 0.18);
        }
    }
    center /= float(count);
    vec3 toCenter = center - position;
    vec3 heading = length(velocity) > 1e-5 ? maker_isf_flock_unit(velocity) : vec3(1.0, 0.0, 0.0);
    vec3 steering = cohesion / max(neighbors, 1.0) + 1.8 * separation;
    if (neighbors > 0.0 && dot(alignment, alignment) > 1e-8) {
        steering += 1.55 * (maker_isf_flock_unit(alignment) - heading);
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
    next = (length(next) > 1e-5 ? maker_isf_flock_unit(next) : heading) * clamp(cruise, 0.25, 1.1);
    nextPosition = vec4(position + next * dt, 1.0);
    nextVelocity = vec4(next, clamp(dot(steering, vec3(-heading.z, 0.0, heading.x)), -1.0, 1.0));
}

#elif FLOCK_GRAVITY == 0
void maker_isf_flock_steer(int member, int count, float time, float dt, out vec4 nextPosition, out vec4 nextVelocity) {
    vec3 position = maker_isf_flock_position(member);
    vec3 velocity = maker_isf_flock_velocity(member);
    float distances[7];
    int nearest[7];
    for (int k = 0; k < 7; ++k) {
        distances[k] = 1e20;
        nearest[k] = 0;
    }

    vec3 separation = vec3(0.0);
    vec3 center = vec3(0.0);
    for (int i = 0; i < 1024; ++i) {
        if (i >= count) break;
        vec3 other = maker_isf_flock_position(i);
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
                for (int j = 6; j > 0; --j) {
                    if (j <= k) break;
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
        alignment += maker_isf_flock_velocity(nearest[k]);
        cohesion += maker_isf_flock_position(nearest[k]) - position;
    }
    vec3 heading = maker_isf_flock_unit(velocity);
    vec3 steering = 2.7 * (maker_isf_flock_unit(alignment) - heading)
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
    steering -= maker_isf_flock_unit(center) * home * 1.5;
    steering -= maker_isf_flock_unit(relative) * smoothstep(1.6, 2.7, length(relative)) * 0.9;
    steering += 0.24 * sin(1.3 * position.yzx + time * vec3(0.61, 0.43, -0.53));
    steering -= heading * dot(heading, steering);
    steering *= min(1.0, 2.8 / max(length(steering), 1e-5));
    vec3 newHeading = maker_isf_flock_unit(heading + dt * steering);
    float speed = mix(length(velocity), 0.92, 1.0 - exp(-2.3 * dt));
    vec3 newVelocity = newHeading * speed;
    nextPosition = vec4(position + newVelocity * dt, 1.0);
    nextVelocity = vec4(newVelocity, clamp(dot(steering, vec3(-heading.z, 0.0, heading.x)), -1.0, 1.0));
}

#endif

float maker_isf_flock_random(float member, float salt) {
    vec3 q = fract(vec3(member, salt + FLOCK_SEED_HI, FLOCK_SEED_LO)
                 * vec3(0.1031, 0.1030, 0.0973) + vec3(0.31, 0.27, 0.73));
    q += dot(q, q.yzx + 19.19);
    return fract((q.x + q.y) * q.z);
}
#if FLOCK_GRAVITY == 1
void gravityInitialState(int member, out vec4 position, out vec4 velocity) {
    float angle = 6.2831853 * maker_isf_flock_random(float(member), 11.0);
    float radius = mix(0.38, 1.8, sqrt(maker_isf_flock_random(float(member), 12.0)));
    float tilt = mix(-1.45, 1.45, maker_isf_flock_random(float(member), 13.0));
    float eccentricity = mix(0.65, 1.03, maker_isf_flock_random(float(member), 14.0));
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
    int steps = int(min(ceil(trajectoryTime / stepSize), 300.0));
    float softSquared = flock_gravity_softening * flock_gravity_softening;
    for (int i = 0; i < 300; ++i) {
        if (i >= steps) break;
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

#endif

float maker_isf_flock_tick(float time) {
    return floor(max(time, 0.0) * 30.0 + 0.0001);
}
vec4 maker_isf_flock_state(vec2 pixel) {
    vec2 cell = floor(pixel);
    float plane = floor(cell.x / 32.0);
    int member = int(mod(cell.x, 32.0) + cell.y * 32.0);
    if (member >= FLOCK_COUNT) return vec4(0.0);
    float tick = maker_isf_flock_tick(TIME);
    bool reset = FRAMEINDEX == 0 || maker_isf_flock_read(member, 0.0).a < 0.5;
    if (!reset && (FLOCK_SPEED == 0.0 || (FLOCK_GRAVITY == 0 && tick <= maker_isf_flock_tick(TIME - max(TIMEDELTA, 0.0))))) {
        return maker_isf_flock_read(member, plane);
    }
    vec4 position, velocity;
#if FLOCK_GRAVITY == 1
    gravitySteer(member, max(TIME, 0.0) * FLOCK_SPEED, position, velocity);
#else
    if (reset) {
        float id = float(member);
        float x = maker_isf_flock_random(id, 1.0) + maker_isf_flock_random(id, 2.0) - 1.0;
        float y = maker_isf_flock_random(id, 3.0) + maker_isf_flock_random(id, 4.0) - 1.0;
        float z = maker_isf_flock_random(id, 5.0) + maker_isf_flock_random(id, 6.0) - 1.0;
        position = vec4(1.5*x - 1.15, 0.48*y, 0.95*z, 1.0);
        velocity = vec4(0.92, 0.12*y, 0.12*z, 0.0);
    } else {
#if FLOCK_FISH == 1
        fishSchoolSteer(member, FLOCK_COUNT, (tick / 30.0) * FLOCK_SPEED,
                         FLOCK_SPEED / 30.0, position, velocity);
#else
        maker_isf_flock_steer(member, FLOCK_COUNT, (tick / 30.0) * FLOCK_SPEED,
                   FLOCK_SPEED / 30.0, position, velocity);
#endif
    }
#endif
    vec4 value = plane < 2.0 ? vec4(position.xyz / 8.0, 1.0) : vec4(velocity.xyz / 2.0, velocity.w);
    vec4 code = floor(clamp(value * 0.5 + 0.5, 0.0, 1.0) * 65535.0 + 0.5);
    vec4 hi = floor(code / 256.0);
    return (mod(plane, 2.0) == 0.0 ? hi : code - 256.0 * hi) / 255.0;
}

vec3 maker_isf_flock_view(vec3 p) {
    float a = radians(FLOCK_YAW);
    float c = cos(a), s = sin(a);
    vec3 r = vec3(c*p.x+s*p.z,p.y,-s*p.x+c*p.z);
    return vec3(r.x,0.966*r.y-0.259*r.z,0.259*r.y+0.966*r.z);
}
vec4 maker_isf_flock_project(vec3 position) {
    vec3 p = maker_isf_flock_view(position);
    float scale = 0.175 * 6.5 / max(2.0, 6.5 + p.z);
#if FLOCK_GRAVITY == 1
    vec2 center = 0.265 * p.xy;
#else
    vec2 center = p.xy * scale;
#endif
    float radius = FLOCK_RADIUS * (FLOCK_CUSTOM_SHAPE == 0 && FLOCK_APPEARANCE == 0 ? 1.0 : 1.875);
    return vec4(center, radius * scale, clamp(0.8 - p.z*0.13, 0.34, 1.0));
}

// 64x16 spatial tiles, each 1/16 of the output height in normalized coordinates.
// Each atlas texel covers 32 members, with one byte per RGBA component.
vec4 maker_isf_flock_tiles(vec2 pixel) {
    vec2 cell = floor(pixel);
    float group = mod(cell.x, float(FLOCK_GROUPS));
    vec2 low = vec2(floor(cell.x / float(FLOCK_GROUPS)), cell.y) / 16.0 - vec2(2.0, 0.5);
    vec2 high = low + 0.0625;
    vec4 mask = vec4(0.0);
    for (int i = 0; i < 32; ++i) {
        int member = int(group * 32.0) + i;
        if (member >= FLOCK_COUNT) break;
        if (maker_isf_flock_read(member, 0.0).a < 0.5) continue;
        vec4 projected = maker_isf_flock_project(maker_isf_flock_position(member));
        // Some hosts bind previous-frame textures for every pass. Pad the
        // tile test to cover one step of motion between state and tile data.
        float radius = projected.z * 1.415 + 0.045;
        vec2 delta = projected.xy - clamp(projected.xy, low, high);
        if (dot(delta, delta) > radius * radius) continue;
        float bit = exp2(mod(float(i), 8.0));
        if (i < 8) mask.r += bit;
        else if (i < 16) mask.g += bit;
        else if (i < 24) mask.b += bit;
        else mask.a += bit;
    }
    return mask / 255.0;
}
vec4 maker_isf_flock_member(int member, vec2 p) {
    vec4 projected = maker_isf_flock_project(maker_isf_flock_position(member));
    vec2 local = (p - projected.xy) / max(projected.z, 1e-6);
#if FLOCK_GRAVITY == 1
    local.x *= RENDERSIZE.x / max(RENDERSIZE.y, 1.0);
#endif
    if (dot(local, local) > 2.0) return vec4(0.0);
    float d = length(local);
    if (FLOCK_APPEARANCE != 0 || FLOCK_CUSTOM_SHAPE != 0) {
        vec4 motion = maker_isf_flock_unpack(member, true);
        vec2 forward = maker_isf_flock_view(motion.xyz).xy;
        forward = length(forward) > 1e-5 ? normalize(forward) : vec2(1.0, 0.0);
        local = vec2(dot(local, forward), dot(local, vec2(-forward.y, forward.x)));
#if FLOCK_CUSTOM_SHAPE == 1
        if (any(greaterThan(abs(local), vec2(1.0)))) return vec4(0.0);
        vec2 uv = 0.5 + 0.5 * local;
        vec3 rgb = IMG_NORM_PIXEL(makerFlockStamp, uv).rgb;
        return vec4(rgb, dot(rgb, vec3(0.2126, 0.7152, 0.0722))) * projected.w;
#elif FLOCK_FISH == 1
        return makerFishSprite(local) * projected.w;
#else
        float wing = abs(local.y);
        float sweep = local.x + 0.65 * wing + 0.25 * motion.w * local.y;
        float body = length(local / vec2(0.75, 0.14));
        float wings = max(wing / 0.88, abs(sweep) / (0.23 - 0.12 * min(wing, 1.0)));
        d = min(body, wings);
#endif
    }
    return vec4((1.0 - smoothstep(0.72, 1.0, d)) * projected.w);
}

vec4 maker_isf_flock_sample(vec2 p) {
#if FLOCK_GRAVITY == 1
    p.x *= RENDERSIZE.y / max(RENDERSIZE.x, 1.0);
#endif
    vec2 tile = floor((p + vec2(2.0, 0.5)) * 16.0);
    if (any(lessThan(tile, vec2(0.0))) || any(greaterThanEqual(tile, vec2(64.0, 16.0)))) return vec4(0.0);
    vec4 coverage = vec4(0.0);
    for (int group = 0; group < 32; ++group) {
        if (group >= FLOCK_GROUPS) break;
        vec2 uv = (vec2(tile.x * float(FLOCK_GROUPS) + float(group), tile.y) + 0.5)
                  / vec2(64.0 * float(FLOCK_GROUPS), 16.0);
        vec4 mask = IMG_NORM_PIXEL(makerFlockTiles, uv);
        mask = floor(mask * 255.0 + 0.5);
        if (all(equal(mask, vec4(0.0)))) continue;
        for (int byteIndex = 0; byteIndex < 4; ++byteIndex) {
            float bits = mask[byteIndex];
            for (int bit = 0; bit < 8; ++bit) {
                if (bits < 0.5) break;
                int member = group * 32 + byteIndex * 8 + bit;
                if (member < FLOCK_COUNT && mod(bits, 2.0) > 0.5) {
                    coverage = max(coverage, maker_isf_flock_member(member, p));
                }
                bits = floor(bits * 0.5);
            }
        }
    }
    return coverage;
}
