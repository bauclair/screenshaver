#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Axial Twist and Pulse Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Gyroid Surface Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spherical Orbital Path 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n39_twist_rate = 3.5e-1;
const float u_n39_twist_speed = 3e-1;
const float u_n39_pulse_frequency = 2e0;
const float u_n39_pulse_depth = 1.5e-1;
const float u_n39_pulse_speed = 1e0;
const float u_n39_minimum_scale = 2e-1;
const float u_n39_coordinate_mapping = 0e0;
const float u_n39_x_mapping_frequency = 1e0;
const float u_n39_y_mapping_frequency = 1e0;
const float u_n39_mapping_amplitude = 1e0;
const float u_n39_mapping_influence = 1e0;
const float u_n145_frequency = 3e0;
const float u_n145_level = 0e0;
const float u_n145_thickness = 2e-1;
const float u_n145_speed = 0e0;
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
vec3 maker_axial_twist_and_pulse_warp(vec3 p,float time,float twist_rate,float twist_speed,float pulse_frequency,float pulse_depth,float pulse_speed,float minimum_scale){
  float angle=p.z*twist_rate+time*twist_speed;
  float cs=cos(angle),sn=sin(angle);
  vec2 rotated=vec2(cs*p.x-sn*p.y,sn*p.x+cs*p.y);
  float depth=clamp(pulse_depth,0.0,0.9);
  float scale=1.0+depth*sin(p.z*pulse_frequency+time*pulse_speed);
  scale=max(scale,max(minimum_scale,0.05));
  return vec3(rotated*scale,p.z);
}
vec3 maker_axial_twist_extended(vec3 p,float t,float tr,float ts,float pf,float pd,float ps,float ms,float tm,float dm,float mode,float fx,float fy,float amp,float influence){
  if(mode<0.5 && tm==0.0 && dm==1.0) return maker_axial_twist_and_pulse_warp(p,t,tr,ts,pf,pd,ps,ms);
  vec2 q=p.xy;
  if(mode>=0.5) q=mix(q,amp*sin(q*vec2(fx,fy)),clamp(influence,0.0,1.0));
  float angle=p.z*tr+t*ts+tm;
  float cs=cos(angle),sn=sin(angle);
  vec2 rotated=vec2(cs*q.x-sn*q.y,sn*q.x+cs*q.y);
  float depth=clamp(pd*max(dm,0.0),0.0,0.9);
  float scale=max(1.0+depth*sin(p.z*pf+t*ps),max(ms,0.05));
  return vec3(rotated*scale,p.z);
}
float maker_bio_gyroid(vec3 p,float freq,float level,float speed){
 vec3 q=p*max(freq,0.001)+vec3(0.0,0.0,u_time*speed);
 return (sin(q.x)*cos(q.y)+sin(q.y)*cos(q.z)+sin(q.z)*cos(q.x))/1.5-level;
}
float maker_bio_gyroid_shell(vec3 p,float freq,float level,float thickness,float speed){
 float f=abs(maker_bio_gyroid(p,freq,level,speed));
 float t=max(thickness,0.001);
 return 1.0-smoothstep(t*0.5,t,f);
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
  vec3 v39_p0=maker_axial_twist_extended(vec3(maker_uv,0.0),u_time,u_n39_twist_rate,u_n39_twist_speed,u_n39_pulse_frequency,u_n39_pulse_depth,u_n39_pulse_speed,u_n39_minimum_scale,0.0,1.0,u_n39_coordinate_mapping,u_n39_x_mapping_frequency,u_n39_y_mapping_frequency,u_n39_mapping_amplitude,u_n39_mapping_influence);
  float v145_p0=maker_bio_gyroid(v39_p0,u_n145_frequency,u_n145_level,u_n145_speed);
  vec3 v175_p3=maker_orbit(u_time+v145_p0,vec3(0.0),u_n175_radius+0.0,u_n175_inclination,u_n175_orbital_speed,u_n175_precession_speed,u_n175_wobble_amplitude,u_n175_wobble_frequency,u_n175_initial_phase).velocity;
  fragColor=vec4(clamp(v175_p3,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
