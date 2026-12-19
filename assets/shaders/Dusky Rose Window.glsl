#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Circle Inversion Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Kaleidoscopic Sector Fold — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Flow Advected Ink 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Component-Wise Coordinate Transformation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * 2D Rotation — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":13,"module_id":"screenshaver.coordinates.circle_inversion_coordinates_2d","name":"Circle Inversion Coordinates 2D"},{"id":45,"module_id":"screenshaver.coordinates.kaleidoscopic_sector_fold","name":"Kaleidoscopic Sector Fold"},{"id":51,"module_id":"screenshaver.fields.flow_advected_ink_2d","name":"Flow Advected Ink 2D"},{"id":119,"module_id":"screenshaver.coordinates.component_wise_coordinate_transformation_2d","name":"Component-Wise Coordinate Transformation 2D"},{"id":127,"module_id":"screenshaver.math.rotation2d","name":"2D Rotation"}],"connections":[{"from":{"node":13,"id":"inverted","name":"Inverted Position","ty":"vec2"},"to":{"node":127,"id":"vector","name":"Vector","ty":"vec2"}},{"from":{"node":45,"id":"folded","name":"Folded Position","ty":"vec2"},"to":{"node":51,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":51,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":119,"id":"transformed_coordinates","name":"Transformed Coordinates","ty":"vec2"},"to":{"node":13,"id":"center","name":"Center","ty":"vec2"}},{"from":{"node":127,"id":"rotated","name":"Rotated","ty":"vec2"},"to":{"node":45,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
uniform sampler2D iChannel0, iChannel1, iChannel2;
const float u_n13_radius = 1e0;
const float u_n13_minimum_radius = 1e-3;
const float u_n13_maximum_distance = 1e3;
const float u_n13_mode = 0e0;
const float u_n45_sectors = 1.2e1;
const float u_n45_rotation = 0e0;
const float u_n45_speed = 0e0;
const float u_n45_scale = 1e0;
const float u_n45_symmetry_mode = 0e0;
const float u_n45_angular_smoothing = 0e0;
const float u_n45_smoothing_profile = 0e0;
const float u_n51_speed = 1e0;
const float u_n51_swirl = 8e-1;
const float u_n51_retention = 9.85e-1;
const float u_n51_width = 2.4e-2;
const float u_n51_phase = 0e0;
const vec3 u_n51_pigment_a = vec3(9.7522455e-1,8.7919736e-1,8.1214315e-1);
const vec3 u_n51_pigment_b = vec3(4.2706823e-1,2.2351511e-1,2.85893e-1);
const float u_n119_x_operator = 2e0;
const float u_n119_y_operator = 0e0;
const float u_n119_input_scale = 1e0;
const float u_n119_input_offset = 0e0;
const float u_n119_period = 1e0;
const float u_n119_clamp_min = -1e0;
const float u_n119_clamp_max = 1e0;
const float u_n119_exponent = 1e0;
const float u_n119_output_scale = 1e0;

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
struct MakerCIResult { vec2 inverted; float original_radius; float inverted_radius; float magnification; float validity; };
MakerCIResult maker_ci_eval(vec2 p,vec2 c,float multiplier,float radius,float minimum_radius,float maximum_distance,float mode){
 if(any(isnan(p))||any(isinf(p))||any(isnan(c))||any(isinf(c))||isnan(multiplier)||isinf(multiplier))return MakerCIResult(vec2(0),0.,0.,0.,0.);
 vec2 q=clamp(p,vec2(-1e10),vec2(1e10))-clamp(c,vec2(-1e10),vec2(1e10));float r=length(q);float R=radius*clamp(multiplier,0.0001,100.0);float m=minimum_radius;
 float k=R*R/(mode<0.5?max(r*r,m*m):r*r+m*m);float d=r*k;float bounded=min(d,maximum_distance);vec2 v=r>0.?q/r*bounded:vec2(0.);float valid=mode<0.5&&r>=m&&d<=maximum_distance&&multiplier>=0.0001&&multiplier<=100.&&all(equal(p,clamp(p,vec2(-1e10),vec2(1e10))))&&all(equal(c,clamp(c,vec2(-1e10),vec2(1e10))))?1.:0.;
 return MakerCIResult(clamp(c,vec2(-1e10),vec2(1e10))+v,r,bounded,k,valid);
}
vec2 maker_kaleidoscopic_sector_fold(vec2 p,float sectors,float rotation,float speed,float scale,float mode,float angular_smoothing,float smoothing_profile){
 float n=clamp(floor(sectors+0.5),2.0,32.0);
 float sector=6.28318530718/n;
 if(dot(p,p)==0.0) return vec2(0.0);
 float angle=atan(p.y,p.x)-rotation-u_time*speed;
 float folded=abs(mod(angle+0.5*sector,sector)-0.5*sector);
 if(mode<.5 && angular_smoothing>0.){float k=sector*clamp(angular_smoothing,0.,.24);float a=folded;float b=.5*sector-a;if(a<k)folded=smoothing_profile<.5?.5*k+.5*a*a/k:k*(sqrt(1.+a*a/(k*k))*1.41421356237-1.);else if(b<k)folded=.5*sector-(smoothing_profile<.5?.5*k+.5*b*b/k:k*(sqrt(1.+b*b/(k*k))*1.41421356237-1.));}
 if(mode>=0.5) folded=mod(angle+0.5*sector,sector)-0.5*sector;
 return vec2(cos(folded),sin(folded))*length(p)*max(scale,0.0001);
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
float maker_component_op(float x,float op,float period,float lo,float hi,float exponent){if(op<.5)return x;if(op<1.5)return floor(x);if(op<2.5)return fract(x);if(op<3.5)return abs(x);if(op<4.5)return sin(x);if(op<5.5)return cos(x);if(op<6.5){float c=cos(x);return sin(x)/(c<0.0?-max(abs(c),.01):max(abs(c),.01));}if(op<7.5)return atan(x);if(op<8.5)return mod(x,max(period,.001));if(op<9.5)return clamp(x,min(lo,hi),max(lo,hi));if(op>=10.5){if(op<11.5)return log(max(x,1e-6));if(op<12.5)return log2(max(x,1e-6));if(op<13.5)return sign(x)*log(1.0+abs(x));if(op<14.5)return exp(clamp(x,-40.0,40.0));return exp2(clamp(x,-40.0,40.0));}return sign(x)*pow(min(abs(x),10000.0),exponent);}
vec2 maker_component_wise_coordinate_transformation_2d(vec2 p,vec2 c,float t,float ox,float oy,float scale,float offset,float period,float lo,float hi,float exponent,float outscale){vec2 q=(p-c)*scale+offset;return c+outscale*vec2(maker_component_op(q.x,ox,period,lo,hi,exponent),maker_component_op(q.y,oy,period,lo,hi,exponent));}
vec2 maker_rotate_2d(vec2 v, float angle) {
    float c = cos(angle);
    float s = sin(angle);
    return vec2(c * v.x - s * v.y, s * v.x + c * v.y);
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
  vec2 v119_p0=maker_component_wise_coordinate_transformation_2d(maker_uv,vec2(0.0),0.0,u_n119_x_operator,u_n119_y_operator,u_n119_input_scale,u_n119_input_offset,u_n119_period,u_n119_clamp_min,u_n119_clamp_max,u_n119_exponent,u_n119_output_scale);
  vec2 v13_p0=maker_ci_eval(maker_uv,v119_p0,1.0,u_n13_radius,u_n13_minimum_radius,u_n13_maximum_distance,u_n13_mode).inverted;
  vec2 v127_p0=maker_rotate_2d(v13_p0,u_time);
  vec2 v45_p0=maker_kaleidoscopic_sector_fold(v127_p0,u_n45_sectors,u_n45_rotation,u_n45_speed,u_n45_scale,u_n45_symmetry_mode,u_n45_angular_smoothing,u_n45_smoothing_profile);
  vec3 v51_p1=maker_ink_color(maker_ink_sample(iChannel0, v45_p0), u_n51_pigment_a, u_n51_pigment_b);
  fragColor=vec4(clamp(v51_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
// Screenshaver-Multipass-v1: {"buffers":[{"channels":[{"buffer":0,"previous":true},null,null,null],"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform sampler2D iChannel0, iChannel1;\n#define SCREENSHAVER_NATIVE_FEEDBACK\n// Screenshaver grants fractional steps to native feedback passes that use\n// screenshaverFeedbackStep. Other hosts use one full step per frame.\n#ifdef SCREENSHAVER_NATIVE_FEEDBACK\nuniform float screenshaverFeedbackStep;\nuniform int screenshaverFeedbackTick, screenshaverFeedbackTickAdvanced;\n\nfloat makerFeedbackStep() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackStep : 1.0;\n}\n\nint makerFeedbackTick() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackTick : iFrame;\n}\n\nbool makerFeedbackTickAdvanced() {\n    return screenshaverFeedbackStep <= 0.0 || screenshaverFeedbackTickAdvanced != 0;\n}\n\nfloat makerFeedbackTime(float fps, float period) {\n    return screenshaverFeedbackStep > 0.0 ? mod(iTime, period) : mod(float(iFrame) / fps, period);\n}\n#else\nfloat makerFeedbackStep() { return 1.0; }\nint makerFeedbackTick() { return iFrame; }\nbool makerFeedbackTickAdvanced() { return true; }\nfloat makerFeedbackTime(float fps, float period) { return mod(float(iFrame) / fps, period); }\n#endif\n\nconst float INK_SPEED=1e0, INK_SWIRL=8e-1, INK_RETENTION=9.85e-1, INK_WIDTH=2.4e-2, INK_PHASE=0e0;\n// Two pigments transported by a periodic, divergence-free flow.\nvec2 inkVelocity(vec2 p, float time) {\n    vec2 q = 6.2831853 * p;\n    float a = q.x + 0.7 * sin(time * 0.43);\n    float b = q.y - time * 0.29;\n    float c = 2.0 * q.x + q.y + time * 0.31;\n    return vec2(sin(a) * cos(b), -cos(a) * sin(b))\n         + INK_SWIRL * 0.32 * vec2(cos(c), -2.0 * cos(c));\n}\n\nvec2 inkRead(vec2 p, ivec2 size) {\n    vec2 cell = fract(p) * vec2(size) - 0.5;\n    ivec2 a = (ivec2(floor(cell)) + size) % size;\n    ivec2 b = (a + 1) % size;\n    vec2 f = fract(cell);\n    return mix(mix(texelFetch(iChannel0, a, 0).rg,\n                   texelFetch(iChannel0, ivec2(b.x, a.y), 0).rg, f.x),\n               mix(texelFetch(iChannel0, ivec2(a.x, b.y), 0).rg,\n                   texelFetch(iChannel0, b, 0).rg, f.x), f.y);\n}\n\nfloat inkEmitter(vec2 p, vec2 center, float angle, float width) {\n    vec2 d = fract(p - center + 0.5) - 0.5;\n    vec2 axis = vec2(cos(angle), sin(angle));\n    vec2 q = vec2(dot(d, axis) * 0.45, dot(d, vec2(-axis.y, axis.x)));\n    return exp(-dot(q, q) / (width * width));\n}\n\nvoid mainImage(out vec4 color, in vec2 pixel) {\n    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(256));\n    color = vec4(0.0, 0.0, 0.0, 1.0);\n    if (any(greaterThanEqual(ivec2(pixel), size))) return;\n\n    vec2 p = pixel / vec2(size);\n    float dt = makerFeedbackStep();\n    float time = makerFeedbackTime(30.0, 65536.0);\n    float phase = (time + INK_PHASE) * 0.8;\n    vec2 first = vec2(0.5) + 0.23 * vec2(cos(phase), sin(phase * 1.3));\n    vec2 second = vec2(0.5) - 0.24 * vec2(sin(phase * 0.8), cos(phase));\n    vec2 pigment = vec2(inkEmitter(p, first, phase, INK_WIDTH),\n                        inkEmitter(p, second, -phase, INK_WIDTH));\n    if (iFrame == 0) {\n        color.rg = 0.75 * pigment;\n        return;\n    }\n\n    float stepSize = INK_SPEED * 0.012 * dt;\n    vec2 midpoint = p - 0.5 * stepSize * inkVelocity(p, time + INK_PHASE);\n    vec2 departure = p - stepSize * inkVelocity(midpoint, time + INK_PHASE);\n    color.rg = clamp(pow(INK_RETENTION, dt) * inkRead(departure, size) + 0.14 * dt * pigment, 0.0, 1.0);\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"}],"image":[{"buffer":0},null,null,null]}
