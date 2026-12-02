#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Vector Alignment Rotation 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Ray–Convex Polyhedron Intersection 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spherical Orbital Path 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n155_solid = 0e0;
const float u_n155_radius = 1.5579522e0;
const float u_n155_limit = 5.0208246e2;
const float u_n155_tolerance = 1.0830585e-3;
const float u_n175_radius = 1e0;
const float u_n175_inclination = 3e1;
const float u_n175_orbital_speed = 4.5e1;
const float u_n175_precession_speed = 3.007143e1;
const float u_n175_wobble_amplitude = 5e0;
const float u_n175_wobble_frequency = 1e0;
const float u_n175_initial_phase = 1.0714285e0;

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
vec3 maker_align_vector_quaternion(vec3 p, vec3 sourceDir, vec3 targetDir) {
    float aLen=length(sourceDir), bLen=length(targetDir);
    if(aLen<=1e-8 || bLen<=1e-8) return p;
    vec3 a=sourceDir/aLen, b=targetDir/bLen;
    vec3 axis=cross(a,b);
    float s=length(axis), c=clamp(dot(a,b),-1.0,1.0);
    if(s<=1e-7) {
        if(c>=0.0) return p;
        vec3 basis=abs(a.x)<=abs(a.y) && abs(a.x)<=abs(a.z) ? vec3(1,0,0) : (abs(a.y)<=abs(a.z) ? vec3(0,1,0) : vec3(0,0,1));
        vec3 u=normalize(cross(a,basis));
        return 2.0*u*dot(u,p)-p;
    }
    float halfAngle=0.5*atan(s,c);
    vec3 q=axis/s*sin(halfAngle);
    return p+2.0*cross(q,cross(q,p)+cos(halfAngle)*p);
}
vec3 maker_convex_face_normal(int shape,int i){
 if(shape==0){
  if(i==0)return vec3(0.000000000,-0.525731112,-0.850650808);
  if(i==1)return vec3(-0.525731112,-0.850650808,0.000000000);
  if(i==2)return vec3(-0.850650808,0.000000000,-0.525731112);
  if(i==3)return vec3(0.000000000,-0.525731112,0.850650808);
  if(i==4)return vec3(-0.525731112,0.850650808,0.000000000);
  if(i==5)return vec3(0.850650808,0.000000000,-0.525731112);
  if(i==6)return vec3(0.000000000,0.525731112,-0.850650808);
  if(i==7)return vec3(0.525731112,-0.850650808,0.000000000);
  if(i==8)return vec3(-0.850650808,0.000000000,0.525731112);
  if(i==9)return vec3(0.000000000,0.525731112,0.850650808);
  if(i==10)return vec3(0.525731112,0.850650808,0.000000000);
  if(i==11)return vec3(0.850650808,0.000000000,0.525731112);
 }
 if(shape==1){
  if(i==0)return vec3(-0.577350269,-0.577350269,0.577350269);
  if(i==1)return vec3(-0.577350269,0.577350269,-0.577350269);
  if(i==2)return vec3(0.577350269,-0.577350269,-0.577350269);
  if(i==3)return vec3(0.577350269,0.577350269,0.577350269);
 }
 if(shape==2){
  if(i==0)return vec3(-1.000000000,0.000000000,0.000000000);
  if(i==1)return vec3(1.000000000,0.000000000,0.000000000);
  if(i==2)return vec3(0.000000000,-1.000000000,0.000000000);
  if(i==3)return vec3(0.000000000,1.000000000,0.000000000);
  if(i==4)return vec3(0.000000000,0.000000000,-1.000000000);
  if(i==5)return vec3(0.000000000,0.000000000,1.000000000);
 }
 if(shape==3){
  if(i==0)return vec3(-0.577350269,-0.577350269,-0.577350269);
  if(i==1)return vec3(-0.577350269,-0.577350269,0.577350269);
  if(i==2)return vec3(-0.577350269,0.577350269,-0.577350269);
  if(i==3)return vec3(-0.577350269,0.577350269,0.577350269);
  if(i==4)return vec3(0.577350269,-0.577350269,-0.577350269);
  if(i==5)return vec3(0.577350269,-0.577350269,0.577350269);
  if(i==6)return vec3(0.577350269,0.577350269,-0.577350269);
  if(i==7)return vec3(0.577350269,0.577350269,0.577350269);
 }
 if(shape==4){
  if(i==0)return vec3(-0.577350269,-0.577350269,-0.577350269);
  if(i==1)return vec3(-0.577350269,-0.577350269,0.577350269);
  if(i==2)return vec3(-0.577350269,0.577350269,-0.577350269);
  if(i==3)return vec3(-0.577350269,0.577350269,0.577350269);
  if(i==4)return vec3(0.577350269,-0.577350269,-0.577350269);
  if(i==5)return vec3(0.577350269,-0.577350269,0.577350269);
  if(i==6)return vec3(0.577350269,0.577350269,-0.577350269);
  if(i==7)return vec3(0.577350269,0.577350269,0.577350269);
  if(i==8)return vec3(0.000000000,-0.356822090,-0.934172359);
  if(i==9)return vec3(-0.356822090,-0.934172359,0.000000000);
  if(i==10)return vec3(-0.934172359,0.000000000,-0.356822090);
  if(i==11)return vec3(0.000000000,-0.356822090,0.934172359);
  if(i==12)return vec3(-0.356822090,0.934172359,0.000000000);
  if(i==13)return vec3(0.934172359,0.000000000,-0.356822090);
  if(i==14)return vec3(0.000000000,0.356822090,-0.934172359);
  if(i==15)return vec3(0.356822090,-0.934172359,0.000000000);
  if(i==16)return vec3(-0.934172359,0.000000000,0.356822090);
  if(i==17)return vec3(0.000000000,0.356822090,0.934172359);
  if(i==18)return vec3(0.356822090,0.934172359,0.000000000);
  if(i==19)return vec3(0.934172359,0.000000000,0.356822090);
 }
 return vec3(0.0,0.0,1.0);
}
struct MakerConvexHit {float hit;float entry;float exit;vec3 position;vec3 normal;float face;float mask;float inside;};
MakerConvexHit maker_convex_intersect(vec3 origin,vec3 direction,vec3 center,float solid,float radius,float limit,float tolerance){
 MakerConvexHit result=MakerConvexHit(-1.0,-1.0,-1.0,vec3(0.0),vec3(0.0),-1.0,0.0,0.0);
 int shape=int(clamp(floor(solid+0.5),0.0,4.0)); int count=shape==0?12:shape==1?4:shape==2?6:shape==3?8:20;
 vec3 o=origin-center; float len=length(direction); float eps=clamp(tolerance,0.00001,0.01); float lo=-1e30,hi=1e30; int enter=-1,leave=-1; bool inside=true; bool miss=false;
 vec3 d=direction/max(len,1e-12);
 for(int i=0;i<20;i++){if(i>=count)break; vec3 n=maker_convex_face_normal(shape,i); float gap=radius-dot(n,o); if(gap<0.0)inside=false; float slope=dot(n,d);
 if(abs(slope)<eps*0.001){if(gap<0.0)miss=true;continue;} float t=gap/slope;
 if(slope<0.0){if(t>lo){lo=t;enter=i;}}else{if(t<hi){hi=t;leave=i;}}
 }
 result.inside=inside?1.0:0.0; if(len<1e-12||miss||lo>hi||hi<0.0)return result;
 float t=inside?hi:lo; int face=inside?leave:enter; if(t<0.0||t>limit||face<0)return result;
 result.hit=t; result.entry=lo; result.exit=hi; result.position=origin+d*t; result.normal=maker_convex_face_normal(shape,face); result.face=float(face); result.mask=1.0; return result;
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
  vec3 v76_p0=maker_align_vector_quaternion(vec3(maker_uv,0.0),vec3(0.0,0.0,1.0),vec3(0.0,1.0,0.0));
  float v155_p2=maker_convex_intersect(vec3(0.0,0.0,-4.0),normalize(vec3(maker_uv,1.5)),v76_p0,u_n155_solid,u_n155_radius,u_n155_limit,u_n155_tolerance).exit;
  vec3 v175_p3=maker_orbit(u_time+v155_p2,vec3(0.0),u_n175_radius+0.0,u_n175_inclination,u_n175_orbital_speed,u_n175_precession_speed,u_n175_wobble_amplitude,u_n175_wobble_frequency,u_n175_initial_phase).velocity;
  fragColor=vec4(clamp(v175_p3,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
