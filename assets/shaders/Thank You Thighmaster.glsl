#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Depth-Gated Axis Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Icosahedral Face Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Clifford Torus Projection Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n120_x_amplitude = 3.5e-1;
const float u_n120_y_amplitude = 3.5e-1;
const float u_n120_frequency = 1.4e0;
const float u_n120_speed = 7e-1;
const float u_n120_start_depth = 0e0;
const float u_n120_fade_depth = 1e0;
const float u_n120_phase_offset = 1.57e0;
const float u_n387_radius = 1e0;
const float u_n387_mix_angle = 4.5e1;
const float u_n387_rotation_xw = 0e0;
const float u_n387_rotation_yw = 0e0;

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
vec3 maker_depth_gated_axis_warp(vec3 p,float ax,float ay,float freq,float speed,float start,float fade,float phase){
    float depth=p.z-start;
    float gate=smoothstep(0.0,max(fade,0.001),depth);
    float theta=depth*freq+u_time*speed;
    vec2 shift=vec2(sin(theta),sin(theta+phase))*vec2(ax,ay)*gate;
    return vec3(p.xy+shift,p.z);
}
struct MakerIcosaFace { vec3 center; vec3 a; vec3 b; vec3 c; float index; vec3 bary; };
MakerIcosaFace maker_icosa_face(vec3 p){
 const vec3 vertices[12]=vec3[12](vec3(0.0000000000,-0.5257311121,-0.8506508084),
vec3(0.0000000000,-0.5257311121,0.8506508084),
vec3(0.0000000000,0.5257311121,-0.8506508084),
vec3(0.0000000000,0.5257311121,0.8506508084),
vec3(-0.5257311121,-0.8506508084,0.0000000000),
vec3(-0.5257311121,0.8506508084,0.0000000000),
vec3(0.5257311121,-0.8506508084,0.0000000000),
vec3(0.5257311121,0.8506508084,0.0000000000),
vec3(-0.8506508084,0.0000000000,-0.5257311121),
vec3(0.8506508084,0.0000000000,-0.5257311121),
vec3(-0.8506508084,0.0000000000,0.5257311121),
vec3(0.8506508084,0.0000000000,0.5257311121));
 const ivec3 faces[20]=ivec3[20](ivec3(0,2,9),
ivec3(0,4,8),
ivec3(0,6,4),
ivec3(0,8,2),
ivec3(0,9,6),
ivec3(1,3,10),
ivec3(1,4,6),
ivec3(1,6,11),
ivec3(1,10,4),
ivec3(1,11,3),
ivec3(2,5,7),
ivec3(2,7,9),
ivec3(2,8,5),
ivec3(3,5,10),
ivec3(3,7,5),
ivec3(3,11,7),
ivec3(4,10,8),
ivec3(5,8,10),
ivec3(6,9,11),
ivec3(7,11,9));
 float m=max(abs(p.x),max(abs(p.y),abs(p.z))); vec3 q=m>0.0?normalize(p/m):vec3(0.0,1.0,0.0);
 float best=-2.0; int idx=0; vec3 n=vec3(0.0);
 for(int i=0;i<20;++i){ivec3 f=faces[i];vec3 cn=normalize(vertices[f.x]+vertices[f.y]+vertices[f.z]);float s=dot(q,cn);if(s>best){best=s;idx=i;n=cn;}}
 ivec3 f=faces[idx];vec3 a=vertices[f.x],b=vertices[f.y],c=vertices[f.z];
 vec3 x=q*(dot(n,a)/max(best,0.000001));vec3 e=b-a,g=c-a,r=x-a;
 float ee=dot(e,e),eg=dot(e,g),gg=dot(g,g),re=dot(r,e),rg=dot(r,g),den=ee*gg-eg*eg;
 float u=(gg*re-eg*rg)/den,w=(ee*rg-eg*re)/den;
 vec3 bary=max(vec3(1.0-u-w,u,w),vec3(0.0));bary/=max(bary.x+bary.y+bary.z,0.000001);
 return MakerIcosaFace(n,a,b,c,float(idx),bary);
}

struct MakerShape2 {vec3 projected; float fourth; float valid;};
MakerShape2 maker_clifford_torus_projection_field(vec2 position,vec2 center,float radius,float mix_angle,float rotation_xw,float rotation_yw){
vec2 a=(position-center)*6.2831853;float b=radians(mix_angle);vec4 q=vec4(cos(b)*vec2(cos(a.x),sin(a.x)),sin(b)*vec2(cos(a.y),sin(a.y)));float c=cos(radians(rotation_xw)),s=sin(radians(rotation_xw));q.xw=mat2(c,s,-s,c)*q.xw;c=cos(radians(rotation_yw));s=sin(radians(rotation_yw));q.yw=mat2(c,s,-s,c)*q.yw;float d=1.-q.w;return MakerShape2(radius*q.xyz/max(d,1e-5),q.w,step(1e-5,d));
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
  vec3 v387_p0=maker_clifford_torus_projection_field(maker_uv,vec2(0.5),u_n387_radius,u_n387_mix_angle,u_n387_rotation_xw,u_n387_rotation_yw).projected;
  vec3 v120_p0=maker_depth_gated_axis_warp(v387_p0,u_n120_x_amplitude,u_n120_y_amplitude,u_n120_frequency,u_n120_speed,u_n120_start_depth,u_n120_fade_depth,u_n120_phase_offset);
  vec3 v139_p5=maker_icosa_face(v120_p0).bary;
  fragColor=vec4(clamp(v139_p5,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
