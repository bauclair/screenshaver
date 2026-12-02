#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Linear RGB Gradient — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Deep FBM Domain Warp — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Anisotropic Radial Glow Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const vec3 u_n22_start_color = vec3(7.6958185e-1,4.724159e-3,5.0354916e-1);
const vec3 u_n22_end_color = vec3(7.595306e-1,8.34998e-1,5.61726e-1);
const float u_n22_input_min = 0e0;
const float u_n22_input_max = 1e0;
const float u_n22_clamp_interpolation = 1e0;
const float u_n50_strength = 1.3928572e0;
const float u_n50_speed = 3.2976195e-1;
const float u_n50_octaves = 6.5e0;
const float u_n93_x_scale = 5.6641965e0;
const float u_n93_y_scale = 3.363759e1;
const float u_n93_rotation = -7.114286e1;
const float u_n93_intensity = 1.0809525e1;
const float u_n93_falloff = 1.4285742e0;
const float u_n93_exponent = 1.8589282e0;
const float u_n93_mode = 0e0;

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
vec3 maker_linear_rgb_gradient(float v, vec3 a, vec3 b, float lo, float hi, float clamp_mode) {
    float span = hi - lo;
    float t = 0.0;
    if (abs(span) < 1e-7) t = step(lo, v);
    else t = (v - lo) / span;
    if (clamp_mode >= 0.5) t = clamp(t, 0.0, 1.0);
    return mix(a, b, t);
}
uint maker_fbm_mixbits(uint v){
  v^=v>>16;
  v*=0x7feb352du;
  v^=v>>15;
  v*=0x846ca68bu;
  return v^(v>>16);
}
float maker_fbm_cell(ivec2 cell){
  uint h=maker_fbm_mixbits(uint(cell.x)*0x9e3779b9u ^ uint(cell.y)*0x85ebca6bu);
  return float(h & 0x00ffffffu)/16777215.0;
}
float maker_fbm_value(vec2 p){
  ivec2 cell=ivec2(floor(p));
  vec2 f=fract(p);
  vec2 w=f*f*(3.0-2.0*f);
  float bottom=mix(maker_fbm_cell(cell),maker_fbm_cell(cell+ivec2(1,0)),w.x);
  float top=mix(maker_fbm_cell(cell+ivec2(0,1)),maker_fbm_cell(cell+ivec2(1,1)),w.x);
  return mix(bottom,top,w.y);
}
float maker_warp_fbm(vec2 p,int steps){
  float amp=1.0,sum=0.0,norm=0.0;
  for(int k=0;k<8;k++){
    if(k>=steps)break;
    sum+=amp*maker_fbm_value(p);
    norm+=amp;
    p=p*2.0+vec2(7.0,-3.0);
    amp*=0.55;
  }
  return sum/max(norm,0.0001);
}
vec2 maker_warp_pair(vec2 p,int steps,float t){
  return vec2(maker_warp_fbm(p+vec2(13.0,2.0)+t*vec2(0.2,-0.1),steps),
              maker_warp_fbm(p+vec2(-4.0,17.0)+t*vec2(-0.13,0.19),steps))-0.5;
}
vec2 maker_warp_independent(vec2 p,float speed,float strength,float oct){
  int steps=int(clamp(floor(oct+0.5),1.0,8.0));
  float t=u_time*speed;
  vec2 first=maker_warp_pair(p,steps,t);
  return p+strength*(first+0.5*maker_warp_pair(p+strength*first,steps,t+1.0));
}
struct MakerARG {float glow;float normalized;float distance;};
MakerARG maker_arg(vec2 p,vec2 c,float offset,float mult,float sx,float sy,float rotation,float intensity,float k,float e,float mode){
 if(any(isnan(p))||any(isinf(p))||any(isnan(c))||any(isinf(c))||isnan(offset)||isinf(offset)||isnan(mult)||isinf(mult))return MakerARG(0.0,0.0,0.0);
 if(any(greaterThan(abs(p),vec2(1e8)))||any(greaterThan(abs(c),vec2(1e8))))return MakerARG(0.0,0.0,0.0);
 float a=radians(mod(rotation+mod(offset,360.0),360.0));float co=cos(a),si=sin(a);vec2 q=p-c;float d=length(vec2(co*q.x+si*q.y,-si*q.x+co*q.y)*vec2(sx,sy));float x=k*d;float f;
 if(mode<0.5)f=exp(-min(80.0,e*log(1.0+x)));else if(mode<1.5)f=exp(-min(80.0,e*x));else f=exp(-min(80.0,e*x*x));
 return MakerARG(intensity*clamp(mult,0.0,32.0)*f,f,d);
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
  vec2 v50_p0=maker_warp_independent(maker_uv,u_n50_speed,u_n50_strength,u_n50_octaves);
  float v93_p0=maker_arg(maker_uv,v50_p0,0.0,1.0,u_n93_x_scale,u_n93_y_scale,u_n93_rotation,u_n93_intensity,u_n93_falloff,u_n93_exponent,u_n93_mode).glow;
  vec3 v22_p0=maker_linear_rgb_gradient(v93_p0,u_n22_start_color,u_n22_end_color,u_n22_input_min,u_n22_input_max,u_n22_clamp_interpolation);
  fragColor=vec4(clamp(v22_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
