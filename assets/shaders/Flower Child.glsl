#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Smooth HSV Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multi-Scale Flow Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Animated Polygon Sector Mask — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n44_primary_strength = 2.5e-1;
const float u_n44_secondary_strength = 1.5e-1;
const float u_n44_frequency = 1.5e0;
const float u_n44_detail_ratio = 1.65e0;
const float u_n44_speed = 3e-1;
const float u_n44_phase = 0e0;
const float u_n94_sectors = 1.2e1;
const float u_n94_radius = 7e-1;
const float u_n94_opening = 7.5e-1;
const float u_n94_pulse = 2e-1;
const float u_n94_speed = 1e0;
const float u_n94_rotation = 0e0;
const float u_n94_feather = 2.122797e-3;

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
vec3 maker_smooth_hsv_color(float hue,float saturation,float value){
    float h=fract(hue)*6.0;
    vec3 phase=mod(vec3(h,h+4.0,h+2.0),6.0);
    vec3 rgb=clamp(2.0-abs(phase-3.0),0.0,1.0);
    rgb=rgb*rgb*(3.0-2.0*rgb);
    return clamp(value,0.0,1.0)*mix(vec3(1.0),rgb,clamp(saturation,0.0,1.0));
}
vec2 maker_multiscale_flow(vec2 p,float a,float b,float f,float ratio,float speed,float phase,float t){
 float w=max(abs(f),0.0001);
 vec2 q=p;
 q.x+=a*(0.72*sin(p.y*w+t*speed+phase)+0.28*sin((p.x+p.y)*w*0.73-t*speed*0.62+phase));
 q.y+=a*(0.72*sin(p.x*w-t*speed*0.86-phase)+0.28*cos((p.x-p.y)*w*0.81+t*speed*0.55));
 vec2 r=q;
 r.x+=b*sin(q.y*w*ratio+t*speed*0.78+phase);
 r.y+=b*cos(q.x*w*ratio-t*speed*0.72-phase);
 return r;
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
  vec2 v44_p0=maker_multiscale_flow(maker_uv,u_n44_primary_strength,u_n44_secondary_strength,u_n44_frequency,u_n44_detail_ratio,u_n44_speed,u_n44_phase,u_time);
  float v94_p0=maker_polygon_iris(v44_p0,u_n94_sectors,u_n94_radius,u_n94_opening,u_n94_pulse,u_n94_speed,u_n94_rotation,u_n94_feather).x;
  vec3 v22_p0=maker_smooth_hsv_color(maker_uv.x,1.0,v94_p0);
  fragColor=vec4(clamp(v22_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
