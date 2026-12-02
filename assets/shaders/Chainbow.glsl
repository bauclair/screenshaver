#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Clifford Torus Projection Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Configurable Lattice Value Noise 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n291_radius = 1e0;
const float u_n291_mix_angle = 4.5e1;
const float u_n291_rotation_xw = 0e0;
const float u_n291_rotation_yw = 0e0;
const float u_n430_frequency = 4e0;
const float u_n430_cx = 1e0;
const float u_n430_cy = 4.3e1;
const float u_n430_cz = 4.7e1;
const float u_n430_seed = 1e0;
const float u_n430_speed = 1e0;
const float u_n430_interpolation = 1e0;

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

struct MakerShape2 {vec3 projected; float fourth; float valid;};
MakerShape2 maker_clifford_torus_projection_field(vec2 position,vec2 center,float radius,float mix_angle,float rotation_xw,float rotation_yw){
vec2 a=(position-center)*6.2831853;float b=radians(mix_angle);vec4 q=vec4(cos(b)*vec2(cos(a.x),sin(a.x)),sin(b)*vec2(cos(a.y),sin(a.y)));float c=cos(radians(rotation_xw)),s=sin(radians(rotation_xw));q.xw=mat2(c,s,-s,c)*q.xw;c=cos(radians(rotation_yw));s=sin(radians(rotation_yw));q.yw=mat2(c,s,-s,c)*q.yw;float d=1.-q.w;return MakerShape2(radius*q.xyz/max(d,1e-5),q.w,step(1e-5,d));
}
struct MakerCLVN { float noise; float signed_noise; vec3 gradient; };
float maker_clvn_hash(int n,uint seed){
 uint h=uint(n+800000000) ^ (seed*747796405u);
 h^=h>>16u; h*=2246822519u; h^=h>>13u; h*=3266489917u; h^=h>>16u;
 return float(h & 16777215u)/16777215.0;
}
MakerCLVN maker_clvn_eval(vec3 p,float offset,float mult,float freq,float cx,float cy,float cz,float seed,float speed,float interp){
 if(any(isnan(p))||any(isinf(p))||isnan(offset)||isinf(offset)||isnan(mult)||isinf(mult)||isnan(u_time)||isinf(u_time))return MakerCLVN(0.0,0.0,vec3(0.0));
 vec3 raw=clamp(p,vec3(-1e6),vec3(1e6))*freq*clamp(mult,-16.0,16.0)+vec3(speed*(clamp(u_time,-1e5,1e5)+clamp(offset,-1e5,1e5)));vec3 q=clamp(raw,vec3(-1e6),vec3(1e6));
 ivec3 cell=ivec3(floor(q)), c=ivec3(clamp(floor(vec3(cx,cy,cz)+0.5),vec3(1.0),vec3(257.0)));
 int n=cell.x*c.x+cell.y*c.y+cell.z*c.z;
 uint s=uint(clamp(floor(seed+0.5),0.0,65535.0));
 vec3 w=fract(q),t=w;vec3 dw=vec3(1.0);if(interp>=1.5)dw=30.0*t*t*(t-1.0)*(t-1.0);else if(interp>=0.5)dw=6.0*t*(1.0-t);
 if(interp>=1.5)w=w*w*w*(w*(6.0*w-15.0)+10.0); else if(interp>=0.5)w=w*w*(3.0-2.0*w);
 float a=mix(maker_clvn_hash(n,s),maker_clvn_hash(n+c.x,s),w.x);
 float b=mix(maker_clvn_hash(n+c.y,s),maker_clvn_hash(n+c.y+c.x,s),w.x);
 float d=mix(maker_clvn_hash(n+c.z,s),maker_clvn_hash(n+c.z+c.x,s),w.x);
 float e=mix(maker_clvn_hash(n+c.z+c.y,s),maker_clvn_hash(n+c.z+c.y+c.x,s),w.x);
 float v=clamp(mix(mix(a,b,w.y),mix(d,e,w.y),w.z),0.0,1.0);
 float dx=mix(mix(maker_clvn_hash(n+c.x,s)-maker_clvn_hash(n,s),maker_clvn_hash(n+c.y+c.x,s)-maker_clvn_hash(n+c.y,s),w.y),mix(maker_clvn_hash(n+c.z+c.x,s)-maker_clvn_hash(n+c.z,s),maker_clvn_hash(n+c.z+c.y+c.x,s)-maker_clvn_hash(n+c.z+c.y,s),w.y),w.z);vec3 g=vec3(dx,mix(b-a,e-d,w.z),mix(d,e,w.y)-mix(a,b,w.y))*dw*freq*clamp(mult,-16.0,16.0);g*=vec3(lessThan(abs(raw),vec3(1e6)))*vec3(lessThan(abs(p),vec3(1e6)));return MakerCLVN(v,2.0*v-1.0,g);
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
  vec3 v291_p0=maker_clifford_torus_projection_field(maker_uv,vec2(0.5),u_n291_radius,u_n291_mix_angle,u_n291_rotation_xw,u_n291_rotation_yw).projected;
  float v291_p1=maker_clifford_torus_projection_field(maker_uv,vec2(0.5),u_n291_radius,u_n291_mix_angle,u_n291_rotation_xw,u_n291_rotation_yw).fourth;
  float v291_p2=maker_clifford_torus_projection_field(maker_uv,vec2(0.5),u_n291_radius,u_n291_mix_angle,u_n291_rotation_xw,u_n291_rotation_yw).valid;
  vec3 v430_p2=maker_clvn_eval(v291_p0,v291_p2,v291_p1,u_n430_frequency,u_n430_cx,u_n430_cy,u_n430_cz,u_n430_seed,u_n430_speed,u_n430_interpolation).gradient;
  fragColor=vec4(clamp(v430_p2,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
