const float vortexTau = 6.28318530718;

float vortexRandom(float index, float salt) {
    vec3 q = fract(vec3(index + 1.0, salt, VORTEX_SEED) * vec3(0.1031, 0.11369, 0.13787));
    q += dot(q, q.yzx + 19.19);
    return fract((q.x + q.y) * q.z);
}

vec2 vortexTangent(vec2 p) { return vec2(-p.y, p.x); }

vec2 vortexDirection(float angle) { return vec2(cos(angle), sin(angle)); }

float vortexOrbitRadius(float index) {
    float spread = vortexRandom(index, 11.9);
    if (VORTEX_PRESET == 2) return mix(0.49, 0.69, spread);
    if (spread < 0.34) return mix(0.045, 0.18, sqrt(spread / 0.34));
    return mix(0.32, 0.71, (spread - 0.34) / 0.66);
}

vec2 vortexFilament(float index, float time) {
    float cluster = floor(5.0 * vortexRandom(index, 5.3));
    float phase = cluster * vortexTau / 5.0;
    float offset = vortexTau * vortexRandom(index, 9.2);
    float spread = mix(0.06, 0.94, vortexRandom(index, 11.9));
    float u = spread + 0.18 * sin(0.43 * time + offset) * sin(3.14159265 * spread);

    // Five curved strands breathe independently, reaching inward and then pulling apart.
    float opening = 0.5 + 0.5 * sin(0.39 * time + phase * 2.0);
    float rotation = 0.26 * VORTEX_SPIN * sin(0.21 * time + phase);
    float bend = 0.93 * sin(0.31 * time + phase) * u;
    float angle = phase + rotation + bend + 0.12 * sin(7.0 * u - 0.52 * time + phase);
    float radius = mix(0.055 + 0.21 * opening, 0.70 + 0.08 * sin(0.29 * time + phase), u);
    vec2 direction = vortexDirection(angle);
    float width = 0.026 * sin(offset + 0.73 * time) * (0.5 + 0.5 * u);
    return radius * direction + width * vortexTangent(direction);
}

vec4 vortexInitial(float index) {
    if (VORTEX_PRESET == 1) return vec4(vortexFilament(index, 0.0), vec2(0.0));
    vec2 radial = vortexDirection(vortexTau * vortexRandom(index, 3.7));
    float radius = vortexOrbitRadius(index);
    return vec4(radial * radius, vortexTangent(radial) * 0.28 * VORTEX_SPIN);
}

vec2 vortexPresetForce(float index, vec4 state, float time) {
    if (VORTEX_PRESET == 1) {
        vec2 target = vortexFilament(index, time);
        return 12.0 * (target - state.xy) - 3.6 * state.zw;
    }
    float radius = length(state.xy);
    vec2 radial = radius > 0.0001 ? state.xy / radius :
        vortexDirection(vortexTau * vortexRandom(index, 3.7));
    vec2 tangent = vortexTangent(radial);
    float targetRadius = vortexOrbitRadius(index);
    if (VORTEX_PRESET == 2) {
        targetRadius += 0.034 * sin(0.43 * time + vortexTau * vortexRandom(index, 9.2));
    }
    float orbitSpeed = 0.28 * VORTEX_SPIN * (0.65 + 0.35 * targetRadius);
    float radialForce = 12.0 * (targetRadius - radius) - 3.2 * dot(state.zw, radial);
    float tangentialForce = 1.8 * (orbitSpeed - dot(state.zw, tangent));
    return radialForce * radial + tangentialForce * tangent;
}

vec4 vortexUpdate(vec2 pixel, float frame, float dt) {
    vec2 cell = floor(pixel);
    // This reserved state texel advances on the same fractional clock as the particles.
    // All phase frequencies are integer multiples of 0.01, so wrapping is continuous.
    float time = frame < 0.5 ? 0.0 : mod(vortexRead(vec2(31.0)).x + dt, 100.0 * vortexTau);
    if (all(equal(cell, vec2(31.0)))) return vec4(time, 0.0, 0.0, 1.0);
    float index = cell.x + 32.0 * cell.y;
    if (cell.x >= 32.0 || index >= float(VORTEX_COUNT)) return vec4(0.0);
    if (frame < 0.5) return vortexInitial(index);
    vec4 state = vortexRead(cell);
    if (dt <= 0.0) return state;
    vec2 force = vec2(0.0);
    for (int member = 0; member < VORTEX_COUNT; ++member) {
        if (float(member) == index) continue;
        float other = float(member);
        vec2 delta = vortexRead(vec2(mod(other, 32.0), floor(other / 32.0))).xy - state.xy;
        float rr = dot(delta, delta);
        float near = 1.0 / (rr + 0.0036);
        float attraction = VORTEX_ATTRACTION / (rr + 0.065);
        float repulsion = VORTEX_REPULSION * 0.09 * near * near;
        float spin = VORTEX_SPIN * 0.23 * near * (rr * near);
        force += (attraction - repulsion) * delta + spin * vortexTangent(delta);
    }
    force *= 0.55 / float(VORTEX_COUNT);
    force += vortexPresetForce(index, state, time);
    float distanceFromCenter = length(state.xy);
    force -= state.xy * (0.10 + 32.0 * max(distanceFromCenter - 0.76, 0.0));
    vec2 velocity = (state.zw + force * dt) * exp(-VORTEX_DAMPING * dt);
    velocity *= min(1.0, 1.25 / max(length(velocity), 0.001));
    vec2 position = state.xy + velocity * dt;
    if (length(position) > 0.94) {
        vec2 radial = normalize(position);
        position = radial * 0.94;
        velocity -= radial * (1.6 * max(dot(velocity, radial), 0.0));
    }
    return vec4(position, velocity);
}
