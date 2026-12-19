#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Modulated Periodic Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Flow Advected Ink 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Deep FBM Domain Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":40,"module_id":"screenshaver.coordinates.modulated_periodic_coordinates_2d","name":"Modulated Periodic Coordinates 2D"},{"id":49,"module_id":"screenshaver.fields.flow_advected_ink_2d","name":"Flow Advected Ink 2D"},{"id":69,"module_id":"screenshaver.coordinates.deep_fbm_domain_warp","name":"Deep FBM Domain Warp"}],"connections":[{"from":{"node":40,"id":"normalized","name":"Normalized Local Coordinate","ty":"vec2"},"to":{"node":69,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":49,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":69,"id":"position","name":"Position","ty":"vec2"},"to":{"node":49,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
uniform sampler2D iChannel0, iChannel1, iChannel2;
const float u_n40_x_frequency = 3e0;
const float u_n40_y_frequency = 3e0;
const float u_n40_x_phase = 0e0;
const float u_n40_y_phase = 0e0;
const float u_n40_convention = 0e0;
const float u_n49_speed = 1e0;
const float u_n49_swirl = 8e-1;
const float u_n49_retention = 9.85e-1;
const float u_n49_width = 2.4e-2;
const float u_n49_phase = 0e0;
const vec3 u_n49_pigment_a = vec3(7.402125e-1,7.5076246e-1,6.128462e-1);
const vec3 u_n49_pigment_b = vec3(3.88734e-1,3.9275077e-1,2.6308838e-1);
const float u_n69_strength = 1.5e0;
const float u_n69_speed = 3e-1;
const float u_n69_octaves = 4e0;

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
struct MakerMPC2 {vec2 local;vec2 normalized;vec2 cell;vec2 frequency;float distance;};
MakerMPC2 maker_mpc2(vec2 p,float mult,vec2 am,vec2 phase,float fx,float fy,float px,float py,float mode){
 if(any(isnan(p))||any(isinf(p)))p=vec2(0.0);
 if(isnan(mult)||isinf(mult))mult=1.0;
 if(any(isnan(am))||any(isinf(am)))am=vec2(1.0);
 if(any(isnan(phase))||any(isinf(phase)))phase=vec2(0.0);
 vec2 freq=clamp(vec2(fx,fy)*clamp(mult,0.0,1000.0)*clamp(am,vec2(0.0),vec2(1000.0)),vec2(0.001),vec2(10000.0));
 vec2 t=clamp(clamp(p,vec2(-1e6),vec2(1e6))*freq-clamp(phase,vec2(-1e6),vec2(1e6))-vec2(px,py),vec2(-1e6),vec2(1e6));
 vec2 cell=floor(t),u=t-cell,centered=u-0.5;
 vec2 local=mode<0.5?centered:u;
 return MakerMPC2(local/freq,local,cell,freq,length(centered/freq));
}
vec2 maker_ink_sample(sampler2D state, vec2 p) {
    ivec2 size = clamp(textureSize(state, 0), ivec2(1), ivec2(256));
    vec2 uv = p * vec2(u_resolution.y / max(u_resolution.x, 1.0), 1.0) + 0.5;
    vec2 grid = clamp(uv * vec2(size) - 0.5, vec2(0.0), vec2(size - 1));
    ivec2 a = ivec2(grid);
    ivec2 b = min(a + 1, size - 1);
    vec2 f = fract(grid);
    return mix(mix(texelFetch(state, a, 0).rg, texelFetch(state, ivec2(b.x,a.y), 0).rg, f.x),
               mix(texelFetch(state, ivec2(a.x,b.y), 0).rg, texelFetch(state, b, 0).rg, f.x), f.y);
}
vec3 maker_ink_color(vec2 ink, vec3 a, vec3 b) {
    return vec3(0.014, 0.019, 0.037) + (1.0 - exp(-2.3 * (ink.x * a + ink.y * b)));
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
  vec2 v40_p1=maker_mpc2(maker_uv,1.0,vec2(1.0),vec2(0.0),u_n40_x_frequency,u_n40_y_frequency,u_n40_x_phase,u_n40_y_phase,u_n40_convention).normalized;
  vec2 v69_p0=maker_warp_independent(v40_p1,u_n69_speed,u_n69_strength,u_n69_octaves);
  vec3 v49_p1=maker_ink_color(maker_ink_sample(iChannel0, v69_p0), u_n49_pigment_a, u_n49_pigment_b);
  fragColor=vec4(clamp(v49_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
// Screenshaver-Multipass-v1: {"buffers":[{"channels":[{"buffer":0,"previous":true},null,null,null],"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform sampler2D iChannel0, iChannel1;\n#define SCREENSHAVER_NATIVE_FEEDBACK\n// Screenshaver grants fractional steps to native feedback passes that use\n// screenshaverFeedbackStep. Other hosts use one full step per frame.\n#ifdef SCREENSHAVER_NATIVE_FEEDBACK\nuniform float screenshaverFeedbackStep;\nuniform int screenshaverFeedbackTick, screenshaverFeedbackTickAdvanced;\n\nfloat makerFeedbackStep() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackStep : 1.0;\n}\n\nint makerFeedbackTick() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackTick : iFrame;\n}\n\nbool makerFeedbackTickAdvanced() {\n    return screenshaverFeedbackStep <= 0.0 || screenshaverFeedbackTickAdvanced != 0;\n}\n\nfloat makerFeedbackTime(float fps, float period) {\n    return screenshaverFeedbackStep > 0.0 ? mod(iTime, period) : mod(float(iFrame) / fps, period);\n}\n#else\nfloat makerFeedbackStep() { return 1.0; }\nint makerFeedbackTick() { return iFrame; }\nbool makerFeedbackTickAdvanced() { return true; }\nfloat makerFeedbackTime(float fps, float period) { return mod(float(iFrame) / fps, period); }\n#endif\n\nconst float INK_SPEED=1e0, INK_SWIRL=8e-1, INK_RETENTION=9.85e-1, INK_WIDTH=2.4e-2, INK_PHASE=0e0;\n// Two pigments transported by a periodic, divergence-free flow.\nvec2 inkVelocity(vec2 p, float time) {\n    vec2 q = 6.2831853 * p;\n    float a = q.x + 0.7 * sin(time * 0.43);\n    float b = q.y - time * 0.29;\n    float c = 2.0 * q.x + q.y + time * 0.31;\n    return vec2(sin(a) * cos(b), -cos(a) * sin(b))\n         + INK_SWIRL * 0.32 * vec2(cos(c), -2.0 * cos(c));\n}\n\nvec2 inkRead(vec2 p, ivec2 size) {\n    vec2 cell = fract(p) * vec2(size) - 0.5;\n    ivec2 a = (ivec2(floor(cell)) + size) % size;\n    ivec2 b = (a + 1) % size;\n    vec2 f = fract(cell);\n    return mix(mix(texelFetch(iChannel0, a, 0).rg,\n                   texelFetch(iChannel0, ivec2(b.x, a.y), 0).rg, f.x),\n               mix(texelFetch(iChannel0, ivec2(a.x, b.y), 0).rg,\n                   texelFetch(iChannel0, b, 0).rg, f.x), f.y);\n}\n\nfloat inkEmitter(vec2 p, vec2 center, float angle, float width) {\n    vec2 d = fract(p - center + 0.5) - 0.5;\n    vec2 axis = vec2(cos(angle), sin(angle));\n    vec2 q = vec2(dot(d, axis) * 0.45, dot(d, vec2(-axis.y, axis.x)));\n    return exp(-dot(q, q) / (width * width));\n}\n\nvoid mainImage(out vec4 color, in vec2 pixel) {\n    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(256));\n    color = vec4(0.0, 0.0, 0.0, 1.0);\n    if (any(greaterThanEqual(ivec2(pixel), size))) return;\n\n    vec2 p = pixel / vec2(size);\n    float dt = makerFeedbackStep();\n    float time = makerFeedbackTime(30.0, 65536.0);\n    float phase = (time + INK_PHASE) * 0.8;\n    vec2 first = vec2(0.5) + 0.23 * vec2(cos(phase), sin(phase * 1.3));\n    vec2 second = vec2(0.5) - 0.24 * vec2(sin(phase * 0.8), cos(phase));\n    vec2 pigment = vec2(inkEmitter(p, first, phase, INK_WIDTH),\n                        inkEmitter(p, second, -phase, INK_WIDTH));\n    if (iFrame == 0) {\n        color.rg = 0.75 * pigment;\n        return;\n    }\n\n    float stepSize = INK_SPEED * 0.012 * dt;\n    vec2 midpoint = p - 0.5 * stepSize * inkVelocity(p, time + INK_PHASE);\n    vec2 departure = p - stepSize * inkVelocity(midpoint, time + INK_PHASE);\n    color.rg = clamp(pow(INK_RETENTION, dt) * inkRead(departure, size) + 0.14 * dt * pigment, 0.0, 1.0);\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"}],"image":[{"buffer":0},null,null,null]}
