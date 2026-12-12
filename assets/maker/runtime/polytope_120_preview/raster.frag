#version 330 core
uniform vec2 u_resolution;
uniform float u_size, u_thickness;
uniform vec3 u_near_color, u_far_color, u_background;
flat in vec3 segmentA;
flat in vec3 segmentB;
out vec4 fragColor;

void main() {
    vec2 point = (gl_FragCoord.xy - 0.5 * u_resolution) / max(u_resolution.y, 1.0);
    vec2 delta = segmentB.xy - segmentA.xy;
    float length2 = dot(delta, delta);
    float along = length2 > 1e-10 * u_size * u_size
        ? clamp(dot(point - segmentA.xy, delta) / length2, 0.0, 1.0)
        : (segmentA.z > segmentB.z ? 0.0 : 1.0);
    float distanceToEdge = length(point - mix(segmentA.xy, segmentB.xy, along));
    float aa = 0.8 / max(u_resolution.y, 1.0);
    float radius = u_size * u_thickness;
    float coverage = 1.0 - smoothstep(max(radius - aa, 0.0), radius + aa, distanceToEdge);
    if (coverage <= 0.0) discard;

    float z = mix(segmentA.z, segmentB.z, along);
    float rank = z - 2.1 * (1.0 - coverage);
    gl_FragDepth = (1.0 - rank) / 4.2;
    vec3 color = mix(u_far_color, u_near_color, smoothstep(0.05, 0.95, 0.5 + 0.5 * z));
    fragColor = vec4(clamp(mix(u_background, color, coverage), 0.0, 1.0), 1.0);
}
