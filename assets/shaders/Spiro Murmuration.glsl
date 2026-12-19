#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Live Murmuration Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Harmonic Radial Curve Accumulation — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":4,"module_id":"screenshaver.particles.live_murmuration_field_2d","name":"Live Murmuration Field 2D"},{"id":29,"module_id":"screenshaver.fields.harmonic_radial_curve_accumulation","name":"Harmonic Radial Curve Accumulation"}],"connections":[{"from":{"node":4,"id":"color","name":"Flock Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":29,"id":"color","name":"Color","ty":"vec3"},"to":{"node":4,"id":"member_shape","name":"Member Shape","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
uniform sampler2D iChannel0, iChannel1, iChannel2;
const float u_n4_member_count = 1.02391675e3;
const float u_n4_seed = 2.4965715e4;
const float u_n4_speed = 2e0;
const float u_n4_radius = 1e-1;
const float u_n4_yaw = 2.7714287e1;
const float u_n4_appearance = 0e0;
const float u_n29_radius = 4.5e-1;
const float u_n29_amplitude = 2e-1;
const float u_n29_frequency = 5e0;
const float u_n29_phase = 0e0;
const float u_n29_speed = 3e-1;
const float u_n29_width = 1.2e-2;
const float u_n29_softness = 8e-3;
const float u_n29_count = 1.2e1;
const float u_n29_spacing = 5e-1;
const float u_n29_hue_cycles = 1e0;
const float u_n29_gain = 6e-1;

float maker_twisted_ring(vec3 p,float radius,float w,float h,float twists,float fold){
 vec2 q=vec2(length(p.xz)-radius,p.y);float a=atan(p.x,p.z)*twists;
 mat2 r=mat2(cos(a),sin(a),-sin(a),cos(a));q=r*q;q.y=abs(q.y)-fold;
 vec2 d=abs(q)-vec2(w,h);return length(max(d,0.0))+min(max(d.x,d.y),0.0);
}
float maker_sequential_morph(float a,float b,float c,float d,float time,float hold){
 float t=mod(time,4.0);float f=clamp((fract(t)-hold)/max(1.0-hold,0.001),0.0,1.0);f=f*f*(3.0-2.0*f);
 return t<1.0?mix(a,b,f):t<2.0?mix(b,c,f):t<3.0?mix(c,d,f):mix(d,a,f);
}
vec3 maker_rotate_3d(vec3 p,float xy,float yz,float xz){
 mat2 a=mat2(cos(xy),sin(xy),-sin(xy),cos(xy));
 mat2 b=mat2(cos(yz),sin(yz),-sin(yz),cos(yz));
 mat2 c=mat2(cos(xz),sin(xz),-sin(xz),cos(xz));
 p.xy=a*p.xy;p.yz=b*p.yz;p.xz=c*p.xz;return p;
}
vec4 maker_sample_live_flock(sampler2D flock, vec2 p) {
    vec2 uv = p * vec2(u_resolution.y / max(u_resolution.x, 1.0), 1.0) + 0.5;
    if (any(lessThan(uv, vec2(0.0))) || any(greaterThan(uv, vec2(1.0)))) return vec4(0.0);
    return textureLod(flock, uv, 0.0);
}
vec3 maker_harmonic_radial_accumulate(vec2 q,float radius,float amplitude,float frequency,float phase,float width,float softness,float count,float spacing,float hueCycles,float gain){
 float r=length(q);
 float theta=r>1e-7?atan(q.y,q.x):0.0;
 float harmonic=floor(frequency+0.5)*theta;
 int n=int(clamp(floor(count+0.5),1.0,64.0));
 vec3 total=vec3(0.0);
 for(int k=0;k<64;++k){
  if(k>=n)break;
  float target=max(0.0,radius+amplitude*cos(harmonic+phase+float(k)*spacing));
  float weight=1.0-smoothstep(max(width,0.0),max(width,0.0)+max(softness,1e-5),abs(r-target));
  float hue=fract(float(k)/float(n)*hueCycles);
  vec3 rgb=clamp(abs(fract(vec3(hue)+vec3(0.0,0.6666667,0.3333333))*6.0-3.0)-1.0,0.0,1.0);
  total+=weight*rgb;
 }
 return total*max(gain,0.0);
}
#define FLOCK_CUSTOM_SHAPE 1
const int FLOCK_COUNT=1024;
const int FLOCK_APPEARANCE=0;
const uint FLOCK_SEED=24966u;
const float FLOCK_SPEED=2e0;
const float FLOCK_YAW=2.7714287e1;
const float FLOCK_RADIUS=1e-1;

ivec2 flockAddress(int index, int width) {
    return ivec2(index % width, index / width);
}

int flockGroups() { return (FLOCK_COUNT + 63) / 64; }

ivec2 flockTiles(vec2 size) { return (ivec2(size) + 31) / 32; }

vec3 flockView(vec3 p) {
    float a = radians(FLOCK_YAW);
    float c = cos(a), s = sin(a);
    vec3 r = vec3(c*p.x+s*p.z,p.y,-s*p.x+c*p.z);
    return vec3(r.x,0.966*r.y-0.259*r.z,0.259*r.y+0.966*r.z);
}

vec4 flockProject(vec3 position, vec2 size) {
    vec3 p = flockView(position);
    float perspective = 6.5 / max(2.0, 6.5 + p.z);
    float radius = FLOCK_RADIUS * (FLOCK_CUSTOM_SHAPE == 0 && FLOCK_APPEARANCE == 0 ? 1.0 : 1.875);
    float scale = perspective * 0.175 * size.y;
    return vec4(0.5 * size + p.xy * scale, radius * scale,
                clamp(0.8 - p.z * 0.13, 0.34, 1.0));
}

vec4 maker_sample_exported_flock(vec2 p) {
    ivec2 size = ivec2(u_resolution);
    ivec2 tiles = flockTiles(u_resolution);
    int groups = flockGroups();
    if (size.x * size.y < max(2 * FLOCK_COUNT, tiles.x * tiles.y * groups)) return vec4(0.0);
    vec2 pixel = p * u_resolution.y + 0.5 * u_resolution;
    if (any(lessThan(pixel, vec2(0.0))) || any(greaterThanEqual(pixel, u_resolution))) return vec4(0.0);
    ivec2 tile = ivec2(pixel) / 32;
    int offset = (tile.y * tiles.x + tile.x) * groups;
    vec4 coverage = vec4(0.0);
    for (int group = 0; group < groups; ++group) {
        uvec4 words = uvec4(texelFetch(iChannel1, flockAddress(offset + group, size.x), 0));
        if (all(equal(words, uvec4(0u)))) continue;
        for (int chunk = 0; chunk < 4; ++chunk) {
            uint bits = words[chunk];
            for (int bit = 0; bit < 16 && bits != 0u; ++bit, bits >>= 1u) {
                if ((bits & 1u) == 0u) continue;
                int member = group * 64 + chunk * 16 + bit;
                vec4 projected = flockProject(texelFetch(iChannel0, flockAddress(member, size.x), 0).xyz, u_resolution);
                vec2 local = (pixel - projected.xy) / max(projected.z, 1e-6);
                if (dot(local, local) > 2.0) continue;
                float d = length(local);
                if (FLOCK_APPEARANCE != 0 || FLOCK_CUSTOM_SHAPE != 0) {
                    vec4 motion = texelFetch(iChannel0, flockAddress(member + FLOCK_COUNT, size.x), 0);
                    vec2 forward = flockView(motion.xyz).xy;
                    forward = length(forward) > 1e-5 ? normalize(forward) : vec2(1.0, 0.0);
                    local = vec2(dot(local, forward), dot(local, vec2(-forward.y, forward.x)));
#if FLOCK_CUSTOM_SHAPE == 1
                    if (any(greaterThan(abs(local), vec2(1.0)))) continue;
                    vec2 square = vec2(min(u_resolution.x, u_resolution.y)) / u_resolution;
                    vec3 rgb = textureLod(iChannel2, 0.5 + 0.5 * local * square, 0.0).rgb;
                    coverage = max(coverage, vec4(rgb, dot(rgb, vec3(0.2126, 0.7152, 0.0722))) * projected.w);
                    continue;
#endif
                    float wing = abs(local.y);
                    float sweep = local.x + 0.65 * wing + 0.25 * motion.w * local.y;
                    float body = length(local / vec2(0.75, 0.14));
                    float wings = max(wing / 0.88, abs(sweep) / (0.23 - 0.12 * min(wing, 1.0)));
                    d = min(body, wings);
                }
                coverage = max(coverage, vec4((1.0 - smoothstep(0.72, 1.0, d)) * projected.w));
            }
        }
    }
    return coverage;
}

vec4 maker_flock_sample_4(vec2 p) { return maker_sample_exported_flock(p); }

// Screenshaver Maker export watermark
// Original SVG geometry, expressed in its 1024-unit coordinate system.
vec3 maker_wm_logo(vec2 p) {
    if (p.x<16.0 || p.y<16.0 || p.x>=1008.0 || p.y>=1008.0) return vec3(0.0);
    float s=p.x+p.y;
    float d=p.x-p.y;
    if ((s>=910.0 && s<=1122.0) || (s>=1008.0 && d>=28.0 && d<=222.0)) return vec3(0.0);
    float t=(p.y-16.0)/992.0;
    vec3 a=vec3(255.0,0.0,0.0), b=vec3(255.0,106.0,0.0), c=vec3(255.0,242.0,0.0);
    vec3 e=vec3(69.0,224.0,0.0), f=vec3(0.0,184.0,120.0), g=vec3(0.0,76.0,255.0);
    if(t<0.18) return mix(a,b,t/0.18)/255.0;
    if(t<0.42) return mix(b,c,(t-0.18)/0.24)/255.0;
    if(t<0.67) return mix(c,e,(t-0.42)/0.25)/255.0;
    if(t<0.84) return mix(e,f,(t-0.67)/0.17)/255.0;
    return mix(f,g,(t-0.84)/0.16)/255.0;
}
vec3 maker_wm_composite(vec3 base,vec2 pixel) {
    vec2 res=max(u_resolution,vec2(1.0));
    float shortSide=min(res.x,res.y);
    // Fixed pixel dimensions, reduced only to fit exceptionally tiny viewports.
    float margin=min(4.0,shortSide*0.125);
    float size=min(32.0,shortSide-2.0*margin);
    vec2 origin=vec2(res.x-margin-size,res.y-margin-size);
    vec2 local=(pixel-origin)/size;
    if(all(greaterThanEqual(local,vec2(0.0))) && all(lessThan(local,vec2(1.0)))) {
        return maker_wm_logo(vec2(local.x,1.0-local.y)*1024.0);
    }
    return base;
}
void main(){
  vec2 maker_uv=(gl_FragCoord.xy-u_viewport_origin-0.5*u_resolution)/max(u_resolution.y,1.0);
  vec3 v4_p1=maker_flock_sample_4(maker_uv).rgb;
  fragColor=vec4(clamp(v4_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
// Screenshaver-Multipass-v1: {"buffers":[{"channels":[{"buffer":0,"previous":true},null,null,null],"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform float screenshaverFeedbackStep;\nuniform int iFrame;\nuniform sampler2D iChannel0;\n#define FLOCK_CUSTOM_SHAPE 1\nconst int FLOCK_COUNT=1024;\nconst int FLOCK_APPEARANCE=0;\nconst uint FLOCK_SEED=24966u;\nconst float FLOCK_SPEED=2e0;\nconst float FLOCK_YAW=2.7714287e1;\nconst float FLOCK_RADIUS=1e-1;\n\nivec2 flockAddress(int index, int width) {\n    return ivec2(index % width, index / width);\n}\n\nint flockGroups() { return (FLOCK_COUNT + 63) / 64; }\n\nivec2 flockTiles(vec2 size) { return (ivec2(size) + 31) / 32; }\n\nvec3 flockView(vec3 p) {\n    float a = radians(FLOCK_YAW);\n    float c = cos(a), s = sin(a);\n    vec3 r = vec3(c*p.x+s*p.z,p.y,-s*p.x+c*p.z);\n    return vec3(r.x,0.966*r.y-0.259*r.z,0.259*r.y+0.966*r.z);\n}\n\nvec4 flockProject(vec3 position, vec2 size) {\n    vec3 p = flockView(position);\n    float perspective = 6.5 / max(2.0, 6.5 + p.z);\n    float radius = FLOCK_RADIUS * (FLOCK_CUSTOM_SHAPE == 0 && FLOCK_APPEARANCE == 0 ? 1.0 : 1.875);\n    float scale = perspective * 0.175 * size.y;\n    return vec4(0.5 * size + p.xy * scale, radius * scale,\n                clamp(0.8 - p.z * 0.13, 0.34, 1.0));\n}\n\n\nvec3 flockPosition(int member) {\n    return texelFetch(iChannel0, flockAddress(member, int(iResolution.x)), 0).xyz;\n}\nvec3 flockVelocity(int member) {\n    return texelFetch(iChannel0, flockAddress(member + FLOCK_COUNT, int(iResolution.x)), 0).xyz;\n}\n\nvec3 unit(vec3 v) { return v / max(length(v), 1e-6); }\n\nvoid flockSteer(int member, int count, float time, float dt, out vec4 nextPosition, out vec4 nextVelocity) {\n    vec3 position = flockPosition(member);\n    vec3 velocity = flockVelocity(member);\n    float distances[7];\n    int nearest[7];\n    for (int k = 0; k < 7; ++k) {\n        distances[k] = 1e20;\n        nearest[k] = 0;\n    }\n\n    vec3 separation = vec3(0.0);\n    vec3 center = vec3(0.0);\n    for (int i = 0; i < count; ++i) {\n        vec3 other = flockPosition(i);\n        center += other;\n        if (i == member) continue;\n        vec3 offset = other - position;\n        float d2 = dot(offset, offset);\n        if (d2 < 0.0484) {\n            float d = sqrt(d2);\n            separation -= offset / max(d, 1e-5) * (1.0 - d / 0.22);\n        }\n        if (d2 >= distances[6]) continue;\n        for (int k = 0; k < 7; ++k) {\n            if (d2 < distances[k]) {\n                for (int j = 6; j > k; --j) {\n                    distances[j] = distances[j-1];\n                    nearest[j] = nearest[j-1];\n                }\n                distances[k] = d2;\n                nearest[k] = i;\n                break;\n            }\n        }\n    }\n    center /= float(count);\n\n    vec3 alignment = vec3(0.0), cohesion = vec3(0.0);\n    for (int k = 0; k < 7; ++k) {\n        alignment += flockVelocity(nearest[k]);\n        cohesion += flockPosition(nearest[k]) - position;\n    }\n    vec3 heading = unit(velocity);\n    vec3 steering = 2.7 * (unit(alignment) - heading)\n                  + 1.1 * cohesion / 7.0 + 2.1 * separation;\n    // Vary the side and strength of a localized push between passes.\n    float phase = mod(time, 7.0);\n    float side = mod(floor(time / 7.0), 2.0) < 0.5 ? 1.0 : -1.0;\n    vec3 relative = position - center;\n    float impulse = smoothstep(0.0, 0.45, phase) * (1.0 - smoothstep(0.6, 1.3, phase));\n    float edge = smoothstep(0.35, 0.8, relative.z * side)\n               * smoothstep(-0.15, 0.55, relative.x);\n    steering += vec3(-0.2, 0.65, -side) * (2.7 * impulse * edge);\n    // Keep the flock in view with a soft boundary and coherent low-frequency motion.\n    float home = smoothstep(0.9, 2.8, length(center));\n    steering -= unit(center) * home * 1.5;\n    steering -= unit(relative) * smoothstep(1.6, 2.7, length(relative)) * 0.9;\n    steering += 0.24 * sin(1.3 * position.yzx + time * vec3(0.61, 0.43, -0.53));\n    steering -= heading * dot(heading, steering);\n    steering *= min(1.0, 2.8 / max(length(steering), 1e-5));\n    vec3 newHeading = unit(heading + dt * steering);\n    float speed = mix(length(velocity), 0.92, 1.0 - exp(-2.3 * dt));\n    vec3 newVelocity = newHeading * speed;\n    nextPosition = vec4(position + newVelocity * dt, 1.0);\n    nextVelocity = vec4(newVelocity, clamp(dot(steering, vec3(-heading.z, 0.0, heading.x)), -1.0, 1.0));\n}\n\nfloat flockRandom(inout uint seed) {\n    seed = seed * 1664525u + 1013904223u;\n    return float(seed >> 8u) / 16777216.0;\n}\n\nvec4 flockInitialState(int member, bool velocity) {\n    uint seed = uint(member) * 2654435761u + FLOCK_SEED + 3256u;\n    float x = flockRandom(seed) + flockRandom(seed) - 1.0;\n    float y = flockRandom(seed) + flockRandom(seed) - 1.0;\n    float z = flockRandom(seed) + flockRandom(seed) - 1.0;\n    if (velocity) return vec4(0.92, 0.12*y, 0.12*z, 0.0);\n    return vec4(1.5*x-1.15, 0.48*y, 0.95*z, 1.0);\n}\n\nvoid mainImage(out vec4 fragColor, in vec2 fragCoord) {\n    int width = int(iResolution.x);\n    ivec2 coord = ivec2(fragCoord);\n    int index = coord.x + coord.y * width;\n    if (index >= 2 * FLOCK_COUNT || width * int(iResolution.y) < 2 * FLOCK_COUNT) {\n        fragColor = vec4(0.0);\n        return;\n    }\n    bool velocity = index >= FLOCK_COUNT;\n    int member = index % FLOCK_COUNT;\n    vec4 previous = texelFetch(iChannel0, flockAddress(member, width), 0);\n    if (iFrame == 0 || previous.w < 0.5) {\n        fragColor = flockInitialState(member, velocity);\n        return;\n    }\n    vec4 nextPosition, nextVelocity;\n    // iTimeDelta is already speed-scaled. Scale the stall limit with the step\n    // so a delayed preview frame cannot turn slow playback into a large leap.\n    float stepFraction = screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackStep : 1.0;\n    float dt = clamp(iTimeDelta, 0.0, 0.05 * stepFraction) * FLOCK_SPEED;\n    flockSteer(member, FLOCK_COUNT, iTime * FLOCK_SPEED, dt, nextPosition, nextVelocity);\n    fragColor = velocity ? nextVelocity : nextPosition;\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"},{"channels":[{"buffer":0},null,null,null],"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform sampler2D iChannel0;\n#define FLOCK_CUSTOM_SHAPE 1\nconst int FLOCK_COUNT=1024;\nconst int FLOCK_APPEARANCE=0;\nconst uint FLOCK_SEED=24966u;\nconst float FLOCK_SPEED=2e0;\nconst float FLOCK_YAW=2.7714287e1;\nconst float FLOCK_RADIUS=1e-1;\n\nivec2 flockAddress(int index, int width) {\n    return ivec2(index % width, index / width);\n}\n\nint flockGroups() { return (FLOCK_COUNT + 63) / 64; }\n\nivec2 flockTiles(vec2 size) { return (ivec2(size) + 31) / 32; }\n\nvec3 flockView(vec3 p) {\n    float a = radians(FLOCK_YAW);\n    float c = cos(a), s = sin(a);\n    vec3 r = vec3(c*p.x+s*p.z,p.y,-s*p.x+c*p.z);\n    return vec3(r.x,0.966*r.y-0.259*r.z,0.259*r.y+0.966*r.z);\n}\n\nvec4 flockProject(vec3 position, vec2 size) {\n    vec3 p = flockView(position);\n    float perspective = 6.5 / max(2.0, 6.5 + p.z);\n    float radius = FLOCK_RADIUS * (FLOCK_CUSTOM_SHAPE == 0 && FLOCK_APPEARANCE == 0 ? 1.0 : 1.875);\n    float scale = perspective * 0.175 * size.y;\n    return vec4(0.5 * size + p.xy * scale, radius * scale,\n                clamp(0.8 - p.z * 0.13, 0.34, 1.0));\n}\n\nvoid mainImage(out vec4 fragColor, in vec2 fragCoord) {\n    ivec2 size = ivec2(iResolution.xy);\n    ivec2 coord = ivec2(fragCoord);\n    int index = coord.x + coord.y * size.x;\n    ivec2 tiles = flockTiles(iResolution.xy);\n    int groups = flockGroups();\n    if (index >= tiles.x * tiles.y * groups || size.x * size.y < 2 * FLOCK_COUNT) {\n        fragColor = vec4(0.0);\n        return;\n    }\n    int tile = index / groups;\n    int first = (index % groups) * 64;\n    vec2 low = vec2(tile % tiles.x, tile / tiles.x) * 32.0;\n    vec2 high = low + 32.0;\n    uvec4 bits = uvec4(0u);\n    for (int local = 0; local < 64; ++local) {\n        int member = first + local;\n        if (member >= FLOCK_COUNT) break;\n        vec4 raw = texelFetch(iChannel0, flockAddress(member, size.x), 0);\n        vec4 projected = flockProject(raw.xyz, iResolution.xy);\n        // A rotated sprite quad fits in a circle of sqrt(2) times its radius.\n        float radius = projected.z * 1.415;\n        vec2 nearest = clamp(projected.xy, low, high);\n        vec2 delta = projected.xy - nearest;\n        if (dot(delta, delta) <= radius * radius) bits[local / 16] |= 1u << uint(local % 16);\n    }\n    fragColor = vec4(bits);\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"},{"source":"#version 330 core\n/*\n * Created using Screenshaver Maker\n * Download Screenshaver at https://github.com/bauclair/screenshaver\n * GLSL_format: Native\n * Maker modules used to create this shader:\n * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me\n * Harmonic Radial Curve Accumulation — Created by: Screenshaver — Creator Email: screenshaver@proton.me\n */\n// Screenshaver-Maker-Graph-v1: {\"nodes\":[{\"id\":1,\"module_id\":\"screenshaver.output.color\",\"name\":\"Output Color\"},{\"id\":29,\"module_id\":\"screenshaver.fields.harmonic_radial_curve_accumulation\",\"name\":\"Harmonic Radial Curve Accumulation\"}],\"connections\":[{\"from\":{\"node\":29,\"id\":\"color\",\"name\":\"Color\",\"ty\":\"vec3\"},\"to\":{\"node\":1,\"id\":\"color\",\"name\":\"Color\",\"ty\":\"vec3\"}}]}\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime;\n#define u_resolution (iResolution.xy)\n#define u_time (iTime)\nconst vec2 u_viewport_origin=vec2(0.0);\nconst float u_n29_radius = 4.5e-1;\nconst float u_n29_amplitude = 2e-1;\nconst float u_n29_frequency = 5e0;\nconst float u_n29_phase = 0e0;\nconst float u_n29_speed = 3e-1;\nconst float u_n29_width = 1.2e-2;\nconst float u_n29_softness = 8e-3;\nconst float u_n29_count = 1.2e1;\nconst float u_n29_spacing = 5e-1;\nconst float u_n29_hue_cycles = 1e0;\nconst float u_n29_gain = 6e-1;\n\nfloat maker_twisted_ring(vec3 p,float radius,float w,float h,float twists,float fold){\n vec2 q=vec2(length(p.xz)-radius,p.y);float a=atan(p.x,p.z)*twists;\n mat2 r=mat2(cos(a),sin(a),-sin(a),cos(a));q=r*q;q.y=abs(q.y)-fold;\n vec2 d=abs(q)-vec2(w,h);return length(max(d,0.0))+min(max(d.x,d.y),0.0);\n}\nfloat maker_sequential_morph(float a,float b,float c,float d,float time,float hold){\n float t=mod(time,4.0);float f=clamp((fract(t)-hold)/max(1.0-hold,0.001),0.0,1.0);f=f*f*(3.0-2.0*f);\n return t<1.0?mix(a,b,f):t<2.0?mix(b,c,f):t<3.0?mix(c,d,f):mix(d,a,f);\n}\nvec3 maker_rotate_3d(vec3 p,float xy,float yz,float xz){\n mat2 a=mat2(cos(xy),sin(xy),-sin(xy),cos(xy));\n mat2 b=mat2(cos(yz),sin(yz),-sin(yz),cos(yz));\n mat2 c=mat2(cos(xz),sin(xz),-sin(xz),cos(xz));\n p.xy=a*p.xy;p.yz=b*p.yz;p.xz=c*p.xz;return p;\n}\nvec3 maker_harmonic_radial_accumulate(vec2 q,float radius,float amplitude,float frequency,float phase,float width,float softness,float count,float spacing,float hueCycles,float gain){\n float r=length(q);\n float theta=r>1e-7?atan(q.y,q.x):0.0;\n float harmonic=floor(frequency+0.5)*theta;\n int n=int(clamp(floor(count+0.5),1.0,64.0));\n vec3 total=vec3(0.0);\n for(int k=0;k<64;++k){\n  if(k>=n)break;\n  float target=max(0.0,radius+amplitude*cos(harmonic+phase+float(k)*spacing));\n  float weight=1.0-smoothstep(max(width,0.0),max(width,0.0)+max(softness,1e-5),abs(r-target));\n  float hue=fract(float(k)/float(n)*hueCycles);\n  vec3 rgb=clamp(abs(fract(vec3(hue)+vec3(0.0,0.6666667,0.3333333))*6.0-3.0)-1.0,0.0,1.0);\n  total+=weight*rgb;\n }\n return total*max(gain,0.0);\n}\nvoid main(){\n  vec2 maker_uv=(gl_FragCoord.xy-u_viewport_origin-0.5*u_resolution)/max(u_resolution.y,1.0);\n  maker_uv *= 1.5 * u_resolution.y / max(min(u_resolution.x, u_resolution.y), 1.0);\n  vec3 v29_p0=maker_harmonic_radial_accumulate(maker_uv,u_n29_radius,u_n29_amplitude,u_n29_frequency,u_n29_phase+u_time*u_n29_speed,u_n29_width,u_n29_softness,u_n29_count,u_n29_spacing,u_n29_hue_cycles,u_n29_gain);\n  fragColor=vec4(clamp(v29_p0,0.0,1.0),1.0);\n}\n"}],"image":[{"buffer":0},{"buffer":1},{"buffer":2},null]}
