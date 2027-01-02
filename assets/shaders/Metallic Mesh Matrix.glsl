#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Periodic Vortex Vector Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cell-Indexed Temporal Oscillator 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Flow Advected Ink 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Depth-Dependent Tapered Mask 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":79,"module_id":"screenshaver.fields.periodic_vortex_vector_field_2d","name":"Periodic Vortex Vector Field 2D"},{"id":85,"module_id":"screenshaver.animation.cell_indexed_temporal_oscillator_2d","name":"Cell-Indexed Temporal Oscillator 2D"},{"id":147,"module_id":"screenshaver.fields.flow_advected_ink_2d","name":"Flow Advected Ink 2D"},{"id":200,"module_id":"screenshaver.fields.depth_dependent_tapered_mask_2d","name":"Depth-Dependent Tapered Mask 2D"}],"connections":[{"from":{"node":79,"id":"displaced","name":"Displaced Position","ty":"vec2"},"to":{"node":85,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":85,"id":"cell_local_coordinates","name":"Cell Local Coordinates","ty":"vec2"},"to":{"node":147,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":147,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":200,"id":"boundary","name":"Boundary Response","ty":"float"},"to":{"node":79,"id":"time_offset","name":"Time Offset","ty":"float"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
uniform sampler2D iChannel0, iChannel1, iChannel2;
const float u_n79_fx = 2e0;
const float u_n79_fy = 2e0;
const float u_n79_sx = 3e-1;
const float u_n79_sy = -2e-1;
const float u_n79_px = 0e0;
const float u_n79_py = 0e0;
const float u_n79_orientation = 0e0;
const float u_n79_rotation = 0e0;
const float u_n79_rotation_speed = 0e0;
const float u_n79_strength = 1e0;
const float u_n79_displacement = 2.5e-1;
const float u_n79_mode = 0e0;
const float u_n85_cell_width = 2e-1;
const float u_n85_cell_height = 2e-1;
const float u_n85_frequency = 1e0;
const float u_n85_frequency_variation = 5e-1;
const float u_n85_phase_variation = 1e0;
const float u_n85_seed = 1e0;
const float u_n85_waveform = 0e0;
const float u_n147_speed = 1e0;
const float u_n147_swirl = 8e-1;
const float u_n147_retention = 9.85e-1;
const float u_n147_width = 2.4e-2;
const float u_n147_phase = 0e0;
const vec3 u_n147_pigment_a = vec3(9.090926e-1,4.289685e-1,9.564014e-1);
const vec3 u_n147_pigment_b = vec3(6.3510823e-1,9.959599e-1,9.3894696e-1);
const float u_n200_initial_width = 1e-1;
const float u_n200_taper = 5e-1;
const float u_n200_max_width = 1e1;
const float u_n200_softness = 5e-2;
const float u_n200_orientation = 0e0;
const float u_n200_extension = 0e0;
const float u_n200_response = 1e0;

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
struct MakerPVFResult { vec2 v; float magnitude; vec2 direction; float potential; vec2 displaced; };
mat2 maker_pvf_rot(float a){float c=cos(a),s=sin(a);return mat2(c,s,-s,c);}
MakerPVFResult maker_pvf_eval(vec2 p,float offset,vec2 phase,float fx,float fy,float sx,float sy,float px,float py,float orientation,float rotation,float rotation_speed,float strength,float displacement,float mode){
 if(any(isnan(p))||any(isinf(p))||any(isnan(phase))||any(isinf(phase))||isnan(offset)||isinf(offset)||isnan(u_time)||isinf(u_time))return MakerPVFResult(vec2(0),0.0,vec2(0),0.0,vec2(0));
 p=clamp(p,vec2(-1e4),vec2(1e4));float t=clamp(u_time+offset,-1e5,1e5);mat2 r=maker_pvf_rot(radians(orientation));vec2 q=p*r;vec2 k=vec2(fx,fy);vec2 a=k*q+vec2(sx,sy)*t+radians(vec2(px,py))+clamp(phase,vec2(-1e5),vec2(1e5));vec2 s=sin(a),c=cos(a);vec2 v=vec2(fy*s.x*c.y,-fx*c.x*s.y);float m=length(v);if(mode>=0.5)v=mode<1.5?(m>1e-6?v/m:vec2(0)):v/sqrt(1.0+m*m);v=r*maker_pvf_rot(radians(rotation+rotation_speed*t))*v*strength;m=length(v);return MakerPVFResult(v,m,m>1e-6?v/m:vec2(0),s.x*s.y,p+v*displacement);
}
vec2 maker_cto(vec2 p,float offset,float w,float h,float f,float fv,float pv,float seed,float mode){vec2 c=floor(p/vec2(w,h));float a=fract(sin(dot(c,vec2(83.7,149.3))+seed*.13)*43758.5453);float b=fract(sin(dot(c,vec2(213.1,57.9))+seed*.19)*19341.13);float clock=(u_time+offset)*f*(1.0+fv*(2.0*a-1.0))+pv*b;float t=fract(clock);float v=.5+.5*sin(6.2831853*t);if(mode>.5)v=1.0-abs(2.0*t-1.0);if(mode>1.5)v=t;if(mode>2.5)v=step(.5,t);if(mode>3.5){float n=floor(clock);float h0=fract(sin(dot(c,vec2(97.3,173.1))+seed*.17+n*41.73)*43758.5453);float h1=fract(sin(dot(c,vec2(97.3,173.1))+seed*.17+(n+1.)*41.73)*43758.5453);v=mode>4.5?mix(h0,h1,t*t*(3.-2.*t)):h0;}return vec2(v,t);}
vec2 maker_ink_sample(sampler2D state, vec2 p) {
#ifdef MAKER_ISF_FEEDBACK_PAIR
    return maker_isf_feedback_sample(p);
#else
    ivec2 size = clamp(textureSize(state, 0), ivec2(1), ivec2(256));
    vec2 uv = p * vec2(u_resolution.y / max(u_resolution.x, 1.0), 1.0) + 0.5;
    vec2 grid = clamp(uv * vec2(size) - 0.5, vec2(0.0), vec2(size - 1));
    ivec2 a = ivec2(grid);
    ivec2 b = min(a + 1, size - 1);
    vec2 f = fract(grid);
    return mix(mix(texelFetch(state, a, 0).rg, texelFetch(state, ivec2(b.x,a.y), 0).rg, f.x),
               mix(texelFetch(state, ivec2(a.x,b.y), 0).rg, texelFetch(state, b, 0).rg, f.x), f.y);
#endif
}
vec3 maker_ink_color(vec2 ink, vec3 a, vec3 b) {
    return vec3(0.014, 0.019, 0.037) + (1.0 - exp(-2.3 * (ink.x * a + ink.y * b)));
}
struct MakerDTM { float mask; float boundary; float width; float longitudinal; float transverse; };
MakerDTM maker_dtm_eval(vec2 pos,vec2 center,float wm,float am,float initial,float taper,float maxw,float soft,float angle,float extension,float response){
 if(any(isnan(pos))||any(isinf(pos))||any(isnan(center))||any(isinf(center))||isnan(wm)||isinf(wm)||isnan(am)||isinf(am))return MakerDTM(0.0,0.0,0.0,0.0,0.0);
 vec2 q=clamp(pos,vec2(-1e6),vec2(1e6))-clamp(center,vec2(-1e6),vec2(1e6));
 float a=radians(angle)+clamp(am,-1e5,1e5),c=cos(a),s=sin(a);
 float longitudinal=dot(q,vec2(-s,c)), transverse=abs(dot(q,vec2(c,s)));
 float z=extension<0.5?longitudinal:(extension<1.5?-longitudinal:abs(longitudinal));
 float w=clamp(max(0.0,initial+taper*max(z,0.0))*clamp(wm,0.0,100.0),0.0,maxw);
 float d=transverse-w, m=0.0;
 if(z>=0.0 && w>0.0){
  if(response<0.5||soft<=0.0)m=d<=0.0?1.0:0.0;
  else if(response<1.5)m=1.0-smoothstep(0.0,soft,max(d,0.0));
  else m=exp(-min(max(d,0.0)/max(soft,1e-6),80.0));
 }
 return MakerDTM(m,d,w,longitudinal,transverse);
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
  float v200_p1=maker_dtm_eval(maker_uv,vec2(0.0),1.0,0.0,u_n200_initial_width,u_n200_taper,u_n200_max_width,u_n200_softness,u_n200_orientation,u_n200_extension,u_n200_response).boundary;
  vec2 v79_p4=maker_pvf_eval(maker_uv,v200_p1,vec2(0.0),u_n79_fx,u_n79_fy,u_n79_sx,u_n79_sy,u_n79_px,u_n79_py,u_n79_orientation,u_n79_rotation,u_n79_rotation_speed,u_n79_strength,u_n79_displacement,u_n79_mode).displaced;
  vec2 v85_p3=fract(v79_p4/vec2(u_n85_cell_width,u_n85_cell_height));
  vec3 v147_p1=maker_ink_color(maker_ink_sample(iChannel0, v85_p3), u_n147_pigment_a, u_n147_pigment_b);
  fragColor=vec4(clamp(v147_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
// Screenshaver-Multipass-v1: {"buffers":[{"channels":[{"buffer":0,"previous":true},null,null,null],"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform sampler2D iChannel0, iChannel1;\n#define SCREENSHAVER_NATIVE_FEEDBACK\n// Screenshaver grants fractional steps to native feedback passes that use\n// screenshaverFeedbackStep. Other hosts use one full step per frame.\n#ifdef SCREENSHAVER_NATIVE_FEEDBACK\nuniform float screenshaverFeedbackStep;\nuniform int screenshaverFeedbackTick, screenshaverFeedbackTickAdvanced;\n\nfloat makerFeedbackStep() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackStep : 1.0;\n}\n\nint makerFeedbackTick() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackTick : iFrame;\n}\n\nbool makerFeedbackTickAdvanced() {\n    return screenshaverFeedbackStep <= 0.0 || screenshaverFeedbackTickAdvanced != 0;\n}\n\nfloat makerFeedbackTime(float fps, float period) {\n    return screenshaverFeedbackStep > 0.0 ? mod(iTime, period) : mod(float(iFrame) / fps, period);\n}\n#else\nfloat makerFeedbackStep() { return 1.0; }\nint makerFeedbackTick() { return iFrame; }\nbool makerFeedbackTickAdvanced() { return true; }\nfloat makerFeedbackTime(float fps, float period) { return mod(float(iFrame) / fps, period); }\n#endif\n\nconst float INK_SPEED=1e0, INK_SWIRL=8e-1, INK_RETENTION=9.85e-1, INK_WIDTH=2.4e-2, INK_PHASE=0e0;\n// Two pigments transported by a periodic, divergence-free flow.\nvec2 inkVelocity(vec2 p, float time) {\n    vec2 q = 6.2831853 * p;\n    float a = q.x + 0.7 * sin(time * 0.43);\n    float b = q.y - time * 0.29;\n    float c = 2.0 * q.x + q.y + time * 0.31;\n    return vec2(sin(a) * cos(b), -cos(a) * sin(b))\n         + INK_SWIRL * 0.32 * vec2(cos(c), -2.0 * cos(c));\n}\n\nvec2 inkRead(vec2 p, ivec2 size) {\n    vec2 cell = fract(p) * vec2(size) - 0.5;\n    ivec2 a = (ivec2(floor(cell)) + size) % size;\n    ivec2 b = (a + 1) % size;\n    vec2 f = fract(cell);\n    return mix(mix(texelFetch(iChannel0, a, 0).rg,\n                   texelFetch(iChannel0, ivec2(b.x, a.y), 0).rg, f.x),\n               mix(texelFetch(iChannel0, ivec2(a.x, b.y), 0).rg,\n                   texelFetch(iChannel0, b, 0).rg, f.x), f.y);\n}\n\nfloat inkEmitter(vec2 p, vec2 center, float angle, float width) {\n    vec2 d = fract(p - center + 0.5) - 0.5;\n    vec2 axis = vec2(cos(angle), sin(angle));\n    vec2 q = vec2(dot(d, axis) * 0.45, dot(d, vec2(-axis.y, axis.x)));\n    return exp(-dot(q, q) / (width * width));\n}\n\nvoid mainImage(out vec4 color, in vec2 pixel) {\n    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(256));\n    color = vec4(0.0, 0.0, 0.0, 1.0);\n    if (any(greaterThanEqual(ivec2(pixel), size))) return;\n\n    vec2 p = pixel / vec2(size);\n    float dt = makerFeedbackStep();\n    float time = makerFeedbackTime(30.0, 65536.0);\n    float phase = (time + INK_PHASE) * 0.8;\n    vec2 first = vec2(0.5) + 0.23 * vec2(cos(phase), sin(phase * 1.3));\n    vec2 second = vec2(0.5) - 0.24 * vec2(sin(phase * 0.8), cos(phase));\n    vec2 pigment = vec2(inkEmitter(p, first, phase, INK_WIDTH),\n                        inkEmitter(p, second, -phase, INK_WIDTH));\n    if (iFrame == 0) {\n        color.rg = 0.75 * pigment;\n        return;\n    }\n\n    float stepSize = INK_SPEED * 0.012 * dt;\n    vec2 midpoint = p - 0.5 * stepSize * inkVelocity(p, time + INK_PHASE);\n    vec2 departure = p - stepSize * inkVelocity(midpoint, time + INK_PHASE);\n    color.rg = clamp(pow(INK_RETENTION, dt) * inkRead(departure, size) + 0.14 * dt * pigment, 0.0, 1.0);\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"}],"image":[{"buffer":0},null,null,null]}
