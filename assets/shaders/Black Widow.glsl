#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Primary Spectrum Palette — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spherical Inversion 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Warped Plane Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n15_scale = 1e0;
const float u_n15_offset = 0e0;
const float u_n15_speed = 0e0;
const vec3 u_n15_color_a = vec3(5.645672e-1,2.970487e-1,5.925049e-1);
const vec3 u_n15_color_b = vec3(1.1014335e-2,2.5968522e-1,3.1850177e-1);
const vec3 u_n15_color_c = vec3(8.233078e-1,2.5365442e-1,9.922955e-3);
const vec3 u_n15_color_d = vec3(5.942546e-1,2.4802583e-1,4.711365e-1);
const vec3 u_n15_color_e = vec3(8.0873257e-1,6.521252e-1,9.5807827e-1);
const float u_n100_radius = 1e0;
const float u_n100_center_x = 0e0;
const float u_n100_center_y = 0e0;
const float u_n100_center_z = 0e0;
const float u_n100_minimum_radius = 1e-1;
const float u_n102_wave_strength = 1e0;
const float u_n102_cell_strength = 1.5e0;
const float u_n102_cell_center = 5e-1;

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
vec3 maker_primary_spectrum_palette(float phase,float scale,float offset,float speed,vec3 a,vec3 b,vec3 c,vec3 d,vec3 e){
 float x=fract(phase*scale+offset+u_time*speed)*5.0;
 float i=floor(x);
 float f=fract(x);f=f*f*(3.0-2.0*f);
 if(i<1.0)return mix(a,b,f);
 if(i<2.0)return mix(b,c,f);
 if(i<3.0)return mix(c,d,f);
 if(i<4.0)return mix(d,e,f);
 return mix(e,a,f);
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
  vec3 v100_p0=(vec3(u_n100_center_x,u_n100_center_y,u_n100_center_z) + (max(u_n100_radius,0.001)*max(u_n100_radius,0.001)) * ((vec3(maker_uv,0.0))-vec3(u_n100_center_x,u_n100_center_y,u_n100_center_z)) / max(dot(((vec3(maker_uv,0.0))-vec3(u_n100_center_x,u_n100_center_y,u_n100_center_z)),((vec3(maker_uv,0.0))-vec3(u_n100_center_x,u_n100_center_y,u_n100_center_z))),max(u_n100_minimum_radius,0.001)*max(u_n100_minimum_radius,0.001)));
  float v102_p0=(v100_p0.y - u_n102_wave_strength * (0.6*sin(1.3*v100_p0.x + 0.4*u_time) + 0.4*cos(0.9*v100_p0.z - 0.25*u_time)) + (u_n102_cell_center-0.5)*u_n102_cell_strength);
  vec3 v15_p0=maker_primary_spectrum_palette(v102_p0,u_n15_scale,u_n15_offset,u_n15_speed,u_n15_color_a,u_n15_color_b,u_n15_color_c,u_n15_color_d,u_n15_color_e);
  fragColor=vec4(clamp(v15_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
