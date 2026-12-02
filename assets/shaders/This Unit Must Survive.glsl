#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Look-at Camera Direction — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Logarithmic Spherical Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multiscale Cyclic Vector Warp 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Stereographic Sphere Projection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n14_fov = 6e1;
const float u_n14_aspect = 1.7777778e0;
const float u_n108_radial_scale = 1e0;
const float u_n108_angular_scale = 1e0;
const float u_n108_radial_animation_speed = 5e-1;
const float u_n108_angular_animation_speed = 0e0;
const float u_n108_logarithmic_twist = 1e0;
const float u_n108_radius_floor = 1e-3;
const float u_n108_azimuth_offset = 0e0;
const float u_n108_polar_axis = 0e0;
const float u_n114_iterations = 3e0;
const float u_n114_frequency = 2e0;
const float u_n114_frequency_multiplier = 2e0;
const float u_n114_amplitude = 5e-1;
const float u_n114_amplitude_multiplier = 5e-1;
const float u_n114_speed = 1e0;
const float u_n114_phase_x = 0e0;
const float u_n114_phase_y = 0e0;
const float u_n114_phase_z = 0e0;
const float u_n114_permutation = 0e0;
const float u_n114_waveform = 0e0;
const float u_n147_radius = 1e0;
const float u_n147_axis = 1e0;
const float u_n147_pole = 0e0;
const float u_n147_plane_scale = 1e0;
const float u_n147_floor = 1e-6;
const float u_n147_cap = 1e4;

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
vec3 maker_look_at_camera_direction(vec3 eye,vec3 target,vec3 up,vec2 uv,float fov,float aspect){
 vec3 forward=target-eye;
 if(dot(forward,forward)<1e-10)forward=vec3(0.0,0.0,-1.0);
 forward=normalize(forward);
 vec3 upDir=dot(up,up)>1e-10?normalize(up):vec3(0.0,1.0,0.0);
 if(abs(dot(forward,upDir))>0.999)upDir=abs(forward.y)<0.9?vec3(0.0,1.0,0.0):vec3(1.0,0.0,0.0);
 vec3 right=normalize(cross(forward,upDir));
 vec3 cameraUp=cross(right,forward);
 float lens=tan(radians(clamp(fov,5.0,150.0))*0.5);
 vec2 screen=(uv*2.0-1.0)*vec2(clamp(aspect,0.25,4.0),1.0)*lens;
 return normalize(forward+right*screen.x+cameraUp*screen.y);
}
struct MakerB354LogarithmicSphericalCoordinates3D {vec3 transformed_coordinates;float radial_distance;float logarithmic_radius;float azimuth;float inclination;float twisted_azimuth;};
MakerB354LogarithmicSphericalCoordinates3D maker_b354_logarithmic_spherical_coordinates_3d(vec3 position,vec3 center,float time_offset,float scale_multiplier,float radial_scale,float angular_scale,float radial_animation_speed,float angular_animation_speed,float logarithmic_twist,float radius_floor,float azimuth_offset,float polar_axis,float tm){
vec3 p=(position-center)*scale_multiplier;if(polar_axis>.5)p=polar_axis<1.5?p.yzx:p.zxy;float r=length(p),rho=log(max(r,radius_floor)),a=length(p.xy)>1e-8?atan(p.y,p.x):0.,b=r>1e-8?acos(clamp(p.z/r,-1.,1.)):0.,t=tm+time_offset,tw=a+logarithmic_twist*rho+radians(azimuth_offset)+angular_animation_speed*t;return MakerB354LogarithmicSphericalCoordinates3D(vec3(radial_scale*rho-radial_animation_speed*t,angular_scale*b,angular_scale*tw),r,rho,a,b,tw);
}
struct MakerMCVW { vec3 warped; vec3 displacement; float magnitude; };
MakerMCVW maker_mcvw_eval(vec3 p,float t,float strength,vec3 phase,float count,float freq,float fm,float amp,float am,float speed,float px,float py,float pz,float perm,float wave){
 if(any(isnan(p))||any(isinf(p))||any(isnan(phase))||any(isinf(phase))||isnan(t)||isinf(t)||isnan(strength)||isinf(strength))return MakerMCVW(vec3(0),vec3(0),0.0);
 p=clamp(p,vec3(-1e4),vec3(1e4)); vec3 delta=vec3(0.0);
 phase=clamp(phase,vec3(-1e5),vec3(1e5))+radians(vec3(px,py,pz))+clamp(t,-1e5,1e5)*speed;
 int n=int(clamp(floor(count+0.5),1.0,8.0));
 float a=amp*clamp(strength,-4.0,4.0);
 for(int k=0;k<8;k++){
  if(k>=n)break;
  vec3 q=p+delta; vec3 v=perm<0.5?q.yzx:(perm<1.5?q.zxy:q);
  vec3 arg=v*freq+phase;
  delta+=a*(wave<0.5?sin(arg):cos(arg));
  freq=min(freq*fm,4096.0); a*=am;
 }
 return MakerMCVW(p+delta,delta,length(delta));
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
  vec3 v147_p0=maker_ssp(maker_uv,vec3(0.0,-1.0,0.0),vec3(0.0),u_n147_radius,u_n147_axis,u_n147_pole,u_n147_plane_scale,u_n147_floor,u_n147_cap).sphere;
  vec3 v14_p1=vec3(0.0,0.0,5.0);
  float v108_p3=maker_b354_logarithmic_spherical_coordinates_3d(v147_p0,v14_p1,0.0,1.0,u_n108_radial_scale,u_n108_angular_scale,u_n108_radial_animation_speed,u_n108_angular_animation_speed,u_n108_logarithmic_twist,u_n108_radius_floor,u_n108_azimuth_offset,u_n108_polar_axis,u_time).azimuth;
  vec3 v114_p1=maker_mcvw_eval(v147_p0,u_time+0.0,v108_p3,vec3(0.0),u_n114_iterations,u_n114_frequency,u_n114_frequency_multiplier,u_n114_amplitude,u_n114_amplitude_multiplier,u_n114_speed,u_n114_phase_x,u_n114_phase_y,u_n114_phase_z,u_n114_permutation,u_n114_waveform).displacement;
  fragColor=vec4(clamp(v114_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
