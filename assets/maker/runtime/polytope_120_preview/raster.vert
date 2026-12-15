uniform vec2 u_resolution;
uniform float u_size, u_configuration, u_thickness, u_spin, u_yaw, u_tilt, u_time;
flat out vec3 segmentA;
flat out vec3 segmentB;

void main() {
    const int graphs[10] = int[10](0, 1, 1, 1, 2, 2, 3, 3, 3, 4);
    const int starts[5] = int[5](0, 600, 960, 1560, 1920);
    int graph = graphs[int(u_configuration)];
    uint edge = maker_cell_edges[starts[graph] + gl_InstanceID / 2];
    float side = (gl_InstanceID & 1) == 0 ? 1.0 : -1.0;
    float clock = 6.283185307 * u_time * u_spin;
    vec2 xw = maker_cell_sincos(0.38 + clock);
    vec2 yz = maker_cell_sincos(-0.21 + clock * 0.63);
    vec2 yaw = maker_cell_sincos(radians(u_yaw));
    vec2 tilt = maker_cell_sincos(radians(u_tilt));
    segmentA = side * maker_cell_rotate(maker_cell_vertex(edge & 1023u), xw, yz, yaw, tilt).xyz;
    segmentB = side * maker_cell_rotate(maker_cell_vertex(edge >> 10u), xw, yz, yaw, tilt).xyz;
    segmentA.xy *= u_size;
    segmentB.xy *= u_size;

    // Rasterize a narrow strip around each edge, including both round caps.
    vec2 delta = segmentB.xy - segmentA.xy;
    float length2 = dot(delta, delta);
    vec2 axis = length2 > 1e-12 ? delta * inversesqrt(length2) : vec2(1.0, 0.0);
    vec2 normal = vec2(-axis.y, axis.x);
    float pad = u_size * u_thickness + 0.8 / max(u_resolution.y, 1.0);
    vec2 end = (gl_VertexID & 1) == 0 ? segmentA.xy - axis * pad : segmentB.xy + axis * pad;
    vec2 corner = end + normal * (gl_VertexID < 2 ? -pad : pad);
    gl_Position = vec4(2.0 * corner * vec2(u_resolution.y / u_resolution.x, 1.0), 0.0, 1.0);
}
