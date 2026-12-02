#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Look-at Camera Direction — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Angular Wave Background — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Animated Polygon Sector Mask — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n168_fov = 6e1;
const float u_n168_aspect = 1.7777778e0;
const float u_n171_speed = 1e0;
const float u_n171_scale = 1e0;
const vec3 u_n171_color_a = vec3(8.428134e-1,4.5483157e-1,4.4033805e-1);
const vec3 u_n171_color_b = vec3(3.9824557e-2,2.476909e-1,8.090868e-1);
const vec3 u_n171_color_c = vec3(1.3681667e-1,4.5341802e-1,6.123846e-1);
const vec3 u_n171_color_d = vec3(9.3987036e-1,8.514939e-1,7.2219855e-1);
const float u_n254_sectors = 1.2e1;
const float u_n254_radius = 7e-1;
const float u_n254_opening = 7.5e-1;
const float u_n254_pulse = 2e-1;
const float u_n254_speed = 1e0;
const float u_n254_rotation = 0e0;
const float u_n254_feather = 8e-3;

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
vec3 maker_angular_waves(vec3 direction,float time,float frequency,vec3 a,vec3 b,vec3 c,vec3 d){
 vec3 ray=normalize(direction);
 float angle=atan(ray.x,ray.z)*frequency;
 float k=clamp(ray.y*0.5+0.5,0.0,1.0);
 float mask=1.0-smoothstep(0.5,0.8,k);
 float w1=sin(angle*2.0+time)*sin(angle*10.0+time)*sin(angle*4.0);
 float w2=sin(angle*10.0+time+10.0)*sin(angle*2.0+time+10.0)*sin(angle*6.0+10.0);
 float w3=sin(angle*5.0+time+20.0)*sin(angle*3.0+time+30.0)*sin(angle*8.0+20.0);
 float w4=sin(angle*3.0+time+30.0)*sin(angle*5.0+time+20.0)*sin(angle*10.0+30.0);
 return max(vec3(0.0),vec3(1.0-k)+mask*(w1*a+w2*b+w3*c+w4*d));
}
// Independently designed polar-sector iris mask; no source-shader expressions reused.
vec4 maker_polygon_iris(vec2 p,float sectors,float radius,float opening,float pulse,float speed,float rotation,float feather){
 float count=clamp(floor(sectors+0.5),3.0,32.0);
 float tau=6.283185307179586;
 float wedge=tau/count;
 float angle=atan(p.y,p.x)-rotation;
 float sectorIndex=mod(floor((angle+0.5*wedge)/wedge),count);
 float localAngle=mod(angle+0.5*wedge,wedge)-0.5*wedge;
 float phase=0.5+0.5*sin(u_time*speed);
 float animated=clamp(opening+pulse*(2.0*phase-1.0),0.02,1.0);
 float halfWidth=0.5*wedge*animated;
 float edge=max(feather,0.0001);
 float radial=length(p);
 // A radial taper makes the aperture read as a polygonal shutter rather than a ring of rectangles.
 float taperedWidth=halfWidth*clamp(1.0-0.22*radial/max(radius,0.0001),0.15,1.0);
 float angularDistance=(abs(localAngle)-taperedWidth)*max(radial,0.025);
 float angularMask=1.0-smoothstep(-edge,edge,angularDistance);
 float radialMask=1.0-smoothstep(max(radius-edge,0.0),radius+edge,radial);
 float mask=clamp(angularMask*radialMask,0.0,1.0);
 vec2 sectorUV=vec2(localAngle/max(halfWidth,0.0001)*0.5+0.5,radial/max(radius,0.0001));
 return vec4(mask,sectorUV,sectorIndex);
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
  vec2 v254_p1=maker_polygon_iris(maker_uv,u_n254_sectors,u_n254_radius,u_n254_opening,u_n254_pulse,u_n254_speed,u_n254_rotation,u_n254_feather).yz;
  vec3 v168_p0=maker_look_at_camera_direction(vec3(0.0,0.0,5.0),vec3(0.0),vec3(0.0,1.0,0.0),v254_p1,u_n168_fov,u_n168_aspect);
  vec3 v171_p0=maker_angular_waves(v168_p0,u_time*u_n171_speed,u_n171_scale,u_n171_color_a,u_n171_color_b,u_n171_color_c,u_n171_color_d);
  fragColor=vec4(clamp(v171_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
