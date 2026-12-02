#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Coordinate Feedback Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spherical Inversion 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Procedural Environment Reflection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n28_iterations = 8e0;
const float u_n28_scale = 2e1;
const float u_n28_strength = 1e0;
const float u_n28_speed = 4e0;
const float u_n100_radius = 1e0;
const float u_n100_center_x = 0e0;
const float u_n100_center_y = 0e0;
const float u_n100_center_z = 0e0;
const float u_n100_minimum_radius = 1e-1;
const float u_n115_frequency = 6e0;
const float u_n115_tile_scale = 5.5e0;
const float u_n115_strength = 5e-1;
const vec3 u_n115_sky_dark = vec3(6.0453895e-2,6.0198087e-2,4.6384625e-2);
const vec3 u_n115_sky_bright = vec3(4.5175594e-1,5.572626e-2,3.0630517e-1);
const vec3 u_n115_accent_color = vec3(1e0,4.3636322e-2,0e0);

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
vec3 maker_independent_feedback(vec3 position,float time,float count,float scale,float strength,float speed){
  vec3 q=position;
  float phase=time*speed;
  int steps=int(clamp(floor(count+0.5),1.0,40.0));
  for(int k=0;k<40;k++){
    if(k>=steps)break;
    float angle=0.19+0.04*sin(phase*0.21+float(k)*0.3);
    float c=cos(angle),s=sin(angle);
    q.xy=mat2(c,-s,s,c)*q.xy;
    vec3 displacement=sin(q.yzx*1.7+vec3(0.0,1.9,3.8)+phase*0.17);
    q+=displacement*(0.18*strength/(1.0+0.12*float(k)));
  }
  return q/max(scale,0.001);
}
vec3 maker_procedural_env(vec3 direction,float frequency,float tileScale,float strength,vec3 skyDark,vec3 skyBright,vec3 accentColor){
 vec3 d=normalize(direction);
 float sky=smoothstep(-0.6,0.9,d.y);
 vec3 base=mix(skyDark,skyBright,sky);
 float f=max(frequency,0.001)/max(tileScale,0.001);
 vec2 uv=d.xz*f;
 vec2 grid=abs(fract(uv)-0.5);
 float lines=1.0-smoothstep(0.43,0.49,max(grid.x,grid.y));
 vec3 accent=accentColor*lines*(0.35+0.65*sky);
 return (base+accent)*strength;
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
  vec3 v28_p0=maker_independent_feedback(v100_p0,u_time,u_n28_iterations,u_n28_scale,u_n28_strength,u_n28_speed);
  vec3 v115_p0=maker_procedural_env(reflect(normalize(v28_p0+vec3(0.000001)),normalize(vec3(0.0,1.0,0.0)+vec3(0.000001))),u_n115_frequency,u_n115_tile_scale,u_n115_strength,u_n115_sky_dark,u_n115_sky_bright,u_n115_accent_color);
  fragColor=vec4(clamp(v115_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
