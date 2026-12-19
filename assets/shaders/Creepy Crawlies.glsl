#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Directional Field Derivative 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Morphing Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multiscale Harmonic Recurrence Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Slime Trail Network 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":16,"module_id":"screenshaver.fields.directional_field_derivative_3d","name":"Directional Field Derivative 3D"},{"id":43,"module_id":"screenshaver.fields.morphing","name":"Morphing Field"},{"id":44,"module_id":"screenshaver.fields.multiscale_harmonic_recurrence_field_3d","name":"Multiscale Harmonic Recurrence Field 3D"},{"id":75,"module_id":"screenshaver.fields.slime_trail_network_2d","name":"Slime Trail Network 2D"}],"connections":[{"from":{"node":16,"id":"derivative","name":"Directional Derivative","ty":"float"},"to":{"node":44,"id":"time_offset","name":"Time Offset","ty":"float"}},{"from":{"node":43,"id":"callable_field","name":"Field 3D","ty":"field3d"},"to":{"node":16,"id":"field","name":"Scalar Field","ty":"field3d"},"callable_output_id":"field"},{"from":{"node":44,"id":"final_cosine_vector","name":"Final Cosine Vector","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":75,"id":"color","name":"Color","ty":"vec3"},"to":{"node":44,"id":"position","name":"Position","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
uniform sampler2D iChannel0, iChannel1, iChannel2;
const float u_n16_epsilon = 3.0650891e-2;
const float u_n16_mode = 0e0;
const float u_n16_gain = 9.452381e0;
const float u_n43_scale = 1.1420834e1;
const float u_n43_strength = 7e-1;
const float u_n43_speed = 5.9821427e-1;
const float u_n43_mode = 1e0;
const float u_n44_harmonic_levels = 6e0;
const float u_n44_initial_frequency = 1.585294e0;
const float u_n44_animation_speed = 2.6739873e-3;
const float u_n44_harmonic_decay = 5e-1;
const float u_n44_coupling_strength = 5e-1;
const float u_n44_response_gain = 1e0;
const float u_n44_response_profile = 0e0;
const float u_n44_accumulation_mode = 0e0;
const float u_n75_speed = 6.0625006e-3;
const float u_n75_sensor = 3.5e-2;
const float u_n75_turn = 9.4562507e-1;
const float u_n75_retention = 9.939584e-1;
const float u_n75_diffusion = 4.1083333e-1;
const float u_n75_seed = 0e0;
const vec3 u_n75_tint = vec3(0e0,0e0,0e0);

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
vec3 maker_dfd_offset(vec3 d,float e){
 float n=length(d);
 return n>1e-8 ? d/n*max(e,1e-6) : vec3(0.0);
}
float maker_dfd_response(float a,float c,float b,float e,float mode,float gain){
 float delta=mode<0.5 ? a-c : (mode<1.5 ? c-b : 0.5*(a-b));
 return gain*delta/e;
}
float maker_morph_hash(vec3 p) {
    return fract(sin(dot(p, vec3(41.37, 89.13, 157.61))) * 24634.6345);
}
float maker_morph_noise(vec3 p) {
    vec3 cell = floor(p);
    vec3 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    float result = 0.0;
    for (int z = 0; z < 2; ++z) {
        for (int y = 0; y < 2; ++y) {
            for (int x = 0; x < 2; ++x) {
                vec3 corner = vec3(float(x), float(y), float(z));
                vec3 w = mix(vec3(1.0) - f, f, corner);
                result += maker_morph_hash(cell + corner) * w.x * w.y * w.z;
            }
        }
    }
    return result;
}
float maker_morph_field(vec3 position, float scale, float strength, float speed, float mode) {
    float t = u_time * speed;
    float a = 0.25 * t;
    float c = cos(a);
    float s = sin(a);
    vec3 p = position;
    p.xy = vec2(c * p.x - s * p.y, s * p.x + c * p.y);
    float f = max(scale, 0.001);
    float noisePart = maker_morph_noise(p * f + vec3(0.0, 0.0, 0.35 * t)) - 0.5;
    float wave = sin(f * p.x + t) * cos(0.8 * f * p.y - 0.7 * t);
    float layered = sin(1.7 * f * p.z - 0.45 * t) * cos(1.3 * f * p.x + t);
    return strength * (0.65 * noisePart + 0.25 * wave + step(0.5, mode) * 0.15 * layered);
}
float maker_morph_field(vec3 position, float scale, float strength, float speed) {
    return maker_morph_field(position, scale, strength, speed, 0.0);
}
struct MakerB354MultiscaleHarmonicRecurrenceField3D {float accumulated_field;float normalized_field;float peak_response;vec3 final_cosine_vector;vec3 final_sine_vector;float mean_response;};
MakerB354MultiscaleHarmonicRecurrenceField3D maker_b354_multiscale_harmonic_recurrence_field_3d(vec3 position,float time_offset,float frequency_multiplier,float strength_multiplier,float harmonic_levels,float initial_frequency,float animation_speed,float harmonic_decay,float coupling_strength,float response_gain,float response_profile,float accumulation_mode,float tm){
vec3 p=position*initial_frequency*frequency_multiplier+vec3((tm+time_offset)*animation_speed),s=sin(p),c=cos(p);float w=1.,sumv=0.,weights=0.,peak=0.;int n=int(clamp(round(harmonic_levels),1.,12.));for(int j=0;j<12;j++){if(j>=n)break;float v=response_profile<.5?length(s)/sqrt(3.):(response_profile<1.5?abs(s.x*s.y*s.z):abs(dot(s,c.yzx))/3.);sumv+=w*v;weights+=w;peak=max(peak,w*v);if(j+1<n){vec3 ns=2.*s*c,nc=c*c-s*s,ph=coupling_strength*s.yzx; s=ns*cos(ph)+nc*sin(ph);c=nc*cos(ph)-ns*sin(ph);vec3 normv=inversesqrt(max(s*s+c*c,vec3(1e-8)));s*=normv;c*=normv;}w*=harmonic_decay;}float m=sumv/max(weights,1e-8),g=response_gain*strength_multiplier;return MakerB354MultiscaleHarmonicRecurrenceField3D(g*(accumulation_mode<.5?m:(accumulation_mode<1.5?sumv:peak)),m,g*peak,c,s,g*m);
}
vec2 maker_slime_sample(sampler2D state, vec2 p) {
    ivec2 size = clamp(textureSize(state, 0), ivec2(1), ivec2(128));
    vec2 uv = p * vec2(u_resolution.y / max(u_resolution.x, 1.0), 1.0) + 0.5;
    vec2 grid = clamp(uv * vec2(size) - 0.5, vec2(0.0), vec2(size - 1));
    ivec2 a = ivec2(grid);
    ivec2 b = min(a + 1, size - 1);
    vec2 f = fract(grid);
    return mix(mix(texelFetch(state, a, 0).rg, texelFetch(state, ivec2(b.x,a.y), 0).rg, f.x),
               mix(texelFetch(state, ivec2(a.x,b.y), 0).rg, texelFetch(state, b, 0).rg, f.x), f.y);
}
vec3 maker_slime_color(float density, vec3 tint) {
    float body = 1.0 - exp(-3.6 * density);
    float core = smoothstep(0.35, 0.95, density);
    return vec3(0.014, 0.020, 0.013) + tint * (0.8 * body) + vec3(0.23, 0.18, 0.06) * core;
}
float maker_callable_43_0(vec3 maker_position);
float maker_callable_43_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_morph_field(maker_position,u_n43_scale,u_n43_strength,u_n43_speed,u_n43_mode);}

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
  vec3 v75_p1=maker_slime_color(maker_slime_sample(iChannel0, maker_uv).r, u_n75_tint);
  float v16_p0=maker_dfd_response(maker_callable_43_0(vec3(0.0)+maker_dfd_offset(vec3(1.0,0.0,0.0),u_n16_epsilon)),maker_callable_43_0(vec3(0.0)),maker_callable_43_0(vec3(0.0)-maker_dfd_offset(vec3(1.0,0.0,0.0),u_n16_epsilon)),max(u_n16_epsilon,1e-6),u_n16_mode,u_n16_gain);
  vec3 v44_p3=maker_b354_multiscale_harmonic_recurrence_field_3d(v75_p1,v16_p0,1.0,1.0,u_n44_harmonic_levels,u_n44_initial_frequency,u_n44_animation_speed,u_n44_harmonic_decay,u_n44_coupling_strength,u_n44_response_gain,u_n44_response_profile,u_n44_accumulation_mode,u_time).final_cosine_vector;
  fragColor=vec4(clamp(v44_p3,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
// Screenshaver-Multipass-v1: {"buffers":[{"channels":[{"buffer":0,"previous":true},{"buffer":1,"previous":true},null,null],"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform float screenshaverFeedbackStep;\nuniform int screenshaverFeedbackTick, screenshaverFeedbackTickAdvanced;\nuniform sampler2D iChannel0, iChannel1;\nconst float SLIME_SPEED=6.0625006e-3, SLIME_SENSOR=3.5e-2, SLIME_TURN=9.4562507e-1;\nconst uint SLIME_SEED=0u;\nfloat slimeRandom(vec2 p) {\n    uvec2 bits = uvec2(p);\n    uint n = bits.x * 747796405u + bits.y * 2891336453u + SLIME_SEED;\n    n = (n ^ (n >> 16u)) * 2246822519u;\n    return float(n >> 8u) / 16777216.0;\n}\nfloat slimeSense(vec2 uv) {\n    ivec2 size = clamp(textureSize(iChannel1, 0), ivec2(1), ivec2(128));\n    vec2 field = texelFetch(iChannel1, ivec2(fract(uv) * vec2(size)), 0).rg;\n    // Faint trails attract. Dense trails and recently crowded cells repel.\n    return field.r * (1.0 - 1.9 * field.r) - 0.85 * field.g;\n}\nvec2 slimeDirection(float angle) {\n    return vec2(cos(angle), sin(angle));\n}\nvoid mainImage(out vec4 color, in vec2 pixel) {\n    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(128));\n    ivec2 cell = ivec2(pixel);\n    color = vec4(0.0);\n    if (any(greaterThanEqual(cell, size))) return;\n    int index = cell.x + size.x * cell.y;\n    if (index >= 64) return;\n    float id = float(index);\n    if (iFrame == 0) {\n        vec2 lattice = vec2(float(index % 8), float(index / 8));\n        vec2 jitter = vec2(slimeRandom(vec2(id, 1.0)), slimeRandom(vec2(id, 2.0)));\n        color = vec4((lattice + 0.15 + 0.7 * jitter) / 8.0,\n                     6.2831853 * slimeRandom(vec2(id, 3.0)), 1.0);\n        return;\n    }\n    // Restart one agent at a time on a seeded schedule so persistent loops\n    // always have a supply of explorers. The trail field keeps its history.\n    float dt = screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackStep : 1.0;\n    int tick = screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackTick : iFrame;\n    bool advanced = screenshaverFeedbackStep <= 0.0 || screenshaverFeedbackTickAdvanced != 0;\n    if (advanced && tick > 0 && (tick - 1) % 9 == 0 && ((tick - 1) / 9) % 64 == index) {\n        float epoch = float(((tick - 1) / 576) % 65536);\n        vec2 uv = vec2(slimeRandom(vec2(id + 64.0, epoch + 1.0)),\n                       slimeRandom(vec2(id + 128.0, epoch + 1.0)));\n        float heading = 6.2831853 * slimeRandom(vec2(id + 192.0, epoch + 1.0));\n        color = vec4(uv, heading, 1.0);\n        return;\n    }\n    vec3 agent = texelFetch(iChannel0, cell, 0).xyz;\n    float angle = agent.z;\n    float ahead = slimeSense(agent.xy + SLIME_SENSOR * slimeDirection(angle));\n    float left = slimeSense(agent.xy + SLIME_SENSOR * slimeDirection(angle + 0.65));\n    float right = slimeSense(agent.xy + SLIME_SENSOR * slimeDirection(angle - 0.65));\n    float steer = max(left, right) > ahead + 0.0001 ? sign(left - right) : 0.0;\n    float jitter = 2.0 * slimeRandom(vec2(id, float(tick % 65536))) - 1.0;\n    angle = mod(angle + dt * (SLIME_TURN * steer + 0.12 * jitter), 6.2831853);\n    color = vec4(fract(agent.xy + dt * SLIME_SPEED * slimeDirection(angle)), angle, 1.0);\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"},{"channels":[{"buffer":0},{"buffer":1,"previous":true},null,null],"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform float screenshaverFeedbackStep;\nuniform sampler2D iChannel0, iChannel1;\nconst float SLIME_RETENTION=9.939584e-1, SLIME_DIFFUSION=4.1083333e-1;\nfloat slimeTrail(ivec2 p, ivec2 size) {\n    return texelFetch(iChannel1, (p + size) % size, 0).r;\n}\nvoid mainImage(out vec4 color, in vec2 pixel) {\n    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(128));\n    ivec2 cell = ivec2(pixel);\n    color = vec4(0.0, 0.0, 0.0, 1.0);\n    if (any(greaterThanEqual(cell, size))) return;\n    float dt = screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackStep : 1.0;\n    float trail = 0.0;\n    float traffic = 0.0;\n    if (iFrame != 0) {\n        vec2 previous = texelFetch(iChannel1, cell, 0).rg;\n        float center = previous.r;\n        traffic = pow(0.90, dt) * previous.g;\n        float neighbor = 0.25 * (slimeTrail(cell + ivec2(1, 0), size)\n                               + slimeTrail(cell - ivec2(1, 0), size)\n                               + slimeTrail(cell + ivec2(0, 1), size)\n                               + slimeTrail(cell - ivec2(0, 1), size));\n        trail = pow(SLIME_RETENTION, dt) * mix(center, neighbor, SLIME_DIFFUSION * dt);\n    }\n    vec2 uv = pixel / vec2(size);\n    float radius = 1.75 / float(min(size.x, size.y));\n    float deposit = 0.0;\n    float visits = 0.0;\n    int count = min(64, size.x * size.y);\n    for (int index = 0; index < count; ++index) {\n        vec2 agent = texelFetch(iChannel0, ivec2(index % size.x, index / size.x), 0).xy;\n        vec2 delta = abs(fract(uv - agent + 0.5) - 0.5);\n        float distanceSquared = dot(delta, delta);\n        float footprint = 1.0 - smoothstep(0.0, radius * radius, distanceSquared);\n        deposit = max(deposit, footprint);\n        visits += footprint;\n    }\n    color.r = clamp(trail + 0.32 * dt * deposit, 0.0, 1.0);\n    color.g = min(1.0, traffic + 0.11 * dt * visits);\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"}],"image":[{"buffer":1},null,null,null]}
