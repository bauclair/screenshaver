#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Deep FBM Domain Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Log Polar Mapping — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Slime Trail Network 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hexagonal Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":18,"module_id":"screenshaver.coordinates.deep_fbm_domain_warp","name":"Deep FBM Domain Warp"},{"id":21,"module_id":"screenshaver.coordinates.log_polar_mapping","name":"Log Polar Mapping"},{"id":42,"module_id":"screenshaver.fields.slime_trail_network_2d","name":"Slime Trail Network 2D"},{"id":68,"module_id":"screenshaver.coordinates.hexagonal_grid_coordinates_2d","name":"Hexagonal Grid Coordinates 2D"}],"connections":[{"from":{"node":18,"id":"position","name":"Position","ty":"vec2"},"to":{"node":68,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":21,"id":"polar","name":"Log Radius / Angle","ty":"vec2"},"to":{"node":18,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":42,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":68,"id":"local","name":"Local Position","ty":"vec2"},"to":{"node":42,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
uniform sampler2D iChannel0, iChannel1, iChannel2;
const float u_n18_strength = 1.5e0;
const float u_n18_speed = 3e-1;
const float u_n18_octaves = 4e0;
const float u_n21_radius_floor = 1e-3;
const float u_n42_speed = 1.2e-2;
const float u_n42_sensor = 3.5e-2;
const float u_n42_turn = 4.8e-1;
const float u_n42_retention = 9.75e-1;
const float u_n42_diffusion = 1.6e-1;
const float u_n42_seed = 0e0;
const vec3 u_n42_tint = vec3(1e0,0e0,6.0653687e-4);
const float u_n68_radius = 2e-1;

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
uint maker_fbm_mixbits(uint v){
  v^=v>>16;
  v*=0x7feb352du;
  v^=v>>15;
  v*=0x846ca68bu;
  return v^(v>>16);
}
float maker_fbm_cell(ivec2 cell){
  uint h=maker_fbm_mixbits(uint(cell.x)*0x9e3779b9u ^ uint(cell.y)*0x85ebca6bu);
  return float(h & 0x00ffffffu)/16777215.0;
}
float maker_fbm_value(vec2 p){
  ivec2 cell=ivec2(floor(p));
  vec2 f=fract(p);
  vec2 w=f*f*(3.0-2.0*f);
  float bottom=mix(maker_fbm_cell(cell),maker_fbm_cell(cell+ivec2(1,0)),w.x);
  float top=mix(maker_fbm_cell(cell+ivec2(0,1)),maker_fbm_cell(cell+ivec2(1,1)),w.x);
  return mix(bottom,top,w.y);
}
float maker_warp_fbm(vec2 p,int steps){
  float amp=1.0,sum=0.0,norm=0.0;
  for(int k=0;k<8;k++){
    if(k>=steps)break;
    sum+=amp*maker_fbm_value(p);
    norm+=amp;
    p=p*2.0+vec2(7.0,-3.0);
    amp*=0.55;
  }
  return sum/max(norm,0.0001);
}
vec2 maker_warp_pair(vec2 p,int steps,float t){
  return vec2(maker_warp_fbm(p+vec2(13.0,2.0)+t*vec2(0.2,-0.1),steps),
              maker_warp_fbm(p+vec2(-4.0,17.0)+t*vec2(-0.13,0.19),steps))-0.5;
}
vec2 maker_warp_independent(vec2 p,float speed,float strength,float oct){
  int steps=int(clamp(floor(oct+0.5),1.0,8.0));
  float t=u_time*speed;
  vec2 first=maker_warp_pair(p,steps,t);
  return p+strength*(first+0.5*maker_warp_pair(p+strength*first,steps,t+1.0));
}
vec2 maker_log_polar(vec2 p,float radius_floor){float r=max(length(p),max(radius_floor,0.000001));return vec2(log(r),atan(p.y,p.x));}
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
vec2 maker_hex_axial_cell(vec2 p,float radius){
 float s=max(abs(radius),0.0001);
 vec2 a=vec2((0.5773502691896258*p.x-0.3333333333333333*p.y)/s,0.6666666666666666*p.y/s);
 vec3 c=vec3(a.x,-a.x-a.y,a.y);
 vec3 rounded=floor(c+0.5);
 vec3 err=abs(rounded-c);
 if(err.x>err.y && err.x>err.z)rounded.x=-rounded.y-rounded.z;
 else if(err.y>err.z)rounded.y=-rounded.x-rounded.z;
 else rounded.z=-rounded.x-rounded.y;
 return vec2(rounded.x,rounded.z);
}
vec2 maker_hex_center(vec2 cell,float radius){
 float s=max(abs(radius),0.0001);
 return s*vec2(1.7320508075688772*(cell.x+0.5*cell.y),1.5*cell.y);
}
vec3 maker_hex_continuous_cube(vec2 p,float radius){
 float scale=max(abs(radius),0.0001);
 float q=(p.x/sqrt(3.0)-p.y/3.0)/scale;
 float r=(2.0*p.y/3.0)/scale;
 return vec3(q,r,-q-r);
}
float maker_hex_effective_radius(float radius,float frequency){
 return max(max(abs(radius),0.0001)/max(frequency,1e-20),0.0001);
}
vec2 maker_hex_modulated_cell(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec2(0.0);
 return maker_hex_axial_cell(p,maker_hex_effective_radius(radius,frequency));
}
vec2 maker_hex_modulated_center(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec2(0.0);
 float r=maker_hex_effective_radius(radius,frequency);
 return maker_hex_center(maker_hex_axial_cell(p,r),r);
}
vec3 maker_hex_modulated_cube(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec3(0.0);
 return maker_hex_continuous_cube(p,maker_hex_effective_radius(radius,frequency));
}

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
  vec2 v21_p0=maker_log_polar(maker_uv,u_n21_radius_floor);
  vec2 v18_p0=maker_warp_independent(v21_p0,u_n18_speed,u_n18_strength,u_n18_octaves);
  vec2 v68_p0=(v18_p0-maker_hex_modulated_center(v18_p0,u_n68_radius,1.0));
  vec3 v42_p1=maker_slime_color(maker_slime_sample(iChannel0, v68_p0).r, u_n42_tint);
  fragColor=vec4(clamp(v42_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
// Screenshaver-Multipass-v1: {"buffers":[{"channels":[{"buffer":0,"previous":true},{"buffer":1,"previous":true},null,null],"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform sampler2D iChannel0, iChannel1;\n#define SCREENSHAVER_NATIVE_FEEDBACK\n// Screenshaver grants fractional steps to native feedback passes that use\n// screenshaverFeedbackStep. Other hosts use one full step per frame.\n#ifdef SCREENSHAVER_NATIVE_FEEDBACK\nuniform float screenshaverFeedbackStep;\nuniform int screenshaverFeedbackTick, screenshaverFeedbackTickAdvanced;\n\nfloat makerFeedbackStep() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackStep : 1.0;\n}\n\nint makerFeedbackTick() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackTick : iFrame;\n}\n\nbool makerFeedbackTickAdvanced() {\n    return screenshaverFeedbackStep <= 0.0 || screenshaverFeedbackTickAdvanced != 0;\n}\n\nfloat makerFeedbackTime(float fps, float period) {\n    return screenshaverFeedbackStep > 0.0 ? mod(iTime, period) : mod(float(iFrame) / fps, period);\n}\n#else\nfloat makerFeedbackStep() { return 1.0; }\nint makerFeedbackTick() { return iFrame; }\nbool makerFeedbackTickAdvanced() { return true; }\nfloat makerFeedbackTime(float fps, float period) { return mod(float(iFrame) / fps, period); }\n#endif\n\nconst float SLIME_SPEED=1.2e-2, SLIME_SENSOR=3.5e-2, SLIME_TURN=4.8e-1;\nconst uint SLIME_SEED=0u;\nfloat slimeRandom(vec2 p) {\n    uvec2 bits = uvec2(p);\n    uint n = bits.x * 747796405u + bits.y * 2891336453u + SLIME_SEED;\n    n = (n ^ (n >> 16u)) * 2246822519u;\n    return float(n >> 8u) / 16777216.0;\n}\nfloat slimeSense(vec2 uv) {\n    ivec2 size = clamp(textureSize(iChannel1, 0), ivec2(1), ivec2(128));\n    vec2 field = texelFetch(iChannel1, ivec2(fract(uv) * vec2(size)), 0).rg;\n    // Faint trails attract. Dense trails and recently crowded cells repel.\n    return field.r * (1.0 - 1.9 * field.r) - 0.85 * field.g;\n}\nvec2 slimeDirection(float angle) {\n    return vec2(cos(angle), sin(angle));\n}\nvoid mainImage(out vec4 color, in vec2 pixel) {\n    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(128));\n    ivec2 cell = ivec2(pixel);\n    color = vec4(0.0);\n    if (any(greaterThanEqual(cell, size))) return;\n    int index = cell.x + size.x * cell.y;\n    if (index >= 64) return;\n    float id = float(index);\n    if (iFrame == 0) {\n        vec2 lattice = vec2(float(index % 8), float(index / 8));\n        vec2 jitter = vec2(slimeRandom(vec2(id, 1.0)), slimeRandom(vec2(id, 2.0)));\n        color = vec4((lattice + 0.15 + 0.7 * jitter) / 8.0,\n                     6.2831853 * slimeRandom(vec2(id, 3.0)), 1.0);\n        return;\n    }\n    // Restart one agent at a time on a seeded schedule so persistent loops\n    // always have a supply of explorers. The trail field keeps its history.\n    float dt = makerFeedbackStep();\n    int tick = makerFeedbackTick();\n    if (makerFeedbackTickAdvanced() && tick > 0 && (tick - 1) % 9 == 0 && ((tick - 1) / 9) % 64 == index) {\n        float epoch = float(((tick - 1) / 576) % 65536);\n        vec2 uv = vec2(slimeRandom(vec2(id + 64.0, epoch + 1.0)),\n                       slimeRandom(vec2(id + 128.0, epoch + 1.0)));\n        float heading = 6.2831853 * slimeRandom(vec2(id + 192.0, epoch + 1.0));\n        color = vec4(uv, heading, 1.0);\n        return;\n    }\n    vec3 agent = texelFetch(iChannel0, cell, 0).xyz;\n    float angle = agent.z;\n    float ahead = slimeSense(agent.xy + SLIME_SENSOR * slimeDirection(angle));\n    float left = slimeSense(agent.xy + SLIME_SENSOR * slimeDirection(angle + 0.65));\n    float right = slimeSense(agent.xy + SLIME_SENSOR * slimeDirection(angle - 0.65));\n    float steer = max(left, right) > ahead + 0.0001 ? sign(left - right) : 0.0;\n    float jitter = 2.0 * slimeRandom(vec2(id, float(tick % 65536))) - 1.0;\n    angle = mod(angle + dt * (SLIME_TURN * steer + 0.12 * jitter), 6.2831853);\n    color = vec4(fract(agent.xy + dt * SLIME_SPEED * slimeDirection(angle)), angle, 1.0);\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"},{"channels":[{"buffer":0},{"buffer":1,"previous":true},null,null],"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform sampler2D iChannel0, iChannel1;\n#define SCREENSHAVER_NATIVE_FEEDBACK\n// Screenshaver grants fractional steps to native feedback passes that use\n// screenshaverFeedbackStep. Other hosts use one full step per frame.\n#ifdef SCREENSHAVER_NATIVE_FEEDBACK\nuniform float screenshaverFeedbackStep;\nuniform int screenshaverFeedbackTick, screenshaverFeedbackTickAdvanced;\n\nfloat makerFeedbackStep() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackStep : 1.0;\n}\n\nint makerFeedbackTick() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackTick : iFrame;\n}\n\nbool makerFeedbackTickAdvanced() {\n    return screenshaverFeedbackStep <= 0.0 || screenshaverFeedbackTickAdvanced != 0;\n}\n\nfloat makerFeedbackTime(float fps, float period) {\n    return screenshaverFeedbackStep > 0.0 ? mod(iTime, period) : mod(float(iFrame) / fps, period);\n}\n#else\nfloat makerFeedbackStep() { return 1.0; }\nint makerFeedbackTick() { return iFrame; }\nbool makerFeedbackTickAdvanced() { return true; }\nfloat makerFeedbackTime(float fps, float period) { return mod(float(iFrame) / fps, period); }\n#endif\n\nconst float SLIME_RETENTION=9.75e-1, SLIME_DIFFUSION=1.6e-1;\nfloat slimeTrail(ivec2 p, ivec2 size) {\n    return texelFetch(iChannel1, (p + size) % size, 0).r;\n}\nvoid mainImage(out vec4 color, in vec2 pixel) {\n    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(128));\n    ivec2 cell = ivec2(pixel);\n    color = vec4(0.0, 0.0, 0.0, 1.0);\n    if (any(greaterThanEqual(cell, size))) return;\n    float dt = makerFeedbackStep();\n    float trail = 0.0;\n    float traffic = 0.0;\n    if (iFrame != 0) {\n        vec2 previous = texelFetch(iChannel1, cell, 0).rg;\n        float center = previous.r;\n        traffic = pow(0.90, dt) * previous.g;\n        float neighbor = 0.25 * (slimeTrail(cell + ivec2(1, 0), size)\n                               + slimeTrail(cell - ivec2(1, 0), size)\n                               + slimeTrail(cell + ivec2(0, 1), size)\n                               + slimeTrail(cell - ivec2(0, 1), size));\n        trail = pow(SLIME_RETENTION, dt) * mix(center, neighbor, SLIME_DIFFUSION * dt);\n    }\n    vec2 uv = pixel / vec2(size);\n    float radius = 1.75 / float(min(size.x, size.y));\n    float deposit = 0.0;\n    float visits = 0.0;\n    int count = min(64, size.x * size.y);\n    for (int index = 0; index < count; ++index) {\n        vec2 agent = texelFetch(iChannel0, ivec2(index % size.x, index / size.x), 0).xy;\n        vec2 delta = abs(fract(uv - agent + 0.5) - 0.5);\n        float distanceSquared = dot(delta, delta);\n        float footprint = 1.0 - smoothstep(0.0, radius * radius, distanceSquared);\n        deposit = max(deposit, footprint);\n        visits += footprint;\n    }\n    color.r = clamp(trail + 0.32 * dt * deposit, 0.0, 1.0);\n    color.g = min(1.0, traffic + 0.11 * dt * visits);\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"}],"image":[{"buffer":1},null,null,null]}
