#version 330 core
uniform sampler2D positions, velocities;
uniform int width, appearance, custom_shape, flock_gravity;
uniform float aspect, yaw, radius;
out vec2 local;
out float shade;
out float bank;

vec3 view(vec3 p) {
    float c = cos(yaw), s = sin(yaw);
    vec3 r = vec3(c*p.x+s*p.z,p.y,-s*p.x+c*p.z);
    return vec3(r.x,0.966*r.y-0.259*r.z,0.259*r.y+0.966*r.z);
}
void main() {
    ivec2 cell = ivec2(gl_InstanceID % width, gl_InstanceID / width);
    vec3 p = view(texelFetch(positions, cell, 0).xyz);
    vec4 motion = texelFetch(velocities, cell, 0);
    vec2 forward = view(motion.xyz).xy;
    forward = length(forward) > 1e-5 ? normalize(forward) : vec2(1.0, 0.0);
    vec2 wing = vec2(-forward.y, forward.x);
    local = vec2((gl_VertexID & 1) == 0 ? -1.0 : 1.0, gl_VertexID < 2 ? -1.0 : 1.0);
    float perspective = 6.5 / max(2.0, 6.5 + p.z);
    float size = radius * (custom_shape == 0 && appearance == 0 ? 1.0 : 1.875);
    vec2 point = p.xy + size * (local.x * forward + local.y * wing);
    gl_Position = vec4(point * perspective * 0.35 / vec2(aspect, 1.0), p.z * 0.12, 1.0);
    if (flock_gravity != 0) {
        // Fit the gravity cloud to normalized viewport coordinates. Keep the
        // local sprite offset aspect-correct so individual dots stay round.
        gl_Position.xy = 0.53 * p.xy
                       + (point - p.xy) * perspective * 0.35 / vec2(aspect, 1.0);
    }
    shade = clamp(0.8 - p.z * 0.13, 0.34, 1.0);
    bank = motion.w;
}
