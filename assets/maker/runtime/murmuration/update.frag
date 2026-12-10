#version 330 core
uniform sampler2D positions, velocities;
uniform int width, count;
uniform float time, dt;
layout(location=0) out vec4 nextPosition;
layout(location=1) out vec4 nextVelocity;

ivec2 address(int i) { return ivec2(i % width, i / width); }
vec3 flockPosition(int member) { return texelFetch(positions, address(member), 0).xyz; }
vec3 flockVelocity(int member) { return texelFetch(velocities, address(member), 0).xyz; }
void flockSteer(int member, int count, float time, float dt, out vec4 nextPosition, out vec4 nextVelocity);

void main() {
    ivec2 cell = ivec2(gl_FragCoord.xy);
    int member = cell.y * width + cell.x;
    if (member >= count) {
        nextPosition = vec4(0.0);
        nextVelocity = vec4(0.0);
        return;
    }
    flockSteer(member, count, time, dt, nextPosition, nextVelocity);
}
