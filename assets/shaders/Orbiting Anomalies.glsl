#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Villarceau Circle Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cubehelix Color Palette — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":25,"module_id":"screenshaver.fields.villarceau_circle_field_3d","name":"Villarceau Circle Field 3D"},{"id":34,"module_id":"screenshaver.color.cubehelix_color_palette","name":"Cubehelix Color Palette"}],"connections":[{"from":{"node":25,"id":"distance","name":"Distance","ty":"float"},"to":{"node":34,"id":"value","name":"Value","ty":"float"}},{"from":{"node":34,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n25_major_radius = 5.9833336e-1;
const float u_n25_minor_radius = 1.2025298e-1;
const float u_n25_azimuth = -1.2428571e2;
const float u_n25_speed = -7.8809524e-1;
const float u_n25_width = 2e-1;
const float u_n25_inclination_sign = 1e0;
const float u_n34_start = 5e-1;
const float u_n34_rotations = -1.5e0;
const float u_n34_hue_strength = 2e0;
const float u_n34_gamma = 1e0;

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
struct MakerAB_villarceau_circle_field_3d{float distance;float circle_mask;vec3 nearest_point;float circle_index;float validity;};
MakerAB_villarceau_circle_field_3d maker_ab_villarceau_circle_field_3d(vec3 position,float time,float major_radius,float minor_radius,float azimuth,float speed,float width,float inclination_sign){
float R=major_radius,r=minor_radius;if(r>=R)return MakerAB_villarceau_circle_field_3d(1e3,0.,vec3(0.),0.,0.);float a=radians(azimuth)+time*speed,c=cos(a),s=sin(a);vec3 e=vec3(c,s,0.),v=vec3(-s,c,0.)*sqrt(max(0.,1.-r*r/(R*R)))+vec3(0.,0.,(inclination_sign<0.?-1.:1.)*r/R);float best=1e20,idx=0.;vec3 hit=vec3(0.);for(int i=0;i<2;i++){vec3 center=e*r*(i==0?-1.:1.);vec3 q=position-center;vec2 uv=vec2(dot(q,e),dot(q,v));float l=length(uv);vec2 n=l>1e-8?uv/l:vec2(1.,0.);vec3 h=center+R*(n.x*e+n.y*v);float d=length(position-h);if(d<best){best=d;hit=h;idx=float(i);}}return MakerAB_villarceau_circle_field_3d(best,1.-smoothstep(width,width*1.5,best),hit,idx,1.);
}
struct MakerAE_cubehelix_color_palette {vec3 color;};
MakerAE_cubehelix_color_palette maker_ae_cubehelix_color_palette(float value,float start,float rotations,float hue_strength,float gamma){float t=pow(clamp(value,0.,1.),gamma),a=hue_strength*t*(1.-t)*.5,h=6.2831853*(start/3.+rotations*clamp(value,0.,1.));return MakerAE_cubehelix_color_palette(clamp(vec3(t)+a*(vec3(-.14861,-.29227,1.97294)*cos(h)+vec3(1.78277,-.90649,0)*sin(h)),0.,1.));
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
  float v25_p0=maker_ab_villarceau_circle_field_3d(vec3(maker_uv-vec2(0.5),0.0),u_time,u_n25_major_radius,u_n25_minor_radius,u_n25_azimuth,u_n25_speed,u_n25_width,u_n25_inclination_sign).distance;
  vec3 v34_p0=maker_ae_cubehelix_color_palette(v25_p0,u_n34_start,u_n34_rotations,u_n34_hue_strength,u_n34_gamma).color;
  fragColor=vec4(clamp(v34_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
