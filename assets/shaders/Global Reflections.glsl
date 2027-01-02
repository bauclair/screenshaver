#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Reflection-Axis Distance Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Analytical Spherical Lens 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Stereographic Sphere Projection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Flow Advected Ink 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":26,"module_id":"screenshaver.coordinates.reflection_axis_distance_coordinates_2d","name":"Reflection-Axis Distance Coordinates 2D"},{"id":37,"module_id":"screenshaver.geometry.analytical_spherical_lens_3d","name":"Analytical Spherical Lens 3D"},{"id":126,"module_id":"screenshaver.coordinates.stereographic_sphere_projection","name":"Stereographic Sphere Projection"},{"id":147,"module_id":"screenshaver.fields.flow_advected_ink_2d","name":"Flow Advected Ink 2D"}],"connections":[{"from":{"node":26,"id":"folded_coordinates","name":"Folded Coordinates","ty":"vec2"},"to":{"node":147,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":37,"id":"exit_direction","name":"Exit Direction","ty":"vec3"},"to":{"node":126,"id":"center","name":"Sphere Center","ty":"vec3"}},{"from":{"node":126,"id":"plane_out","name":"Projected Plane Position","ty":"vec2"},"to":{"node":26,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":147,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
uniform sampler2D iChannel0, iChannel1, iChannel2;
const float u_n26_orientation = 0e0;
const float u_n26_axis_offset = 0e0;
const float u_n26_reflection_displacement = 0e0;
const float u_n26_distance_scale = 1e0;
const float u_n26_distance_exponent = 1e0;
const float u_n37_radius = 1e0;
const float u_n37_exterior = 1e0;
const float u_n37_interior = 1.5e0;
const float u_n126_radius = 1e0;
const float u_n126_axis = 1e0;
const float u_n126_pole = 0e0;
const float u_n126_plane_scale = 1e0;
const float u_n126_floor = 1e-6;
const float u_n126_cap = 1e4;
const float u_n147_speed = 1e0;
const float u_n147_swirl = 8e-1;
const float u_n147_retention = 9.85e-1;
const float u_n147_width = 2.4e-2;
const float u_n147_phase = 0e0;
const vec3 u_n147_pigment_a = vec3(5.753537e-1,2.0701475e-1,8.594785e-2);
const vec3 u_n147_pigment_b = vec3(1.0798086e-1,5.8133267e-2,7.889225e-1);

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
struct MakerReflectResult{vec2 reflected;vec2 folded;float signed_axis;float separation;float modulated;};
MakerReflectResult maker_reflection_axis_distance_coordinates_2d(vec2 p,vec2 c,float t,float angle,float offset,float shift,float scale,float exponent){float a=radians(angle);vec2 n=vec2(-sin(a),cos(a));float d=dot(p-c,n)-offset;vec2 r=p+n*(shift-2.0*d);float s=length(r-p);return MakerReflectResult(r,p+n*(abs(d)-d),d,s,pow(max(s*scale,0.0),exponent));}
vec3 maker_sl3_unit(vec3 v){if(any(isnan(v))||any(isinf(v)))return vec3(0.0);float m=max(max(abs(v.x),abs(v.y)),abs(v.z));if(m==0.0)return vec3(0.0);v/=m;return v*inversesqrt(dot(v,v));}
struct MakerSL3Result {vec3 direction;vec3 exit_pos;vec3 entry_pos;float travel;float hit;float transmission;};
vec3 maker_sl3_bend(vec3 d,vec3 n,float eta){float c=clamp(-dot(d,n),0.0,1.0);float k=1.0-eta*eta*(1.0-c*c);if(k<0.0)return vec3(0.0);return maker_sl3_unit(eta*d+(eta*c-sqrt(k))*n);}
MakerSL3Result maker_sl3_eval(vec3 o,vec3 d,vec3 center,float radius,float ext,float interior){
 MakerSL3Result r=MakerSL3Result(vec3(0.0),vec3(0.0),vec3(0.0),0.0,0.0,0.0);
 if(any(isnan(o))||any(isinf(o))||any(isnan(center))||any(isinf(center)))return r;
 d=maker_sl3_unit(d);if(dot(d,d)==0.0)return r;
 vec3 v=o-center;if(any(greaterThan(abs(v),vec3(1e7))))return r;
 float b=dot(v,d);vec3 perp=v-b*d;float h2=radius*radius-dot(perp,perp);if(h2<0.0)return r;
 float h=sqrt(h2);float nearT=-b-h;float farT=-b+h;if(farT<0.0)return r;
 bool inside=dot(v,v)<radius*radius;vec3 entry;vec3 internal=d;
 if(inside){entry=v;}else{if(nearT<0.0)return r;entry=perp-h*d;}
 r.hit=1.0;r.entry_pos=center+entry;
 if(!inside){vec3 n=maker_sl3_unit(entry);internal=maker_sl3_bend(d,n,ext/interior);if(dot(internal,internal)==0.0)return r;}
 float t;if(inside){t=farT;}else{t=max(0.0,-2.0*dot(entry,internal));}
 vec3 exitLocal=entry+t*internal; r.exit_pos=center+exitLocal;r.travel=t;
 vec3 nout=maker_sl3_unit(exitLocal);r.direction=maker_sl3_bend(internal,-nout,interior/ext);
 if(dot(r.direction,r.direction)>0.0)r.transmission=1.0;return r;
}
struct MakerSSP {vec3 sphere;vec2 plane;vec3 normal;float fv;float iv;};
vec3 maker_ssp_pack(vec3 p,float axis){return axis<0.5?p.zxy:(axis<1.5?p.yzx:p);}
vec3 maker_ssp_unpack(vec3 p,float axis){return axis<0.5?p.yzx:(axis<1.5?p.zxy:p);}
MakerSSP maker_ssp(vec2 plane,vec3 sphere,vec3 center,float radius,float axis,float pole,float scale,float eps,float cap){
 MakerSSP r=MakerSSP(vec3(0.0),vec2(0.0),vec3(0.0),0.0,0.0);if(any(isnan(center))||any(isinf(center))||any(greaterThan(abs(center),vec3(1e8))))return r;
 float signp=pole<0.5?1.0:-1.0;
 if(!any(isnan(plane))&&!any(isinf(plane))&&all(lessThanEqual(abs(plane),vec2(1e8)))){vec2 q=plane/scale;float d=dot(q,q);vec3 n=vec3(2.0*q,signp*(d-1.0))/(1.0+d);r.normal=maker_ssp_pack(n,axis);r.sphere=center+radius*r.normal;r.fv=1.0;}
 if(!any(isnan(sphere))&&!any(isinf(sphere))&&all(lessThanEqual(abs(sphere),vec3(1e8)))){vec3 q=maker_ssp_unpack(sphere-center,axis);float l=length(q);if(l>1e-12){q/=l;float den=1.0-signp*q.z;if(den>=eps){vec2 v=scale*q.xy/den;if(length(v)<=cap){r.plane=v;r.iv=1.0;}}}}
 return r;
}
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
  vec3 v37_p0=maker_sl3_eval(vec3(0,0,-4),normalize(vec3(maker_uv,1.5)),vec3(0.0),u_n37_radius,u_n37_exterior,u_n37_interior).direction;
  vec2 v126_p1=maker_ssp(maker_uv,vec3(0.0,-1.0,0.0),v37_p0,u_n126_radius,u_n126_axis,u_n126_pole,u_n126_plane_scale,u_n126_floor,u_n126_cap).plane;
  vec2 v26_p1=maker_reflection_axis_distance_coordinates_2d(v126_p1,vec2(0.0),0.0,u_n26_orientation,u_n26_axis_offset,u_n26_reflection_displacement,u_n26_distance_scale,u_n26_distance_exponent).folded;
  vec3 v147_p1=maker_ink_color(maker_ink_sample(iChannel0, v26_p1), u_n147_pigment_a, u_n147_pigment_b);
  fragColor=vec4(clamp(v147_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
// Screenshaver-Multipass-v1: {"buffers":[{"channels":[{"buffer":0,"previous":true},null,null,null],"source":"#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform sampler2D iChannel0, iChannel1;\n#define SCREENSHAVER_NATIVE_FEEDBACK\n// Screenshaver grants fractional steps to native feedback passes that use\n// screenshaverFeedbackStep. Other hosts use one full step per frame.\n#ifdef SCREENSHAVER_NATIVE_FEEDBACK\nuniform float screenshaverFeedbackStep;\nuniform int screenshaverFeedbackTick, screenshaverFeedbackTickAdvanced;\n\nfloat makerFeedbackStep() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackStep : 1.0;\n}\n\nint makerFeedbackTick() {\n    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackTick : iFrame;\n}\n\nbool makerFeedbackTickAdvanced() {\n    return screenshaverFeedbackStep <= 0.0 || screenshaverFeedbackTickAdvanced != 0;\n}\n\nfloat makerFeedbackTime(float fps, float period) {\n    return screenshaverFeedbackStep > 0.0 ? mod(iTime, period) : mod(float(iFrame) / fps, period);\n}\n#else\nfloat makerFeedbackStep() { return 1.0; }\nint makerFeedbackTick() { return iFrame; }\nbool makerFeedbackTickAdvanced() { return true; }\nfloat makerFeedbackTime(float fps, float period) { return mod(float(iFrame) / fps, period); }\n#endif\n\nconst float INK_SPEED=1e0, INK_SWIRL=8e-1, INK_RETENTION=9.85e-1, INK_WIDTH=2.4e-2, INK_PHASE=0e0;\n// Two pigments transported by a periodic, divergence-free flow.\nvec2 inkVelocity(vec2 p, float time) {\n    vec2 q = 6.2831853 * p;\n    float a = q.x + 0.7 * sin(time * 0.43);\n    float b = q.y - time * 0.29;\n    float c = 2.0 * q.x + q.y + time * 0.31;\n    return vec2(sin(a) * cos(b), -cos(a) * sin(b))\n         + INK_SWIRL * 0.32 * vec2(cos(c), -2.0 * cos(c));\n}\n\nvec2 inkRead(vec2 p, ivec2 size) {\n    vec2 cell = fract(p) * vec2(size) - 0.5;\n    ivec2 a = (ivec2(floor(cell)) + size) % size;\n    ivec2 b = (a + 1) % size;\n    vec2 f = fract(cell);\n    return mix(mix(texelFetch(iChannel0, a, 0).rg,\n                   texelFetch(iChannel0, ivec2(b.x, a.y), 0).rg, f.x),\n               mix(texelFetch(iChannel0, ivec2(a.x, b.y), 0).rg,\n                   texelFetch(iChannel0, b, 0).rg, f.x), f.y);\n}\n\nfloat inkEmitter(vec2 p, vec2 center, float angle, float width) {\n    vec2 d = fract(p - center + 0.5) - 0.5;\n    vec2 axis = vec2(cos(angle), sin(angle));\n    vec2 q = vec2(dot(d, axis) * 0.45, dot(d, vec2(-axis.y, axis.x)));\n    return exp(-dot(q, q) / (width * width));\n}\n\nvoid mainImage(out vec4 color, in vec2 pixel) {\n    ivec2 size = clamp(ivec2(iResolution.xy), ivec2(1), ivec2(256));\n    color = vec4(0.0, 0.0, 0.0, 1.0);\n    if (any(greaterThanEqual(ivec2(pixel), size))) return;\n\n    vec2 p = pixel / vec2(size);\n    float dt = makerFeedbackStep();\n    float time = makerFeedbackTime(30.0, 65536.0);\n    float phase = (time + INK_PHASE) * 0.8;\n    vec2 first = vec2(0.5) + 0.23 * vec2(cos(phase), sin(phase * 1.3));\n    vec2 second = vec2(0.5) - 0.24 * vec2(sin(phase * 0.8), cos(phase));\n    vec2 pigment = vec2(inkEmitter(p, first, phase, INK_WIDTH),\n                        inkEmitter(p, second, -phase, INK_WIDTH));\n    if (iFrame == 0) {\n        color.rg = 0.75 * pigment;\n        return;\n    }\n\n    float stepSize = INK_SPEED * 0.012 * dt;\n    vec2 midpoint = p - 0.5 * stepSize * inkVelocity(p, time + INK_PHASE);\n    vec2 departure = p - stepSize * inkVelocity(midpoint, time + INK_PHASE);\n    color.rg = clamp(pow(INK_RETENTION, dt) * inkRead(departure, size) + 0.14 * dt * pigment, 0.0, 1.0);\n}\n\nvoid main() { mainImage(fragColor, gl_FragCoord.xy); }\n"}],"image":[{"buffer":0},null,null,null]}
