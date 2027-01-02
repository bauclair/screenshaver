#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Möbius Coordinate Transformation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Oblique Periodic Lattice Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Deep FBM Domain Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Optical Feedback Chamber 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":70,"module_id":"screenshaver.coordinates.mobius_coordinate_transformation_2d","name":"Möbius Coordinate Transformation 2D"},{"id":102,"module_id":"screenshaver.coordinates.oblique_periodic_lattice_coordinates_2d","name":"Oblique Periodic Lattice Coordinates 2D"},{"id":115,"module_id":"screenshaver.coordinates.deep_fbm_domain_warp","name":"Deep FBM Domain Warp"},{"id":121,"module_id":"screenshaver.compositing.optical_feedback_chamber_2d","name":"Optical Feedback Chamber 2D"}],"connections":[{"from":{"node":70,"id":"transformed","name":"Transformed Position","ty":"vec2"},"to":{"node":102,"id":"center","name":"Center","ty":"vec2"}},{"from":{"node":102,"id":"transformed","name":"Transformed Coordinates","ty":"vec2"},"to":{"node":121,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":115,"id":"position","name":"Position","ty":"vec2"},"to":{"node":102,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":121,"id":"color","name":"Echo Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
uniform sampler2D iChannel0, iChannel1, iChannel2;
const float u_n70_a_real = 1e0;
const float u_n70_a_imaginary = 0e0;
const float u_n70_b_real = 0e0;
const float u_n70_b_imaginary = 0e0;
const float u_n70_c_real = 0e0;
const float u_n70_c_imaginary = 0e0;
const float u_n70_d_real = 1e0;
const float u_n70_d_imaginary = 0e0;
const float u_n70_denominator_floor = 1e-6;
const float u_n70_maximum_output = 1e4;
const float u_n102_sx = 1e0;
const float u_n102_sy = 1e0;
const float u_n102_xy = 5e-1;
const float u_n102_yx = 5e-1;
const float u_n102_px = 1e0;
const float u_n102_py = 1e0;
const float u_n102_rotation = 0e0;
const float u_n102_mode = 0e0;
const float u_n115_strength = 1.5e0;
const float u_n115_speed = 3e-1;
const float u_n115_octaves = 4e0;
const float u_n121_mirrors = 7e0;
const float u_n121_twist = 1.15e0;
const float u_n121_zoom = 1.026e0;
const float u_n121_retention = 9.62e-1;
const float u_n121_hue = 5.371429e0;
const float u_n121_gain = 5.794048e-1;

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
struct MakerMobiusResult {vec2 p;float mag;float angle;float scale;float valid;};
vec2 maker_mobius_mul(vec2 a,vec2 b){return vec2(a.x*b.x-a.y*b.y,a.x*b.y+a.y*b.x);}
vec2 maker_mobius_coeff(vec2 a,vec2 fallback){return all(isnan(a))?fallback:a;}
MakerMobiusResult maker_mobius(vec2 z,vec2 a,vec2 b,vec2 c,vec2 d,float ar,float ai,float br,float bi,float cr,float ci,float dr,float di,float eps,float cap){
 MakerMobiusResult bad=MakerMobiusResult(vec2(0.0),0.0,0.0,0.0,0.0);
 a=maker_mobius_coeff(a,vec2(ar,ai));b=maker_mobius_coeff(b,vec2(br,bi));c=maker_mobius_coeff(c,vec2(cr,ci));d=maker_mobius_coeff(d,vec2(dr,di));
 if(any(isnan(z))||any(isinf(z))||any(isnan(a))||any(isinf(a))||any(isnan(b))||any(isinf(b))||any(isnan(c))||any(isinf(c))||any(isnan(d))||any(isinf(d)))return bad;
 if(any(greaterThan(abs(z),vec2(1e8))))return bad;
 float s=max(max(max(abs(a.x),abs(a.y)),max(abs(b.x),abs(b.y))),max(max(abs(c.x),abs(c.y)),max(abs(d.x),abs(d.y))));
 if(s<1e-30)return bad;a/=s;b/=s;c/=s;d/=s;
 vec2 det=maker_mobius_mul(a,d)-maker_mobius_mul(b,c);float dm=length(det);if(dm<=1e-12)return bad;
 vec2 den=maker_mobius_mul(c,z)+d;float dn=length(den);if(dn<eps)return bad;
 vec2 num=maker_mobius_mul(a,z)+b;vec2 p=maker_mobius_mul(num,vec2(den.x,-den.y)/dn)/dn;
 float m=length(p);float sc=dm/(dn*dn);float valid=1.0;
 if(m>cap){p*=cap/m;m=cap;valid=0.0;}if(sc>cap){sc=cap;valid=0.0;}
 return MakerMobiusResult(p,m,m>0.0?atan(p.y,p.x):0.0,sc,valid);
}
struct MakerOPL { vec2 local; vec2 cell; vec2 transformed; float radius; float boundary; };
MakerOPL maker_opl_eval(vec2 p,vec2 center,vec2 phase,float sx,float sy,float xy,float yx,float px,float py,float rotation,float mode){
 if(any(isnan(p))||any(isinf(p))||any(isnan(center))||any(isinf(center))||any(isnan(phase))||any(isinf(phase)))return MakerOPL(vec2(0.0),vec2(0.0),vec2(0.0),0.0,0.0);
 vec2 q=clamp(p,vec2(-1e6),vec2(1e6))-clamp(center,vec2(-1e6),vec2(1e6));
 float a=radians(rotation), c=cos(a), s=sin(a);
 q=vec2(c*q.x-s*q.y,s*q.x+c*q.y);
 vec2 t=clamp(vec2(sx*q.x+xy*q.y,yx*q.x+sy*q.y)+clamp(phase,vec2(-1e6),vec2(1e6)),vec2(-1e5),vec2(1e5));
 vec2 period=max(vec2(px,py),vec2(0.01));
 vec2 u=t/period+vec2(mode<0.5||mode>=1.5?0.5:0.0);
 vec2 cell=floor(u), f=fract(u), centered=(f-0.5)*period;
 vec2 local=centered;
 if(mode>=0.5&&mode<1.5)local=f*period;
 else if(mode>=1.5)local=centered*(1.0-2.0*mod(cell,2.0));
 vec2 b=min(f,1.0-f)*period;
 return MakerOPL(local,cell,t,length(centered),min(b.x,b.y));
}
#if __VERSION__ < 130
float maker_fbm_cell(ivec2 cell) {
  vec2 grid = mod(vec2(cell), vec2(4093.0));
  vec3 p = fract(vec3(grid.x, grid.y, grid.x) * vec3(0.1031, 0.1030, 0.0973)
                 + vec3(0.31, 0.57, 0.73));
  p += dot(p, p.yzx + 19.19);
  return fract((p.x + p.y) * p.z);
}
#else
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
#endif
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
vec3 maker_optical_chamber_sample(vec2 p) {
#ifdef MAKER_ISF_COLOR_HISTORY
    return maker_isf_history_sample(p);
#else
    vec2 uv = p * vec2(u_resolution.y / max(u_resolution.x, 1.0), 1.0) + 0.5;
    return textureLod(iChannel0, clamp(uv, vec2(0.0), vec2(1.0)), 0.0).rgb;
#endif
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
  vec2 v115_p0=maker_warp_independent(maker_uv,u_n115_speed,u_n115_strength,u_n115_octaves);
  vec2 v70_p0=maker_mobius(maker_uv,vec2(u_n70_a_real, u_n70_a_imaginary),vec2(u_n70_b_real, u_n70_b_imaginary),vec2(u_n70_c_real, u_n70_c_imaginary),vec2(u_n70_d_real, u_n70_d_imaginary),u_n70_a_real,u_n70_a_imaginary,u_n70_b_real,u_n70_b_imaginary,u_n70_c_real,u_n70_c_imaginary,u_n70_d_real,u_n70_d_imaginary,u_n70_denominator_floor,u_n70_maximum_output).p;
  vec2 v102_p2=maker_opl_eval(v115_p0,v70_p0,vec2(0.0),u_n102_sx,u_n102_sy,u_n102_xy,u_n102_yx,u_n102_px,u_n102_py,u_n102_rotation,u_n102_mode).transformed;
  vec3 v121_p0=maker_optical_chamber_sample(v102_p2);
  fragColor=vec4(clamp(v121_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
// Screenshaver-Multipass-v1: {"buffers":[{"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform sampler2D iChannel0, iChannel1;\nvoid mainImage(out vec4 color, in vec2 pixel) {\n    vec2 p = (pixel - 0.5*iResolution.xy) / max(iResolution.y,1.0);\n    float t = mod(iTime, 62.831853) * 0.4;\n    vec3 rgb = vec3(0.0);\n    for (int i=0; i<3; ++i) {\n        float n = float(i);\n        vec2 center = vec2(0.12 + 0.09*n + 0.036*cos(t+n),\n                           0.045 + 0.029*n + 0.014*sin(t+n*1.7));\n        vec2 q = p - center;\n        float ring = exp(-abs(length(q) - 0.021 - 0.004*n)*245.0);\n        float hot = exp(-dot(q,q)*1800.0);\n        vec3 tint = 0.57 + 0.43*cos(vec3(0.0,2.1,4.2) + n*1.85 + 0.25*t);\n        rgb += tint * (0.68*ring + 0.37*hot);\n    }\n    color = vec4(clamp(rgb,0.0,1.0),1.0);\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"},{"channels":[{"buffer":0},{"buffer":1,"previous":true},null,null],"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform sampler2D iChannel0, iChannel1;\n#define SCREENSHAVER_NATIVE_FEEDBACK\n// Screenshaver grants fractional steps to native feedback passes that use\n// screenshaverFeedbackStep. Other hosts use one full step per frame.\n#ifdef SCREENSHAVER_NATIVE_FEEDBACK\nuniform float screenshaverFeedbackStep;\nuniform int screenshaverFeedbackTick, screenshaverFeedbackTickAdvanced;\n\nfloat makerFeedbackStep() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackStep : 1.0;\n}\n\nint makerFeedbackTick() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackTick : iFrame;\n}\n\nbool makerFeedbackTickAdvanced() {\n    return screenshaverFeedbackStep <= 0.0 || screenshaverFeedbackTickAdvanced != 0;\n}\n\nfloat makerFeedbackTime(float fps, float period) {\n    return screenshaverFeedbackStep > 0.0 ? mod(iTime, period) : mod(float(iFrame) / fps, period);\n}\n#else\nfloat makerFeedbackStep() { return 1.0; }\nint makerFeedbackTick() { return iFrame; }\nbool makerFeedbackTickAdvanced() { return true; }\nfloat makerFeedbackTime(float fps, float period) { return mod(float(iFrame) / fps, period); }\n#endif\n\nconst float CHAMBER_MIRRORS=7e0, CHAMBER_TWIST=1.15e0, CHAMBER_ZOOM=1.026e0;\nconst float CHAMBER_RETENTION=9.62e-1, CHAMBER_HUE=5.371429e0, CHAMBER_GAIN=5.794048e-1;\nvec3 chamberSample(sampler2D image, vec2 uv) {\n    if (any(lessThan(uv, vec2(0.0))) || any(greaterThan(uv, vec2(1.0)))) return vec3(0.0);\n    ivec2 size = textureSize(image, 0);\n    vec2 p = clamp(uv * vec2(size) - 0.5, vec2(0.0), vec2(size - 1));\n    ivec2 a = ivec2(p), b = min(a + 1, size - 1);\n    vec2 f = fract(p);\n    return mix(mix(texelFetch(image, a, 0).rgb, texelFetch(image, ivec2(b.x,a.y), 0).rgb, f.x),\n               mix(texelFetch(image, ivec2(a.x,b.y), 0).rgb, texelFetch(image, b, 0).rgb, f.x), f.y);\n}\n\nvec3 chamberHue(vec3 rgb, float angle) {\n    const vec3 axis = vec3(0.577350269);\n    float c = cos(angle), s = sin(angle);\n    return max(vec3(0.0), rgb*c + cross(axis,rgb)*s + axis*dot(axis,rgb)*(1.0-c));\n}\n\nvoid mainImage(out vec4 color, in vec2 pixel) {\n    vec2 uv = pixel / max(iResolution.xy, vec2(1.0));\n    vec2 aspect = vec2(iResolution.x / max(iResolution.y, 1.0), 1.0);\n    vec2 p = (uv - 0.5) * aspect;\n    float radius = length(p);\n    float angle = abs(p.x) < 0.000001 ? sign(p.y)*1.570796327 : atan(p.y,p.x);\n    float sector = 6.283185307 / CHAMBER_MIRRORS;\n    float folded = CHAMBER_MIRRORS < 1.5 ? angle\n                 : abs(mod(angle + 0.5*sector, sector) - 0.5*sector);\n    vec2 sourcePoint = radius * vec2(cos(folded), sin(folded));\n    vec3 emitter = clamp(chamberSample(iChannel0, sourcePoint/aspect + 0.5), 0.0, 1.0);\n    // Suppress a dim background so the echoes do not accumulate into a flat wash.\n    emitter = max(vec3(0.0), (emitter - 0.025) / 0.975);\n\n    float dt = makerFeedbackStep();\n    float turn = radians(CHAMBER_TWIST) * dt;\n    vec2 previous = mat2(cos(turn), sin(turn), -sin(turn), cos(turn)) * p / pow(CHAMBER_ZOOM, dt);\n    vec3 echo = iFrame == 0 ? vec3(0.0) : chamberSample(iChannel1, previous/aspect + 0.5);\n    echo = chamberHue(echo, radians(CHAMBER_HUE) * dt) * pow(CHAMBER_RETENTION, dt);\n    vec3 injection = 1.0 - pow(1.0 - clamp(emitter * CHAMBER_GAIN, 0.0, 0.98), vec3(dt));\n    color = vec4(clamp(echo + injection * (1.0 - echo), 0.0, 1.0), 1.0);\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"}],"image":[{"buffer":1},null,null,null]}
