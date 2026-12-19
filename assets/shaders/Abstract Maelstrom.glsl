#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Logarithmic Spiral Coordinate Mapping 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Slime Trail Network 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Staggered Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cosine Palette — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":11,"module_id":"screenshaver.coordinates.logarithmic_spiral_coordinate_mapping_2d","name":"Logarithmic Spiral Coordinate Mapping 2D"},{"id":42,"module_id":"screenshaver.fields.slime_trail_network_2d","name":"Slime Trail Network 2D"},{"id":54,"module_id":"screenshaver.coordinates.staggered_grid_coordinates_2d","name":"Staggered Grid Coordinates 2D"},{"id":79,"module_id":"screenshaver.color.cosine_palette","name":"Cosine Palette"}],"connections":[{"from":{"node":11,"id":"mapped","name":"Mapped Position","ty":"vec2"},"to":{"node":54,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":54,"id":"local","name":"Local Position","ty":"vec2"},"to":{"node":42,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":42,"id":"density","name":"Trail Density","ty":"float"},"to":{"node":79,"id":"value","name":"Value","ty":"float"}},{"from":{"node":79,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
uniform sampler2D iChannel0, iChannel1, iChannel2;
const float u_n11_u_angular = 4e0;
const float u_n11_u_log = 1e0;
const float u_n11_v_angular = 1e0;
const float u_n11_v_log = -1e0;
const float u_n11_reference_radius = 1e0;
const float u_n11_radius_floor = 1e-4;
const float u_n11_u_speed = 1e-1;
const float u_n11_v_speed = 0e0;
const float u_n11_u_phase = 0e0;
const float u_n11_v_phase = 0e0;
const float u_n11_winding_mode = 0e0;
const float u_n11_log_interval = 1e0;
const float u_n11_angular_progression = 0e0;
const float u_n42_speed = 8.3125e-3;
const float u_n42_sensor = 3.5e-2;
const float u_n42_turn = 4.8e-1;
const float u_n42_retention = 9.810834e-1;
const float u_n42_diffusion = 2.5598213e-1;
const float u_n42_seed = 0e0;
const vec3 u_n42_tint = vec3(7.17793e-1,6.1010575e-1,3.035315e-1);
const float u_n54_cell_width = 2.5e-1;
const float u_n54_cell_height = 2.5e-1;
const float u_n54_row_offset = 5e-1;
const float u_n54_stagger_axis = 0e0;
const float u_n54_stagger_mode = 0e0;
const float u_n54_random_seed = 1e0;
const float u_n79_frequency = 1e0;
const vec3 u_n79_color = vec3(6.7907204e-3,3.351598e-1,6.224833e-1);
const vec3 u_n79_color_2 = vec3(4.1858375e-4,5.7037277e-3,7.1944077e-3);
const vec3 u_n79_color_3 = vec3(4.4168743e-1,3.877229e-2,8.2018274e-1);
const vec3 u_n79_color_4 = vec3(1e0,5.4e-1,0e0);
const vec3 u_n79_color_5 = vec3(1e0,9.5e-1,7e-1);
const float u_n79_animation_speed = 0e0;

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
struct MakerLogSpiralResult {vec2 p;float lr;float a;float r;float valid;float wi;float wp;};
MakerLogSpiralResult maker_log_spiral(vec2 p,vec2 center,float t,vec2 phase,float ua,float ul,float va,float vl,float refR,float floorR,float us,float vs,float up,float vp,float wm,float interval,float progression){
 MakerLogSpiralResult bad=MakerLogSpiralResult(vec2(0.0),0.0,0.0,0.0,0.0,0.0,0.0);
 if(any(isnan(p))||any(isinf(p))||any(isnan(center))||any(isinf(center))||isnan(t)||isinf(t)||any(isnan(phase))||any(isinf(phase)))return bad;
 if(any(greaterThan(abs(p),vec2(1e8)))||any(greaterThan(abs(center),vec2(1e8)))||abs(t)>1e6||any(greaterThan(abs(phase),vec2(1e6))))return bad;
 vec2 q=p-center;float r=length(q);float rr=r/refR;float a=r>0.0?atan(q.y,q.x)/6.283185307179586:0.0;float lr=log(max(rr,floorR));
 float w=lr/max(interval,.001),wi=wm<.5?w:(wm<1.5?floor(w):(wm<2.5?ceil(w):floor(w+.5)));float aa=a+(wm<.5?0.0:wi*progression/360.0);
 vec2 mapped=vec2(ua*aa+ul*lr,va*aa+vl*lr)+vec2(up,vp)+phase+t*vec2(us,vs);
 return MakerLogSpiralResult(mapped,lr,a,r,rr>=floorR?1.0:0.0,wi,fract(w));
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
vec2 maker_bokeh_grid_cell(vec2 p,vec2 size,float offset){
 vec2 s=max(abs(size),vec2(0.0001));
 float row=floor(p.y/s.y+0.5);
 float shift=mod(row,2.0)*offset*s.x;
 return vec2(floor((p.x-shift)/s.x+0.5),row);
}
vec2 maker_bokeh_grid_local(vec2 p,vec2 size,float offset){
 vec2 s=max(abs(size),vec2(0.0001));
 vec2 cell=maker_bokeh_grid_cell(p,s,offset);
 float shift=mod(cell.y,2.0)*offset*s.x;
 return p-vec2(cell.x*s.x+shift,cell.y*s.y);
}
float maker_stagger_shift(float i,float mode,float seed){
 if(mode<0.5)return mod(i,2.0);
 uint h=uint(mod(i,1048576.0))+uint(clamp(floor(seed+0.5),0.0,65535.0))*747796405u;
 h=(h^(h>>16u))*2246822519u;h=(h^(h>>13u))*3266489917u;h^=h>>16u;
 return float(h>>8u)/16777216.0;
}
vec2 maker_stagger_extended(vec2 p,vec2 size,float offset,float axis,float mode,float seed,bool local){
 if(axis<0.5&&mode<0.5)return local?maker_bokeh_grid_local(p,size,offset):maker_bokeh_grid_cell(p,size,offset);
 bool flip=axis>=0.5;vec2 q=flip?p.yx:p;vec2 s=max(abs(flip?size.yx:size),vec2(0.0001));
 float row=floor(q.y/s.y+0.5);float shift=maker_stagger_shift(row,mode,seed)*offset*s.x;
 vec2 cell=vec2(floor((q.x-shift)/s.x+0.5),row);vec2 v=local?q-vec2(cell.x*s.x+shift,cell.y*s.y):cell;return flip?v.yx:v;
}
vec2 maker_stagger_progressive(vec2 p,vec2 size,float offset,float axis,float mode,float seed,bool local){
 if(mode<1.5)return maker_stagger_extended(p,size,offset,axis,mode,seed,local);
 bool flip=axis>=0.5;
 vec2 q=flip?p.yx:p;
 vec2 s=max(abs(flip?size.yx:size),vec2(0.0001));
 float row=floor(q.y/s.y+0.5);
 float shift=fract(row*offset)*s.x;
 vec2 cell=vec2(floor((q.x-shift)/s.x+0.5),row);
 vec2 v=local?q-vec2(cell.x*s.x+shift,cell.y*s.y):cell;
 return flip?v.yx:v;
}
vec3 screenshaver_cosine_palette_five(float phase, vec3 c1, vec3 c2, vec3 c3, vec3 c4, vec3 c5) {
    float scaled = fract(phase) * 5.0;
    float segment = floor(scaled);
    float local = fract(scaled);
    float blend = 0.5 - 0.5 * cos(3.141592653589793 * local);
    if (segment < 1.0) return mix(c1, c2, blend);
    if (segment < 2.0) return mix(c2, c3, blend);
    if (segment < 3.0) return mix(c3, c4, blend);
    if (segment < 4.0) return mix(c4, c5, blend);
    return mix(c5, c1, blend);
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
  vec2 v11_p0=maker_log_spiral(maker_uv,vec2(0.0),(u_time+0.0),vec2(0.0),u_n11_u_angular,u_n11_u_log,u_n11_v_angular,u_n11_v_log,u_n11_reference_radius,u_n11_radius_floor,u_n11_u_speed,u_n11_v_speed,u_n11_u_phase,u_n11_v_phase,u_n11_winding_mode,u_n11_log_interval,u_n11_angular_progression).p;
  vec2 v54_p0=maker_stagger_progressive(v11_p0,vec2(u_n54_cell_width,u_n54_cell_height),u_n54_row_offset,u_n54_stagger_axis,u_n54_stagger_mode,u_n54_random_seed,true);
  float v42_p0=maker_slime_sample(iChannel0, v54_p0).r;
  vec3 v79_p0=screenshaver_cosine_palette_five((v42_p0)*(u_n79_frequency)+u_time*(u_n79_animation_speed), u_n79_color, u_n79_color_2, u_n79_color_3, u_n79_color_4, u_n79_color_5);
  fragColor=vec4(clamp(v79_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
// Screenshaver-Multipass-v1: {"buffers":[{"channels":[{"buffer":0,"previous":true},{"buffer":1,"previous":true},null,null],"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform sampler2D iChannel0, iChannel1;\n#define SCREENSHAVER_NATIVE_FEEDBACK\n// Screenshaver grants fractional steps to native feedback passes that use\n// screenshaverFeedbackStep. Other hosts use one full step per frame.\n#ifdef SCREENSHAVER_NATIVE_FEEDBACK\nuniform float screenshaverFeedbackStep;\nuniform int screenshaverFeedbackTick, screenshaverFeedbackTickAdvanced;\n\nfloat makerFeedbackStep() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackStep : 1.0;\n}\n\nint makerFeedbackTick() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackTick : iFrame;\n}\n\nbool makerFeedbackTickAdvanced() {\n    return screenshaverFeedbackStep <= 0.0 || screenshaverFeedbackTickAdvanced != 0;\n}\n\nfloat makerFeedbackTime(float fps, float period) {\n    return screenshaverFeedbackStep > 0.0 ? mod(iTime, period) : mod(float(iFrame) / fps, period);\n}\n#else\nfloat makerFeedbackStep() { return 1.0; }\nint makerFeedbackTick() { return iFrame; }\nbool makerFeedbackTickAdvanced() { return true; }\nfloat makerFeedbackTime(float fps, float period) { return mod(float(iFrame) / fps, period); }\n#endif\n\nconst float SLIME_SPEED=8.3125e-3, SLIME_SENSOR=3.5e-2, SLIME_TURN=4.8e-1;\nconst uint SLIME_SEED=0u;\nfloat slimeRandom(vec2 p) {\n    uvec2 bits = uvec2(p);\n    uint n = bits.x * 747796405u + bits.y * 2891336453u + SLIME_SEED;\n    n = (n ^ (n >> 16u)) * 2246822519u;\n    return float(n >> 8u) / 16777216.0;\n}\nfloat slimeSense(vec2 uv) {\n    ivec2 size = clamp(textureSize(iChannel1, 0), ivec2(1), ivec2(128));\n    vec2 field = texelFetch(iChannel1, ivec2(fract(uv) * vec2(size)), 0).rg;\n    // Faint trails attract. Dense trails and recently crowded cells repel.\n    return field.r * (1.0 - 1.9 * field.r) - 0.85 * field.g;\n}\nvec2 slimeDirection(float angle) {\n    return vec2(cos(angle), sin(angle));\n}\nvoid mainImage(out vec4 color, in vec2 pixel) {\n    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(128));\n    ivec2 cell = ivec2(pixel);\n    color = vec4(0.0);\n    if (any(greaterThanEqual(cell, size))) return;\n    int index = cell.x + size.x * cell.y;\n    if (index >= 64) return;\n    float id = float(index);\n    if (iFrame == 0) {\n        vec2 lattice = vec2(float(index % 8), float(index / 8));\n        vec2 jitter = vec2(slimeRandom(vec2(id, 1.0)), slimeRandom(vec2(id, 2.0)));\n        color = vec4((lattice + 0.15 + 0.7 * jitter) / 8.0,\n                     6.2831853 * slimeRandom(vec2(id, 3.0)), 1.0);\n        return;\n    }\n    // Restart one agent at a time on a seeded schedule so persistent loops\n    // always have a supply of explorers. The trail field keeps its history.\n    float dt = makerFeedbackStep();\n    int tick = makerFeedbackTick();\n    if (makerFeedbackTickAdvanced() && tick > 0 && (tick - 1) % 9 == 0 && ((tick - 1) / 9) % 64 == index) {\n        float epoch = float(((tick - 1) / 576) % 65536);\n        vec2 uv = vec2(slimeRandom(vec2(id + 64.0, epoch + 1.0)),\n                       slimeRandom(vec2(id + 128.0, epoch + 1.0)));\n        float heading = 6.2831853 * slimeRandom(vec2(id + 192.0, epoch + 1.0));\n        color = vec4(uv, heading, 1.0);\n        return;\n    }\n    vec3 agent = texelFetch(iChannel0, cell, 0).xyz;\n    float angle = agent.z;\n    float ahead = slimeSense(agent.xy + SLIME_SENSOR * slimeDirection(angle));\n    float left = slimeSense(agent.xy + SLIME_SENSOR * slimeDirection(angle + 0.65));\n    float right = slimeSense(agent.xy + SLIME_SENSOR * slimeDirection(angle - 0.65));\n    float steer = max(left, right) > ahead + 0.0001 ? sign(left - right) : 0.0;\n    float jitter = 2.0 * slimeRandom(vec2(id, float(tick % 65536))) - 1.0;\n    angle = mod(angle + dt * (SLIME_TURN * steer + 0.12 * jitter), 6.2831853);\n    color = vec4(fract(agent.xy + dt * SLIME_SPEED * slimeDirection(angle)), angle, 1.0);\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"},{"channels":[{"buffer":0},{"buffer":1,"previous":true},null,null],"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform sampler2D iChannel0, iChannel1;\n#define SCREENSHAVER_NATIVE_FEEDBACK\n// Screenshaver grants fractional steps to native feedback passes that use\n// screenshaverFeedbackStep. Other hosts use one full step per frame.\n#ifdef SCREENSHAVER_NATIVE_FEEDBACK\nuniform float screenshaverFeedbackStep;\nuniform int screenshaverFeedbackTick, screenshaverFeedbackTickAdvanced;\n\nfloat makerFeedbackStep() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackStep : 1.0;\n}\n\nint makerFeedbackTick() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackTick : iFrame;\n}\n\nbool makerFeedbackTickAdvanced() {\n    return screenshaverFeedbackStep <= 0.0 || screenshaverFeedbackTickAdvanced != 0;\n}\n\nfloat makerFeedbackTime(float fps, float period) {\n    return screenshaverFeedbackStep > 0.0 ? mod(iTime, period) : mod(float(iFrame) / fps, period);\n}\n#else\nfloat makerFeedbackStep() { return 1.0; }\nint makerFeedbackTick() { return iFrame; }\nbool makerFeedbackTickAdvanced() { return true; }\nfloat makerFeedbackTime(float fps, float period) { return mod(float(iFrame) / fps, period); }\n#endif\n\nconst float SLIME_RETENTION=9.810834e-1, SLIME_DIFFUSION=2.5598213e-1;\nfloat slimeTrail(ivec2 p, ivec2 size) {\n    return texelFetch(iChannel1, (p + size) % size, 0).r;\n}\nvoid mainImage(out vec4 color, in vec2 pixel) {\n    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(128));\n    ivec2 cell = ivec2(pixel);\n    color = vec4(0.0, 0.0, 0.0, 1.0);\n    if (any(greaterThanEqual(cell, size))) return;\n    float dt = makerFeedbackStep();\n    float trail = 0.0;\n    float traffic = 0.0;\n    if (iFrame != 0) {\n        vec2 previous = texelFetch(iChannel1, cell, 0).rg;\n        float center = previous.r;\n        traffic = pow(0.90, dt) * previous.g;\n        float neighbor = 0.25 * (slimeTrail(cell + ivec2(1, 0), size)\n                               + slimeTrail(cell - ivec2(1, 0), size)\n                               + slimeTrail(cell + ivec2(0, 1), size)\n                               + slimeTrail(cell - ivec2(0, 1), size));\n        trail = pow(SLIME_RETENTION, dt) * mix(center, neighbor, SLIME_DIFFUSION * dt);\n    }\n    vec2 uv = pixel / vec2(size);\n    float radius = 1.75 / float(min(size.x, size.y));\n    float deposit = 0.0;\n    float visits = 0.0;\n    int count = min(64, size.x * size.y);\n    for (int index = 0; index < count; ++index) {\n        vec2 agent = texelFetch(iChannel0, ivec2(index % size.x, index / size.x), 0).xy;\n        vec2 delta = abs(fract(uv - agent + 0.5) - 0.5);\n        float distanceSquared = dot(delta, delta);\n        float footprint = 1.0 - smoothstep(0.0, radius * radius, distanceSquared);\n        deposit = max(deposit, footprint);\n        visits += footprint;\n    }\n    color.r = clamp(trail + 0.32 * dt * deposit, 0.0, 1.0);\n    color.g = min(1.0, traffic + 0.11 * dt * visits);\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"}],"image":[{"buffer":1},null,null,null]}
