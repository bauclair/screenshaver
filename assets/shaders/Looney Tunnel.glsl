#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cylindrical Direction Projection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Inversion Fold 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spherical Orbital Path 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n45_projection_axis = 2e0;
const float u_n45_cylinder_radius = 1e0;
const float u_n45_angular_scale = 1e0;
const float u_n45_axial_scale = 1e0;
const float u_n45_angular_speed = 0e0;
const float u_n45_axial_speed = 0e0;
const float u_n45_angular_offset = 0e0;
const float u_n45_axial_offset = 0e0;
const float u_n45_radial_floor = 1e-3;
const float u_n45_axial_mapping = 0e0;
const float u_n55_iterations = 5e0;
const float u_n55_fold_center = 3.5e-1;
const float u_n55_inversion = 9e-1;
const float u_n55_radius_floor = 1.5e-1;
const float u_n55_offset = 6.5e-1;
const float u_n55_fold_convention = 0e0;
const float u_n55_translation_profile = 0e0;
const float u_n55_initial_reflection = 0e0;
const float u_n55_transform_order = 0e0;
const float u_n55_permutation = 0e0;
const float u_n175_radius = 1e0;
const float u_n175_inclination = 3e1;
const float u_n175_orbital_speed = 4.5e1;
const float u_n175_precession_speed = 5e0;
const float u_n175_wobble_amplitude = 5e0;
const float u_n175_wobble_frequency = 1e0;
const float u_n175_initial_phase = 0e0;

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

vec3 maker_cdp_direction(vec3 d){
 float m=max(max(abs(d.x),abs(d.y)),abs(d.z));
 if(m<=0.0)return vec3(0.0);
 vec3 q=d/m;return q/length(q);
}
vec3 maker_cdp_axes(vec3 d,float axis){
 vec3 q=maker_cdp_direction(d);
 return axis<0.5?q.yzx:(axis<1.5?q.zxy:q);
}
vec4 maker_cdp_geometry(vec3 d,float axis,float radius,float floor_r){
 vec3 q=maker_cdp_axes(d,axis);
 float r=length(q.xy),eps=clamp(floor_r,0.0001,0.1);
 if(dot(q,q)==0.0)return vec4(0.0);
 float s=max(radius,0.0)/max(r,eps);
 float u=r>0.0?atan(q.y,q.x)/6.283185307179586+0.5:0.5;
 return vec4(u,s*q.z,r,s);
}
vec2 maker_cdp_project(vec3 d,float t,float am,float zm,float axis,float radius,float ascale,float zscale,float aspeed,float zspeed,float aoffset,float zoffset,float floor_r,float mapping){
 vec4 g=maker_cdp_geometry(d,axis,radius,floor_r);
 if(g.w==0.0)return vec2(0.0);
 float z=mapping>=0.5?abs(g.y):g.y;
 return vec2(g.x*ascale+aoffset/360.0+t*aspeed+am,z*zscale+zoffset+t*zspeed+zm);
}
float maker_cdp_valid(vec3 d,float axis,float floor_r){
 return step(clamp(floor_r,0.0001,0.1),length(maker_cdp_axes(d,axis).xy));
}
struct MakerInversionResult { vec3 position; float scale; float log_scale; };
MakerInversionResult maker_modulated_inversion(vec3 p,float count,float center,float gain,float radius_floor,float shift,float cm,float gm,float tm,float convention,float profile,float reflection,vec3 axis_gain,vec3 axis_translation,float transform_order,float permutation){
 float c=clamp(center+cm,-3.0,3.0),g=clamp(gain+gm,0.0,10.0),b=clamp(shift+tm,-10.0,10.0);
 float rf=clamp(radius_floor,0.001,2.0);
 vec3 q=reflection<0.5?p:(reflection<1.5?abs(p):-abs(p));
 vec3 translation=profile<0.5?vec3(b,b*0.73,b*1.19):vec3(b);
 float ls=0.0;
 int n=int(clamp(floor(count+0.5),1.0,32.0));
 for(int i=0;i<32;++i){
  if(i>=n)break;
  vec3 v=convention<0.5?abs(q-vec3(c)):abs(q)-vec3(c);
  if(transform_order>=0.5)v=q;
  float factor=g/max(dot(v,v),rf*rf);
  ls+=log(max(factor,1e-35));
  vec3 delta=clamp(axis_translation,vec3(-10.0),vec3(10.0));
  vec3 next=transform_order<0.5?abs(v)*factor-translation+delta:abs(v*factor-translation+delta);
  next*=clamp(axis_gain,vec3(-10.0),vec3(10.0));
  int perm=int(clamp(floor(permutation+0.5),0.0,5.0));
  if(perm==1)next=next.xzy;
  else if(perm==2)next=next.yxz;
  else if(perm==3)next=next.yzx;
  else if(perm==4)next=next.zxy;
  else if(perm==5)next=next.zyx;
  q=clamp(next,vec3(-10000.0),vec3(10000.0));
 }
 return MakerInversionResult(q,g<=0.0?0.0:exp(clamp(ls,-80.0,80.0)),g<=0.0?-80.0:ls);
}
struct MakerOrbit {vec3 p;vec3 radial;vec3 tangent;vec3 velocity;vec3 lateral;float speed;};
vec3 maker_orbit_rx(vec3 p,float a){return vec3(p.x,cos(a)*p.y-sin(a)*p.z,sin(a)*p.y+cos(a)*p.z);}
vec3 maker_orbit_rz(vec3 p,float a){return vec3(cos(a)*p.x-sin(a)*p.y,sin(a)*p.x+cos(a)*p.y,p.z);}
MakerOrbit maker_orbit(float t,vec3 c,float r,float inc,float os,float ps,float wa,float wf,float phase){r=clamp(r,0.0,20.0);float w=radians(os),v=radians(ps),k=6.28318530718*wf,a=w*t+radians(phase),b=radians(wa)*sin(k*t),bd=radians(wa)*k*cos(k*t);vec3 u=vec3(cos(a)*cos(b),sin(a)*cos(b),sin(b));vec3 du=w*vec3(-sin(a)*cos(b),cos(a)*cos(b),0.0)+bd*vec3(-cos(a)*sin(b),-sin(a)*sin(b),cos(b));vec3 n=maker_orbit_rz(maker_orbit_rx(u,radians(inc)),v*t);vec3 vel=r*(maker_orbit_rz(maker_orbit_rx(du,radians(inc)),v*t)+v*cross(vec3(0,0,1),n));float s=length(vel);vec3 tangent=s>1e-8?vel/s:normalize(cross(abs(n.z)<0.9?vec3(0,0,1):vec3(1,0,0),n));return MakerOrbit(c+r*n,n,tangent,vel,normalize(cross(n,tangent)),s);}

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
  float v45_p3=maker_cdp_geometry(vec3(maker_uv, 1.0),u_n45_projection_axis,u_n45_cylinder_radius,u_n45_radial_floor).z;
  float v55_p2=maker_modulated_inversion(vec3(maker_uv,0.35),u_n55_iterations,u_n55_fold_center,u_n55_inversion,u_n55_radius_floor,u_n55_offset,v45_p3,0.0,0.0,u_n55_fold_convention,u_n55_translation_profile,u_n55_initial_reflection,vec3(1.0),vec3(0.0),u_n55_transform_order,u_n55_permutation).log_scale;
  vec3 v175_p3=maker_orbit(u_time+v55_p2,vec3(0.0),u_n175_radius+0.0,u_n175_inclination,u_n175_orbital_speed,u_n175_precession_speed,u_n175_wobble_amplitude,u_n175_wobble_frequency,u_n175_initial_phase).velocity;
  fragColor=vec4(clamp(v175_p3,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
