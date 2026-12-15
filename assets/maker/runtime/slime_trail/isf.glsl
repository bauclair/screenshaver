// Exact texel centers for feedback; interpolate only when drawing the image.
vec2 maker_isf_slime_read(vec2 cell) {
    vec2 texel = (mod(cell, vec2(128.0)) + vec2(0.5)) / 128.0;
    return IMG_NORM_PIXEL(makerSlimeTrails, texel).rg;
}
vec2 maker_isf_slime_sample(vec2 position) {
    vec2 uv = position * vec2(RENDERSIZE.y / max(RENDERSIZE.x, 1.0), 1.0) + 0.5;
    vec2 grid = clamp(uv * 128.0 - 0.5, 0.0, 127.0);
    vec2 a = floor(grid), b = min(a + 1.0, 127.0), f = fract(grid);
    return mix(mix(maker_isf_slime_read(a), maker_isf_slime_read(vec2(b.x, a.y)), f.x),
               mix(maker_isf_slime_read(vec2(a.x, b.y)), maker_isf_slime_read(b), f.x), f.y);
}

const float maker_slime_tau = 6.28318530718;

// Match Maker's nominal 30 Hz live preview. Hold the saved state on
// display frames that do not cross a simulation tick boundary.
float maker_slime_tick(float time) {
    return floor(max(time, 0.0) * 30.0 + 0.0001);
}
bool maker_slime_advance(float tick) {
    return tick > maker_slime_tick(TIME - max(TIMEDELTA, 0.0));
}

float maker_slime_random(vec2 p) {
    vec3 q = fract(vec3(p, makerSlimeSeed) * vec3(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yzx + 19.19);
    return fract((q.x + q.y) * q.z);
}
vec2 maker_slime_direction(float angle) {
    return vec2(cos(angle), sin(angle));
}
float maker_slime_sense(vec2 uv) {
    vec2 field = maker_isf_slime_read(floor(fract(uv) * 128.0));
    return field.r * (1.0 - 1.9 * field.r) - 0.85 * field.g;
}
vec4 maker_isf_slime_agents(vec2 pixel) {
    vec2 cell = floor(pixel);
    float index = cell.x + 8.0 * cell.y;
    vec2 texel = (cell + vec2(0.5)) / 8.0;
    vec4 previous = IMG_NORM_PIXEL(makerSlimeAgents, texel);
    if (FRAMEINDEX == 0 || previous.a < 0.5) {
        vec2 jitter = vec2(maker_slime_random(vec2(index, 1.0)),
                           maker_slime_random(vec2(index, 2.0)));
        return vec4((cell + 0.15 + 0.7 * jitter) / 8.0,
                    maker_slime_random(vec2(index, 3.0)), 1.0);
    }
    float tick = maker_slime_tick(TIME);
    if (!maker_slime_advance(tick)) return previous;
    float frame = tick - 1.0;
    if (mod(frame, 9.0) == 0.0 && mod(floor(frame / 9.0), 64.0) == index) {
        float epoch = mod(floor(frame / 576.0), 4096.0) + 1.0;
        vec2 uv = vec2(maker_slime_random(vec2(index + 64.0, epoch)),
                       maker_slime_random(vec2(index + 128.0, epoch)));
        return vec4(uv, maker_slime_random(vec2(index + 192.0, epoch)), 1.0);
    }
    float angle = previous.z * maker_slime_tau;
    float ahead = maker_slime_sense(previous.xy + makerSlimeSensor * maker_slime_direction(angle));
    float left = maker_slime_sense(previous.xy + makerSlimeSensor * maker_slime_direction(angle + 0.65));
    float right = maker_slime_sense(previous.xy + makerSlimeSensor * maker_slime_direction(angle - 0.65));
    float steer = max(left, right) > ahead + 0.0001 ? sign(left - right) : 0.0;
    float jitter = 2.0 * maker_slime_random(vec2(index, mod(tick, 4096.0))) - 1.0;
    angle = mod(angle + makerSlimeTurn * steer + 0.12 * jitter, maker_slime_tau);
    return vec4(fract(previous.xy + makerSlimeSpeed * maker_slime_direction(angle)), angle / maker_slime_tau, 1.0);
}
vec4 maker_isf_slime_trails(vec2 pixel) {
    vec2 cell = floor(pixel);
    vec2 previous = vec2(0.0);
    if (FRAMEINDEX != 0) {
        previous = maker_isf_slime_read(cell);
        if (!maker_slime_advance(maker_slime_tick(TIME))) {
            return vec4(previous, 0.0, 1.0);
        }
        float neighbor = 0.25 * (maker_isf_slime_read(cell + vec2(1, 0)).r
            + maker_isf_slime_read(cell - vec2(1, 0)).r
            + maker_isf_slime_read(cell + vec2(0, 1)).r
            + maker_isf_slime_read(cell - vec2(0, 1)).r);
        previous.r = makerSlimeRetention * mix(previous.r, neighbor, makerSlimeDiffusion);
        previous.g *= 0.90;
    }
    vec2 uv = pixel / 128.0;
    const float radius = 1.75 / 128.0;
    float deposit = 0.0, visits = 0.0;
    for (int i = 0; i < 64; ++i) {
        float index = float(i);
        vec2 agentCell = vec2(mod(index, 8.0), floor(index / 8.0));
        vec2 texel = (agentCell + vec2(0.5)) / 8.0;
        vec2 agent = IMG_NORM_PIXEL(makerSlimeAgents, texel).xy;
        vec2 delta = fract(uv - agent + 0.5) - 0.5;
        float footprint = 1.0 - smoothstep(0.0, radius * radius, dot(delta, delta));
        deposit = max(deposit, footprint);
        visits += footprint;
    }
    // Round down so low values continue to decay in an 8-bit target.
    vec2 field = clamp(previous + vec2(0.32 * deposit, 0.11 * visits), 0.0, 1.0);
    return vec4(floor(field * 255.0) / 255.0, 0.0, 1.0);
}
