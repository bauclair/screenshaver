#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Three-Color Cycling Palette — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Organic Coordinate Mutation 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Sinusoidal Tunnel Path 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * 3D Grid Ray Step — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n22_shift = 0e0;
const float u_n22_cycle_speed = 0e0;
const vec3 u_n22_color_a = vec3(7.991414e-1,5.261807e-1,1.8384013e-1);
const vec3 u_n22_color_b = vec3(9.371992e-1,9.625965e-1,3.428731e-1);
const vec3 u_n22_color_c = vec3(7.228646e-1,6.1790824e-1,1.3330093e-1);
const float u_n37_strength = 2.5e-1;
const float u_n37_frequency = 3e0;
const float u_n37_speed = 3e-1;
const float u_n37_phase = 0e0;
const float u_n40_horizontal_amplitude = 2.5e0;
const float u_n40_vertical_amplitude = 1.8e0;
const float u_n40_horizontal_frequency = 1.1e-1;
const float u_n40_vertical_frequency = 1.4e-1;
const float u_n40_horizontal_phase = 0e0;
const float u_n40_vertical_phase = 1.5708e0;
const float u_n40_speed = 0e0;
const float u_n40_path_mode = 0e0;
const float u_n40_horizontal_slope = 0e0;
const float u_n40_vertical_slope = 0e0;
const float u_n78_cell_size = 1e0;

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
vec3 maker_abs_three_palette(float v,float shift,float cycle,vec3 a,vec3 b,vec3 c){float t=fract(v+shift+u_time*cycle*0.1);return t<0.5?mix(a,b,t*2.0):mix(b,c,(t-0.5)*2.0);}
vec3 maker_bio_mutate(vec3 p,float strength,float frequency,float speed,float phase){
 vec3 q=p*max(frequency,0.001);float t=u_time*speed+phase;
 vec3 w=vec3(sin(q.y+0.61*q.z+t),sin(q.z-0.73*q.x+0.8*t),sin(q.x+0.47*q.y-0.6*t));
 return p+strength*w;
}
vec2 maker_sinusoidal_tunnel_offset(vec3 p,float ax,float ay,float fx,float fy,float phx,float phy,float speed,float mode,float sx,float sy){
 vec2 linear=vec2(sx,sy)*p.z;
 if(mode>=0.5 && mode<1.5) return linear;
 float t=u_time*speed;
 vec2 wave=vec2(ax*sin(p.z*fx+phx+t),ay*sin(p.z*fy+phy+t));
 return mode>=1.5 ? wave+linear : wave;
}
vec3 maker_sinusoidal_tunnel_warp(vec3 p,float ax,float ay,float fx,float fy,float phx,float phy,float speed,float mode,float sx,float sy){
 vec2 d=maker_sinusoidal_tunnel_offset(p,ax,ay,fx,fy,phx,phy,speed,mode,sx,sy);
 return vec3(p.xy-d,p.z);
}
vec4 maker_grid_ray_step(vec3 p,vec3 d,float cellSize){float s=max(cellSize,0.00001);vec3 c=floor(p/s);if(dot(d,d)<1e-12)return vec4(c,-1.0);vec3 edge=vec3(d.x>0.0?c.x+1.0:c.x,d.y>0.0?c.y+1.0:c.y,d.z>0.0?c.z+1.0:c.z)*s;vec3 t=vec3(d.x==0.0?1e30:(edge.x-p.x)/d.x,d.y==0.0?1e30:(edge.y-p.y)/d.y,d.z==0.0?1e30:(edge.z-p.z)/d.z);t=max(t,vec3(0.0));float dt=min(t.x,min(t.y,t.z));vec3 delta=vec3(t.x<=dt+1e-6?sign(d.x):0.0,t.y<=dt+1e-6?sign(d.y):0.0,t.z<=dt+1e-6?sign(d.z):0.0);return vec4(c+delta,dt);}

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
  vec3 v37_p0=maker_bio_mutate(vec3(maker_uv,0.0),u_n37_strength,u_n37_frequency,u_n37_speed,u_n37_phase);
  vec3 v40_p0=maker_sinusoidal_tunnel_warp(v37_p0,u_n40_horizontal_amplitude,u_n40_vertical_amplitude,u_n40_horizontal_frequency,u_n40_vertical_frequency,u_n40_horizontal_phase,u_n40_vertical_phase,u_n40_speed,u_n40_path_mode,u_n40_horizontal_slope,u_n40_vertical_slope);
  float v78_p0=maker_grid_ray_step(v40_p0,normalize(vec3(1.0,0.4,0.3)),u_n78_cell_size).w;
  vec3 v22_p0=maker_abs_three_palette(v78_p0,u_n22_shift,u_n22_cycle_speed,u_n22_color_a,u_n22_color_b,u_n22_color_c);
  fragColor=vec4(clamp(v22_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
